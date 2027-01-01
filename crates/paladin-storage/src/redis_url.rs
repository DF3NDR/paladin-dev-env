//! Redis connection URLs: building one from a configuration, and redacting one, shared by the
//! Redis-backed adapters in this crate.
//!
//! A Redis URL can embed a password (`redis://:secret@host:6379/0`). It must never reach a
//! log line, an error message or a `Debug` rendering unredacted (security.instructions.md,
//! "Manual review still matters"). This helper was lifted verbatim from the run queue's
//! private copy (PACE-03, plan 43-07) so the run queue and the cadence adapter route through
//! one function rather than two that could drift apart.

/// The URL an adapter connects with: `redis://[:password@]host:port/db`.
///
/// The password is percent-encoded, so that one holding `@`, `/`, `:`, `#`, `%` or a space is
/// sent as configured; the `redis` crate decodes it. The result holds the password, so it goes
/// to the client only, never to a log or an error.
#[cfg(any(feature = "redis-queue", feature = "redis-cache"))]
pub(crate) fn connection_url(host: &str, port: u16, db: u8, password: Option<&str>) -> String {
    match password {
        Some(password) => format!("redis://:{}@{host}:{port}/{db}", encode_userinfo(password)),
        None => format!("redis://{host}:{port}/{db}"),
    }
}

/// `text` with every byte that is not unreserved in a URL (RFC 3986) written as `%XX`.
#[cfg(any(feature = "redis-queue", feature = "redis-cache"))]
fn encode_userinfo(text: &str) -> String {
    text.bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

/// Render `url` with any embedded password replaced by a fixed placeholder, or a fixed
/// placeholder for the whole value if it does not even parse as a URL (never echo an
/// unparsable value verbatim -- it could still be, or contain, a credential).
#[cfg(any(feature = "redis-queue", feature = "redis-cadence"))]
pub(crate) fn redact_connection_url(url: &str) -> String {
    match url::Url::parse(url) {
        Ok(mut parsed) => {
            if parsed.password().is_some() {
                let _ = parsed.set_password(Some("REDACTED"));
            }
            parsed.to_string()
        }
        Err(_) => "[REDACTED: unparsable connection url]".to_string(),
    }
}

#[cfg(all(test, any(feature = "redis-queue", feature = "redis-cache")))]
mod connection_url_tests {
    use super::*;

    /// What the `redis` crate reads back from the URL.
    fn read_back(password: &str) -> redis::ConnectionInfo {
        let url = connection_url("cache.internal", 6390, 2, Some(password));
        redis::IntoConnectionInfo::into_connection_info(url.as_str())
            .unwrap_or_else(|_| panic!("the URL for a password of {} bytes", password.len()))
    }

    #[test]
    fn every_password_is_read_back_as_configured() {
        let every_ascii: String = (0x20..0x7f_u8).map(char::from).collect();
        for password in [
            "plain-password",
            "p@ss",
            "a/b",
            "a:b",
            "a#b",
            "a%41b",
            "a b",
            "a?b",
            "pässword€",
            every_ascii.as_str(),
        ] {
            let info = read_back(password);

            assert!(
                info.redis.password.as_deref() == Some(password),
                "a password of {} bytes was read differently",
                password.len()
            );
            assert_eq!(info.redis.db, 2);
            assert_eq!(
                info.addr,
                redis::ConnectionAddr::Tcp("cache.internal".to_string(), 6390)
            );
        }
    }

    #[test]
    fn a_plain_password_and_none_give_the_urls_they_gave_before() {
        assert_eq!(
            connection_url("localhost", 6379, 0, Some("s3cret-_.~")),
            "redis://:s3cret-_.~@localhost:6379/0"
        );
        assert_eq!(
            connection_url("localhost", 6379, 0, None),
            "redis://localhost:6379/0"
        );
    }
}

#[cfg(all(test, any(feature = "redis-queue", feature = "redis-cadence")))]
mod tests {
    use super::*;

    #[test]
    fn a_password_is_replaced_and_the_rest_of_the_url_survives() {
        let rendered = redact_connection_url("redis://:hunter2@cache.internal:6379/2");
        assert!(!rendered.contains("hunter2"), "{rendered}");
        assert!(rendered.contains("REDACTED"), "{rendered}");
        assert!(rendered.contains("cache.internal"), "{rendered}");
        assert!(rendered.contains("/2"), "{rendered}");
    }

    #[test]
    fn a_url_without_a_password_is_unchanged() {
        let rendered = redact_connection_url("redis://127.0.0.1:6380/2");
        assert_eq!(rendered, "redis://127.0.0.1:6380/2");
        assert!(!rendered.contains("REDACTED"));
    }

    #[test]
    fn an_unparsable_value_is_never_echoed() {
        let rendered = redact_connection_url("not a url :: password=hunter2");
        assert!(!rendered.contains("hunter2"), "{rendered}");
        assert!(rendered.contains("REDACTED"), "{rendered}");
    }
}

/// A stand-in server that keeps what an adapter sends first, for the tests of the adapters
/// that authenticate.
#[cfg(all(test, any(feature = "redis-queue", feature = "redis-cache")))]
pub(crate) mod auth_stand_in {
    use std::time::Duration;
    use tokio::io::AsyncReadExt;
    use tokio::net::TcpListener;

    /// A password that holds each character with a meaning of its own in a URL. Not a real one.
    pub(crate) const PASSWORD: &str = "test p@ss/w:rd#%41?";

    /// How long a test waits for an adapter's constructor. Once the stand-in has read the
    /// password it closes, and the adapter then retries with a backoff that can last minutes, so
    /// a test must not wait for the constructor to return.
    pub(crate) const CONSTRUCTOR_WAIT: Duration = Duration::from_secs(2);

    /// A listener on a loopback port, and the port.
    pub(crate) async fn bind() -> (TcpListener, u16) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let port = listener.local_addr().expect("address").port();
        (listener, port)
    }

    /// Asserts that the first connection to `listener` sends `AUTH` with exactly [`PASSWORD`],
    /// then closes it.
    pub(crate) async fn assert_sends_the_password(listener: TcpListener) {
        let expected = format!("*2\r\n$4\r\nAUTH\r\n${}\r\n{PASSWORD}\r\n", PASSWORD.len());
        let received = tokio::time::timeout(Duration::from_secs(5), async {
            let (mut socket, _) = listener.accept().await.expect("accept");
            let mut received = Vec::new();
            let mut chunk = [0_u8; 1024];
            while received.len() < expected.len() {
                let read = socket.read(&mut chunk).await.expect("read");
                if read == 0 {
                    break;
                }
                received.extend_from_slice(&chunk[..read]);
            }
            received
        })
        .await
        .expect("the adapter connects and authenticates");

        assert!(
            received.starts_with(expected.as_bytes()),
            "the adapter did not send the password as it is configured"
        );
    }
}
