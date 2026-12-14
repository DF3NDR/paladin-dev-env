//! The streamed half of the OpenAI Responses wire (`stream: true`).
//!
//! A pro-tier call can run for many minutes and, once its request may have reached OpenAI, may be
//! billed whatever happens to the body afterwards. So a stream here is a strict state machine over
//! typed server-sent events, never a best-effort reader (RESP-02):
//!
//! - **`Reading`** until a terminal event arrives. `response.output_text.delta` fragments are
//!   yielded in wire order, whatever the message's `phase` (FA-07); unknown event types are
//!   ignored, so a vendor adding an event never breaks a billed call.
//! - **`Terminal`** after exactly one of `response.completed`, `response.incomplete` or
//!   `response.failed`. The embedded response goes through the same status table a buffered call
//!   uses ([`parse::terminal`]), the shared [`StreamCompletion`] guard decides refusal and empty
//!   answers, usage is reconciled once, exactly one terminal item is emitted, and nothing after it
//!   is read.
//! - **`Failed`** on anything else that ends the stream: a body that ends with no terminal event,
//!   a read failure or timeout mid-body, a line past [`RESPONSES_MAX_LINE_BYTES`]. Each is a
//!   [`LlmError::PostSendFailure`] and never an `Ok` terminal item: the answer may be truncated
//!   and the call may be billed. The chat stream silently ends without `[DONE]`; this wire must
//!   not.
//!
//! The request is opened by [`super::open`], so a stream is never re-opened after its request may
//! have reached OpenAI (D-03): only a refused connection is retried, before any byte was sent.
//! The one total timeout of the call bounds the body read too; there is no idle bound before the
//! probe measures one.

use std::collections::{HashMap, VecDeque};
use std::fmt::Display;
use std::pin::Pin;

use futures::{Stream, StreamExt};
use paladin_ports::output::llm_port::{LlmError, LlmRequest, StreamingResponse};
use paladin_ports::output::spend_scope::SendInFlight;
use serde::Deserialize;
use serde_json::Value;

use crate::redaction::diagnostic_excerpt;
use crate::response_guards::{CompletionFacts, StreamCompletion, bill};
use crate::sse::SseLines;
use crate::usage_reconcile::{USAGE_UNRECONCILED_METADATA_KEY, UsageLog};

use super::super::adapter::{OPENAI_PROVIDER, OpenAIAdapter};
use super::parse::{self, ResponsesBody};
use super::request;

/// UNMEASURED placeholder (Phase 66 stream line cap): the most bytes one SSE line of a Responses
/// stream may hold, 32 MiB.
///
/// A terminal event carries the whole response on one `data:` line, so a line that is dropped
/// would turn a billed call into a stream with no terminal event. This wire's reader therefore
/// fails when a line passes the cap, with a [`LlmError::PostSendFailure`] naming the line size,
/// and an over-long line is an error and never dropped. The number is a guess, not a measurement
/// (flagged assumption FA-03). Too small a number shows up as a loud failure, never as silent
/// truncation. Pinned by `responses_max_line_bytes_is_the_unmeasured_placeholder`.
///
/// Owner ruling (2026-12-10, `66-SEED-PROBE.md` `## Owner rulings` item 9, reply "approve
/// recommendations"): keep 32 MiB. The probe's P-06 rows put the largest `data:` line at 4,806
/// bytes (`gpt-5.5-pro`, P-03, which is also its terminal event's line; 4,652 for `gpt-5.4-pro`
/// and 3,649 for `gpt-5.2-pro`, both P-13), and in every successful stream the terminal event's
/// line was the largest. Every probed output was 16 to 58 tokens, though, so the size of a line
/// that carries a long output is not measured, and the cap stays the placeholder it was, which is
/// why the label and the test name are unchanged.
pub(crate) const RESPONSES_MAX_LINE_BYTES: usize = 32 * 1024 * 1024;

/// A boxed, pinned stream of streamed-call items.
pub(crate) type LlmStream = Pin<Box<dyn Stream<Item = Result<StreamingResponse, LlmError>> + Send>>;

/// One stream item: a chunk, or the error that ends the stream.
type Item = Result<StreamingResponse, LlmError>;

/// Where the stream is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// No terminal event yet; every line is still read.
    Reading,
    /// A terminal event was settled; nothing more is read.
    Terminal,
    /// The stream ended without a terminal event; nothing more is read.
    Failed,
}

/// The state machine over one stream's lines. Pure: it holds no connection, so a test drives it
/// with bytes and a small line cap.
struct Machine {
    phase: Phase,
    lines: SseLines,
    completion: StreamCompletion,
    usage_log: UsageLog,
    /// The requested model id.
    model: String,
    api_key: String,
    /// The notes of the request, stamped on the `Ok` terminal item only.
    metadata: HashMap<String, String>,
    /// The request-side facts (effort in force, cap sent) a length-truncated empty answer
    /// reports (REASON-09); the reasoning count joins them at the terminal event.
    facts: CompletionFacts,
    /// Whether the call opted into reasoning summaries (D-16): only then do summary fragments
    /// reach `StreamingResponse::reasoning`.
    summaries: bool,
    /// The line cap this machine reads under.
    max_line_bytes: usize,
}

impl Machine {
    fn new(
        usage_log: UsageLog,
        model: String,
        api_key: String,
        metadata: HashMap<String, String>,
        facts: CompletionFacts,
        summaries: bool,
        max_line_bytes: usize,
    ) -> Self {
        Self {
            phase: Phase::Reading,
            lines: SseLines::with_max_line_bytes(max_line_bytes),
            completion: StreamCompletion::default(),
            usage_log,
            model,
            api_key,
            metadata,
            facts,
            summaries,
            max_line_bytes,
        }
    }

    /// Whether a terminal item or a failure was emitted: the stream is over.
    fn is_finished(&self) -> bool {
        self.phase != Phase::Reading
    }

    fn post_send(&self, detail: impl Into<String>) -> LlmError {
        LlmError::post_send_failure(OPENAI_PROVIDER, &self.model, detail)
    }

    /// End the stream with `detail` as a post-send failure.
    fn fail(&mut self, detail: impl Into<String>) -> Item {
        self.phase = Phase::Failed;
        Err(self.post_send(detail))
    }

    /// Read one network chunk.
    fn feed(&mut self, bytes: &[u8]) -> Vec<Item> {
        if self.is_finished() {
            return Vec::new();
        }
        // The complete lines read before an over-long line are handled first: one read can hold
        // a terminal event and then a line over the cap, and the terminal settles the bill. A
        // terminal in that prefix finishes the stream, so the over-long line after it is ignored,
        // as a malformed frame after a terminal already is.
        let (lines, too_long) = self.lines.push_checked(bytes);
        let mut items = self.handle_lines(lines);
        if let Some(too_long) = too_long
            && !self.is_finished()
        {
            items.push(self.fail(format!(
                "a stream line of {} bytes passed the {} byte line cap, so the stream was \
                 stopped rather than dropping part of it; the call may have been billed",
                too_long.bytes, self.max_line_bytes
            )));
        }
        items
    }

