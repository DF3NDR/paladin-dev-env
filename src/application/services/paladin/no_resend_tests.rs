//! D-21 through the production execution stack (Phase 66, plan 66-19, gap 2, RESP-05).
//!
//! A Responses-wire call (a pro-tier model such as `gpt-5.5-pro`) that an Aegis timeout above the
//! adapter cuts while it may have been sent must not be sent again by the Aegis retry policy: the
//! vendor may still be running, and billing, the first request. These tests drive the real
//! [`PaladinExecutionService`] over a real [`OpenAIAdapter`] through a one-step Formation, against
//! a local server that counts requests at arrival, so a re-send cannot hide behind a mock's
//! after-the-handler hit record.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use paladin_battalion::formation_service::FormationExecutionService;
use paladin_core::platform::container::aegis::{Aegis, RetryPolicy, RetryPredicate, TimeoutPolicy};
use paladin_core::platform::container::battalion::formation::Formation;
use paladin_core::platform::container::battalion::{BattalionConfig, BattalionError};
use paladin_core::platform::container::node_error::{NodeErrorSource, TimeoutKind};
use paladin_core::platform::container::transience::Transience;
use paladin_llm::openai::{OpenAIAdapter, OpenAIConfig};
use paladin_ports::output::llm_port::LlmPort;
use paladin_ports::output::paladin_port::{PaladinPort, PaladinResult, PaladinStream};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use crate::application::services::paladin::error::PaladinError;
use crate::application::services::paladin::paladin_execution_service::PaladinExecutionService;
use crate::core::base::entity::Entity;
use crate::core::platform::container::paladin::{MaxLoops, Paladin, PaladinData};
use crate::infrastructure::resilience::circuit_breaker::CircuitBreaker;

/// The pro-tier model id: served only on the Responses wire.
const PRO: &str = "gpt-5.5-pro";
/// A chat-wire model id.
const CHAT: &str = "gpt-4o";

/// A local server on `127.0.0.1` that counts each request the moment its head has been read and
/// answers every one with `body` after `delay`.
struct ArrivalServer {
    port: u16,
    arrivals: Arc<AtomicUsize>,
    accept_loop: tokio::task::JoinHandle<()>,
}

impl Drop for ArrivalServer {
    fn drop(&mut self) {
        self.accept_loop.abort();
    }
}

impl ArrivalServer {
    async fn start(delay: Duration, body: String) -> Self {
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
                let body = body.clone();
                tokio::spawn(async move { serve(socket, counter, delay, body).await });
            }
        });
        Self {
            port,
            arrivals,
            accept_loop,
        }
    }

    fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    fn arrivals(&self) -> usize {
        self.arrivals.load(Ordering::SeqCst)
    }
}

/// The index just past the blank line that ends a request head.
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

/// Read one request, count it as soon as its head is complete, wait `delay`, answer `body`.
async fn serve(mut socket: TcpStream, arrivals: Arc<AtomicUsize>, delay: Duration, body: String) {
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
    arrivals.fetch_add(1, Ordering::SeqCst);
    let wanted = head_len + declared_length(&buffer[..head_len]);
    while buffer.len() < wanted {
        match socket.read(&mut chunk).await {
            Ok(0) | Err(_) => return,
            Ok(read) => buffer.extend_from_slice(&chunk[..read]),
        }
    }
    tokio::time::sleep(delay).await;
    let response = format!(
        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\
         connection: close\r\n\r\n{body}",
        body.len()
    );
    // A write error only means the caller already gave up, which is the point of the test.
    let _ = socket.write_all(response.as_bytes()).await;
    let _ = socket.flush().await;
}

/// A completed Responses body with one message.
fn responses_body() -> String {
    json!({
        "id": "resp_1",
        "object": "response",
        "status": "completed",
        "model": "gpt-5.5-pro-2026-04-23",
        "output": [
            {"type": "message", "role": "assistant", "content": [
                {"type": "output_text", "text": "Hello"}
            ]}
        ],
        "usage": {"input_tokens": 8, "output_tokens": 4, "total_tokens": 12}
    })
    .to_string()
}

/// A completed chat-completions body.
fn chat_body() -> String {
    json!({
        "id": "cmpl-1",
        "model": CHAT,
        "choices": [{
            "index": 0,
            "message": {"role": "assistant", "content": "Hello"},
            "finish_reason": "stop"
        }],
        "usage": {"prompt_tokens": 8, "completion_tokens": 4, "total_tokens": 12}
    })
    .to_string()
}

/// The engine-facing [`PaladinPort`] seam over the real execution service.
struct ServicePort(PaladinExecutionService);

