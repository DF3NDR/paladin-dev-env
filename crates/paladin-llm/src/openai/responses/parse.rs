//! The Responses wire's response body: lenient types, the outcome and the usage mapping.
//!
//! The types ignore every field they do not name and every output item type they do not
//! recognise, so a vendor adding a field or an item kind never turns a billed answer into a
//! parse failure.

use paladin_core::platform::container::token_usage::TokenUsage;
use paladin_ports::output::llm_port::{FinishReason, LlmError};
use serde::Deserialize;
use serde_json::Value;

use crate::redaction::diagnostic_excerpt;
use crate::response_guards::bill;

use super::super::adapter::OPENAI_PROVIDER;

/// `usage.input_tokens_details`.
#[derive(Debug, Default, Clone, Deserialize)]
pub(crate) struct ResponsesInputDetails {
    /// Input tokens served from the prompt cache.
    #[serde(default)]
    pub(crate) cached_tokens: Option<u32>,
    /// Input tokens written to the prompt cache. Parsed but not placed: how it relates to
    /// `input_tokens` is unmeasured (RESEARCH A11), so [`map_usage`] hands it on as an unplaced
    /// count to be flagged (FA-08).
    #[serde(default)]
    pub(crate) cache_write_tokens: Option<u32>,
}

/// `usage.output_tokens_details`.
#[derive(Debug, Default, Clone, Deserialize)]
pub(crate) struct ResponsesOutputDetails {
    /// Reasoning tokens, a sub-count of `output_tokens`.
    #[serde(default)]
    pub(crate) reasoning_tokens: Option<u32>,
}

/// The `usage` object of a Responses body.
#[derive(Debug, Default, Clone, Deserialize)]
pub(crate) struct ResponsesUsage {
    /// Every billed input token.
    #[serde(default)]
    pub(crate) input_tokens: Option<u32>,
    /// The input split.
    #[serde(default)]
    pub(crate) input_tokens_details: Option<ResponsesInputDetails>,
    /// Every billed output token, reasoning included.
    #[serde(default)]
    pub(crate) output_tokens: Option<u32>,
    /// The output split.
    #[serde(default)]
    pub(crate) output_tokens_details: Option<ResponsesOutputDetails>,
    /// The vendor's own total, reconciled and never copied.
    #[serde(default)]
    pub(crate) total_tokens: Option<u32>,
}

/// A Responses body, read leniently.
#[derive(Debug, Deserialize)]
pub(crate) struct ResponsesBody {
    /// The served model id.
    #[serde(default)]
    pub(crate) model: Option<String>,
    /// `completed`, `incomplete`, `failed`, `cancelled`, `queued` or `in_progress`.
    #[serde(default)]
    pub(crate) status: Option<String>,
    /// The output items, kept as raw values so an unknown item type is simply skipped.
    #[serde(default)]
    pub(crate) output: Vec<Value>,
    /// Token usage, when reported.
    #[serde(default)]
    pub(crate) usage: Option<ResponsesUsage>,
    /// Why an `incomplete` response stopped.
    #[serde(default)]
    pub(crate) incomplete_details: Option<Value>,
    /// The vendor's error object on a `failed` response.
    #[serde(default)]
    pub(crate) error: Option<Value>,
}

/// What a settled Responses body means for the caller.
#[derive(Debug)]
pub(crate) struct Outcome {
    /// The model the vendor says served the call (the requested id when it named none).
    pub(crate) served_model: String,
    /// The answer text: every `output_text` part of every `message` item, in order.
    pub(crate) text: String,
    /// Why generation stopped.
    pub(crate) finish_reason: FinishReason,
    /// The mapped usage, when the body reported any.
    pub(crate) usage: Option<TokenUsage>,
    /// The vendor's own total, for reconciliation.
    pub(crate) vendor_total: Option<u32>,
    /// A reasoning summary, when the call opted in and the body carried one.
    pub(crate) reasoning: Option<String>,
    /// The vendor's refusal text (every `refusal` content part, in order), when the body carried
    /// one. The shared guard decides what it means: a refusal wins over any text.
    pub(crate) refusal: Option<String>,
    /// The reported `cache_write_tokens`, when the body carried a count. Its placement relative to
    /// `input_tokens` is unmeasured, so it is flagged on the call and never placed (FA-08).
    pub(crate) unplaced_cache_write: Option<u32>,
}

