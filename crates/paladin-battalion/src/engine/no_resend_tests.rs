//! D-21 on the superstep engine path (Phase 66, plan 66-20, gap 2, RESP-05).
//!
//! A WarGraph Paladin node whose Aegis timeout cuts a Responses-wire call (a pro-tier model such
//! as `gpt-5.5-pro`) while the request may have been sent must not be retried by the node's retry
//! policy: the vendor may still be running, and billing, the first request. The engine reads its
//! per-attempt [`SpendScope`] after the bound fires and classifies such a cut `Permanent`.
//!
//! The headline tests drive a real [`OpenAIAdapter`] against a local server that counts requests
//! at arrival, so a re-send cannot hide behind a mock's after-the-handler hit record. They use
//! the real clock (a paused clock and real sockets do not mix). The idle-bound tests use a
//! scripted port and the paused clock.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use paladin_core::platform::container::aegis::{Aegis, RetryPolicy, RetryPredicate, TimeoutPolicy};
use paladin_core::platform::container::battlefield::{
    BattlefieldSchema, DispatchRule, FieldName, FieldSpec, StateDelta,
};
use paladin_core::platform::container::node_error::{NodeError, NodeErrorSource, TimeoutKind};
use paladin_core::platform::container::paladin::{Paladin, PaladinData};
use paladin_core::platform::container::paladin_error::PaladinError;
use paladin_core::platform::container::prompt::{PromptItem, PromptType, UserPrompt};
use paladin_core::platform::container::token_usage::TokenUsage;
use paladin_core::platform::container::transience::Transience;
use paladin_core::platform::container::waypoint::{NodeId, ThreadId};
use paladin_llm::openai::{OpenAIAdapter, OpenAIConfig};
use paladin_ports::output::llm_port::{LlmPort, LlmRequest};
use paladin_ports::output::paladin_port::{PaladinPort, PaladinResult, PaladinStream, StopReason};
use paladin_ports::output::spend_scope::{ATTEMPT_SPEND, SpendScope, mark_send_in_flight};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use crate::engine::test_support::RecordingWaypointStore;
use crate::engine::{EngineLimits, InputMapping, NodeSpec, RunOutcome, WarEngine, WarGraph};
use crate::llm_failure::to_paladin_error;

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

/// A bare successful result for a scripted port.
fn ok_result() -> PaladinResult {
    PaladinResult {
        output: "done".to_string(),
        usage: TokenUsage::default(),
        cost: None,
        execution_time_ms: 0,
        loop_count: 1,
        stop_reason: StopReason::Completed,
        plan: None,
        handoff_history: Vec::new(),
        served_by: None,
        run_metadata: Default::default(),
    }
}

/// A [`PaladinPort`] that calls a real [`OpenAIAdapter`] with the node's input and maps the
/// adapter's error to a `PaladinError::LlmFailure` by its own `transience()` -- the thinnest seam
/// the engine needs, so the only timers in play are the engine's own and the adapter's.
struct AdapterPort {
    llm: Arc<dyn LlmPort>,
}

