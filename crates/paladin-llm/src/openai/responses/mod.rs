//! The OpenAI Responses wire (`POST <base>/responses`), buffered.
//!
//! A pro-tier model such as `gpt-5.5-pro` is served only here. A call can run for many minutes
//! and, once its bytes may have reached OpenAI, may already be billed, so this wire is built
//! around three rules (Phase 66):
//!
//! - **Never re-sent after it may have been sent** (D-03, D-04, RESP-05). The one failure this
//!   adapter retries is one that provably happened before sending: a connection that could not be
//!   made ([`reqwest::Error::is_connect`] and not `is_timeout`). A timeout, an HTTP 408 or 5xx, a
//!   body cut off mid-read and an unparsable 2xx body each return
//!   [`LlmError::PostSendFailure`], which is `Permanent`, so neither the retry loop here, the
//!   Aegis retry policy nor the fallback chain sends the request again.
//! - **Never retained and never chained** (RESP-03). Every body carries `store: false` and the
//!   request type has no chaining field, so the adapter keeps no response id between calls.
//! - **Bounded by its own timeout** (D-01, D-02): see [`super::wire::responses_timeout`].
//!
//! The pieces: [`request`] builds the body, [`send_buffered_with_summary`] (or [`send_buffered`]
//! for a call with no summary) sends it and classifies a failure as before or after the send,
//! [`finish_with_summaries`] (or [`finish`]) settles the raw body into an [`LlmResponse`], and
//! [`generate`] chains the three.

pub(crate) mod parse;
pub(crate) mod request;
pub(crate) mod stream;
#[cfg(test)]
pub(crate) mod test_server;

use paladin_ports::output::llm_port::{LlmError, LlmResponse};
use paladin_ports::output::spend_scope::{SendInFlight, mark_send_in_flight};
use serde::Serialize;
use uuid::Uuid;

use crate::redaction::diagnostic_excerpt;
use crate::registry::ReasoningSummary;
use crate::response_guards::{CompletionFacts, bill, classify_completion};
use crate::sampling::RequestNotes;
use crate::usage_reconcile::USAGE_UNRECONCILED_METADATA_KEY;

use super::adapter::{OPENAI_PROVIDER, OpenAIAdapter};
use super::http::{authed_post, map_status_error, run_with_retries, snapshot_rate_limit_hints};
use super::wire::{TimeoutSource, responses_timeout};
use parse::{Outcome, ResponsesBody};

/// Classify a transport failure of the send itself into one of three classes:
///
/// - **not built** (`is_builder`): reqwest could not build the request (an invalid header value,
///   an unparsable URL). Nothing was sent, so it is a [`LlmError::InvalidPrompt`] that says so,
///   permanent and never retried.
/// - **not connected**: the connection could not be established (`is_connect`) and was not a
///   timeout (a connect timeout is ambiguous to a proxy in the path, so it is treated as possibly
///   sent). Nothing was sent, so it is a retryable [`LlmError::NetworkError`].
/// - **everything else**, a timeout, a reset, a TLS failure mid-flight: the request may have been
///   sent, so it is a [`LlmError::PostSendFailure`] and is never sent again.
///
/// The URL is stripped from the error text (`without_url`): it is operator configuration and
/// never belongs in an error message.
fn classify_send_error(model: &str, err: reqwest::Error) -> LlmError {
    let err = err.without_url();
    if err.is_builder() {
        // reqwest defers a request-building failure (an invalid header value, an unparsable URL)
        // to `send()`. Nothing was written to any socket, so this must not read as a call that may
        // have been billed, and it is never retried: the same request would fail the same way.
        LlmError::InvalidPrompt(format!(
            "the request could not be built, so it was not sent: {err}"
        ))
    } else if err.is_connect() && !err.is_timeout() {
        LlmError::NetworkError(format!("the connection could not be made: {err}"))
    } else {
        LlmError::post_send_failure(
            OPENAI_PROVIDER,
            model,
            format!("the request failed after it may have been sent: {err}"),
        )
    }
}

/// Warn, once per model per adapter instance, that `model` runs on the unmeasured built-in
/// Responses timeout (D-02). Names the model id only.
fn warn_default_timeout_once(adapter: &OpenAIAdapter, model: &str) {
    let first = adapter
        .responses_timeout_warned
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .insert(model.to_string());
    if first {
        log::warn!(
            target: "paladin::openai",
            "model '{model}' is on the OpenAI Responses wire with no `timeout_seconds` override \
             and an adapter-wide timeout below {}: using the built-in {} second request timeout, \
             an UNMEASURED placeholder. Set llm.openai.models.{model}.timeout_seconds to choose \
             one.",
            super::wire::RESPONSES_DEFAULT_TIMEOUT_SECONDS,
            super::wire::RESPONSES_DEFAULT_TIMEOUT_SECONDS,
        );
    }
}

/// One send of `body` to `url`, with the per-request `timeout`: the response on a 2xx, its body
/// still unread, together with the [`SendInFlight`] guard that covers it; or the classified
/// failure.
///
/// The guard is armed immediately before `send()` and handed back with a 2xx response, so the
/// caller keeps it armed until the body has been read (D-21: a timeout above this adapter that
/// drops the future while it is armed is counted on the attempt's spend scope, and no layer above
/// sends the request again). It is settled here, before returning, on every path where the outcome
/// is already known: a send that failed (a refused connection, a request that could not be built,
/// a timeout the HTTP client itself reported) and a status that proves the request was not run (a
/// 4xx other than 408). A 408 or 5xx keeps it armed through the body read, because the server
/// accepted the request and may have run it.
async fn open_once(
    adapter: &OpenAIAdapter,
    model: &str,
    url: &str,
    timeout: std::time::Duration,
    body: &(impl Serialize + Sync),
) -> Result<(reqwest::Response, SendInFlight), LlmError> {
    let api_key = &adapter.config.api_key;
    let request = authed_post(
        &adapter.client,
        url,
        api_key,
        adapter.config.organization.as_deref(),
    )
    .timeout(timeout)
    .json(body);

    // The one arming site of the Responses wire (D-21): from here the bytes may leave.
    let in_flight = mark_send_in_flight();
    let response = match request.send().await {
        Ok(response) => response,
        Err(err) => {
            in_flight.settle();
            return Err(classify_send_error(model, err));
        }
    };

    let status = response.status();
    if status.is_success() {
        return Ok((response, in_flight));
    }
    let code = status.as_u16();
    let may_have_run = code == 408 || (500..=599).contains(&code);
    // A 4xx other than 408 proves the request was refused, so there is nothing to cut.
    let in_flight = if may_have_run {
        Some(in_flight)
    } else {
        in_flight.settle();
        None
    };
    // Snapshot the 429 headers BEFORE `.text()` consumes the response.
    let hints = snapshot_rate_limit_hints(status, response.headers());
    let text = response.text().await;
    if let Some(in_flight) = in_flight {
        // The outcome is a typed failure from here on, whether or not the body was read.
        in_flight.settle();
    }
    let text = text.map_err(|err| {
        LlmError::post_send_failure(
            OPENAI_PROVIDER,
            model,
            format!(
                "the response body could not be read in full: {}",
                err.without_url()
            ),
        )
    })?;

    if may_have_run {
        // The server accepted the request and failed or gave up on it: it may have run, so it is
        // never sent again (D-03). Redact before truncating.
        return Err(LlmError::post_send_failure(
            OPENAI_PROVIDER,
            model,
            format!("HTTP {code}: {}", diagnostic_excerpt(&text, api_key)),
        ));
    }
    Err(map_status_error(api_key, code, &text, hints))
}

/// The sentence an opted-in call's refused request gains (D-15). Fixed text plus the model id:
/// no vendor text, no guess at why OpenAI refused.
fn summary_setting_note(model: &str) -> String {
    format!(
        "This call requested reasoning summaries (llm.openai.models.{model}.reasoning_summary); \
         if OpenAI refused them for this model or organisation, remove that setting to call \
         without them (D-15)."
    )
}