/// Map a Responses usage to [`TokenUsage`], the vendor's own total and the unplaced cache-write
/// count.
///
/// `TokenUsage::new(input, output)` derives the total; cache reads and reasoning are sub-counts
/// of their parents (reasoning inside `output_tokens`, never added again). A figure the body
/// does not carry is `None`, never a fabricated zero. `cache_write_tokens` is returned as the
/// third element and placed nowhere in the mapped usage, neither as a sub-count of input nor
/// added to it, because its relation to `input_tokens` is unmeasured (RESEARCH A11, FA-08): the
/// caller flags it instead of pricing it on a guess.
///
/// Owner ruling (2026-12-10, `66-SEED-PROBE.md` `## Owner rulings` item 13, reply "approve
/// recommendations"): this stays, owner-accepted unverified. The probe's P-04 rows (and every
/// other usage row) read `cache_write_tokens` as 0 on every row that carried usage (65 of 66), so
/// they place nothing; the unplaced count and its `cache_write` finding are kept for a body that
/// reports a non-zero figure, on the buffered and the streamed path alike.
pub(crate) fn map_usage(usage: ResponsesUsage) -> (TokenUsage, Option<u32>, Option<u32>) {
    let mut mapped = TokenUsage::new(
        usage.input_tokens.unwrap_or(0),
        usage.output_tokens.unwrap_or(0),
    );
    let mut unplaced_cache_write = None;
    if let Some(details) = usage.input_tokens_details {
        if let Some(cached) = details.cached_tokens {
            mapped = mapped.with_cache_read(cached);
        }
        unplaced_cache_write = details.cache_write_tokens;
    }
    if let Some(reasoning) = usage
        .output_tokens_details
        .and_then(|details| details.reasoning_tokens)
    {
        mapped = mapped.with_reasoning(reasoning);
    }
    (mapped, usage.total_tokens, unplaced_cache_write)
}

/// The answer text of `output`: every `output_text` part of every `message` item, in wire order.
///
/// No message is filtered by its `phase` (`commentary`, `final_answer` or absent): which phases a
/// pro model emits was unmeasured (RESEARCH A12), so dropping any would lose text on a guess
/// (FA-07).
///
/// Owner ruling (2026-12-10, `66-SEED-PROBE.md` `## Owner rulings` item 10, reply "approve
/// recommendations"): keep returning every message's text, with no `final_answer` filter. The
/// probe's P-12 rows show `final_answer` on every message item that carried a `phase` for
/// `gpt-5.5-pro` and `gpt-5.4-pro`, no `phase` at all on `gpt-5.2-pro`'s messages, and
/// `commentary` never; a `final_answer`-only filter would therefore return no text for
/// `gpt-5.2-pro`. The streamed path ([`super::stream`]) reads every message's deltas the same
/// way.
fn collect_text(output: &[Value]) -> String {
    let mut text = String::new();
    for item in output {
        if item.get("type").and_then(Value::as_str) != Some("message") {
            continue;
        }
        let Some(parts) = item.get("content").and_then(Value::as_array) else {
            continue;
        };
        for part in parts {
            if part.get("type").and_then(Value::as_str) == Some("output_text")
                && let Some(piece) = part.get("text").and_then(Value::as_str)
            {
                text.push_str(piece);
            }
        }
    }
    text
}

/// The refusal text of `output`: every `refusal` content part of every `message` item, in wire
/// order, joined as [`collect_text`] joins text. `None` when there is none.
fn collect_refusal(output: &[Value]) -> Option<String> {
    let mut refusal = String::new();
    for item in output {
        if item.get("type").and_then(Value::as_str) != Some("message") {
            continue;
        }
        let Some(parts) = item.get("content").and_then(Value::as_array) else {
            continue;
        };
        for part in parts {
            if part.get("type").and_then(Value::as_str) == Some("refusal")
                && let Some(piece) = part.get("refusal").and_then(Value::as_str)
            {
                refusal.push_str(piece);
            }
        }
    }
    (!refusal.trim().is_empty()).then_some(refusal)
}