    /// The body ended. A final line without a newline is read first; a stream still `Reading`
    /// after that never got its terminal event.
    fn end_of_body(&mut self) -> Vec<Item> {
        if self.is_finished() {
            return Vec::new();
        }
        let lines = self.lines.finish();
        let mut items = self.handle_lines(lines);
        if !self.is_finished() {
            items.push(self.fail(
                "the stream ended without a terminal event (response.completed, \
                 response.incomplete or response.failed), so the answer may be truncated; the \
                 call may have been billed",
            ));
        }
        items
    }

    /// Reading the body failed (a reset, or the call's timeout).
    fn read_failed(&mut self, detail: &dyn Display) -> Vec<Item> {
        if self.is_finished() {
            return Vec::new();
        }
        vec![self.fail(format!(
            "the response stream failed after the request was sent: {detail}; the call may \
             have been billed"
        ))]
    }

    fn handle_lines(&mut self, lines: Vec<String>) -> Vec<Item> {
        let mut items = Vec::new();
        for line in lines {
            if self.is_finished() {
                break;
            }
            // Only `data:` lines matter: the event name is repeated in the JSON `type`, and
            // blank, comment and `id:` lines carry nothing. One optional space follows the colon.
            let Some(rest) = line.strip_prefix("data:") else {
                continue;
            };
            let data = rest.strip_prefix(' ').unwrap_or(rest);
            self.handle_data(data, &mut items);
        }
        items
    }

    fn handle_data(&mut self, data: &str, items: &mut Vec<Item>) {
        let data = data.trim();
        // The chat wire's end marker, tolerated: a body that ends after it with no terminal event
        // is still an error at the end of the body.
        if data.is_empty() || data == "[DONE]" {
            return;
        }
        let value = match serde_json::from_str::<Value>(data) {
            Ok(value) => value,
            Err(err) => {
                // A frame that cannot be read before the terminal event may have been the answer
                // or the terminal itself: ending here is truthful, skipping it is not.
                items.push(self.fail(format!(
                    "a stream frame was not valid JSON ({}), so the stream was stopped; the \
                     call may have been billed",
                    diagnostic_excerpt(&err.to_string(), &self.api_key)
                )));
                return;
            }
        };
        match value.get("type").and_then(Value::as_str) {
            Some("response.output_text.delta") => match fragment(&value) {
                Some(delta) => {
                    self.completion.observe_content(delta);
                    items.push(Ok(StreamingResponse::delta(delta)));
                }
                None => items.push(self.malformed("response.output_text.delta")),
            },
            Some("response.refusal.delta") => match fragment(&value) {
                Some(delta) => self.completion.observe_refusal(delta),
                None => items.push(self.malformed("response.refusal.delta")),
            },
            Some("response.reasoning_summary_text.delta") => {
                // Summary text goes only into the typed `reasoning` field, and only when the call
                // opted in (D-16); it is never logged and never put in metadata.
                if self.summaries
                    && let Some(delta) = fragment(&value)
                    && !delta.trim().is_empty()
                {
                    items.push(Ok(StreamingResponse::delta("").with_reasoning(delta)));
                }
            }
            Some("error") => items.push(self.vendor_error(&value)),
            Some(kind @ ("response.completed" | "response.incomplete" | "response.failed")) => {
                items.push(self.settle(kind, &value));
            }
            _ => {}
        }
    }

    /// End the stream: a delta event that carries no `delta` text cannot be trusted to have lost
    /// nothing.
    fn malformed(&mut self, kind: &str) -> Item {
        self.fail(format!(
            "a {kind} event carried no text, so the stream was stopped; the call may have been \
             billed"
        ))
    }

    /// End the stream with the vendor's own `error` event: its `code` and `message`, redacted
    /// against the key and only then bounded. The stream carries no usage here, so no bill.
    fn vendor_error(&mut self, event: &Value) -> Item {
        let field = |name: &str| {
            event
                .get(name)
                .and_then(Value::as_str)
                .filter(|text| !text.is_empty())
        };
        let vendor_text = match (field("code"), field("message")) {
            (Some(code), Some(message)) => format!("{code}: {message}"),
            (Some(only), None) | (None, Some(only)) => only.to_string(),
            (None, None) => "no error detail".to_string(),
        };
        self.fail(format!(
            "the stream reported an error: {}; usage was not reported, so the call may have been \
             billed",
            diagnostic_excerpt(&vendor_text, &self.api_key)
        ))
    }

    /// Settle a terminal event into the one item that ends the stream.
    fn settle(&mut self, kind: &str, event: &Value) -> Item {
        self.phase = Phase::Terminal;
        let Some(response) = event.get("response") else {
            return Err(self.post_send(format!("the {kind} event carried no response")));
        };
        let mut body = match ResponsesBody::deserialize(response) {
            Ok(body) => body,
            Err(err) => {
                return Err(self.post_send(format!(
                    "the {kind} event's response could not be parsed: {}",
                    diagnostic_excerpt(&err.to_string(), &self.api_key)
                )));
            }
        };
        // The event type is the authority on how the stream ended; a body that omits its own
        // status is read as the status its event names.
        if body.status.is_none() {
            body.status = Some(kind.trim_start_matches("response.").to_string());
        }
        let settled = parse::terminal(&body, &self.model, &self.api_key)?;
        if kind == "response.failed" {
            return Err(bill(
                self.post_send(
                    "a response.failed event carried a response that was not failed; the call \
                     may have been billed",
                ),
                &settled.served_model,
                settled.usage,
            ));
        }
        self.completion
            .finish(
                OPENAI_PROVIDER,
                &self.model,
                &settled.finish_reason,
                &self.api_key,
                &self
                    .facts
                    .with_reasoning_tokens(settled.usage.as_ref().and_then(|u| u.reasoning_tokens)),
            )
            .map_err(|err| bill(err, &settled.served_model, settled.usage.clone()))?;

        let mut terminal = StreamingResponse::terminal(settled.finish_reason);
        // A stream that reported no usage ends with a usage-less terminal item, never a
        // fabricated zero. Usage is recorded and attached here, once.
        if let Some(usage) = settled.usage {
            if let Some(finding) = self.usage_log.record_with_unplaced(
                OPENAI_PROVIDER,
                &self.model,
                &usage,
                settled.vendor_total,
                settled.unplaced_cache_write,
            ) {
                terminal = terminal.with_metadata(USAGE_UNRECONCILED_METADATA_KEY, finding);
            }
            terminal = terminal.with_usage(usage);
        }
        for (key, value) in &self.metadata {
            terminal = terminal.with_metadata(key.as_str(), value.as_str());
        }
        Ok(terminal)
    }
}

