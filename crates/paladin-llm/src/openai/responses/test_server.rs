//! A counting local HTTP server for the no-re-send guards (test-only).
//!
//! Phase 66 guards "a call that may have been sent is never sent again". Asserting that through
//! mockito's hit record is a race: mockito records a hit only after its handler has returned, so
//! a handler that blocks for longer than the client's timeout (the very shape of a post-send
//! timeout test) lets a client that gave up at 1 s run `mock.assert_async()` before the hit is
//! recorded, and a loaded runner loses (review finding WR-04).
//!
//! [`CountingServer`] counts at arrival instead: the counter is incremented as soon as a request
//! head has been read, before a single byte of the reply is written, so by the time the client
//! has timed out (it cannot time out before the head left its socket) the count is already final
//! for any send the adapter made.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// What the server does with a connection once its request has arrived and been counted.
#[derive(Debug, Clone)]
pub(crate) enum Reply {
    /// Write nothing, hold the socket for the duration, then close it. A client waiting for the
    /// response head times out here.
    Silent(Duration),
    /// Wait, then write the given complete HTTP/1.1 response (see [`ok_json`]).
    After(Duration, String),
    /// Write the prefix (a status line, headers and any body bytes), then hold the socket for the
    /// duration without finishing the response. A client reading the body times out here.
    Partial {
        /// The bytes to write at once, verbatim.
        prefix: String,
        /// How long to hold the connection open afterwards.
        hold: Duration,
    },
}

/// A complete `200` response with a JSON body, closing the connection afterwards.
pub(crate) fn ok_json(body: &str) -> String {
    format!(
        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\
         connection: close\r\n\r\n{body}",
        body.len()
    )
}

/// A local server on `127.0.0.1` that counts the requests that arrive.
#[derive(Debug)]
pub(crate) struct CountingServer {
    port: u16,
    arrivals: Arc<AtomicUsize>,
    accept_loop: tokio::task::JoinHandle<()>,
}

impl Drop for CountingServer {
    fn drop(&mut self) {
        self.accept_loop.abort();
    }
}

/// Start a [`CountingServer`] that plays `reply` for every request.
///
/// # Panics
///
/// When the loopback listener cannot be bound; a test cannot proceed without it.
pub(crate) async fn start(reply: Reply) -> CountingServer {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("a loopback listener binds");
    let port = listener
        .local_addr()
        .expect("a bound listener has an address")
        .port();
    let arrivals = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&arrivals);
    let accept_loop = tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            let counter = Arc::clone(&counter);
            let reply = reply.clone();
            tokio::spawn(async move { serve(socket, counter, reply).await });
        }
    });
    CountingServer {
        port,
        arrivals,
        accept_loop,
    }
}

impl CountingServer {
    /// The base URL, `http://127.0.0.1:<port>`.
    pub(crate) fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// How many requests have arrived so far.
    pub(crate) fn arrivals(&self) -> usize {
        self.arrivals.load(Ordering::SeqCst)
    }

    /// Poll every 10 ms until `at_least` requests have arrived or `within` has passed; return the
    /// count at that moment.
    pub(crate) async fn wait_for_arrivals(&self, at_least: usize, within: Duration) -> usize {
        let deadline = tokio::time::Instant::now() + within;
        loop {
            let seen = self.arrivals();
            if seen >= at_least || tokio::time::Instant::now() >= deadline {
                return seen;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }
}

/// The index just past the blank line that ends a request head, if the buffer holds one.
fn head_end(buffer: &[u8]) -> Option<usize> {
    buffer
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .map(|at| at + 4)
}

/// The `content-length` a request head declares (0 when absent).
fn declared_length(head: &[u8]) -> usize {
    String::from_utf8_lossy(head)
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse().ok())
                .flatten()
        })
        .unwrap_or(0)
}

/// Read one request (counting it the moment its head is complete), then play `reply`.
async fn serve(mut socket: TcpStream, arrivals: Arc<AtomicUsize>, reply: Reply) {
    let mut buffer = Vec::new();
    let mut chunk = [0_u8; 4096];
    let head_len = loop {
        if let Some(end) = head_end(&buffer) {
            break end;
        }
        match socket.read(&mut chunk).await {
            Ok(0) | Err(_) => return,
            Ok(read) => buffer.extend_from_slice(&chunk[..read]),
        }
    };
    // Counted before any reply byte is written, and before the body is drained.
    arrivals.fetch_add(1, Ordering::SeqCst);

    let wanted = head_len + declared_length(&buffer[..head_len]);
    while buffer.len() < wanted {
        match socket.read(&mut chunk).await {
            Ok(0) | Err(_) => return,
            Ok(read) => buffer.extend_from_slice(&chunk[..read]),
        }
    }

    // A write error only means the client has already given up; that is the point of the test.
    match reply {
        Reply::Silent(hold) => tokio::time::sleep(hold).await,
        Reply::After(delay, response) => {
            tokio::time::sleep(delay).await;
            let _ = socket.write_all(response.as_bytes()).await;
            let _ = socket.flush().await;
        }
        Reply::Partial { prefix, hold } => {
            let _ = socket.write_all(prefix.as_bytes()).await;
            let _ = socket.flush().await;
            tokio::time::sleep(hold).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_request_is_counted_before_any_reply_byte() {
        let server = start(Reply::Silent(Duration::from_millis(200))).await;
        let mut socket = TcpStream::connect(("127.0.0.1", server.port))
            .await
            .expect("connects");
        socket
            .write_all(b"POST /responses HTTP/1.1\r\ncontent-length: 2\r\n\r\n{}")
            .await
            .expect("writes");
        assert_eq!(server.wait_for_arrivals(1, Duration::from_secs(5)).await, 1);
        assert_eq!(server.arrivals(), 1);
    }

    #[tokio::test]
    async fn waiting_for_an_arrival_that_never_comes_returns_the_count_at_the_deadline() {
        let server = start(Reply::Silent(Duration::from_millis(10))).await;
        assert_eq!(
            server.wait_for_arrivals(1, Duration::from_millis(50)).await,
            0
        );
    }

    #[tokio::test]
    async fn an_after_reply_writes_the_complete_response_once_the_delay_has_passed() {
        let body = r#"{"ok":true}"#;
        let server = start(Reply::After(Duration::from_millis(20), ok_json(body))).await;
        let mut socket = TcpStream::connect(("127.0.0.1", server.port))
            .await
            .expect("connects");
        socket
            .write_all(b"GET / HTTP/1.1\r\n\r\n")
            .await
            .expect("writes");
        let mut answer = String::new();
        socket
            .read_to_string(&mut answer)
            .await
            .expect("the server closes after its response");
        assert!(answer.starts_with("HTTP/1.1 200 OK"), "{answer}");
        assert!(answer.ends_with(body), "{answer}");
    }

    #[test]
    fn the_declared_length_is_read_case_insensitively() {
        assert_eq!(
            declared_length(b"POST / HTTP/1.1\r\nContent-Length: 7\r\n\r\n"),
            7
        );
        assert_eq!(declared_length(b"GET / HTTP/1.1\r\n\r\n"), 0);
    }
}