/// The reasoning summary text of `output`: the non-empty `summary_text` parts of every
/// `reasoning` item, in wire order, joined by a blank line. `None` when the body carried none.
fn collect_reasoning(output: &[Value]) -> Option<String> {
    let pieces: Vec<&str> = output
        .iter()
        .filter(|item| item.get("type").and_then(Value::as_str) == Some("reasoning"))
        .filter_map(|item| item.get("summary").and_then(Value::as_array))
        .flatten()
        .filter(|part| part.get("type").and_then(Value::as_str) == Some("summary_text"))
        .filter_map(|part| part.get("text").and_then(Value::as_str))
        .filter(|text| !text.is_empty())
        .collect();
    (!pieces.is_empty()).then(|| pieces.join("\n\n"))
}

/// The finish reason of an `incomplete` response, from `incomplete_details.reason`.
///
/// `max_output_tokens` is [`FinishReason::Length`] and `content_filter` is
/// [`FinishReason::ContentFilter`]. Any other reason, or none, is
/// `FinishReason::Error("incomplete: <reason or unspecified>")`: never `Stop`, because the answer
/// is not whole, and never dropped, because the caller should see why it stopped. The reason is
/// vendor text, so it is redacted against `api_key` and bounded before it is embedded.
fn incomplete_finish_reason(details: Option<&Value>, api_key: &str) -> FinishReason {
    match details
        .and_then(|details| details.get("reason"))
        .and_then(Value::as_str)
    {
        Some("max_output_tokens") => FinishReason::Length,
        Some("content_filter") => FinishReason::ContentFilter,
        Some(other) => FinishReason::Error(format!(
            "incomplete: {}",
            diagnostic_excerpt(other, api_key)
        )),
        None => FinishReason::Error("incomplete: unspecified".to_string()),
    }
}

/// The detail of a `failed` response: the vendor's `error.code` and `error.message`, redacted
/// against `api_key` and only then bounded, and, when the body reported no usage, a fixed
/// sentence saying so (D-04).
fn failed_detail(error: Option<&Value>, usage_reported: bool, api_key: &str) -> String {
    let field = |name: &str| {
        error
            .and_then(|error| error.get(name))
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
    };
    let vendor_text = match (field("code"), field("message")) {
        (Some(code), Some(message)) => format!("{code}: {message}"),
        (Some(only), None) | (None, Some(only)) => only.to_string(),
        (None, None) => "no error detail".to_string(),
    };
    let mut detail = format!(
        "the response failed: {}",
        diagnostic_excerpt(&vendor_text, api_key)
    );
    if !usage_reported {
        detail.push_str(". Usage was not reported, so the call may have been billed");
    }
    detail
}

/// Settle a parsed Responses body, with reasoning summaries off.
///
/// Delegates to [`outcome_with_summaries`] with `summaries: false`. Only the tests of this module
/// call it now: the buffered path settles through [`outcome_with_summaries`] and the stream
/// through [`terminal`] directly.
///
/// # Errors
///
/// As [`outcome_with_summaries`].
#[cfg(test)]
pub(crate) fn outcome(
    body: ResponsesBody,
    requested_model: &str,
    api_key: &str,
) -> Result<Outcome, LlmError> {
    outcome_with_summaries(body, requested_model, api_key, false)
}

/// What a finished Responses body says about how the call ended, before its text is read: the one
/// status table a buffered call and a streamed terminal event share (RESP-04).
#[derive(Debug)]
pub(crate) struct Terminal {
    /// The model the vendor says served the call (the requested id when it named none).
    pub(crate) served_model: String,
    /// Why generation stopped.
    pub(crate) finish_reason: FinishReason,
    /// The mapped usage, when the body reported any.
    pub(crate) usage: Option<TokenUsage>,
    /// The vendor's own total, for reconciliation.
    pub(crate) vendor_total: Option<u32>,
    /// The reported `cache_write_tokens`, flagged and never placed (FA-08).
    pub(crate) unplaced_cache_write: Option<u32>,
}

