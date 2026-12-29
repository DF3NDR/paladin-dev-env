//! HTTP and error plumbing shared by the OpenAI wires.
//!
//! The Chat Completions adapter ([`super::adapter`]) and the Responses wire (Phase 66) POST to the
//! same host with the same credential, read the same error bodies and retry the same way, differing
//! only in which failures are worth a second attempt. Everything they share lives here so the two
//! wires cannot drift apart:
//!
//! - [`INSUFFICIENT_QUOTA`] and [`signals_insufficient_quota`]: the account-level quota wall.
//! - [`snapshot_rate_limit_hints`]: the `429` rate-limit header snapshot.
//! - [`map_status_error`]: a non-2xx status and body mapped to an [`LlmError`].
//! - [`authed_post`]: the authenticated JSON `POST` builder.
//! - [`run_with_retries`]: the jittered exponential back-off runner, taking a retry predicate.
//!
//! Moved out of `adapter.rs` without a behaviour change (Phase 66 plan 66-02); the golden table in
//! `adapter.rs`'s test module pins the chat request bytes across the move.

use std::future::Future;
use std::time::{Duration, SystemTime};

use paladin_ports::output::llm_port::LlmError;
use paladin_ports::output::rate_limit_hints::RateLimitHints;
use rand::Rng;
use reqwest::{Client, RequestBuilder};

use super::adapter::OPENAI_PROVIDER;
use crate::backoff::exponential_backoff;
use crate::http_status::map_http_status_with_hints;
use crate::rate_limit_headers::{RateLimitHeaderFamily, hints_from_headers};

/// The OpenAI error identifier of an account-level quota wall, carried as `error.code` (and, on
/// some responses, `error.type`).
///
/// Verified against <https://platform.openai.com/docs/guides/error-codes> on 2026-10-09 (plan 43-12; evidence:
/// .planning/phases/43-rate-pacing/43-PROVIDER-HEADER-EVIDENCE.md): the operator confirmed that a
/// quota/billing 429 carries the code `insufficient_quota`. Were the string ever to change, the
/// mapping would simply stop firing and the 429 would be paced and bounded by `max_backoff_ms`.
pub(crate) const INSUFFICIENT_QUOTA: &str = "insufficient_quota";

/// Whether a `429` body identifies an exhausted quota rather than a transient rate limit.
///
/// Compares only the short `error.code` / `error.type` identifiers of the parsed JSON; it never
/// renders or stores any body text, and a body that is not JSON (or has no such field) is simply
/// "not a quota error".
pub(crate) fn signals_insufficient_quota(body: &str) -> bool {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(body) else {
        return false;
    };
    let Some(error) = value.get("error") else {
        return false;
    };
    ["code", "type"]
        .iter()
        .any(|field| error.get(field).and_then(|v| v.as_str()) == Some(INSUFFICIENT_QUOTA))
}

/// Parse a `429` response's rate-limit headers. Must run BEFORE `response.text()` consumes the
/// response (research Pitfall 2). Only a 429 is parsed: no other status carries hints, and no
/// credential header is read.
pub(crate) fn snapshot_rate_limit_hints(
    status: reqwest::StatusCode,
    headers: &reqwest::header::HeaderMap,
) -> Option<RateLimitHints> {
    if status != reqwest::StatusCode::TOO_MANY_REQUESTS {
        return None;
    }
    hints_from_headers(RateLimitHeaderFamily::OpenAi, SystemTime::now(), |name| {
        headers.get(name).and_then(|v| v.to_str().ok())
    })
}