/// Send `body` to `<base>/responses` and return the raw 2xx body text.
///
/// The only failure retried, up to `max_retries` times with the shared back-off, is one the
/// classifier proved happened before sending (a refused connection). Everything else returns at
/// once: a [`LlmError::PostSendFailure`] for a timeout, an HTTP 408 or 5xx and a body cut off
/// mid-read; a mapped error for any other non-2xx status, so a 429 is surfaced once as
/// `RateLimitExceeded` (or `UsageLimitExceeded` for an insufficient-quota body).
///
/// The request carries its own total timeout ([`responses_timeout`]), covering the response
/// body, so a hung call ends.
///
/// This is [`send_buffered_with_summary`] for a call that requested no reasoning summary; the
/// vision path (`openai::vision`, feature `vision`) sends its image body through it.
///
/// `body` is any serializable request body: [`request::ResponsesRequest`] for a text call, and the vision
/// path's own body for one carrying `input_image` parts. Whatever the body, the send, the
/// pre/post-send classification and the retry rule are the same.
///
/// # Errors
///
/// As described above; every message is redacted against the adapter's key and carries no URL.
// Only the `vision` feature calls this; without it `generate` calls `send_buffered_with_summary`.
#[cfg_attr(not(feature = "vision"), allow(dead_code))]
pub(crate) async fn send_buffered(
    adapter: &OpenAIAdapter,
    model: &str,
    body: &(impl Serialize + Sync),
) -> Result<String, LlmError> {
    send_buffered_with_summary(adapter, model, body, None).await
}

/// [`send_buffered`] for a call that may have requested a reasoning summary (`summary`).
///
/// The request is sent exactly as [`send_buffered`] sends it, and never re-sent without the
/// summary. A non-2xx answer is mapped exactly as [`send_buffered`] maps it; then, only when a
/// summary was requested and that mapping is [`LlmError::InvalidPrompt`], the message gains one
/// fixed sentence naming `llm.openai.models.<id>.reasoning_summary` as the opted-in setting to
/// remove if the refusal concerns summaries (D-15). No status, `error.param` or phrase is matched
/// to decide that the refusal is about summaries: its shape is unmeasured (RESEARCH S-02, probe
/// P-09), so every refusal of an opted-in call keeps its shared variant and only the sentence is
/// added.
///
/// Owner ruling (2026-12-10, `66-SEED-PROBE.md` `## Owner rulings` item 7, reply "approve
/// recommendations"): this stays. The dated probe provoked no refusal of a valid level (`auto`,
/// `concise` and `detailed` each answered 200, buffered and streamed, on all three ids); its one
/// refused P-09 row was the invalid `bogus-summary-66` (400 `invalid_value` on
/// `reasoning.summary`), a different case from an organisation refusal of a valid level. The real
/// refusal's shape is owner-accepted unverified, so no field or phrase is matched to it.
///
/// # Errors
///
/// As [`send_buffered`].
pub(crate) async fn send_buffered_with_summary(
    adapter: &OpenAIAdapter,
    model: &str,
    body: &(impl Serialize + Sync),
    summary: Option<ReasoningSummary>,
) -> Result<String, LlmError> {
    let (response, in_flight) = open(adapter, model, body, summary).await?;
    let text = response.text().await;
    // Known either way: the body is read, or the read failed and the call is a typed failure.
    in_flight.settle();
    text.map_err(|err| {
        LlmError::post_send_failure(
            OPENAI_PROVIDER,
            model,
            format!(
                "the response body could not be read in full: {}",
                err.without_url()
            ),
        )
    })
}

/// Open a Responses call: send `body` to `<base>/responses` and return the 2xx response with its
/// body unread, together with the [`SendInFlight`] guard that covers it. The one send both the
/// buffered and the streamed call go through, so both classify a failure before or after the
/// send, and retry, identically.
///
/// The caller owns the guard from here: it settles it once the body has been read (a buffered
/// call) or once the stream has yielded its terminal item or its failure item. A guard dropped
/// earlier is counted as a send cut in flight on the attempt's spend scope (D-21).
///
/// The only failure retried, up to `max_retries` times with the shared back-off, is one the
/// classifier proved happened before sending (a refused connection). Everything else returns at
/// once: a [`LlmError::PostSendFailure`] for a timeout and an HTTP 408 or 5xx; a mapped error for
/// any other non-2xx status. The request carries its own total timeout ([`responses_timeout`]),
/// which bounds the response body read afterwards too, so a hung stream ends.
///
/// When `summary` is `Some` (the call opted into reasoning summaries) and the mapped error is
/// [`LlmError::InvalidPrompt`], the message gains the fixed D-15 sentence naming the setting; the
/// request is never re-sent without the summary.
///
/// # Errors
///
/// As described above; every message is redacted against the adapter's key and carries no URL.
pub(crate) async fn open(
    adapter: &OpenAIAdapter,
    model: &str,
    body: &(impl Serialize + Sync),
    summary: Option<ReasoningSummary>,
) -> Result<(reqwest::Response, SendInFlight), LlmError> {
    let (timeout, source) = responses_timeout(&adapter.config, model);
    if source == TimeoutSource::BuiltInDefault {
        warn_default_timeout_once(adapter, model);
    }
    let url = format!("{}/responses", adapter.config.base_url);
    let opened = run_with_retries(
        adapter.config.max_retries,
        || open_once(adapter, model, &url, timeout, body),
        |error| matches!(error, LlmError::NetworkError(_)),
    )
    .await;
    match opened {
        Err(LlmError::InvalidPrompt(message)) if summary.is_some() => Err(LlmError::InvalidPrompt(
            format!("{message} {}", summary_setting_note(model)),
        )),
        other => other,
    }
}

/// Settle a raw Responses body into an [`LlmResponse`], with reasoning summaries off.
///
/// [`finish_with_summaries`] with `summaries: false`; the vision path ([`super::vision`], feature
/// `vision`) settles its answer through it, so a vision call is parsed, guarded, billed and
/// reconciled exactly as a `generate` call is.
///
/// # Errors
///
/// As [`finish_with_summaries`].
// Only the `vision` feature calls this; without it `generate` calls `finish_with_summaries`.
#[cfg_attr(not(feature = "vision"), allow(dead_code))]
pub(crate) fn finish(
    adapter: &OpenAIAdapter,
    request_id: Uuid,
    model: &str,
    raw: &str,
    notes: RequestNotes,
) -> Result<LlmResponse, LlmError> {
    finish_with_summaries(adapter, request_id, model, raw, notes, false)
}

/// Settle a raw Responses body into an [`LlmResponse`]: the whole post-send half of a buffered
/// call, so every buffered path settles the same way.
///
/// Parses the body (a failure is a [`LlmError::PostSendFailure`]), maps it with
/// [`parse::outcome_with_summaries`], applies the shared guard (a refusal is a `Refusal` and an
/// empty answer an `EmptyCompletion`, each carrying the bill), reconciles usage against the
/// vendor's own total, flags a reported cache-write count that is not placed (recording
/// [`USAGE_UNRECONCILED_METADATA_KEY`] on `Ok` only) and stamps the request notes into the
/// response metadata. `cost` is left `None` for a pricing decorator.
///
/// `request_id` is the originating [`LlmRequest::id`](paladin_ports::output::llm_port::LlmRequest)
/// for correlation; `model` is the requested model id; `summaries` is whether the call opted into
/// reasoning summaries, and only then does [`LlmResponse::reasoning`] carry the summary text
/// (D-16). Summary text goes nowhere else: not into metadata, not into a log line.
///
/// # Errors
///
/// [`LlmError::PostSendFailure`] for an unparsable body or a status other than `completed` and
/// `incomplete`; the guard's error for a refusal or an empty answer.
pub(crate) fn finish_with_summaries(
    adapter: &OpenAIAdapter,
    request_id: Uuid,
    model: &str,
    raw: &str,
    notes: RequestNotes,
    summaries: bool,
) -> Result<LlmResponse, LlmError> {
    let api_key = &adapter.config.api_key;
    let parsed: ResponsesBody = serde_json::from_str(raw).map_err(|err| {
        LlmError::post_send_failure(
            OPENAI_PROVIDER,
            model,
            format!(
                "the response body could not be parsed: {}",
                diagnostic_excerpt(&err.to_string(), api_key)
            ),
        )
    })?;
    let Outcome {
        served_model,
        text,
        finish_reason,
        usage,
        vendor_total,
        reasoning,
        refusal,
        unplaced_cache_write,
    } = parse::outcome_with_summaries(parsed, model, api_key, summaries)?;

    // REASON-09: a length-truncated empty answer names the effort and cap this request sent and
    // the reasoning count the vendor reported (`None` when it reported none or no usage).
    let facts = CompletionFacts::for_request(&notes)
        .with_reasoning_tokens(usage.as_ref().and_then(|u| u.reasoning_tokens));
    classify_completion(
        OPENAI_PROVIDER,
        model,
        &text,
        &finish_reason,
        refusal.as_deref(),
        api_key,
        &facts,
    )
    .map_err(|err| bill(err, &served_model, usage.clone()))?;

    // A body that reported no usage maps to the all-zero usage, as the Gemini adapter does for an
    // absent `usageMetadata`. This is not flagged yet: it remains an open item (see the plan 66-07
    // summary), because the metadata contract has no finding for it.
    let usage = usage.unwrap_or_default();
    let unreconciled = adapter.usage_log.record_with_unplaced(
        OPENAI_PROVIDER,
        model,
        &usage,
        vendor_total,
        unplaced_cache_write,
    );

    let mut response = LlmResponse::new(request_id, served_model, text, finish_reason, usage);
    if let Some(reasoning) = reasoning {
        response = response.with_reasoning(reasoning);
    }
    response.metadata = notes.into_metadata();
    if let Some(value) = unreconciled {
        response
            .metadata
            .insert(USAGE_UNRECONCILED_METADATA_KEY.to_string(), value);
    }
    Ok(response)
}