#[async_trait]
impl PaladinPort for AdapterPort {
    async fn execute(&self, paladin: &Paladin, input: &str) -> Result<PaladinResult, PaladinError> {
        let prompt = PromptItem::new(PromptType::User(UserPrompt {
            query: input.to_string(),
            context: None,
        }))
        .map_err(|e| PaladinError::ExecutionError(e.to_string()))?;
        let request = LlmRequest::new(paladin.data.model.clone(), prompt);
        let response = self
            .llm
            .generate(request)
            .await
            .map_err(|e| to_paladin_error(&e))?;
        Ok(PaladinResult {
            output: response.content,
            usage: response.usage,
            ..ok_result()
        })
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

/// A scripted [`PaladinPort`] that runs under its own child scope, optionally marks a send in
/// flight inside it (what a Responses call does, one scope below the engine's attempt scope, where
/// the `aegis_attempt` and wall-clock children sit in production) and then stalls for `stall`.
struct StallingPort {
    marks_a_send: bool,
    stall: Duration,
    calls: AtomicUsize,
}

impl StallingPort {
    fn new(marks_a_send: bool, stall: Duration) -> Arc<Self> {
        Arc::new(Self {
            marks_a_send,
            stall,
            calls: AtomicUsize::new(0),
        })
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl PaladinPort for StallingPort {
    async fn execute(
        &self,
        _paladin: &Paladin,
        _input: &str,
    ) -> Result<PaladinResult, PaladinError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let child = ATTEMPT_SPEND
            .try_with(SpendScope::child_with_own_sends)
            .unwrap_or_else(|_| SpendScope::new());
        let marks_a_send = self.marks_a_send;
        let stall = self.stall;
        ATTEMPT_SPEND
            .scope(child, async move {
                // Held across the stall: dropped armed when the engine drops this future.
                let _send = marks_a_send.then(mark_send_in_flight);
                tokio::time::sleep(stall).await;
                Ok(ok_result())
            })
            .await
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
/// engine's Aegis layer decides whether a cut call goes out again.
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
        ..Default::default()
    };
    paladin_core::base::entity::Entity::new(data, Some("scout".to_string()))
}

/// An Aegis bounding each attempt (`run_timeout` and/or `idle_timeout`) and retrying up to 3
/// attempts on a transient or unknown failure, with no jitter.
fn bounded_retrying_aegis(run: Option<Duration>, idle: Option<Duration>) -> Aegis {
    Aegis {
        timeout: Some(TimeoutPolicy {
            run_timeout: run,
            idle_timeout: idle,
        }),
        retry: Some(RetryPolicy {
            max_attempts: 3,
            retry_on: RetryPredicate::TransientAndUnknown,
            jitter: false,
            initial_interval: Duration::from_millis(1),
            ..RetryPolicy::default()
        }),
        ..Aegis::default()
    }
}

/// Run a one-node graph (a Paladin on `model` under `aegis`) through `port` and return the node
/// error the run failed with.
async fn run_one_node(port: Arc<dyn PaladinPort>, model: &str, aegis: Aegis) -> NodeError {
    let out = FieldName::new("out").expect("a valid field name");
    let schema = BattlefieldSchema::new(vec![FieldSpec::new(
        out.clone(),
        DispatchRule::LastWrite,
        None,
        false,
    )]);
    let mut graph = WarGraph::new(schema, EngineLimits::default());
    let node_id = NodeId::new("scout");
    graph.add_node(
        node_id.clone(),
        NodeSpec::paladin(paladin_on(model), InputMapping::new("go"), out),
    );
    graph.add_entry(node_id.clone());
    graph.set_aegis(node_id, aegis);

    let engine = WarEngine::new(port, Arc::new(RecordingWaypointStore::new()));
    let outcome = engine
        .start(
            &graph,
            ThreadId::new("no-resend").expect("a valid thread id"),
            StateDelta::new(),
        )
        .await
        .expect("the run starts");
    match &outcome {
        RunOutcome::Failed { .. } => outcome
            .node_error()
            .cloned()
            .unwrap_or_else(|| panic!("a failed run carries a node error, got {outcome:?}")),
        other => panic!("a bound shorter than the call must fail the run, got {other:?}"),
    }
}

/// D-21, the owner's test through the engine (gap 2, RESP-05): a Responses-wire node slower than
/// its Aegis `TimeoutPolicy`, under a `RetryPolicy` with `max_attempts: 3`, reaches the server
/// exactly once. The node fails with the typed run timeout and it is `Permanent`, so no layer
/// sends the request a second time.
#[tokio::test]
async fn an_engine_node_slower_than_its_aegis_bound_sends_a_responses_call_once() {
    let server = ArrivalServer::start(Duration::from_secs(3), responses_body()).await;
    let port = Arc::new(AdapterPort {
        llm: adapter_at(&server.url()),
    });

    let error = run_one_node(
        port,
        PRO,
        bounded_retrying_aegis(Some(Duration::from_secs(1)), None),
    )
    .await;

    // A late re-send would arrive after the failure was recorded; give it room to show.
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(
        server.arrivals(),
        1,
        "a pro call the engine's bound cut must not be sent again"
    );
    assert_eq!(error.source, NodeErrorSource::Timeout(TimeoutKind::Run));
    assert_eq!(error.transience, Transience::Permanent);
    assert_eq!(error.attempt, 1, "the first attempt is the only one");
}

/// The chat-wire control: the same node on `gpt-4o` is retried as before, so three requests
/// arrive and the timeout stays `Transient` on its last attempt (T-66-73: only a cut Responses
/// send changes class).
#[tokio::test]
async fn an_engine_node_slower_than_its_aegis_bound_on_the_chat_wire_is_retried() {
    let server = ArrivalServer::start(Duration::from_secs(3), chat_body()).await;
    let port = Arc::new(AdapterPort {
        llm: adapter_at(&server.url()),
    });

    let error = run_one_node(
        port,
        CHAT,
        bounded_retrying_aegis(Some(Duration::from_secs(1)), None),
    )
    .await;

    assert_eq!(server.arrivals(), 3, "a chat call's timeouts are retried");
    assert_eq!(error.source, NodeErrorSource::Timeout(TimeoutKind::Run));
    assert_eq!(error.transience, Transience::Transient);
    assert_eq!(error.attempt, 3);
}

/// An `idle_timeout` acts as a wall clock on a buffered call. One that cuts a marked send, counted
/// on a child scope below the engine's attempt scope, is `Permanent` with `Timeout(Idle)` and the
/// node is called once: the engine reads a send counted anywhere under its per-attempt scope.
#[tokio::test(start_paused = true)]
async fn an_idle_bound_that_cuts_a_marked_send_is_permanent() {
    let port = StallingPort::new(true, Duration::from_secs(60));

    let error = run_one_node(
        port.clone(),
        PRO,
        bounded_retrying_aegis(None, Some(Duration::from_secs(5))),
    )
    .await;

    assert_eq!(port.calls(), 1, "a cut marked send is not retried");
    assert_eq!(error.source, NodeErrorSource::Timeout(TimeoutKind::Idle));
    assert_eq!(error.transience, Transience::Permanent);
}

/// The same idle bound cutting an attempt that marked nothing keeps today's behaviour: three
/// attempts, `Transient` (T-66-73).
#[tokio::test(start_paused = true)]
async fn an_idle_bound_that_cuts_an_unmarked_attempt_is_still_retried() {
    let port = StallingPort::new(false, Duration::from_secs(60));

    let error = run_one_node(
        port.clone(),
        CHAT,
        bounded_retrying_aegis(None, Some(Duration::from_secs(5))),
    )
    .await;

    assert_eq!(port.calls(), 3);
    assert_eq!(error.source, NodeErrorSource::Timeout(TimeoutKind::Idle));
    assert_eq!(error.transience, Transience::Transient);
    assert_eq!(error.attempt, 3);
}

/// A run-bound cut of a marked send is `Permanent` on the paused clock too, and an `EngineRun`
/// budget cut is untouched by the reader: it ends the run unretried as before.
#[tokio::test(start_paused = true)]
async fn the_engine_run_budget_cut_is_not_reclassified() {
    let out = FieldName::new("out").expect("a valid field name");
    let schema = BattlefieldSchema::new(vec![FieldSpec::new(
        out.clone(),
        DispatchRule::LastWrite,
        None,
        false,
    )]);
    let limits = EngineLimits {
        run_timeout: Some(Duration::from_secs(2)),
        ..EngineLimits::default()
    };
    let mut graph = WarGraph::new(schema, limits);
    let node_id = NodeId::new("scout");
    graph.add_node(
        node_id.clone(),
        NodeSpec::paladin(paladin_on(PRO), InputMapping::new("go"), out),
    );
    graph.add_entry(node_id.clone());
    // No Aegis timeout: only the engine's own budget can cut this marked send.
    graph.set_aegis(node_id, bounded_retrying_aegis(None, None));
    let port = StallingPort::new(true, Duration::from_secs(60));
    let engine = WarEngine::new(port.clone(), Arc::new(RecordingWaypointStore::new()));

    let outcome = engine
        .start(
            &graph,
            ThreadId::new("engine-budget").expect("a valid thread id"),
            StateDelta::new(),
        )
        .await;

    assert_eq!(port.calls(), 1, "an engine budget cut is never retried");
    assert!(
        matches!(
            outcome,
            Ok(RunOutcome::Failed { .. })
                | Err(crate::engine::EngineError::RunTimeoutExceeded { .. })
        ),
        "the run ends on the engine budget as before, got {outcome:?}"
    );
}