/// Map a non-2xx OpenAI response to [`LlmError`], carrying the parsed rate-limit headers of a
/// `429` (PACE-01).
///
/// `300..=399` is named explicitly (mirroring `CompatEngine::map_error` and
/// `GeminiAdapter::map_error`) because the OpenAI client's redirect policy is `none`, so a `3xx`
/// response is never followed; it arrives here as an ordinary non-success status instead. The
/// redirect arm's response excerpt is redacted against `api_key` and only then bounded
/// ([`crate::redaction::diagnostic_excerpt`]).
///
/// A `429` whose body names `insufficient_quota` is an account-level quota wall, not a rate limit
/// (research Pitfall 6): it maps to the permanent [`LlmError::UsageLimitExceeded`] so it is
/// neither retried nor paced. Everything else is the crate-wide [`map_http_status_with_hints`]
/// (Phase 25 D-03, FT-FR-01).
pub(crate) fn map_status_error(
    api_key: &str,
    status: u16,
    body: &str,
    hints: Option<RateLimitHints>,
) -> LlmError {
    match status {
        300..=399 => LlmError::ProviderError {
            provider: OPENAI_PROVIDER.to_string(),
            status,
            message: format!(
                "the configured base URL responded with a redirect (HTTP {status}), which \
                 this client refuses to follow because doing so would forward the \
                 credential header to a different, potentially attacker-influenced host. \
                 Correct the configured base-URL setting to point directly at the intended \
                 endpoint. Response excerpt: {}",
                crate::redaction::diagnostic_excerpt(body, api_key)
            ),
        },
        429 if signals_insufficient_quota(body) => LlmError::UsageLimitExceeded {
            provider: OPENAI_PROVIDER.to_string(),
            regain_hint: None,
        },
        _ => map_http_status_with_hints(OPENAI_PROVIDER, status, body, api_key, hints),
    }
}

/// The two phrases OpenAI's chat endpoint answers a Responses-only model with, matched as
/// byte-exact substrings of the parsed `error.message`.
///
/// Measured 2026-10-20 (`.planning/milestones/v0.11.0-phases/50.1-consumer-surface-readiness/
/// 50.1-SEED-PROBE.md` lines 191-192): "This is not a chat model and thus not supported in the
/// v1/chat/completions endpoint. Did you mean to use v1/completions?" and "This model is only
/// supported in v1/responses and not in v1/chat/completions." Probe P-15 re-measures them; plan
/// 66-15 updates these strings if the vendor changed its wording.
const RESPONSES_ONLY_PHRASES: [&str; 2] = ["not a chat model", "only supported in v1/responses"];

/// Whether a chat-endpoint error body is OpenAI saying the model is served only by the Responses
/// wire (D-11).
///
/// True only when the body parses as JSON and its string `error.message` contains one of the two
/// measured phrases, byte for byte: a different letter case, a phrase that appears only in
/// `error.code` or elsewhere, an empty body and a body that is not JSON all return `false`. The
/// body text is only compared, never rendered or stored.
pub(crate) fn signals_responses_only(body: &str) -> bool {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(body) else {
        return false;
    };
    let Some(message) = value
        .get("error")
        .and_then(|error| error.get("message"))
        .and_then(|message| message.as_str())
    else {
        return false;
    };
    RESPONSES_ONLY_PHRASES
        .iter()
        .any(|phrase| message.contains(phrase))
}

/// Map a non-2xx answer to a *chat-wire* request for `model` to an [`LlmError`].
///
/// Identical to [`map_status_error`] except for one case: an HTTP `404` whose body
/// [`signals_responses_only`] is the vendor refusing a Responses-only model on the chat wire
/// (RESP-06, D-11). That becomes [`LlmError::UnsupportedParameter`] with `param` `wire`, `value`
/// `chat`, the provider, the request's `model` and a reason naming the exact setting to change,
/// `llm.openai.models.<model>.wire: responses`. It covers a listed id an operator forced onto chat
/// with `wire: chat` (D-17: the escape hatch is honoured on the wire, never refused before HTTP)
/// and any unlisted id, such as a dated snapshot. The reason is built from `model` and fixed text;
/// no vendor text is echoed. A `404` that does not signal (empty body, not JSON, a generic
/// `model_not_found`) stays [`LlmError::ModelNotAvailable`] through [`map_status_error`].
pub(crate) fn map_chat_status_error(
    api_key: &str,
    model: &str,
    status: u16,
    body: &str,
    hints: Option<RateLimitHints>,
) -> LlmError {
    if status == 404 && signals_responses_only(body) {
        return LlmError::unsupported_parameter(
            "wire",
            "chat",
            OPENAI_PROVIDER,
            model,
            format!(
                "OpenAI serves this model only on the Responses wire; \
                 set llm.openai.models.{model}.wire: responses"
            ),
        );
    }
    map_status_error(api_key, status, body, hints)
}