#[async_trait]
impl PaladinPort for ServicePort {
    async fn execute(&self, paladin: &Paladin, input: &str) -> Result<PaladinResult, PaladinError> {
        self.0.execute(paladin, input).await
    }

    async fn execute_stream(
        &self,
        _paladin: &Paladin,
        _input: &str,
    ) -> Result<PaladinStream, PaladinError> {
        Err(PaladinError::ExecutionError(
            "this test never streams".to_string(),
        ))
    }

    fn validate(&self, _paladin: &Paladin) -> Result<(), PaladinError> {
        Ok(())
    }
}

/// The real adapter against `base_url`, with its own retries on (`max_retries: 3`), so only the
/// Aegis layer decides whether a cut call goes out again.
fn adapter_at(base_url: &str) -> Arc<dyn LlmPort> {
    let mut config = OpenAIConfig::new("sk-test-key".to_string(), CHAT.to_string());
    config.base_url = base_url.to_string();
    config.timeout_seconds = 30;
    config.max_retries = 3;
    Arc::new(OpenAIAdapter::new(config).expect("a test config builds an adapter"))
}

fn paladin_on(model: &str) -> Paladin {
    let data = PaladinData {
        system_prompt: "You are a scout.".to_string(),
        name: "scout".to_string(),
        model: model.to_string(),
        max_loops: MaxLoops::Fixed(1),
        ..Default::default()
    };
    Entity::new(data, Some("scout".to_string()))
}

/// A one-step Formation bounded to 1 s per attempt and retrying up to 3 attempts on a transient
/// or unknown failure, with no jitter.
fn formation_on(model: &str) -> Formation {
    let aegis = Aegis {
        timeout: Some(TimeoutPolicy {
            run_timeout: Some(Duration::from_secs(1)),
            idle_timeout: None,
        }),
        retry: Some(RetryPolicy {
            max_attempts: 3,
            retry_on: RetryPredicate::TransientAndUnknown,
            jitter: false,
            ..RetryPolicy::default()
        }),
        ..Aegis::default()
    };
    Formation::new(
        vec![paladin_on(model)],
        BattalionConfig::new("no_resend").with_aegis(aegis),
    )
    .expect("a one-step Formation is valid")
}

/// Run the one-step Formation on `model` against `server` and return the Formation's error.
async fn run_cut_formation(server: &ArrivalServer, model: &str) -> BattalionError {
    let service = PaladinExecutionService::new(
        adapter_at(&server.url()),
        Arc::new(CircuitBreaker::new(50, 25, Duration::from_secs(60))),
        None,
        None,
    );
    let formation_service = FormationExecutionService::new(Arc::new(ServicePort(service)));
    formation_service
        .execute(&formation_on(model), "go")
        .await
        .expect_err("a 3 s answer is slower than the 1 s Aegis bound")
}

/// D-21, the owner's test (gap 2, RESP-05): a Responses-wire call slower than the Aegis
/// `TimeoutPolicy`, under a `RetryPolicy` with `max_attempts: 3`, reaches the server exactly once.
/// The Formation fails with the typed run timeout and it is `Permanent`, so no layer sends the
/// request a second time.
#[tokio::test]
async fn a_responses_call_slower_than_the_aegis_bound_is_sent_once() {
    let server = ArrivalServer::start(Duration::from_secs(3), responses_body()).await;

    let error = run_cut_formation(&server, PRO).await;

    match error {
        BattalionError::Node(node) => {
            assert_eq!(node.source, NodeErrorSource::Timeout(TimeoutKind::Run));
            assert_eq!(node.transience, Transience::Permanent);
            assert_eq!(node.attempt, 1, "no second attempt was made");
        }
        other => panic!("expected BattalionError::Node, got {other:?}"),
    }
    assert_eq!(
        server.arrivals(),
        1,
        "the cut Responses call was not re-sent"
    );
}

/// The control (D-21 scope, D-03's chat rule): a chat-wire call slower than the same bound keeps
/// today's behaviour. It is retried until `max_attempts` is spent and the timeout stays
/// `Transient`.
#[tokio::test]
async fn a_chat_call_slower_than_the_aegis_bound_is_still_retried() {
    let server = ArrivalServer::start(Duration::from_secs(3), chat_body()).await;

    let error = run_cut_formation(&server, CHAT).await;

    match error {
        BattalionError::Node(node) => {
            assert_eq!(node.source, NodeErrorSource::Timeout(TimeoutKind::Run));
            assert_eq!(node.transience, Transience::Transient);
            assert_eq!(node.attempt, 3, "all three attempts were made");
        }
        other => panic!("expected BattalionError::Node, got {other:?}"),
    }
    assert_eq!(server.arrivals(), 3, "a chat call is retried as before");
}
