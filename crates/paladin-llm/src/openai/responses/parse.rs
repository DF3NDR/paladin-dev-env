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
#[derive(Debug, Default, Deserialize)]
pub(crate) struct ResponsesInputDetails {
    /// Input tokens served from the prompt cache.
    #[serde(default)]
    pub(crate) cached_tokens: Option<u32>,
    /// Input tokens written to the prompt cache. Parsed but not placed: how it relates to
    /// `input_tokens` is unmeasured (RESEARCH A11).
    #[allow(dead_code)] // read by plan 66-07, which flags a reported value (FA-08)
    #[serde(default)]
    pub(crate) cache_write_tokens: Option<u32>,
}

/// `usage.output_tokens_details`.
#[derive(Debug, Default, Deserialize)]
pub(crate) struct ResponsesOutputDetails {
    /// Reasoning tokens, a sub-count of `output_tokens`.
    #[serde(default)]
    pub(crate) reasoning_tokens: Option<u32>,
}

/// The `usage` object of a Responses body.
#[derive(Debug, Default, Deserialize)]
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
    /// A reasoning summary, when the body carried one.
    pub(crate) reasoning: Option<String>,
}

/// Map a Responses usage to [`TokenUsage`] and the vendor's own total.
///
/// `TokenUsage::new(input, output)` derives the total; cache reads and reasoning are sub-counts
/// of their parents (reasoning inside `output_tokens`, never added again). A figure the body
/// does not carry is `None`, never a fabricated zero. `cache_write_tokens` is parsed but placed
/// nowhere, neither as a sub-count of input nor added to it, because its relation to
/// `input_tokens` is unmeasured (RESEARCH A11; plan 66-07 flags a reported value).
pub(crate) fn map_usage(usage: ResponsesUsage) -> (TokenUsage, Option<u32>) {
    let mut mapped = TokenUsage::new(
        usage.input_tokens.unwrap_or(0),
        usage.output_tokens.unwrap_or(0),
    );
    if let Some(cached) = usage
        .input_tokens_details
        .and_then(|details| details.cached_tokens)
    {
        mapped = mapped.with_cache_read(cached);
    }
    if let Some(reasoning) = usage
        .output_tokens_details
        .and_then(|details| details.reasoning_tokens)
    {
        mapped = mapped.with_reasoning(reasoning);
    }
    (mapped, usage.total_tokens)
}

/// The answer text of `output`: every `output_text` part of every `message` item, in order.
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

/// The reasoning summary text of `output`: the `summary_text` parts of every `reasoning` item,
/// joined by a blank line. `None` when the body carried none.
fn collect_reasoning(output: &[Value]) -> Option<String> {
    let pieces: Vec<&str> = output
        .iter()
        .filter(|item| item.get("type").and_then(Value::as_str) == Some("reasoning"))
        .filter_map(|item| item.get("summary").and_then(Value::as_array))
        .flatten()
        .filter(|part| part.get("type").and_then(Value::as_str) == Some("summary_text"))
        .filter_map(|part| part.get("text").and_then(Value::as_str))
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

/// Settle a parsed Responses body.
///
/// A `completed` response yields its text with finish reason `Stop`. Every other or missing
/// status is a [`LlmError::PostSendFailure`]: the call was sent, so it is never re-sent, and the
/// usage the body reported (when any) rides on the error as its bill. Plan 66-07 refines
/// `incomplete` and `failed`; plans 66-07, 66-08 and 66-10 call this with the same signature.
///
/// The detail of a failure is the vendor's own status and error text, redacted against
/// `api_key` and only then bounded.
///
/// # Errors
///
/// [`LlmError::PostSendFailure`] for any status other than `completed`.
pub(crate) fn outcome(
    body: ResponsesBody,
    requested_model: &str,
    api_key: &str,
) -> Result<Outcome, LlmError> {
    let served_model = body
        .model
        .as_deref()
        .filter(|model| !model.is_empty())
        .unwrap_or(requested_model)
        .to_string();
    let (usage, vendor_total) = match body.usage {
        Some(usage) => {
            let (mapped, total) = map_usage(usage);
            (Some(mapped), total)
        }
        None => (None, None),
    };

    // An `incomplete` answer is a usable, labelled one: the model stopped before it finished, and
    // what it produced is returned with the reason it stopped (RESP-04). The shared guard still
    // decides whether there is any visible text.
    if body.status.as_deref() == Some("incomplete") {
        return Ok(Outcome {
            served_model,
            text: collect_text(&body.output),
            finish_reason: incomplete_finish_reason(body.incomplete_details.as_ref(), api_key),
            usage,
            vendor_total,
            reasoning: collect_reasoning(&body.output),
        });
    }

    if body.status.as_deref() != Some("completed") {
        let status = body.status.as_deref().unwrap_or("missing");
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

    Ok(Outcome {
        served_model,
        text: collect_text(&body.output),
        finish_reason: FinishReason::Stop,
        usage,
        vendor_total,
        reasoning: collect_reasoning(&body.output),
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
        let (mapped, total) = map_usage(usage);
        assert_eq!(mapped.prompt_tokens, 81);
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
        let (mapped, total) = map_usage(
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
        let outcome = outcome(
            body(json!({
                "status": "completed",
                "output": [{"type": "reasoning", "summary": [
                    {"type": "summary_text", "text": "first"},
                    {"type": "summary_text", "text": "second"}
                ]}]
            })),
            "m",
            "k",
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
}