/// Map a Responses body's `status` to how the call ended, once and truthfully (RESP-04).
///
/// - `completed` is [`FinishReason::Stop`].
/// - `incomplete` is the finish reason its `incomplete_details.reason` names
///   ([`incomplete_finish_reason`]); the shared guard then decides whether there is any visible
///   text.
/// - `failed` is a [`LlmError::PostSendFailure`] whose detail is the vendor's redacted, bounded
///   `error.code` and `error.message`.
/// - `cancelled`, `queued`, `in_progress` and a missing status are a [`LlmError::PostSendFailure`]
///   too: the call was sent, so it is never re-sent, and an unfinished body is never an `Ok`.
///
/// Every failure carries the usage the body reported (when any) as its bill; a body that reported
/// none carries none, never a fabricated zero. The vendor total is returned for reconciliation and
/// never copied over the mapped one. `body` is borrowed: the caller still owns its output items.
///
/// Owner ruling (2026-12-10, `66-SEED-PROBE.md` `## Owner rulings` item 11, reply "approve
/// recommendations"): the `incomplete` mapping is confirmed. The probe's P-04 rows show usage
/// populated on an `incomplete` body for all three ids buffered (`input 26`, `output 16`,
/// `total 42`, `reasoning 16`) and on the `response.incomplete` terminal event for `gpt-5.5-pro`
/// and `gpt-5.4-pro` streamed, so a settlement can bill from it. The one streamed
/// `gpt-5.2-pro` forced-incomplete call ended `response.failed` with no usage; one example on one
/// id, kept as a [`LlmError::PostSendFailure`] without a bill (item 17).
///
/// # Errors
///
/// [`LlmError::PostSendFailure`] for any status other than `completed` and `incomplete`.
pub(crate) fn terminal(
    body: &ResponsesBody,
    requested_model: &str,
    api_key: &str,
) -> Result<Terminal, LlmError> {
    let served_model = body
        .model
        .as_deref()
        .filter(|model| !model.is_empty())
        .unwrap_or(requested_model)
        .to_string();
    let (usage, vendor_total, unplaced_cache_write) = match body.usage.clone() {
        Some(usage) => {
            let (mapped, total, unplaced) = map_usage(usage);
            (Some(mapped), total, unplaced)
        }
        None => (None, None, None),
    };

    let finish_reason = match body.status.as_deref() {
        Some("completed") => FinishReason::Stop,
        Some("incomplete") => incomplete_finish_reason(body.incomplete_details.as_ref(), api_key),
        Some("failed") => {
            let detail = failed_detail(body.error.as_ref(), usage.is_some(), api_key);
            let error = LlmError::post_send_failure(OPENAI_PROVIDER, requested_model, detail);
            return Err(bill(error, &served_model, usage));
        }
        other => {
            let status = other.unwrap_or("missing");
            let extra = body
                .error
                .as_ref()
                .or(body.incomplete_details.as_ref())
                .map(|value| format!(": {}", diagnostic_excerpt(&value.to_string(), api_key)))
                .unwrap_or_default();
            let error = LlmError::post_send_failure(
                OPENAI_PROVIDER,
                requested_model,
                format!(
                    "the response did not complete (status {}){extra}",
                    diagnostic_excerpt(status, api_key)
                ),
            );
            return Err(bill(error, &served_model, usage));
        }
    };

    Ok(Terminal {
        served_model,
        finish_reason,
        usage,
        vendor_total,
        unplaced_cache_write,
    })
}