/// An authenticated JSON `POST` to `url` on `client`: the bearer credential, the JSON content
/// type, and the `OpenAI-Organization` header when `organization` is set. The caller attaches the
/// body.
///
/// Only headers are built here. The client (and its `redirect::Policy::none()`, which keeps the
/// credential header from being forwarded to another host) is the caller's own.
pub(crate) fn authed_post(
    client: &Client,
    url: &str,
    api_key: &str,
    organization: Option<&str>,
) -> RequestBuilder {
    let mut req = client
        .post(url)
        .header("Authorization", format!("Bearer {api_key}"))
        .header("Content-Type", "application/json");

    if let Some(org) = organization {
        req = req.header("OpenAI-Organization", org);
    }
    req
}

/// Run `attempt` up to `max_retries + 1` times, sleeping a jittered exponential back-off between
/// attempts, and return the first success or the last error.
///
/// `may_retry` decides whether a failure is worth another attempt: when it returns `false` the
/// error is returned at once, with no sleep and no second request. The back-off is
/// `exponential_backoff(1 s, attempt, 10 s)` plus jitter of `0..=delay/5` milliseconds; it sleeps
/// only between attempts, never after the last one.
///
/// The Chat Completions wire refuses to retry an authentication failure, a rate limit and a spend
/// cap (D-02, PACE-02): retrying a `429` here would multiply the attempts `RetryPolicy` and
/// `FallbackLlmAdapter` count above the adapter, and the Cadence decorator paces the next call
/// instead. The Responses wire supplies its own predicate (D-03).
pub(crate) async fn run_with_retries<T, F, Fut>(
    max_retries: u32,
    mut attempt: F,
    may_retry: impl Fn(&LlmError) -> bool,
) -> Result<T, LlmError>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, LlmError>>,
{
    let mut last_error = None;

    for attempt_number in 0..=max_retries {
        match attempt().await {
            Ok(value) => return Ok(value),
            Err(e) => {
                if !may_retry(&e) {
                    return Err(e);
                }
                last_error = Some(e);

                if attempt_number < max_retries {
                    let base_delay = Duration::from_secs(1);
                    let max_delay = Duration::from_secs(10);
                    let delay = exponential_backoff(base_delay, attempt_number, max_delay);

                    let jitter_ms = {
                        let mut rng = rand::thread_rng();
                        rng.gen_range(0..=(delay.as_millis() / 5)) as u64
                    };
                    let total_delay = delay + Duration::from_millis(jitter_ms);

                    tokio::time::sleep(total_delay).await;
                }
            }
        }
    }

    Err(last_error
        .unwrap_or_else(|| LlmError::ProcessingError("Maximum retries exceeded".to_string())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// The two measured 404 bodies (50.1 probe, 2026-10-20).
    const NOT_A_CHAT_MODEL: &str = r#"{"error":{"message":"This is not a chat model and thus not supported in the v1/chat/completions endpoint. Did you mean to use v1/completions?","type":"invalid_request_error","param":"model","code":null}}"#;
    const ONLY_IN_RESPONSES: &str = r#"{"error":{"message":"This model is only supported in v1/responses and not in v1/chat/completions.","type":"invalid_request_error","param":"model","code":null}}"#;

    /// Both measured phrases signal; every near miss (empty, not JSON, a generic
    /// `model_not_found`, the phrase only in `error.code` or in a field that is not
    /// `error.message`, different letter case) does not.
    #[test]
    fn signals_responses_only_matches_only_the_measured_phrases_in_error_message() {
        assert!(signals_responses_only(NOT_A_CHAT_MODEL));
        assert!(signals_responses_only(ONLY_IN_RESPONSES));

        let near_misses = [
            "",
            "not json",
            r#"{"error":{"message":"The model x does not exist","code":"model_not_found"}}"#,
            r#"{"error":{"message":"nope","code":"not a chat model"}}"#,
            r#"{"error":{"message":"nope","type":"only supported in v1/responses"}}"#,
            r#"{"message":"not a chat model"}"#,
            r#"{"detail":"This is not a chat model"}"#,
            r#"{"error":{"message":"This is Not A Chat Model"}}"#,
            r#"{"error":{"message":"ONLY SUPPORTED IN V1/RESPONSES"}}"#,
            r#"{"error":{"message":["not a chat model"]}}"#,
            r#"{"error":"not a chat model"}"#,
            "null",
        ];
        for body in near_misses {
            assert!(!signals_responses_only(body), "{body:?} must not signal");
        }
    }

    /// Only a 404 that signals becomes the typed `wire` error; the same body on any other status,
    /// and every near-miss 404, keeps the shared mapping.
    #[test]
    fn map_chat_status_error_types_only_a_signalling_404() {
        for body in [NOT_A_CHAT_MODEL, ONLY_IN_RESPONSES] {
            let error = map_chat_status_error("sk-key", "gpt-5.5-pro", 404, body, None);
            match &error {
                LlmError::UnsupportedParameter {
                    param,
                    value,
                    provider,
                    model,
                    reason,
                    ..
                } => {
                    assert_eq!(param, "wire");
                    assert_eq!(value, "chat");
                    assert_eq!(provider, "openai");
                    assert_eq!(model, "gpt-5.5-pro");
                    assert!(
                        reason.contains("llm.openai.models.gpt-5.5-pro.wire: responses"),
                        "{reason}"
                    );
                    assert!(
                        !reason.contains("Did you mean"),
                        "no vendor text is echoed: {reason}"
                    );
                }
                other => panic!("expected UnsupportedParameter, got {other:?}"),
            }
        }

        for body in [
            "",
            "not json",
            r#"{"error":{"message":"The model x does not exist","code":"model_not_found"}}"#,
            r#"{"error":{"message":"nope","code":"not a chat model"}}"#,
            r#"{"error":{"message":"This is Not A Chat Model"}}"#,
        ] {
            let error = map_chat_status_error("sk-key", "gpt-5.5-pro", 404, body, None);
            assert!(
                matches!(error, LlmError::ModelNotAvailable(_)),
                "{body:?} must stay ModelNotAvailable, got {error:?}"
            );
        }

        // The same signalling body on another status keeps the shared mapping.
        let error = map_chat_status_error("sk-key", "gpt-5.5-pro", 400, NOT_A_CHAT_MODEL, None);
        assert!(
            !matches!(error, LlmError::UnsupportedParameter { .. }),
            "{error:?}"
        );
    }

    /// A failing attempt the predicate refuses is returned on the first try: one call, no sleep.
    #[tokio::test(start_paused = true)]
    async fn a_refused_failure_is_returned_after_one_attempt() {
        let calls = AtomicU32::new(0);
        let started = tokio::time::Instant::now();

        let result: Result<(), LlmError> = run_with_retries(
            3,
            || {
                calls.fetch_add(1, Ordering::SeqCst);
                async { Err(LlmError::AuthenticationError("bad key".to_string())) }
            },
            |e| !matches!(e, LlmError::AuthenticationError(_)),
        )
        .await;

        assert!(matches!(result, Err(LlmError::AuthenticationError(_))));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(started.elapsed(), Duration::ZERO, "a refusal never sleeps");
    }

    /// A failure the predicate admits is retried `max_retries` more times, sleeping between
    /// attempts only, and the last error comes back.
    #[tokio::test(start_paused = true)]
    async fn an_admitted_failure_is_retried_up_to_max_retries() {
        let calls = AtomicU32::new(0);
        let started = tokio::time::Instant::now();

        let result: Result<(), LlmError> = run_with_retries(
            2,
            || {
                let n = calls.fetch_add(1, Ordering::SeqCst) + 1;
                async move { Err(LlmError::NetworkError(format!("attempt {n}"))) }
            },
            |_| true,
        )
        .await;

        assert!(matches!(result, Err(LlmError::NetworkError(ref m)) if m == "attempt 3"));
        assert_eq!(calls.load(Ordering::SeqCst), 3);
        // Two sleeps between three attempts: 1 s then 2 s, each plus at most a fifth in jitter.
        let slept = started.elapsed();
        assert!(
            slept >= Duration::from_secs(3) && slept <= Duration::from_millis(3600),
            "unexpected total back-off {slept:?}"
        );
    }

    /// A success after an admitted failure stops the loop.
    #[tokio::test(start_paused = true)]
    async fn a_later_success_ends_the_retries() {
        let calls = AtomicU32::new(0);

        let result = run_with_retries(
            5,
            || {
                let n = calls.fetch_add(1, Ordering::SeqCst) + 1;
                async move {
                    if n < 2 {
                        Err(LlmError::NetworkError("flaky".to_string()))
                    } else {
                        Ok(n)
                    }
                }
            },
            |_| true,
        )
        .await;

        assert_eq!(result.expect("the second attempt succeeds"), 2);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }
}