/// A buffered Responses-wire call: build the body, send it once (retrying only before send),
/// settle the answer.
///
/// # Errors
///
/// Whatever [`request::build`], [`send_buffered_with_summary`] and [`finish_with_summaries`]
/// return.
pub(crate) async fn generate(
    adapter: &OpenAIAdapter,
    request: paladin_ports::output::llm_port::LlmRequest,
) -> Result<LlmResponse, LlmError> {
    let (body, notes) = request::build(adapter, &request, false)?;
    // What the body asked for is what the call opted into.
    let summary = body
        .reasoning
        .as_ref()
        .and_then(|reasoning| reasoning.summary);
    let raw = send_buffered_with_summary(adapter, &request.model, &body, summary).await?;
    finish_with_summaries(
        adapter,
        request.id,
        &request.model,
        &raw,
        notes,
        summary.is_some(),
    )
}

#[cfg(test)]
mod tests {
    use super::super::adapter::{OPENAI_DEFAULT_MODEL, OpenAIConfig};
    use super::*;
    use crate::fallback::FallbackLlmAdapter;
    use crate::mock::MockLlmAdapter;
    use crate::registry::{ModelOverride, OpenAiWire, ReasoningSummary};
    use mockito::{Matcher, Server};
    use paladin_core::platform::container::prompt::{PromptItem, PromptType, UserPrompt};
    use paladin_core::platform::container::transience::Transience;
    use paladin_ports::output::llm_port::{FinishReason, LlmPort, LlmRequest};
    use serde_json::{Value, json};
    use std::collections::BTreeMap;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    const PRO: &str = "gpt-5.5-pro";

    fn config_at(base_url: &str, max_retries: u32) -> OpenAIConfig {
        let mut config = OpenAIConfig::new("sk-test-key".to_string(), OPENAI_DEFAULT_MODEL.into());
        config.base_url = base_url.to_string();
        config.timeout_seconds = 5;
        config.max_retries = max_retries;
        config
    }

    fn adapter_with(config: OpenAIConfig) -> OpenAIAdapter {
        OpenAIAdapter::new(config).expect("the test config builds an adapter")
    }

    fn adapter_at(base_url: &str, max_retries: u32) -> OpenAIAdapter {
        adapter_with(config_at(base_url, max_retries))
    }