/// Settle a parsed Responses body once and truthfully (RESP-04): its [`terminal`] status, plus the
/// text, refusal and (when opted in) reasoning summary of its output items.
///
/// `summaries` is whether the call opted into reasoning summaries: only then is the summary text
/// of the `reasoning` items returned in [`Outcome::reasoning`] (D-16); otherwise it is `None`
/// whatever the vendor sent, and `encrypted_content` is never read.
///
/// # Errors
///
/// As [`terminal`].
pub(crate) fn outcome_with_summaries(
    body: ResponsesBody,
    requested_model: &str,
    api_key: &str,
    summaries: bool,
) -> Result<Outcome, LlmError> {
    let Terminal {
        served_model,
        finish_reason,
        usage,
        vendor_total,
        unplaced_cache_write,
    } = terminal(&body, requested_model, api_key)?;

    Ok(Outcome {
        served_model,
        text: collect_text(&body.output),
        finish_reason,
        usage,
        vendor_total,
        reasoning: if summaries {
            collect_reasoning(&body.output)
        } else {
            None
        },
        refusal: collect_refusal(&body.output),
        unplaced_cache_write,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn body(value: Value) -> ResponsesBody {
        serde_json::from_value(value).expect("a lenient body always parses")
    }

    #[test]
    fn usage_is_mapped_once_with_reasoning_as_a_sub_count() {
        let usage: ResponsesUsage = serde_json::from_value(json!({
            "input_tokens": 81,
            "output_tokens": 1035,
            "output_tokens_details": {"reasoning_tokens": 832},
            "input_tokens_details": {"cached_tokens": 10, "cache_write_tokens": 5},
            "total_tokens": 1116
        }))
        .unwrap();
        let (mapped, total, unplaced) = map_usage(usage);
        assert_eq!(mapped.prompt_tokens, 81);
        assert_eq!(
            unplaced,
            Some(5),
            "the cache write count is handed on, to be flagged"
        );
        assert_eq!(mapped.completion_tokens, 1035);
        assert_eq!(mapped.total_tokens, 1116);
        assert_eq!(mapped.reasoning_tokens, Some(832));
        assert_eq!(mapped.cache_read_tokens, Some(10));
        assert_eq!(
            mapped.cache_write_tokens, None,
            "the unmeasured cache write count is placed nowhere"
        );
        assert_eq!(total, Some(1116));
    }

    #[test]
    fn absent_sub_counts_stay_none() {
        let (mapped, total, _) = map_usage(
            serde_json::from_value(json!({"input_tokens": 1, "output_tokens": 2})).unwrap(),
        );
        assert_eq!(mapped.reasoning_tokens, None);
        assert_eq!(mapped.cache_read_tokens, None);
        assert_eq!(total, None);
    }

    #[test]
    fn a_completed_body_yields_its_message_text_in_order_and_skips_unknown_items() {
        let outcome = outcome(
            body(json!({
                "model": "gpt-5.5-pro-2026-04-23",
                "status": "completed",
                "output": [
                    {"type": "reasoning", "summary": []},
                    {"type": "future_item_kind", "payload": 1},
                    {"type": "message", "content": [
                        {"type": "output_text", "text": "Hel"},
                        {"type": "unknown_part"},
                        {"type": "output_text", "text": "lo"}
                    ]},
                    {"type": "message", "content": [{"type": "output_text", "text": "!"}]}
                ],
                "usage": {"input_tokens": 1, "output_tokens": 2},
                "a_new_top_level_field": true
            })),
            "gpt-5.5-pro",
            "sk-key",
        )
        .unwrap();
        assert_eq!(outcome.text, "Hello!");
        assert_eq!(outcome.served_model, "gpt-5.5-pro-2026-04-23");
        assert!(matches!(outcome.finish_reason, FinishReason::Stop));
        assert!(outcome.usage.is_some());
    }

    #[test]
    fn a_missing_served_model_falls_back_to_the_requested_one() {
        let outcome = outcome(
            body(json!({"status": "completed", "output": []})),
            "gpt-5.5-pro",
            "k",
        )
        .unwrap();
        assert_eq!(outcome.served_model, "gpt-5.5-pro");
        assert!(outcome.usage.is_none());
    }

    #[test]
    fn a_reasoning_summary_is_collected() {
        let outcome = outcome_with_summaries(
            body(json!({
                "status": "completed",
                "output": [{"type": "reasoning", "summary": [
                    {"type": "summary_text", "text": "first"},
                    {"type": "summary_text", "text": "second"}
                ]}]
            })),
            "m",
            "k",
            true,
        )
        .unwrap();
        assert_eq!(outcome.reasoning.as_deref(), Some("first\n\nsecond"));
    }

    #[test]
    fn a_non_completed_status_is_a_post_send_failure_carrying_its_bill_redacted() {
        for status in [json!("failed"), json!("queued"), json!(null)] {
            let error = outcome(
                body(json!({
                    "model": "gpt-5.5-pro-2026-04-23",
                    "status": status,
                    "error": {"message": "boom sk-secret-key leaked"},
                    "usage": {"input_tokens": 3, "output_tokens": 4}
                })),
                "gpt-5.5-pro",
                "sk-secret-key",
            )
            .unwrap_err();
            let LlmError::PostSendFailure { detail, .. } = &error else {
                panic!("expected PostSendFailure, got {error:?}");
            };
            assert!(!detail.contains("sk-secret-key"), "{detail}");
            let billed = error.billed_usage().expect("the usage rides as the bill");
            assert_eq!(billed.model, "gpt-5.5-pro-2026-04-23");
            assert_eq!(billed.usage.total_tokens, 7);
        }
    }

    #[test]
    fn every_message_text_is_returned_whatever_its_phase() {
        let settled = outcome(
            body(json!({
                "status": "completed",
                "output": [
                    {"type": "message", "phase": "commentary",
                     "content": [{"type": "output_text", "text": "Working. "}]},
                    {"type": "message", "phase": "final_answer",
                     "content": [{"type": "output_text", "text": "Answer"}]},
                    {"type": "message",
                     "content": [{"type": "output_text", "text": "!"}]}
                ]
            })),
            "m",
            "k",
        )
        .unwrap();
        assert_eq!(settled.text, "Working. Answer!");
    }

    #[test]
    fn a_reported_cache_write_count_is_flagged_not_placed() {
        let settled = outcome(
            body(json!({
                "status": "completed",
                "output": [],
                "usage": {
                    "input_tokens": 100,
                    "input_tokens_details": {"cache_write_tokens": 12},
                    "output_tokens": 20
                }
            })),
            "m",
            "k",
        )
        .unwrap();
        let usage = settled.usage.expect("usage was reported");
        assert_eq!(usage.prompt_tokens, 100);
        assert_eq!(usage.cache_write_tokens, None);
        assert_eq!(settled.unplaced_cache_write, Some(12));
    }

    #[test]
    fn an_incomplete_body_maps_each_reason_to_a_finish() {
        let finish = |details: Value| {
            outcome(
                body(json!({"status": "incomplete", "incomplete_details": details})),
                "m",
                "sk-key",
            )
            .unwrap()
            .finish_reason
        };
        assert!(matches!(
            finish(json!({"reason": "max_output_tokens"})),
            FinishReason::Length
        ));
        assert!(matches!(
            finish(json!({"reason": "content_filter"})),
            FinishReason::ContentFilter
        ));
        assert!(matches!(
            finish(json!({"reason": "steered"})),
            FinishReason::Error(text) if text == "incomplete: steered"
        ));
        assert!(matches!(
            finish(json!(null)),
            FinishReason::Error(text) if text == "incomplete: unspecified"
        ));
        // A hostile reason cannot carry the key into a finish reason.
        assert!(matches!(
            finish(json!({"reason": "leak sk-key"})),
            FinishReason::Error(text) if !text.contains("sk-key")
        ));
    }

    #[test]
    fn a_failed_body_names_code_and_message_and_redacts_the_key_before_bounding() {
        let error = outcome(
            body(json!({
                "status": "failed",
                "error": {"code": "server_error", "message": format!("{} sk-secret-key", "x".repeat(5000))}
            })),
            "m",
            "sk-secret-key",
        )
        .unwrap_err();
        let LlmError::PostSendFailure { detail, .. } = &error else {
            panic!("expected PostSendFailure, got {error:?}");
        };
        assert!(detail.contains("server_error"), "{detail}");
        assert!(!detail.contains("sk-secret-key"), "{detail}");
        assert!(detail.contains("Usage was not reported"), "{detail}");
        assert!(error.billed_usage().is_none());
    }

    #[test]
    fn summaries_are_returned_only_when_opted_in() {
        let wire = json!({
            "status": "completed",
            "output": [
                {"type": "reasoning", "summary": [
                    {"type": "summary_text", "text": "A"},
                    {"type": "summary_text", "text": ""},
                    {"type": "summary_text", "text": "B"}
                ], "encrypted_content": "opaque"},
                {"type": "reasoning", "summary": [{"type": "summary_text", "text": "C"}]}
            ]
        });
        let on = outcome_with_summaries(body(wire.clone()), "m", "k", true).unwrap();
        assert_eq!(on.reasoning.as_deref(), Some("A\n\nB\n\nC"));
        let off = outcome_with_summaries(body(wire), "m", "k", false).unwrap();
        assert_eq!(off.reasoning, None);
    }
}