/// The `delta` text of a delta event, when it carries a string.
fn fragment(event: &Value) -> Option<&str> {
    event.get("delta").and_then(Value::as_str)
}

/// Drive `machine` over the body's chunks: yield what the machine yields, in order, and stop the
/// moment it is finished (a terminal item or a failure), reading nothing further.
///
/// `in_flight` is the send guard of the request that opened this body (D-21). It is settled the
/// first time the machine reports finished, because from then on the call's outcome is known: a
/// terminal item or a failure item is queued. A stream dropped before that drops the guard armed,
/// which counts the send as cut on the attempt's spend scope, so a timeout above the adapter that
/// cancels a streamed call mid-flight is not retried.
fn drive<B, E>(
    body: impl Stream<Item = Result<B, E>> + Send + 'static,
    machine: Machine,
    in_flight: SendInFlight,
) -> LlmStream
where
    B: AsRef<[u8]> + Send + 'static,
    E: Display + Send + 'static,
{
    struct State<B, E> {
        body: Pin<Box<dyn Stream<Item = Result<B, E>> + Send>>,
        machine: Machine,
        queue: VecDeque<Item>,
        /// `None` once settled.
        in_flight: Option<SendInFlight>,
    }
    let state = State {
        body: body.boxed(),
        machine,
        queue: VecDeque::new(),
        in_flight: Some(in_flight),
    };
    Box::pin(futures::stream::unfold(state, |mut state| async move {
        loop {
            if let Some(item) = state.queue.pop_front() {
                return Some((item, state));
            }
            if state.machine.is_finished() {
                return None;
            }
            let items = match state.body.next().await {
                Some(Ok(bytes)) => state.machine.feed(bytes.as_ref()),
                Some(Err(err)) => state.machine.read_failed(&err),
                None => state.machine.end_of_body(),
            };
            if state.machine.is_finished()
                && let Some(in_flight) = state.in_flight.take()
            {
                in_flight.settle();
            }
            state.queue.extend(items);
        }
    }))
}