    fn override_for(model: &str, entry: ModelOverride) -> BTreeMap<String, ModelOverride> {
        BTreeMap::from([(model.to_string(), entry)])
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

    /// A request whose own parameters are all unset: no output cap, no temperature, no `top_p`.
    /// A default `PromptParameters` carries `max_tokens` 1000, `temperature` 0.7 and `top_p` 1.0,
    /// so the tests of what the adapter itself adds or withholds start from this one.
    fn bare_request(model: &str) -> LlmRequest {
        let mut request = request_for(model);
        let params = &mut request.prompt.entity.data.parameters;
        params.max_tokens = None;
        params.temperature = None;
        params.top_p = None;
        request
    }

    /// The tracer's completed body: one message item, the served snapshot id and the 81/1035/832
    /// usage the plan names.
    fn completed_body() -> String {
        json!({
            "id": "resp_1",
            "object": "response",
            "status": "completed",
            "model": "gpt-5.5-pro-2026-04-23",
            "output": [
                {"type": "reasoning", "summary": []},
                {"type": "message", "role": "assistant", "content": [
                    {"type": "output_text", "text": "Hello"}
                ]}
            ],
            "usage": {
                "input_tokens": 81,
                "output_tokens": 1035,
                "output_tokens_details": {"reasoning_tokens": 832},
                "total_tokens": 1116
            }
        })
        .to_string()
    }

    fn chat_body(model: &str) -> String {
        json!({
            "id": "cmpl-1",
            "model": model,
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": "chat"},
                "finish_reason": "stop"
            }],
            "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
        })
        .to_string()
    }

    type Captured = Arc<Mutex<Vec<String>>>;

    /// A `/responses` mock answering `completed_body()` and recording every request body text.
    async fn capturing_responses_mock(
        server: &mut Server,
        expect: usize,
    ) -> (mockito::Mock, Captured) {
        let captured: Captured = Arc::new(Mutex::new(Vec::new()));
        let writer = Arc::clone(&captured);
        let mock = server
            .mock("POST", "/responses")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body_from_request(move |req| {
                writer
                    .lock()
                    .expect("capture lock")
                    .push(req.utf8_lossy_body().unwrap_or_default().into_owned());
                completed_body().into_bytes()
            })
            .expect(expect)
            .create_async()
            .await;
        (mock, captured)
    }

    fn body_json(text: &str) -> Value {
        serde_json::from_str(text).expect("the captured body is JSON")
    }

    // ---- Task 1: the tracer and the selector truths ----

    #[tokio::test]
    async fn gpt_5_5_pro_generate_goes_over_the_responses_wire() {
        let mut server = Server::new_async().await;
        let (responses, captured) = capturing_responses_mock(&mut server, 1).await;
        let chat = server
            .mock("POST", "/chat/completions")
            .expect(0)
            .create_async()
            .await;
        let adapter = adapter_at(&server.url(), 0);

        let response = adapter.generate(bare_request(PRO)).await.unwrap();

        responses.assert_async().await;
        chat.assert_async().await;
        assert_eq!(response.content, "Hello");
        assert_eq!(response.model, "gpt-5.5-pro-2026-04-23");
        assert!(matches!(response.finish_reason, FinishReason::Stop));
        assert_eq!(response.usage.prompt_tokens, 81);
        assert_eq!(response.usage.completion_tokens, 1035);
        assert_eq!(response.usage.reasoning_tokens, Some(832));
        assert_eq!(
            response.usage.total_tokens, 1116,
            "reasoning is a sub-count of output, never added again"
        );
        assert!(
            !response
                .metadata
                .contains_key(USAGE_UNRECONCILED_METADATA_KEY),
            "{:?}",
            response.metadata
        );
        assert_eq!(response.cost, None);

        let body = body_json(&captured.lock().unwrap()[0]);
        assert_eq!(body["model"], PRO);
        assert_eq!(body["store"], false, "{body}");
        assert_eq!(body["stream"], false, "{body}");
        let input = body["input"].as_array().expect("input is an array");
        assert_eq!(input.len(), 1);
        assert_eq!(input[0]["role"], "user");
        assert!(input[0]["content"].as_str().unwrap().contains("Hello"));
        assert!(
            body.get("max_output_tokens").is_none(),
            "the configured 4096 chat default never reaches this wire: {body}"
        );
        for key in ["max_tokens", "max_completion_tokens", "messages", "stop"] {
            assert!(
                body.get(key).is_none(),
                "{key} must not be on the wire: {body}"
            );
        }
    }

    #[tokio::test]
    async fn max_output_tokens_is_sent_only_when_the_request_sets_max_tokens() {
        let mut server = Server::new_async().await;
        let (mock, captured) = capturing_responses_mock(&mut server, 1).await;
        let adapter = adapter_at(&server.url(), 0);
        let mut request = bare_request(PRO);
        request.prompt.entity.data.parameters.max_tokens = Some(2000);

        adapter.generate(request).await.unwrap();

        mock.assert_async().await;
        let body = body_json(&captured.lock().unwrap()[0]);
        assert_eq!(body["max_output_tokens"], 2000, "{body}");
    }

    /// RESP-01 concurrency edge and RESP-03 concurrency edge: two calls on one shared adapter
    /// each reach only their own endpoint, once, and the Responses body is not stored.
    #[tokio::test]
    async fn concurrent_calls_on_one_adapter_reach_only_their_own_endpoint() {
        let mut server = Server::new_async().await;
        let (responses, captured) = capturing_responses_mock(&mut server, 1).await;
        let chat = server
            .mock("POST", "/chat/completions")
            .with_status(200)
            .with_body(chat_body("gpt-4o"))
            .expect(1)
            .create_async()
            .await;
        let adapter = Arc::new(adapter_at(&server.url(), 0));

        let (pro, chat_response) = tokio::join!(
            {
                let adapter = Arc::clone(&adapter);
                async move { adapter.generate(request_for(PRO)).await }
            },
            {
                let adapter = Arc::clone(&adapter);
                async move { adapter.generate(request_for("gpt-4o")).await }
            }
        );

        assert_eq!(pro.unwrap().content, "Hello");
        assert_eq!(chat_response.unwrap().content, "chat");
        responses.assert_async().await;
        chat.assert_async().await;
        let body = body_json(&captured.lock().unwrap()[0]);
        assert_eq!(body["store"], false);
    }

    /// RESP-03 concurrency edge: two simultaneous Responses calls both carry `store: false`.
    #[tokio::test]
    async fn two_concurrent_responses_calls_both_send_store_false() {
        let mut server = Server::new_async().await;
        let (mock, captured) = capturing_responses_mock(&mut server, 2).await;
        let adapter = Arc::new(adapter_at(&server.url(), 0));

        let (a, b) = tokio::join!(
            {
                let adapter = Arc::clone(&adapter);
                async move { adapter.generate(request_for(PRO)).await }
            },
            {
                let adapter = Arc::clone(&adapter);
                async move { adapter.generate(request_for("gpt-5.4-pro")).await }
            }
        );
        a.unwrap();
        b.unwrap();

        mock.assert_async().await;
        let bodies = captured.lock().unwrap();
        assert_eq!(bodies.len(), 2);
        for text in bodies.iter() {
            assert_eq!(body_json(text)["store"], false, "{text}");
        }
    }

    /// RESP-03 idempotency edge: two consecutive calls with the same request send byte-identical
    /// bodies, and no body carries a chaining or background key.
    #[tokio::test]
    async fn consecutive_calls_send_identical_bodies_with_no_chaining_state() {
        let mut server = Server::new_async().await;
        let (mock, captured) = capturing_responses_mock(&mut server, 2).await;
        let adapter = adapter_at(&server.url(), 0);

        adapter.generate(request_for(PRO)).await.unwrap();
        adapter.generate(request_for(PRO)).await.unwrap();

        mock.assert_async().await;
        let bodies = captured.lock().unwrap();
        assert_eq!(bodies.len(), 2);
        assert_eq!(
            bodies[0], bodies[1],
            "the adapter keeps no state between calls"
        );
        for text in bodies.iter() {
            let body = body_json(text);
            for key in ["previous_response_id", "conversation", "background"] {
                assert!(body.get(key).is_none(), "{key} must never be sent: {body}");
            }
            assert_eq!(body["store"], false);
        }
    }

    #[tokio::test]
    async fn an_override_moves_a_chat_model_onto_the_responses_wire() {
        let mut server = Server::new_async().await;
        let (responses, _) = capturing_responses_mock(&mut server, 1).await;
        let chat = server
            .mock("POST", "/chat/completions")
            .expect(0)
            .create_async()
            .await;
        let mut config = config_at(&server.url(), 0);
        config.model_overrides = override_for(
            "gpt-4o",
            ModelOverride {
                wire: Some(OpenAiWire::Responses),
                ..ModelOverride::default()
            },
        );

        adapter_with(config)
            .generate(request_for("gpt-4o"))
            .await
            .unwrap();

        responses.assert_async().await;
        chat.assert_async().await;
    }

    #[tokio::test]
    async fn an_override_keeps_a_listed_model_on_chat() {
        let mut server = Server::new_async().await;
        let responses = server
            .mock("POST", "/responses")
            .expect(0)
            .create_async()
            .await;
        let chat = server
            .mock("POST", "/chat/completions")
            .with_status(200)
            .with_body(chat_body(PRO))
            .expect(1)
            .create_async()
            .await;
        let mut config = config_at(&server.url(), 0);
        config.model_overrides = override_for(
            PRO,
            ModelOverride {
                wire: Some(OpenAiWire::Chat),
                ..ModelOverride::default()
            },
        );

        adapter_with(config)
            .generate(request_for(PRO))
            .await
            .unwrap();

        responses.assert_async().await;
        chat.assert_async().await;
    }

    #[tokio::test]
    async fn the_dated_snapshot_id_goes_to_chat() {
        let mut server = Server::new_async().await;
        let responses = server
            .mock("POST", "/responses")
            .expect(0)
            .create_async()
            .await;
        let chat = server
            .mock("POST", "/chat/completions")
            .with_status(200)
            .with_body(chat_body("gpt-5.5-pro-2026-04-23"))
            .expect(1)
            .create_async()
            .await;

        adapter_at(&server.url(), 0)
            .generate(request_for("gpt-5.5-pro-2026-04-23"))
            .await
            .unwrap();

        responses.assert_async().await;
        chat.assert_async().await;
    }

    #[tokio::test]
    async fn the_credential_and_content_type_headers_are_sent() {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/responses")
            .match_header("authorization", "Bearer sk-test-key")
            .match_header("content-type", Matcher::Regex("application/json".into()))
            .with_status(200)
            .with_body(completed_body())
            .expect(1)
            .create_async()
            .await;

        adapter_at(&server.url(), 0)
            .generate(request_for(PRO))
            .await
            .unwrap();
        mock.assert_async().await;
    }

    #[tokio::test]
    async fn an_empty_answer_is_an_empty_completion_carrying_the_bill() {
        let mut server = Server::new_async().await;
        let body = json!({
            "status": "completed",
            "model": "gpt-5.5-pro-2026-04-23",
            "output": [{"type": "message", "content": [{"type": "output_text", "text": ""}]}],
            "usage": {"input_tokens": 5, "output_tokens": 6}
        });
        server
            .mock("POST", "/responses")
            .with_status(200)
            .with_body(body.to_string())
            .expect(1)
            .create_async()
            .await;

        let error = adapter_at(&server.url(), 3)
            .generate(request_for(PRO))
            .await
            .unwrap_err();

        assert!(
            matches!(error, LlmError::EmptyCompletion { .. }),
            "{error:?}"
        );
        let billed = error.billed_usage().expect("the bill rides on the error");
        assert_eq!(billed.model, "gpt-5.5-pro-2026-04-23");
        assert_eq!(billed.usage.total_tokens, 11);
    }

    #[tokio::test]
    async fn a_failed_status_is_a_post_send_failure_after_one_request() {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/responses")
            .with_status(200)
            .with_body(
                json!({"status": "failed", "error": {"message": "server_error"},
                       "usage": {"input_tokens": 2, "output_tokens": 3}})
                .to_string(),
            )
            .expect(1)
            .create_async()
            .await;

        let error = adapter_at(&server.url(), 3)
            .generate(request_for(PRO))
            .await
            .unwrap_err();

        mock.assert_async().await;
        assert!(
            matches!(error, LlmError::PostSendFailure { .. }),
            "{error:?}"
        );
        assert_eq!(error.billed_usage().map(|b| b.usage.total_tokens), Some(5));
    }

    // ---- Plan 66-07 Task 1: an incomplete answer settles once as a length finish ----

    /// A `/responses` mock answering `body` once with HTTP 200.
    async fn answering(server: &mut Server, body: Value) -> mockito::Mock {
        server
            .mock("POST", "/responses")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(body.to_string())
            .expect(1)
            .create_async()
            .await
    }

    #[tokio::test]
    async fn an_incomplete_pro_answer_with_text_is_ok_with_length() {
        let mut server = Server::new_async().await;
        let mock = answering(
            &mut server,
            json!({
                "status": "incomplete",
                "incomplete_details": {"reason": "max_output_tokens"},
                "model": "gpt-5.5-pro-2026-04-23",
                "output": [
                    {"type": "reasoning", "summary": []},
                    {"type": "message", "content": [{"type": "output_text", "text": "Partial"}]}
                ],
                "usage": {
                    "input_tokens": 10,
                    "output_tokens": 64,
                    "output_tokens_details": {"reasoning_tokens": 40},
                    "total_tokens": 74
                }
            }),
        )
        .await;

        let response = adapter_at(&server.url(), 3)
            .generate(request_for(PRO))
            .await
            .expect("a cut-off answer with text is Ok");

        mock.assert_async().await;
        assert!(
            matches!(response.finish_reason, FinishReason::Length),
            "{:?}",
            response.finish_reason
        );
        assert_eq!(response.content, "Partial");
        assert_eq!(response.usage.prompt_tokens, 10);
        assert_eq!(response.usage.completion_tokens, 64);
        assert_eq!(response.usage.reasoning_tokens, Some(40));
        assert_eq!(response.usage.total_tokens, 74);
        assert!(
            !response
                .metadata
                .contains_key(USAGE_UNRECONCILED_METADATA_KEY),
            "{:?}",
            response.metadata
        );
    }

    // ---- Plan 66-07 Task 2: the rest of the outcome table ----

    /// A `message` item with one `output_text` part.
    fn message(text: &str) -> Value {
        json!({"type": "message", "content": [{"type": "output_text", "text": text}]})
    }

    /// Run one buffered pro call against a body the vendor answers once, with retries on.
    async fn call_with(body: Value) -> Result<LlmResponse, LlmError> {
        let mut server = Server::new_async().await;
        let mock = answering(&mut server, body).await;
        let result = adapter_at(&server.url(), 3)
            .generate(request_for(PRO))
            .await;
        mock.assert_async().await;
        result
    }

    fn incomplete_with(reason: Option<&str>, output: Vec<Value>) -> Value {
        let details = reason.map_or(json!({}), |reason| json!({"reason": reason}));
        json!({
            "status": "incomplete",
            "incomplete_details": details,
            "model": "gpt-5.5-pro-2026-04-23",
            "output": output,
            "usage": {"input_tokens": 10, "output_tokens": 64, "total_tokens": 74}
        })
    }

    #[tokio::test]
    async fn an_incomplete_answer_maps_each_reason_and_never_stops() {
        let response = call_with(incomplete_with(
            Some("content_filter"),
            vec![message("Some")],
        ))
        .await
        .unwrap();
        assert!(matches!(
            response.finish_reason,
            FinishReason::ContentFilter
        ));

        let response = call_with(incomplete_with(Some("max_messages"), vec![message("Some")]))
            .await
            .unwrap();
        assert!(
            matches!(&response.finish_reason, FinishReason::Error(text) if text == "incomplete: max_messages"),
            "{:?}",
            response.finish_reason
        );

        let response = call_with(incomplete_with(None, vec![message("Some")]))
            .await
            .unwrap();
        assert!(
            matches!(&response.finish_reason, FinishReason::Error(text) if text == "incomplete: unspecified"),
            "{:?}",
            response.finish_reason
        );
    }

    #[tokio::test]
    async fn an_incomplete_answer_with_no_text_is_an_empty_completion_with_the_bill() {
        let error = call_with(incomplete_with(
            Some("max_output_tokens"),
            vec![json!({"type": "reasoning", "summary": []})],
        ))
        .await
        .unwrap_err();
        assert!(
            matches!(error, LlmError::EmptyCompletion { .. }),
            "{error:?}"
        );
        let billed = error.billed_usage().expect("the bill rides on the error");
        assert_eq!(billed.model, "gpt-5.5-pro-2026-04-23");
        assert_eq!(billed.usage.prompt_tokens, 10);
        assert_eq!(billed.usage.completion_tokens, 64);
        assert_eq!(billed.usage.total_tokens, 74);
    }

    /// REASON-09: an empty answer cut off at the output cap names the effort in force, the
    /// reasoning count the vendor reported and the cap the request sent (1000, the cap a default
    /// prompt carries).
    #[tokio::test]
    async fn an_incomplete_empty_answer_names_effort_reasoning_tokens_and_the_cap() {
        let mut body = incomplete_with(
            Some("max_output_tokens"),
            vec![json!({"type": "reasoning", "summary": []})],
        );
        body["usage"] = json!({
            "input_tokens": 10,
            "output_tokens": 64,
            "total_tokens": 74,
            "output_tokens_details": {"reasoning_tokens": 64}
        });
        let error = call_with(body).await.unwrap_err();
        let LlmError::EmptyCompletion { detail, .. } = &error else {
            panic!("expected EmptyCompletion, got {error:?}");
        };
        assert!(
            detail.contains(
                "(effort: not set (vendor default); reasoning_tokens: 64; max_tokens: 1000)"
            ),
            "{detail}"
        );
        assert!(detail.contains("larger max_tokens"), "{detail}");
    }

    /// A body that reports no reasoning count reads `not reported`, never a guessed number.
    #[tokio::test]
    async fn an_incomplete_empty_answer_with_no_reasoning_count_says_not_reported() {
        let error = call_with(incomplete_with(
            Some("max_output_tokens"),
            vec![json!({"type": "reasoning", "summary": []})],
        ))
        .await
        .unwrap_err();
        let LlmError::EmptyCompletion { detail, .. } = &error else {
            panic!("expected EmptyCompletion, got {error:?}");
        };
        assert!(
            detail.contains("reasoning_tokens: not reported"),
            "{detail}"
        );
    }

    fn failed_detail_of(error: &LlmError) -> &str {
        match error {
            LlmError::PostSendFailure { detail, .. } => detail,
            other => panic!("expected PostSendFailure, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn a_failed_response_carries_the_vendor_code_and_its_bill() {
        let error = call_with(json!({
            "status": "failed",
            "model": "gpt-5.5-pro-2026-04-23",
            "error": {"code": "server_error", "message": "the model hit an internal fault"},
            "usage": {"input_tokens": 2, "output_tokens": 3}
        }))
        .await
        .unwrap_err();
        let detail = failed_detail_of(&error);
        assert!(detail.contains("server_error"), "{detail}");
        assert!(
            detail.contains("the model hit an internal fault"),
            "{detail}"
        );
        assert!(!detail.contains("Usage was not reported"), "{detail}");
        let billed = error.billed_usage().expect("the vendor reported usage");
        assert_eq!(billed.usage.total_tokens, 5);
    }

    #[tokio::test]
    async fn a_failed_response_with_null_usage_has_no_bill_and_says_so() {
        let error = call_with(json!({
            "status": "failed",
            "error": {"code": "server_error", "message": "boom"},
            "usage": null
        }))
        .await
        .unwrap_err();
        let detail = failed_detail_of(&error);
        assert!(detail.contains("Usage was not reported"), "{detail}");
        assert!(detail.contains("may have been billed"), "{detail}");
        assert!(
            error.billed_usage().is_none(),
            "no usage reported means no bill, never a zero"
        );
    }

    #[tokio::test]
    async fn a_failed_detail_never_carries_the_api_key() {
        let error = call_with(json!({
            "status": "failed",
            "error": {"code": "invalid_prompt sk-test-key", "message": "echo sk-test-key done"},
            "usage": {"input_tokens": 1, "output_tokens": 1}
        }))
        .await
        .unwrap_err();
        let detail = failed_detail_of(&error);
        assert!(!detail.contains("sk-test-key"), "{detail}");
        assert!(!error.to_string().contains("sk-test-key"), "{error}");
    }

    #[tokio::test]
    async fn a_status_that_is_not_finished_is_never_ok() {
        for status in [
            json!("cancelled"),
            json!("queued"),
            json!("in_progress"),
            Value::Null,
        ] {
            let error = call_with(json!({
                "status": status,
                "output": [message("looks like an answer")],
                "usage": {"input_tokens": 1, "output_tokens": 1}
            }))
            .await
            .unwrap_err();
            assert!(
                matches!(error, LlmError::PostSendFailure { .. }),
                "status {status}: {error:?}"
            );
        }
        let error = call_with(json!({"output": [message("no status key at all")]}))
            .await
            .unwrap_err();
        assert!(
            matches!(error, LlmError::PostSendFailure { .. }),
            "{error:?}"
        );
    }

    #[tokio::test]
    async fn a_refusal_part_is_a_refusal_carrying_the_bill() {
        let error = call_with(json!({
            "status": "completed",
            "model": "gpt-5.5-pro-2026-04-23",
            "output": [{"type": "message", "content": [
                {"type": "output_text", "text": "partial words"},
                {"type": "refusal", "refusal": "I can't help with that."}
            ]}],
            "usage": {"input_tokens": 4, "output_tokens": 5}
        }))
        .await
        .unwrap_err();
        assert!(matches!(error, LlmError::Refusal { .. }), "{error:?}");
        assert!(error.to_string().contains("I can't help with that."));
        assert_eq!(error.billed_usage().map(|b| b.usage.total_tokens), Some(9));
    }

    #[tokio::test]
    async fn every_message_text_is_returned_whatever_its_phase() {
        let response = call_with(json!({
            "status": "completed",
            "output": [
                {"type": "message", "phase": "commentary",
                 "content": [{"type": "output_text", "text": "Working. "}]},
                {"type": "message", "phase": "final_answer",
                 "content": [{"type": "output_text", "text": "Answer"}]}
            ],
            "usage": {"input_tokens": 1, "output_tokens": 1}
        }))
        .await
        .unwrap();
        assert_eq!(response.content, "Working. Answer");

        let response = call_with(json!({
            "status": "completed",
            "output": [message("Working. "), message("Answer")],
            "usage": {"input_tokens": 1, "output_tokens": 1}
        }))
        .await
        .unwrap();
        assert_eq!(response.content, "Working. Answer");
    }

    #[tokio::test]
    async fn a_disagreeing_vendor_total_is_flagged_never_repaired() {
        let response = call_with(json!({
            "status": "completed",
            "output": [message("x")],
            "usage": {"input_tokens": 10, "output_tokens": 64, "total_tokens": 9999}
        }))
        .await
        .unwrap();
        assert_eq!(
            response.usage.total_tokens, 74,
            "the vendor total is not copied"
        );
        let flag = response.metadata[USAGE_UNRECONCILED_METADATA_KEY].as_str();
        assert_eq!(flag, "total:vendor=9999,mapped=74");
    }

    #[tokio::test]
    async fn reasoning_beyond_output_is_flagged_and_never_added() {
        let response = call_with(json!({
            "status": "completed",
            "output": [message("x")],
            "usage": {
                "input_tokens": 10,
                "output_tokens": 64,
                "output_tokens_details": {"reasoning_tokens": 70},
                "total_tokens": 74
            }
        }))
        .await
        .unwrap();
        assert_eq!(response.usage.total_tokens, 74);
        let flag = response.metadata[USAGE_UNRECONCILED_METADATA_KEY].as_str();
        assert_eq!(flag, "reasoning:reasoning=70,completion=64");
    }

    #[tokio::test]
    async fn a_reported_cache_write_count_is_flagged_not_placed() {
        let response = call_with(json!({
            "status": "completed",
            "output": [message("x")],
            "usage": {
                "input_tokens": 100,
                "input_tokens_details": {"cache_write_tokens": 12},
                "output_tokens": 20,
                "total_tokens": 120
            }
        }))
        .await
        .unwrap();
        assert_eq!(response.usage.prompt_tokens, 100, "not folded into input");
        assert_eq!(
            response.usage.cache_write_tokens, None,
            "no sub-count is set"
        );
        assert_eq!(response.usage.total_tokens, 120);
        let flag = response.metadata[USAGE_UNRECONCILED_METADATA_KEY].as_str();
        assert_eq!(flag, "cache_write:reported=12,placement=unmeasured");
    }

    #[tokio::test]
    async fn a_zero_or_absent_cache_write_count_adds_no_finding() {
        for details in [
            json!({"cache_write_tokens": 0}),
            json!({"cached_tokens": 3}),
            json!({}),
        ] {
            let response = call_with(json!({
                "status": "completed",
                "output": [message("x")],
                "usage": {
                    "input_tokens": 100,
                    "input_tokens_details": details,
                    "output_tokens": 20,
                    "total_tokens": 120
                }
            }))
            .await
            .unwrap();
            assert!(
                !response
                    .metadata
                    .contains_key(USAGE_UNRECONCILED_METADATA_KEY),
                "{:?}",
                response.metadata
            );
        }
    }

    // ---- Plan 66-07 Task 3: opted-in summaries and the D-15 sentence ----

    /// An adapter whose `gpt-5.5-pro` override opts into a reasoning summary. The YAML loader
    /// refuses every level until the probe fills the probed list, so the opt-in is set in code.
    fn summary_adapter(base_url: &str, summary: Option<ReasoningSummary>) -> OpenAIAdapter {
        let mut config = config_at(base_url, 3);
        config.model_overrides = override_for(
            PRO,
            ModelOverride {
                reasoning_summary: summary,
                ..ModelOverride::default()
            },
        );
        adapter_with(config)
    }

    fn body_with_summaries() -> Value {
        json!({
            "status": "completed",
            "output": [
                {"type": "reasoning", "summary": [
                    {"type": "summary_text", "text": "A"},
                    {"type": "summary_text", "text": "B"}
                ], "encrypted_content": "opaque-blob"},
                {"type": "reasoning", "summary": [{"type": "summary_text", "text": "C"}]},
                message("Answer")
            ],
            "usage": {"input_tokens": 1, "output_tokens": 1}
        })
    }

    #[tokio::test]
    async fn an_opted_in_summary_reaches_the_typed_reasoning_field_in_wire_order() {
        let mut server = Server::new_async().await;
        let mock = answering(&mut server, body_with_summaries()).await;

        let response = summary_adapter(&server.url(), Some(ReasoningSummary::Auto))
            .generate(request_for(PRO))
            .await
            .unwrap();

        mock.assert_async().await;
        assert_eq!(response.reasoning.as_deref(), Some("A\n\nB\n\nC"));
        assert_eq!(response.content, "Answer");
        for value in response.metadata.values() {
            for secret in ["A", "B", "C", "opaque-blob"] {
                assert_ne!(value, secret, "summary text must stay out of metadata");
                assert!(!value.contains("opaque-blob"), "{value}");
            }
        }
    }

    #[tokio::test]
    async fn without_an_opt_in_the_summary_text_is_dropped_and_the_response_is_unchanged() {
        let mut server = Server::new_async().await;
        let mock = answering(&mut server, body_with_summaries()).await;

        let response = summary_adapter(&server.url(), None)
            .generate(request_for(PRO))
            .await
            .unwrap();

        mock.assert_async().await;
        assert_eq!(response.reasoning, None);
        let serialized = serde_json::to_value(&response).unwrap();
        assert!(
            serialized.get("reasoning").is_none(),
            "a serialized response is unchanged: {serialized}"
        );
        assert!(!serialized.to_string().contains("opaque-blob"));
    }

    const SUMMARY_SENTENCE: &str = "This call requested reasoning summaries \
        (llm.openai.models.gpt-5.5-pro.reasoning_summary); if OpenAI refused them for this model \
        or organisation, remove that setting to call without them (D-15).";

    /// The three 400 bodies a refused summary might plausibly take. No field or phrase of any of
    /// them decides anything before the probe: all three get the same treatment.
    fn refusal_bodies() -> Vec<String> {
        vec![
            json!({"error": {"message": "Unsupported parameter", "param": "reasoning.summary",
                             "type": "invalid_request_error"}})
            .to_string(),
            json!({"error": {"message": "Your organization must be verified to generate \
                              reasoning summaries.", "type": "invalid_request_error"}})
            .to_string(),
            json!({"error": {"message": "Unknown parameter: 'foo'.", "param": "foo",
                             "type": "invalid_request_error"}})
            .to_string(),
        ]
    }

    #[tokio::test]
    async fn a_400_on_an_opted_in_call_keeps_its_variant_names_the_setting_and_is_sent_once() {
        for refused in refusal_bodies() {
            let mut server = Server::new_async().await;
            let mock = server
                .mock("POST", "/responses")
                .with_status(400)
                .with_body(refused.clone())
                .expect(1)
                .create_async()
                .await;

            let error = summary_adapter(&server.url(), Some(ReasoningSummary::Concise))
                .generate(request_for(PRO))
                .await
                .unwrap_err();

            mock.assert_async().await;
            let shared = map_status_error("sk-test-key", 400, &refused, None);
            let (LlmError::InvalidPrompt(message), LlmError::InvalidPrompt(shared_message)) =
                (&error, &shared)
            else {
                panic!("expected InvalidPrompt twice, got {error:?} and {shared:?}");
            };
            assert_eq!(message, &format!("{shared_message} {SUMMARY_SENTENCE}"));
            assert!(message.ends_with(SUMMARY_SENTENCE), "{message}");
        }
    }

    #[tokio::test]
    async fn the_same_400s_without_an_opt_in_keep_todays_message_byte_for_byte() {
        for refused in refusal_bodies() {
            let mut server = Server::new_async().await;
            let mock = server
                .mock("POST", "/responses")
                .with_status(400)
                .with_body(refused.clone())
                .expect(1)
                .create_async()
                .await;

            let error = summary_adapter(&server.url(), None)
                .generate(request_for(PRO))
                .await
                .unwrap_err();

            mock.assert_async().await;
            let shared = map_status_error("sk-test-key", 400, &refused, None);
            let (LlmError::InvalidPrompt(message), LlmError::InvalidPrompt(shared_message)) =
                (&error, &shared)
            else {
                panic!("expected InvalidPrompt twice, got {error:?} and {shared:?}");
            };
            assert_eq!(message, shared_message);
            assert!(!message.contains("reasoning_summary"), "{message}");
        }
    }

    #[tokio::test]
    async fn a_401_and_a_429_on_an_opted_in_call_keep_their_own_variants_without_the_sentence() {
        for (status, body) in [
            (
                401_usize,
                json!({"error": {"message": "bad key"}}).to_string(),
            ),
            (429, json!({"error": {"message": "slow down"}}).to_string()),
        ] {
            let mut server = Server::new_async().await;
            let mock = server
                .mock("POST", "/responses")
                .with_status(status)
                .with_body(body.clone())
                .expect(1)
                .create_async()
                .await;

            let error = summary_adapter(&server.url(), Some(ReasoningSummary::Detailed))
                .generate(request_for(PRO))
                .await
                .unwrap_err();

            mock.assert_async().await;
            assert!(!matches!(error, LlmError::InvalidPrompt(_)), "{error:?}");
            assert!(!error.to_string().contains("reasoning_summary"), "{error}");
            assert_eq!(
                std::mem::discriminant(&error),
                std::mem::discriminant(&map_status_error(
                    "sk-test-key",
                    status as u16,
                    &body,
                    None
                ))
            );
        }
    }

    // ---- Task 2: never re-sent after send, retried only before send, its own timeout ----

    /// A config whose per-model override bounds `PRO` at 1 second, retries allowed.
    fn one_second_pro_config(base_url: &str) -> OpenAIConfig {
        let mut config = config_at(base_url, 3);
        config.model_overrides = override_for(
            PRO,
            ModelOverride {
                timeout_seconds: Some(1),
                ..ModelOverride::default()
            },
        );
        config
    }

    /// The guard shared by the two timeout shapes: one request reached the server, it was never
    /// sent again, and the failure is a permanent `PostSendFailure` (RESP-05, WR-04).
    async fn assert_arrivals_is_one_and_post_send_failure(
        server: &test_server::CountingServer,
        error: LlmError,
    ) {
        assert!(
            matches!(error, LlmError::PostSendFailure { .. }),
            "{error:?}"
        );
        assert_eq!(error.transience(), Transience::Permanent);
        assert_eq!(
            server.wait_for_arrivals(1, Duration::from_secs(5)).await,
            1,
            "the request must have reached the server"
        );
        // The adapter re-sends only before it returns, so the count read now is final.
        assert_eq!(server.arrivals(), 1, "the request must not be sent again");
    }

    #[tokio::test]
    async fn a_post_send_timeout_is_not_re_sent() {
        // The head and no body byte, held past the 1 second timeout: a timeout during the body
        // read, after the server has accepted and begun to answer.
        let server = test_server::start(test_server::Reply::Partial {
            prefix: "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\n\
                     transfer-encoding: chunked\r\n\r\n"
                .to_string(),
            hold: Duration::from_secs(3),
        })
        .await;

        let error = adapter_with(one_second_pro_config(&server.url()))
            .generate(request_for(PRO))
            .await
            .unwrap_err();

        assert_arrivals_is_one_and_post_send_failure(&server, error).await;
    }

    #[tokio::test]
    async fn a_timeout_before_the_response_head_is_not_re_sent() {
        // Nothing at all comes back within the 1 second timeout: a timeout waiting for the head.
        let server = test_server::start(test_server::Reply::Silent(Duration::from_secs(3))).await;

        let error = adapter_with(one_second_pro_config(&server.url()))
            .generate(request_for(PRO))
            .await
            .unwrap_err();

        assert_arrivals_is_one_and_post_send_failure(&server, error).await;
    }

    #[tokio::test]
    async fn a_request_that_could_not_be_built_is_invalid_prompt_not_possibly_billed() {
        // A newline in the organisation id is an invalid header value: reqwest defers the
        // failure to `send()` and reports it as a builder error, before any byte is written.
        let server =
            test_server::start(test_server::Reply::Silent(Duration::from_millis(50))).await;
        let mut config = config_at(&server.url(), 3);
        config.organization = Some("org\nbroken".to_string());

        let error = adapter_with(config)
            .generate(request_for(PRO))
            .await
            .unwrap_err();

        let text = error.to_string();
        assert!(matches!(error, LlmError::InvalidPrompt(_)), "{error:?}");
        assert_eq!(error.transience(), Transience::Permanent);
        assert!(text.contains("was not sent"), "{text}");
        assert!(!text.contains("billed"), "{text}");
        assert!(!text.contains(&server.url()), "no URL in the error: {text}");
        assert!(!text.contains("127.0.0.1"), "no host in the error: {text}");
        assert!(!text.contains("sk-test-key"), "no key in the error: {text}");
        // Nothing is retried because nothing was sent; give a stray send time to show up.
        assert_eq!(
            server
                .wait_for_arrivals(1, Duration::from_millis(300))
                .await,
            0,
            "zero requests may reach the server"
        );
    }

    #[tokio::test]
    async fn a_refused_connection_is_still_a_network_error() {
        // Nothing listens here: bind a port, then free it.
        let port = {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port binds");
            listener.local_addr().expect("an address").port()
        };
        let error = adapter_at(&format!("http://127.0.0.1:{port}"), 1)
            .generate(request_for(PRO))
            .await
            .unwrap_err();
        assert!(matches!(error, LlmError::NetworkError(_)), "{error:?}");
    }

    #[tokio::test]
    async fn the_per_request_timeout_replaces_the_client_wide_one() {
        // Adapter-wide 1 second, no per-model override: the Responses call gets the built-in
        // 1800 second request timeout, so an answer after 2 seconds is read, not timed out.
        let server = test_server::start(test_server::Reply::After(
            Duration::from_secs(2),
            test_server::ok_json(&completed_body()),
        ))
        .await;
        let mut config = config_at(&server.url(), 0);
        config.timeout_seconds = 1;

        let response = adapter_with(config)
            .generate(request_for(PRO))
            .await
            .expect("the 2 second answer lands inside the per-request timeout");

        assert_eq!(response.content, "Hello");
        assert_eq!(server.arrivals(), 1);
    }

    #[tokio::test]
    async fn a_5xx_on_the_responses_wire_is_not_re_sent() {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/responses")
            .with_status(503)
            .with_body("upstream sk-test-key unavailable")
            .expect(1)
            .create_async()
            .await;

        let error = adapter_at(&server.url(), 3)
            .generate(request_for(PRO))
            .await
            .unwrap_err();

        mock.assert_async().await;
        let LlmError::PostSendFailure { detail, .. } = &error else {
            panic!("expected PostSendFailure, got {error:?}");
        };
        assert!(detail.contains("HTTP 503"), "{detail}");
        assert!(
            !detail.contains("sk-test-key"),
            "the key is redacted: {detail}"
        );
        assert!(
            !error.to_string().contains(&server.url()),
            "no URL in the message"
        );
    }

    #[tokio::test]
    async fn a_408_on_the_responses_wire_is_not_re_sent() {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/responses")
            .with_status(408)
            .expect(1)
            .create_async()
            .await;

        let error = adapter_at(&server.url(), 3)
            .generate(request_for(PRO))
            .await
            .unwrap_err();

        mock.assert_async().await;
        assert!(
            matches!(error, LlmError::PostSendFailure { .. }),
            "{error:?}"
        );
        assert_eq!(error.transience(), Transience::Permanent);
    }

    #[tokio::test]
    async fn a_body_cut_off_mid_read_is_not_re_sent() {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/responses")
            .with_status(200)
            .with_chunked_body(|w| {
                w.write_all(b"{\"status\":\"comp")?;
                w.flush()?;
                Err(std::io::Error::other("cut off"))
            })
            .expect(1)
            .create_async()
            .await;

        let error = adapter_at(&server.url(), 3)
            .generate(request_for(PRO))
            .await
            .unwrap_err();

        mock.assert_async().await;
        assert!(
            matches!(error, LlmError::PostSendFailure { .. }),
            "{error:?}"
        );
        assert_eq!(error.transience(), Transience::Permanent);
    }

    #[tokio::test]
    async fn an_unparsable_2xx_body_is_a_post_send_failure() {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/responses")
            .with_status(200)
            .with_body("this is not json")
            .expect(1)
            .create_async()
            .await;

        let error = adapter_at(&server.url(), 3)
            .generate(request_for(PRO))
            .await
            .unwrap_err();

        mock.assert_async().await;
        assert!(
            matches!(error, LlmError::PostSendFailure { .. }),
            "{error:?}"
        );
        assert_eq!(error.transience(), Transience::Permanent);
    }

    #[tokio::test]
    async fn a_429_on_the_responses_wire_is_surfaced_once() {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/responses")
            .with_status(429)
            .with_body(json!({"error": {"message": "slow down"}}).to_string())
            .expect(1)
            .create_async()
            .await;

        let error = adapter_at(&server.url(), 3)
            .generate(request_for(PRO))
            .await
            .unwrap_err();

        mock.assert_async().await;
        assert!(
            matches!(error, LlmError::RateLimitExceeded { .. }),
            "{error:?}"
        );
        assert_eq!(error.transience(), Transience::Transient);
    }

    #[tokio::test]
    async fn an_insufficient_quota_429_is_a_usage_limit_once() {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/responses")
            .with_status(429)
            .with_body(json!({"error": {"code": "insufficient_quota"}}).to_string())
            .expect(1)
            .create_async()
            .await;

        let error = adapter_at(&server.url(), 3)
            .generate(request_for(PRO))
            .await
            .unwrap_err();

        mock.assert_async().await;
        assert!(
            matches!(error, LlmError::UsageLimitExceeded { .. }),
            "{error:?}"
        );
    }

    /// A refused connection provably never sent the request, so it is retried under
    /// `max_retries` with the shared back-off (1 s, then 2 s, each plus up to a fifth in jitter).
    #[tokio::test(start_paused = true)]
    async fn a_refused_connection_is_retried_under_max_retries() {
        // Bind a port, then release it so nothing is listening there.
        let port = {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            listener.local_addr().unwrap().port()
        };
        let adapter = adapter_at(&format!("http://127.0.0.1:{port}"), 2);
        let started = tokio::time::Instant::now();

        let error = adapter.generate(request_for(PRO)).await.unwrap_err();

        assert!(matches!(error, LlmError::NetworkError(_)), "{error:?}");
        let slept = started.elapsed();
        assert!(
            slept >= Duration::from_secs(3) && slept <= Duration::from_millis(3600),
            "two back-off sleeps between three attempts, got {slept:?}"
        );
    }

    #[tokio::test]
    async fn fallback_does_not_hop_on_a_responses_post_send_failure() {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/responses")
            .with_status(500)
            .expect(1)
            .create_async()
            .await;
        let primary: Arc<dyn LlmPort> = Arc::new(adapter_at(&server.url(), 3));
        let backup = Arc::new(MockLlmAdapter::new());
        let chain = FallbackLlmAdapter::new(vec![primary, backup.clone() as Arc<dyn LlmPort>])
            .expect("a two-link chain");

        let error = chain.generate(request_for(PRO)).await.unwrap_err();

        mock.assert_async().await;
        assert!(
            matches!(error, LlmError::PostSendFailure { .. }),
            "{error:?}"
        );
        assert_eq!(backup.call_count(), 0, "the backup must never be called");
    }

    #[tokio::test]
    async fn a_chat_model_timeout_override_bounds_its_request() {
        let mut server = Server::new_async().await;
        server
            .mock("POST", "/chat/completions")
            .with_status(200)
            .with_chunked_body(|w| {
                std::thread::sleep(Duration::from_secs(2));
                w.write_all(chat_body("gpt-4o").as_bytes())
            })
            .expect(2)
            .create_async()
            .await;

        // No override: the 5 second client timeout covers the 2 second body.
        let ok = adapter_at(&server.url(), 0)
            .generate(request_for("gpt-4o"))
            .await;
        assert!(ok.is_ok(), "{ok:?}");

        // A 1 second override bounds the same call.
        let mut config = config_at(&server.url(), 0);
        config.model_overrides = override_for(
            "gpt-4o",
            ModelOverride {
                timeout_seconds: Some(1),
                ..ModelOverride::default()
            },
        );
        let failed = adapter_with(config).generate(request_for("gpt-4o")).await;
        assert!(failed.is_err(), "the override must bound the request");
    }

    // ---- Phase 66 D-21: the send guard on the buffered Responses call ----

    /// Run `body` inside a fresh attempt scope and return the cut-send count it left.
    async fn cut_sends_after<F: std::future::Future<Output = ()>>(body: F) -> u32 {
        use paladin_ports::output::spend_scope::{ATTEMPT_SPEND, SpendScope};
        let scope = SpendScope::new();
        ATTEMPT_SPEND.scope(scope.clone(), body).await;
        scope.sends_cut_in_flight()
    }

    #[tokio::test]
    async fn a_completed_buffered_call_leaves_no_cut_send() {
        let mut server = Server::new_async().await;
        server
            .mock("POST", "/responses")
            .with_status(200)
            .with_body(completed_body())
            .create_async()
            .await;
        let adapter = adapter_at(&server.url(), 0);

        let cut = cut_sends_after(async {
            adapter
                .generate(request_for(PRO))
                .await
                .expect("a completed call");
        })
        .await;

        assert_eq!(cut, 0);
    }

    #[tokio::test]
    async fn a_503_leaves_no_cut_send() {
        let mut server = Server::new_async().await;
        server
            .mock("POST", "/responses")
            .with_status(503)
            .create_async()
            .await;
        let adapter = adapter_at(&server.url(), 3);

        let cut = cut_sends_after(async {
            let error = adapter.generate(request_for(PRO)).await.unwrap_err();
            assert!(
                matches!(error, LlmError::PostSendFailure { .. }),
                "{error:?}"
            );
        })
        .await;

        assert_eq!(cut, 0, "a typed failure is a known outcome");
    }

    #[tokio::test(start_paused = true)]
    async fn a_refused_connection_retried_under_max_retries_leaves_no_cut_send() {
        let port = {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            listener.local_addr().unwrap().port()
        };
        let adapter = adapter_at(&format!("http://127.0.0.1:{port}"), 2);

        let cut = cut_sends_after(async {
            let error = adapter.generate(request_for(PRO)).await.unwrap_err();
            assert!(matches!(error, LlmError::NetworkError(_)), "{error:?}");
        })
        .await;

        assert_eq!(cut, 0, "every refused attempt settled its guard");
    }

    #[tokio::test]
    async fn a_request_that_could_not_be_built_leaves_no_cut_send() {
        let server =
            test_server::start(test_server::Reply::Silent(Duration::from_millis(50))).await;
        let mut config = config_at(&server.url(), 3);
        config.organization = Some("org\nbroken".to_string());
        let adapter = adapter_with(config);

        let cut = cut_sends_after(async {
            let error = adapter.generate(request_for(PRO)).await.unwrap_err();
            assert!(matches!(error, LlmError::InvalidPrompt(_)), "{error:?}");
        })
        .await;

        assert_eq!(cut, 0, "nothing was sent, nothing was cut");
    }

    #[tokio::test]
    async fn a_buffered_call_dropped_by_a_timeout_while_the_server_holds_leaves_one_cut_send() {
        let server = test_server::start(test_server::Reply::Silent(Duration::from_secs(5))).await;
        let adapter = adapter_at(&server.url(), 3);

        let cut = cut_sends_after(async {
            let outcome =
                tokio::time::timeout(Duration::from_secs(1), adapter.generate(request_for(PRO)))
                    .await;
            assert!(outcome.is_err(), "the caller's timeout dropped the call");
        })
        .await;

        assert_eq!(cut, 1, "a possibly-billed send was abandoned");
        assert_eq!(server.arrivals(), 1, "and it was sent exactly once");
    }

    /// The placeholder warning fires once per model per instance.
    #[tokio::test]
    async fn the_default_timeout_warning_is_recorded_once_per_model() {
        let mut server = Server::new_async().await;
        let (mock, _) = capturing_responses_mock(&mut server, 2).await;
        let adapter = adapter_at(&server.url(), 0);

        adapter.generate(request_for(PRO)).await.unwrap();
        adapter.generate(request_for(PRO)).await.unwrap();

        mock.assert_async().await;
        assert_eq!(adapter.responses_timeout_warned.lock().unwrap().len(), 1);
    }
}