/// A streamed Responses-wire call: build the body with `stream: true`, open it once (retrying only
/// a refused connection), then read it as a strict state machine.
///
/// # Errors
///
/// Whatever [`request::build`] and [`super::open`] return when the stream cannot be opened; every
/// failure after it is an item of the stream: a [`LlmError::PostSendFailure`] for a stream that
/// ends without a terminal event, and the guard's `Refusal` or `EmptyCompletion`, each carrying
/// the billed usage.
pub(crate) async fn generate_stream(
    adapter: &OpenAIAdapter,
    request: LlmRequest,
) -> Result<LlmStream, LlmError> {
    let (body, notes) = request::build(adapter, &request, true)?;
    // What the body asked for is what the call opted into.
    let summary = body
        .reasoning
        .as_ref()
        .and_then(|reasoning| reasoning.summary);
    let (response, in_flight) = super::open(adapter, &request.model, &body, summary).await?;
    let facts = CompletionFacts::for_request(&notes);
    let machine = Machine::new(
        adapter.usage_log.clone(),
        request.model.clone(),
        adapter.config.api_key.clone(),
        notes.into_metadata(),
        facts,
        summary.is_some(),
        RESPONSES_MAX_LINE_BYTES,
    );
    Ok(drive(
        response
            .bytes_stream()
            .map(|chunk| chunk.map_err(reqwest::Error::without_url)),
        machine,
        in_flight,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::openai::adapter::{OPENAI_DEFAULT_MODEL, OpenAIConfig};
    use crate::openai::responses::test_server;
    use crate::registry::{ModelOverride, ReasoningSummary};
    use crate::sampling::RESPONSE_FORMAT_ADJUSTED_METADATA_KEY;
    use futures::StreamExt;
    use mockito::{Matcher, Server};
    use paladin_core::platform::container::prompt::{PromptItem, PromptType, UserPrompt};
    use paladin_core::platform::container::transience::Transience;
    use paladin_ports::output::llm_port::{FinishReason, LlmPort, ResponseFormat};
    use serde_json::{Value, json};
    use std::collections::BTreeMap;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    const PRO: &str = "gpt-5.5-pro";

    type Item = Result<StreamingResponse, LlmError>;

    fn config_at(base_url: &str, max_retries: u32) -> OpenAIConfig {
        let mut config = OpenAIConfig::new("sk-test-key".to_string(), OPENAI_DEFAULT_MODEL.into());
        config.base_url = base_url.to_string();
        config.timeout_seconds = 5;
        config.max_retries = max_retries;
        config
    }

    fn adapter_at(base_url: &str, max_retries: u32) -> OpenAIAdapter {
        OpenAIAdapter::new(config_at(base_url, max_retries)).expect("a test config builds")
    }

    fn request_for(model: &str) -> LlmRequest {
        LlmRequest::new(
            model,
            PromptItem::new(PromptType::User(UserPrompt {
                query: "Hello".to_string(),
                context: None,
            }))
            .expect("a user prompt must build"),
        )
    }

    /// One SSE event as OpenAI frames it: `event:` then `data:` carrying the same `type`.
    fn event(data: Value) -> String {
        let name = data["type"].as_str().unwrap_or("unknown").to_string();
        format!("event: {name}\ndata: {data}\n\n")
    }

    fn text_delta(text: &str) -> String {
        event(json!({"type": "response.output_text.delta", "output_index": 0, "delta": text}))
    }

    fn terminal_event(kind: &str, response: Value) -> String {
        event(json!({"type": kind, "response": response}))
    }

    fn completed(usage: Value) -> String {
        terminal_event(
            "response.completed",
            json!({
                "status": "completed",
                "model": "gpt-5.5-pro-2026-04-23",
                "output": [],
                "usage": usage
            }),
        )
    }

    fn usage_5_3() -> Value {
        json!({"input_tokens": 5, "output_tokens": 3, "total_tokens": 8})
    }

    fn opening() -> String {
        [
            event(json!({"type": "response.created",
                "response": {"status": "in_progress", "usage": null}})),
            event(json!({"type": "response.in_progress",
                "response": {"status": "in_progress", "usage": null}})),
        ]
        .concat()
    }

    type Captured = Arc<Mutex<Vec<String>>>;

    /// A `/responses` mock answering `body` as an event stream, recording every request body.
    async fn stream_mock(
        server: &mut Server,
        body: String,
        expect: usize,
    ) -> (mockito::Mock, Captured) {
        let captured: Captured = Arc::new(Mutex::new(Vec::new()));
        let writer = Arc::clone(&captured);
        let mock = server
            .mock("POST", "/responses")
            .match_header("authorization", Matcher::Any)
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body_from_request(move |req| {
                writer
                    .lock()
                    .expect("capture lock")
                    .push(req.utf8_lossy_body().unwrap_or_default().into_owned());
                body.clone().into_bytes()
            })
            .expect(expect)
            .create_async()
            .await;
        (mock, captured)
    }

    async fn collect(adapter: &OpenAIAdapter, request: LlmRequest) -> Vec<Item> {
        let stream = adapter
            .generate_stream(request)
            .await
            .unwrap_or_else(|error| panic!("the stream must open: {error:?}"));
        Box::into_pin(stream).collect().await
    }

    // ---- Task 1: the tracer ----

    #[tokio::test]
    async fn gpt_5_5_pro_streams_over_the_responses_wire() {
        let mut server = Server::new_async().await;
        let body = [
            opening(),
            text_delta("Hel"),
            text_delta("lo "),
            text_delta("world"),
            completed(usage_5_3()),
        ]
        .concat();
        let (mock, captured) = stream_mock(&mut server, body, 1).await;
        let chat = server
            .mock("POST", "/chat/completions")
            .expect(0)
            .create_async()
            .await;
        let adapter = adapter_at(&server.url(), 0);

        let items = collect(&adapter, request_for(PRO)).await;

        mock.assert_async().await;
        chat.assert_async().await;
        assert_eq!(items.len(), 4, "{items:?}");
        let chunks: Vec<&StreamingResponse> = items.iter().map(|i| i.as_ref().unwrap()).collect();
        for (chunk, text) in chunks.iter().zip(["Hel", "lo ", "world"]) {
            assert_eq!(chunk.delta, text);
            assert!(chunk.usage.is_none(), "no earlier item carries usage");
            assert!(chunk.finish_reason.is_none());
        }
        let last = chunks[3];
        assert!(matches!(last.finish_reason, Some(FinishReason::Stop)));
        let usage = last.usage.as_ref().expect("the terminal carries usage");
        assert_eq!(
            (
                usage.prompt_tokens,
                usage.completion_tokens,
                usage.total_tokens
            ),
            (5, 3, 8)
        );

        let sent: Value = serde_json::from_str(&captured.lock().unwrap()[0]).unwrap();
        assert_eq!(sent["stream"], true, "{sent}");
        assert_eq!(sent["store"], false, "{sent}");
        assert!(sent.get("stream_options").is_none(), "{sent}");
    }

    #[test]
    fn responses_max_line_bytes_is_the_unmeasured_placeholder() {
        assert_eq!(RESPONSES_MAX_LINE_BYTES, 32 * 1024 * 1024);
    }

    // ---- Task 2: every way a stream can fail ----

    fn config_with(base_url: &str, max_retries: u32, entry: ModelOverride) -> OpenAIConfig {
        let mut config = config_at(base_url, max_retries);
        config.model_overrides = BTreeMap::from([(PRO.to_string(), entry)]);
        config
    }

    fn summary_adapter(base_url: &str, summary: Option<ReasoningSummary>) -> OpenAIAdapter {
        let entry = ModelOverride {
            reasoning_summary: summary,
            ..ModelOverride::default()
        };
        OpenAIAdapter::new(config_with(base_url, 3, entry)).expect("a test config builds")
    }

    /// The detail of a `PostSendFailure` item, or a panic naming the item.
    fn post_send_detail(item: &Item) -> &str {
        match item {
            Err(LlmError::PostSendFailure { detail, .. }) => detail,
            other => panic!("expected PostSendFailure, got {other:?}"),
        }
    }

    fn deltas(items: &[Item]) -> Vec<&str> {
        items
            .iter()
            .filter_map(|item| item.as_ref().ok())
            .map(|chunk| chunk.delta.as_str())
            .collect()
    }

    /// No item carries a finish reason, usage or cost: the stream never reached a terminal.
    fn assert_no_terminal(items: &[Item]) {
        for item in items.iter().filter_map(|item| item.as_ref().ok()) {
            assert!(item.finish_reason.is_none(), "{item:?}");
            assert!(item.usage.is_none(), "{item:?}");
        }
    }

    #[tokio::test]
    async fn a_body_that_ends_without_a_terminal_event_is_a_post_send_failure() {
        let mut server = Server::new_async().await;
        let body = [opening(), text_delta("one "), text_delta("two")].concat();
        let (mock, _) = stream_mock(&mut server, body, 1).await;
        let adapter = adapter_at(&server.url(), 3);

        let items = collect(&adapter, request_for(PRO)).await;

        mock.assert_async().await;
        assert_eq!(items.len(), 3, "{items:?}");
        assert_eq!(deltas(&items), ["one ", "two"]);
        assert_no_terminal(&items);
        let detail = post_send_detail(&items[2]);
        assert!(detail.contains("without a terminal event"), "{detail}");
        assert_eq!(
            items[2].as_ref().unwrap_err().transience(),
            Transience::Permanent
        );
    }

    #[tokio::test]
    async fn an_unterminated_final_terminal_line_is_still_read() {
        // The terminal line has no trailing newline; the end of the body releases it.
        let mut server = Server::new_async().await;
        let body = [text_delta("hi"), completed(usage_5_3())]
            .concat()
            .trim_end()
            .to_string();
        let (mock, _) = stream_mock(&mut server, body, 1).await;

        let items = collect(&adapter_at(&server.url(), 0), request_for(PRO)).await;

        mock.assert_async().await;
        assert_eq!(items.len(), 2, "{items:?}");
        assert!(matches!(
            items[1].as_ref().unwrap().finish_reason,
            Some(FinishReason::Stop)
        ));
    }

    #[tokio::test]
    async fn an_error_event_ends_the_stream_redacted_after_one_request() {
        let mut server = Server::new_async().await;
        let body = [
            text_delta("partial"),
            event(json!({
                "type": "error",
                "code": "server_error",
                "message": format!("boom sk-test-key {}", "y".repeat(5000)),
                "sequence_number": 4
            })),
            completed(usage_5_3()),
        ]
        .concat();
        let (mock, _) = stream_mock(&mut server, body, 1).await;

        let items = collect(&adapter_at(&server.url(), 3), request_for(PRO)).await;

        mock.assert_async().await;
        assert_eq!(items.len(), 2, "nothing after the error is read: {items:?}");
        assert_no_terminal(&items);
        let detail = post_send_detail(&items[1]);
        assert!(detail.contains("server_error"), "{detail}");
        assert!(detail.contains("boom"), "{detail}");
        assert!(!detail.contains("sk-test-key"), "{detail}");
        assert!(detail.len() < 4000, "the vendor text is bounded");
    }

    #[tokio::test]
    async fn an_error_event_whose_key_straddles_the_bound_leaks_no_tail() {
        let mut server = Server::new_async().await;
        let body = event(json!({
            "type": "error",
            "message": format!("{}sk-test-key", "z".repeat(5000))
        }));
        let (mock, _) = stream_mock(&mut server, body, 1).await;

        let items = collect(&adapter_at(&server.url(), 0), request_for(PRO)).await;

        mock.assert_async().await;
        let detail = post_send_detail(&items[0]);
        assert!(detail.contains("the stream reported an error"), "{detail}");
        assert!(detail.contains("zzz"), "{detail}");
        assert!(!detail.contains("sk-test"), "{detail}");
    }

    #[tokio::test]
    async fn a_malformed_frame_before_the_terminal_is_a_post_send_failure() {
        let mut server = Server::new_async().await;
        let body = [
            text_delta("one"),
            "data: {not json\n\n".to_string(),
            completed(usage_5_3()),
        ]
        .concat();
        let (mock, _) = stream_mock(&mut server, body, 1).await;

        let items = collect(&adapter_at(&server.url(), 3), request_for(PRO)).await;

        mock.assert_async().await;
        assert_eq!(items.len(), 2, "{items:?}");
        assert_no_terminal(&items);
        assert!(post_send_detail(&items[1]).contains("not valid JSON"));
    }

    #[tokio::test]
    async fn every_line_after_the_terminal_is_ignored_even_a_malformed_one() {
        let mut server = Server::new_async().await;
        let body = [
            text_delta("a"),
            completed(usage_5_3()),
            "data: {not json\n\n".to_string(),
            text_delta("never"),
            completed(json!({"input_tokens": 99, "output_tokens": 99, "total_tokens": 198})),
        ]
        .concat();
        let (mock, _) = stream_mock(&mut server, body, 1).await;

        let items = collect(&adapter_at(&server.url(), 0), request_for(PRO)).await;

        mock.assert_async().await;
        assert_eq!(items.len(), 2, "{items:?}");
        let usage_items: Vec<_> = items
            .iter()
            .filter_map(|item| item.as_ref().ok())
            .filter(|chunk| chunk.usage.is_some())
            .collect();
        assert_eq!(usage_items.len(), 1, "usage is settled exactly once");
        assert_eq!(usage_items[0].usage.as_ref().unwrap().total_tokens, 8);
    }

    /// The head of a chunked event-stream answer plus `frames` as one chunk, with no terminating
    /// chunk: the response is left open for the server to hold or cut.
    fn open_event_stream(frames: &str) -> String {
        format!(
            "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\n\
             transfer-encoding: chunked\r\n\r\n{:x}\r\n{frames}\r\n",
            frames.len()
        )
    }

    /// The guard shared by the two cut-stream shapes: one request reached the server and was
    /// never sent again, the stream ends in a `PostSendFailure` item, and no terminal was seen
    /// (WR-04: counted at arrival, not by mockito's hit record).
    async fn assert_one_arrival_and_a_post_send_end(
        server: &test_server::CountingServer,
        items: &[Item],
    ) {
        assert_eq!(
            server.wait_for_arrivals(1, Duration::from_secs(5)).await,
            1,
            "the request must have reached the server"
        );
        assert_eq!(server.arrivals(), 1, "the request must not be sent again");
        let last = items.last().expect("an error item ends the stream");
        post_send_detail(last);
        assert_no_terminal(items);
    }

    #[tokio::test]
    async fn a_body_cut_mid_stream_is_a_post_send_failure_after_one_request() {
        // Two deltas, then the connection is closed without the terminating chunk.
        let server = test_server::start(test_server::Reply::Partial {
            prefix: open_event_stream(&[opening(), text_delta("one "), text_delta("two")].concat()),
            hold: Duration::from_millis(100),
        })
        .await;

        let items = collect(&adapter_at(&server.url(), 3), request_for(PRO)).await;

        assert_one_arrival_and_a_post_send_end(&server, &items).await;
        let detail = post_send_detail(items.last().expect("an error item"));
        assert!(detail.contains("after the request was sent"), "{detail}");
        assert_eq!(deltas(&items), ["one ", "two"]);
    }

    #[tokio::test]
    async fn a_stall_past_the_calls_timeout_is_a_post_send_failure_after_one_request() {
        // One delta, then silence for longer than the 1 second timeout.
        let server = test_server::start(test_server::Reply::Partial {
            prefix: open_event_stream(&text_delta("one")),
            hold: Duration::from_secs(3),
        })
        .await;
        let entry = ModelOverride {
            timeout_seconds: Some(1),
            ..ModelOverride::default()
        };
        let adapter = OpenAIAdapter::new(config_with(&server.url(), 3, entry)).unwrap();

        let items = collect(&adapter, request_for(PRO)).await;

        assert_one_arrival_and_a_post_send_end(&server, &items).await;
    }

    // ---- Phase 66 D-21: the send guard on a stream ----

    /// The cut-send count a scope shows after `body` ran inside it.
    async fn cut_sends_after<F: std::future::Future<Output = ()>>(body: F) -> u32 {
        use paladin_ports::output::spend_scope::{ATTEMPT_SPEND, SpendScope};
        let scope = SpendScope::new();
        ATTEMPT_SPEND.scope(scope.clone(), body).await;
        scope.sends_cut_in_flight()
    }

    #[tokio::test]
    async fn a_stream_read_to_its_terminal_leaves_no_cut_send() {
        let frames = [opening(), text_delta("one"), completed(usage_5_3())].concat();
        let reply = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ncontent-length: {}\r\n\
             connection: close\r\n\r\n{frames}",
            frames.len()
        );
        let server =
            test_server::start(test_server::Reply::After(Duration::from_millis(10), reply)).await;
        let adapter = adapter_at(&server.url(), 0);

        let cut = cut_sends_after(async {
            let items = collect(&adapter, request_for(PRO)).await;
            assert!(items.iter().all(Result::is_ok), "{items:?}");
        })
        .await;

        assert_eq!(
            cut, 0,
            "a stream that reached its terminal settled its guard"
        );
    }

    #[tokio::test]
    async fn a_stream_that_ends_in_a_failure_item_leaves_no_cut_send() {
        // Two deltas, then the connection closes without a terminal: a PostSendFailure item.
        let server = test_server::start(test_server::Reply::Partial {
            prefix: open_event_stream(&[opening(), text_delta("one")].concat()),
            hold: Duration::from_millis(50),
        })
        .await;
        let adapter = adapter_at(&server.url(), 0);

        let cut = cut_sends_after(async {
            let items = collect(&adapter, request_for(PRO)).await;
            post_send_detail(items.last().expect("an error item ends the stream"));
        })
        .await;

        assert_eq!(cut, 0, "a failure item is a known outcome");
    }

    #[tokio::test]
    async fn a_stream_dropped_after_its_first_delta_leaves_one_cut_send() {
        let server = test_server::start(test_server::Reply::Partial {
            prefix: open_event_stream(&[opening(), text_delta("one")].concat()),
            hold: Duration::from_secs(3),
        })
        .await;
        let adapter = adapter_at(&server.url(), 0);

        let cut = cut_sends_after(async {
            let mut stream = Box::into_pin(
                adapter
                    .generate_stream(request_for(PRO))
                    .await
                    .expect("the stream opens"),
            );
            let first = stream.next().await.expect("a first item").expect("a delta");
            assert_eq!(first.delta, "one");
            drop(stream);
        })
        .await;

        assert_eq!(
            cut, 1,
            "a stream abandoned before its terminal is a cut send"
        );
    }

    fn machine_with_cap(cap: usize) -> Machine {
        Machine::new(
            UsageLog::new(),
            PRO.to_string(),
            "sk-test-key".to_string(),
            HashMap::new(),
            CompletionFacts {
                effort: None,
                output_cap: None,
                reasoning_tokens: None,
            },
            false,
            cap,
        )
    }

    #[test]
    fn a_line_past_the_cap_is_a_post_send_failure_naming_its_size_never_dropped() {
        let mut machine = machine_with_cap(64);
        let line = format!("data: {}\n", "x".repeat(100));

        let items = machine.feed(line.as_bytes());

        assert_eq!(items.len(), 1, "{items:?}");
        let detail = post_send_detail(&items[0]);
        assert!(detail.contains("106 bytes"), "{detail}");
        assert!(detail.contains("64 byte"), "{detail}");
        assert!(machine.is_finished());
        assert!(
            machine.feed(b"data: {}\n").is_empty(),
            "nothing is read after"
        );
        assert!(machine.end_of_body().is_empty());
    }

    #[test]
    fn an_unterminated_line_past_the_cap_is_a_post_send_failure_too() {
        let mut machine = machine_with_cap(64);
        assert!(machine.feed(&[b'x'; 60]).is_empty());
        let items = machine.feed(&[b'x'; 10]);
        assert_eq!(items.len(), 1, "{items:?}");
        assert!(post_send_detail(&items[0]).contains("70 bytes"));
    }

    // ---- IN-01: streamed structured output ----

    fn sent_body(captured: &Captured) -> Value {
        let bodies = captured.lock().expect("capture lock");
        serde_json::from_str(bodies.first().expect("one body was sent")).expect("body is JSON")
    }

    #[tokio::test]
    async fn a_streamed_json_schema_response_format_reaches_the_wire_flat() {
        let mut server = Server::new_async().await;
        let body = [text_delta("{}"), completed(usage_5_3())].concat();
        let (mock, captured) = stream_mock(&mut server, body, 1).await;
        let schema = json!({
            "type": "object",
            "properties": {"answer": {"type": "integer"}},
            "required": ["answer"],
            "additionalProperties": false
        });
        let request = request_for(PRO).with_response_format(ResponseFormat::JsonSchema {
            name: "the_answer".to_string(),
            schema: schema.clone(),
            strict: true,
        });

        let items = collect(&adapter_at(&server.url(), 0), request).await;

        mock.assert_async().await;
        assert!(items.iter().all(Result::is_ok), "{items:?}");
        let sent = sent_body(&captured);
        assert_eq!(sent["stream"], true, "{sent}");
        assert_eq!(
            sent["text"]["format"],
            json!({
                "type": "json_schema",
                "name": "the_answer",
                "schema": schema,
                "strict": true
            }),
            "{sent}"
        );
        assert!(
            sent["text"]["format"].get("json_schema").is_none(),
            "the chat wire's nested object must not reach the Responses body: {sent}"
        );
        assert!(sent.get("response_format").is_none(), "{sent}");
    }

    #[tokio::test]
    async fn a_streamed_json_object_response_format_reaches_the_wire_flat() {
        let mut server = Server::new_async().await;
        let body = [text_delta("{}"), completed(usage_5_3())].concat();
        let (mock, captured) = stream_mock(&mut server, body, 1).await;
        let request = request_for(PRO).with_response_format(ResponseFormat::JsonObject);

        let items = collect(&adapter_at(&server.url(), 0), request).await;

        mock.assert_async().await;
        assert!(items.iter().all(Result::is_ok), "{items:?}");
        let sent = sent_body(&captured);
        assert_eq!(sent["stream"], true, "{sent}");
        assert_eq!(
            sent["text"]["format"],
            json!({"type": "json_object"}),
            "{sent}"
        );
        assert!(sent.get("response_format").is_none(), "{sent}");
    }

    #[tokio::test]
    async fn a_downgraded_streamed_format_is_recorded_on_the_terminal_item() {
        let mut server = Server::new_async().await;
        let body = [text_delta("{}"), completed(usage_5_3())].concat();
        let (mock, captured) = stream_mock(&mut server, body, 1).await;
        let entry = ModelOverride {
            json_schema: Some(false),
            ..ModelOverride::default()
        };
        let adapter = OpenAIAdapter::new(config_with(&server.url(), 0, entry)).unwrap();
        let request = request_for(PRO).with_response_format(ResponseFormat::JsonSchema {
            name: "n".to_string(),
            schema: json!({"type": "object"}),
            strict: false,
        });

        let items = collect(&adapter, request).await;

        mock.assert_async().await;
        let sent = sent_body(&captured);
        assert_eq!(
            sent["text"]["format"],
            json!({"type": "json_object"}),
            "{sent}"
        );
        let terminal = items
            .last()
            .and_then(|item| item.as_ref().ok())
            .expect("a terminal item ends the stream");
        assert_eq!(
            terminal
                .metadata
                .get(RESPONSE_FORMAT_ADJUSTED_METADATA_KEY)
                .map(String::as_str),
            Some("json_object"),
            "{:?}",
            terminal.metadata
        );
    }

    #[test]
    fn a_terminal_read_before_an_over_long_line_is_yielded_once_with_its_usage() {
        let mut machine = machine_with_cap(256);
        let mut read = [text_delta("hi"), completed(usage_5_3())]
            .concat()
            .into_bytes();
        read.extend_from_slice(format!("data: {}\n", "x".repeat(400)).as_bytes());

        let items = machine.feed(&read);

        assert_eq!(
            items.len(),
            2,
            "a delta and the terminal, no failure item after it: {items:?}"
        );
        assert_eq!(deltas(&items), ["hi", ""]);
        let terminal = items[1].as_ref().expect("the terminal item");
        assert!(matches!(terminal.finish_reason, Some(FinishReason::Stop)));
        assert_eq!(terminal.usage.as_ref().expect("usage").total_tokens, 8);
        assert!(machine.is_finished());
        assert!(machine.feed(b"data: {}\n").is_empty());
        assert!(machine.end_of_body().is_empty());
    }

    #[test]
    fn deltas_read_before_an_over_long_line_are_yielded_then_one_failure() {
        let mut machine = machine_with_cap(256);
        let mut read = [text_delta("one "), text_delta("two")]
            .concat()
            .into_bytes();
        read.extend_from_slice(format!("data: {}\n", "x".repeat(400)).as_bytes());

        let items = machine.feed(&read);

        assert_eq!(items.len(), 3, "{items:?}");
        assert_eq!(deltas(&items), ["one ", "two"]);
        assert_no_terminal(&items);
        assert!(post_send_detail(&items[2]).contains("line cap"));
        assert!(machine.is_finished());
    }

    #[tokio::test]
    async fn unknown_events_are_ignored_and_data_without_a_space_is_read() {
        let mut server = Server::new_async().await;
        let body = [
            "event: response.future_thing\ndata: {\"type\":\"response.future_thing\",\"x\":1}\n\n"
                .to_string(),
            ": a keep-alive comment\n\n".to_string(),
            "data:{\"type\":\"response.output_text.delta\",\"delta\":\"a\"}\n\n".to_string(),
            "id: 7\nretry: 100\n\n".to_string(),
            "event: response.output_text.delta\r\ndata: {\"type\":\"response.output_text.delta\",\
             \"delta\":\"b\"}\r\n\r\n"
                .to_string(),
            completed(usage_5_3()),
        ]
        .concat();
        let (mock, _) = stream_mock(&mut server, body, 1).await;

        let items = collect(&adapter_at(&server.url(), 0), request_for(PRO)).await;

        mock.assert_async().await;
        assert_eq!(deltas(&items), ["a", "b", ""], "{items:?}");
        assert!(items.iter().all(Result::is_ok), "{items:?}");
    }

    #[tokio::test]
    async fn an_incomplete_terminal_is_a_length_finish_with_its_usage_once() {
        let mut server = Server::new_async().await;
        let body = [
            text_delta("cut"),
            terminal_event(
                "response.incomplete",
                json!({
                    "status": "incomplete",
                    "incomplete_details": {"reason": "max_output_tokens"},
                    "output": [],
                    "usage": {"input_tokens": 7, "output_tokens": 9, "total_tokens": 16}
                }),
            ),
        ]
        .concat();
        let (mock, _) = stream_mock(&mut server, body, 1).await;

        let items = collect(&adapter_at(&server.url(), 0), request_for(PRO)).await;

        mock.assert_async().await;
        assert_eq!(items.len(), 2, "{items:?}");
        let terminal = items[1].as_ref().unwrap();
        assert!(matches!(terminal.finish_reason, Some(FinishReason::Length)));
        let usage = terminal.usage.as_ref().unwrap();
        assert_eq!((usage.prompt_tokens, usage.completion_tokens), (7, 9));
        assert!(items[0].as_ref().unwrap().usage.is_none());
    }

    #[tokio::test]
    async fn a_failed_terminal_is_a_post_send_failure_carrying_its_bill_redacted() {
        let mut server = Server::new_async().await;
        let body = [
            text_delta("some"),
            terminal_event(
                "response.failed",
                json!({
                    "status": "failed",
                    "model": "gpt-5.5-pro-2026-04-23",
                    "error": {"code": "server_error", "message": "bad sk-test-key"},
                    "output": [],
                    "usage": {"input_tokens": 3, "output_tokens": 4, "total_tokens": 7}
                }),
            ),
        ]
        .concat();
        let (mock, _) = stream_mock(&mut server, body, 1).await;

        let items = collect(&adapter_at(&server.url(), 3), request_for(PRO)).await;

        mock.assert_async().await;
        assert_eq!(items.len(), 2, "{items:?}");
        let detail = post_send_detail(&items[1]);
        assert!(detail.contains("server_error"), "{detail}");
        assert!(!detail.contains("sk-test-key"), "{detail}");
        let billed = items[1]
            .as_ref()
            .unwrap_err()
            .billed_usage()
            .expect("the failed event's usage is the bill");
        assert_eq!(billed.model, "gpt-5.5-pro-2026-04-23");
        assert_eq!(billed.usage.total_tokens, 7);
    }

    #[tokio::test]
    async fn a_failed_event_with_no_usage_carries_no_bill() {
        let mut server = Server::new_async().await;
        let body = terminal_event(
            "response.failed",
            json!({"status": "failed", "error": {"message": "x"}, "usage": null}),
        );
        let (mock, _) = stream_mock(&mut server, body, 1).await;

        let items = collect(&adapter_at(&server.url(), 0), request_for(PRO)).await;

        mock.assert_async().await;
        assert!(items[0].as_ref().unwrap_err().billed_usage().is_none());
        assert!(post_send_detail(&items[0]).contains("Usage was not reported"));
    }

    #[tokio::test]
    async fn refusal_deltas_end_in_a_refusal_with_the_bill() {
        let mut server = Server::new_async().await;
        let body = [
            event(json!({"type": "response.refusal.delta", "delta": "I can't "})),
            event(json!({"type": "response.refusal.delta", "delta": "help"})),
            completed(usage_5_3()),
        ]
        .concat();
        let (mock, _) = stream_mock(&mut server, body, 1).await;

        let items = collect(&adapter_at(&server.url(), 0), request_for(PRO)).await;

        mock.assert_async().await;
        let error = items.last().unwrap().as_ref().unwrap_err();
        assert!(matches!(error, LlmError::Refusal { .. }), "{error:?}");
        let billed = error.billed_usage().expect("a refusal is billed");
        assert_eq!(billed.usage.total_tokens, 8);
        assert_eq!(billed.model, "gpt-5.5-pro-2026-04-23");
        assert!(
            items
                .iter()
                .filter_map(|item| item.as_ref().ok())
                .all(|chunk| chunk.finish_reason.is_none())
        );
    }

    #[tokio::test]
    async fn a_completed_stream_with_no_text_is_an_empty_completion_with_the_bill() {
        let mut server = Server::new_async().await;
        let body = [opening(), completed(usage_5_3())].concat();
        let (mock, _) = stream_mock(&mut server, body, 1).await;

        let items = collect(&adapter_at(&server.url(), 0), request_for(PRO)).await;

        mock.assert_async().await;
        assert_eq!(items.len(), 1, "{items:?}");
        let error = items[0].as_ref().unwrap_err();
        assert!(
            matches!(error, LlmError::EmptyCompletion { .. }),
            "{error:?}"
        );
        assert_eq!(error.billed_usage().unwrap().usage.total_tokens, 8);
    }

    #[tokio::test]
    async fn a_reported_cache_write_is_flagged_on_the_terminal_item_not_placed() {
        let mut server = Server::new_async().await;
        let body = [
            text_delta("x"),
            completed(json!({
                "input_tokens": 100,
                "input_tokens_details": {"cache_write_tokens": 12},
                "output_tokens": 20,
                "total_tokens": 120
            })),
        ]
        .concat();
        let (mock, _) = stream_mock(&mut server, body, 1).await;

        let items = collect(&adapter_at(&server.url(), 0), request_for(PRO)).await;

        mock.assert_async().await;
        let terminal = items[1].as_ref().unwrap();
        assert_eq!(terminal.usage.as_ref().unwrap().prompt_tokens, 100);
        assert_eq!(terminal.usage.as_ref().unwrap().cache_write_tokens, None);
        let finding = terminal
            .metadata
            .get(USAGE_UNRECONCILED_METADATA_KEY)
            .expect("the finding rides the terminal item");
        assert!(
            finding.contains("cache_write:reported=12,placement=unmeasured"),
            "{finding}"
        );
        assert!(items[0].as_ref().unwrap().metadata.is_empty());
    }

    #[tokio::test]
    async fn text_from_every_message_phase_is_yielded_in_order() {
        let mut server = Server::new_async().await;
        let item_added = |phase: &str| {
            event(json!({"type": "response.output_item.added",
                "item": {"type": "message", "phase": phase}}))
        };
        let body = [
            item_added("commentary"),
            text_delta("Working. "),
            item_added("final_answer"),
            text_delta("Answer"),
            completed(usage_5_3()),
        ]
        .concat();
        let (mock, _) = stream_mock(&mut server, body, 1).await;

        let items = collect(&adapter_at(&server.url(), 0), request_for(PRO)).await;

        mock.assert_async().await;
        assert_eq!(deltas(&items), ["Working. ", "Answer", ""]);
    }

    fn summary_body() -> String {
        [
            event(json!({"type": "response.reasoning_summary_text.delta", "delta": "A"})),
            text_delta("ans"),
            event(json!({"type": "response.reasoning_summary_text.delta", "delta": "B"})),
            completed(usage_5_3()),
        ]
        .concat()
    }

    #[tokio::test]
    async fn opted_in_summary_fragments_stream_in_order_as_reasoning() {
        let mut server = Server::new_async().await;
        let (mock, captured) = stream_mock(&mut server, summary_body(), 1).await;
        let adapter = summary_adapter(&server.url(), Some(ReasoningSummary::Auto));

        let items = collect(&adapter, request_for(PRO)).await;

        mock.assert_async().await;
        let fragments: Vec<&str> = items
            .iter()
            .filter_map(|item| item.as_ref().ok())
            .filter_map(|chunk| chunk.reasoning.as_deref())
            .collect();
        assert_eq!(fragments, ["A", "B"]);
        assert_eq!(deltas(&items), ["", "ans", "", ""]);
        let sent: Value = serde_json::from_str(&captured.lock().unwrap()[0]).unwrap();
        assert_eq!(sent["reasoning"]["summary"], "auto", "{sent}");
    }

    #[tokio::test]
    async fn without_the_opt_in_no_item_carries_reasoning() {
        let mut server = Server::new_async().await;
        let (mock, _) = stream_mock(&mut server, summary_body(), 1).await;
        let adapter = summary_adapter(&server.url(), None);

        let items = collect(&adapter, request_for(PRO)).await;

        mock.assert_async().await;
        assert!(
            items
                .iter()
                .filter_map(|item| item.as_ref().ok())
                .all(|chunk| chunk.reasoning.is_none()),
            "{items:?}"
        );
        assert_eq!(deltas(&items).concat(), "ans");
    }

    async fn open_error(adapter: &OpenAIAdapter) -> LlmError {
        match adapter.generate_stream(request_for(PRO)).await {
            Err(error) => error,
            Ok(_) => panic!("the stream must not open"),
        }
    }

    #[tokio::test]
    async fn a_503_on_open_is_a_post_send_failure_after_one_request() {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/responses")
            .with_status(503)
            .with_body("overloaded sk-test-key")
            .expect(1)
            .create_async()
            .await;

        let error = open_error(&adapter_at(&server.url(), 3)).await;

        mock.assert_async().await;
        let LlmError::PostSendFailure { detail, .. } = &error else {
            panic!("expected PostSendFailure, got {error:?}");
        };
        assert!(detail.contains("503"), "{detail}");
        assert!(!detail.contains("sk-test-key"), "{detail}");
    }

    #[tokio::test]
    async fn a_408_on_open_is_a_post_send_failure_after_one_request() {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/responses")
            .with_status(408)
            .expect(1)
            .create_async()
            .await;

        let error = open_error(&adapter_at(&server.url(), 3)).await;

        mock.assert_async().await;
        assert!(
            matches!(error, LlmError::PostSendFailure { .. }),
            "{error:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_refused_connection_on_open_is_retried_then_a_network_error() {
        let port = {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            listener.local_addr().unwrap().port()
        };
        let adapter = adapter_at(&format!("http://127.0.0.1:{port}"), 2);
        let started = tokio::time::Instant::now();

        let error = open_error(&adapter).await;

        assert!(matches!(error, LlmError::NetworkError(_)), "{error:?}");
        assert!(started.elapsed() >= Duration::from_secs(3), "two back-offs");
    }

    #[tokio::test]
    async fn a_refused_opted_in_stream_names_the_setting_and_is_sent_once() {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/responses")
            .with_status(400)
            .with_body(
                json!({"error": {"message": "summaries are not allowed",
                                 "type": "invalid_request_error"}})
                .to_string(),
            )
            .expect(1)
            .create_async()
            .await;
        let adapter = summary_adapter(&server.url(), Some(ReasoningSummary::Concise));

        let error = open_error(&adapter).await;

        mock.assert_async().await;
        let LlmError::InvalidPrompt(message) = &error else {
            panic!("expected InvalidPrompt, got {error:?}");
        };
        assert!(message.contains("reasoning_summary"), "{message}");
    }
}
