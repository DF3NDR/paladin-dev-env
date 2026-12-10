//! The Responses wire's request body and the profile its builder judges a request against.
//!
//! [`ResponsesRequest`] has a field for exactly what this adapter sends and nothing else: no
//! chaining field (`previous_response_id`, `conversation`), no `background`, no `tools`, no
//! `stop`, no `stream_options`. A request that must not be retained or chained cannot be built
//! into one that is, because the type has nowhere to put it (RESP-03).

use paladin_ports::output::llm_port::{LlmError, LlmRequest, ModelProfile, StopSupport};
use serde::Serialize;

use crate::reasoning;
use crate::sampling::{self, RequestNotes};

use super::super::adapter::{OPENAI_PROVIDER, OpenAIAdapter, map_reasoning};

/// One input turn: a role and a plain string, the same converted turn the chat wire sends.
#[derive(Debug, Serialize)]
pub(crate) struct ResponsesInputMessage {
    /// `system`, `user` or `assistant`.
    pub(crate) role: String,
    /// The turn's text.
    pub(crate) content: String,
}

/// The `reasoning` object of a Responses request: only the effort, and only when one is set.
#[derive(Debug, Serialize)]
pub(crate) struct ResponsesReasoning {
    /// A listed level, or `none` for an effort of off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) effort: Option<&'static str>,
}

/// The body POSTed to `<base>/responses`.
///
/// Every `Option` is skipped when `None`, so an unset parameter is absent from the bytes. `store`
/// is always present and always `false`: OpenAI keeps a stored response server-side for 30 days
/// by default, and this adapter never wants that (D-05).
#[derive(Debug, Serialize)]
pub(crate) struct ResponsesRequest {
    /// The model id, exactly as the caller named it.
    pub(crate) model: String,
    /// The conversation turns.
    pub(crate) input: Vec<ResponsesInputMessage>,
    /// Always `false`: the response is not retained by OpenAI.
    pub(crate) store: bool,
    /// Whether the response is streamed.
    pub(crate) stream: bool,
    /// The output cap, sent only when the request set `max_tokens` (D-20): the adapter's
    /// configured chat default never reaches this wire.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) max_output_tokens: Option<u32>,
    /// `temperature`, when the caller set it and the profile admits it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) temperature: Option<f32>,
    /// `top_p`, when the caller set it and the profile admits it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) top_p: Option<f32>,
    /// The reasoning effort, when one is in force.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) reasoning: Option<ResponsesReasoning>,
}

/// The profile a Responses-wire request is judged against: the adapter's wire profile for
/// `model` with stop sequences set to `NotSent`, because this wire has no `stop` field.
///
/// A caller's stop sequences are therefore omitted and recorded through the same omission path a
/// chat model that rejects them uses, never silently dropped and never sent.
pub(crate) fn responses_profile(adapter: &OpenAIAdapter, model: &str) -> ModelProfile {
    adapter
        .wire_profile(model)
        .with_stop_sequences(StopSupport::NotSent)
}

/// Build the Responses body for `request`, plus the notes the buffered path records on its
/// response.
///
/// What reaches the wire follows the same rules as the chat builder: `temperature` and `top_p`
/// only when the caller set them and the profile admits them, an explicit reasoning effort sent
/// exactly or refused before any HTTP call (ADR-0062). The output cap differs: it is the
/// request's own `max_tokens` only (D-20), checked against the model's profiled maximum, and the
/// adapter-wide configured default is never applied here.
///
/// # Errors
///
/// [`LlmError::InvalidPrompt`] for a `max_tokens` above the model's maximum output, and the
/// effort refusals [`reasoning::admit`] and the reasoning mapper return.
pub(crate) fn build(
    adapter: &OpenAIAdapter,
    request: &LlmRequest,
    stream: bool,
) -> Result<(ResponsesRequest, RequestNotes), LlmError> {
    let messages = adapter.convert_to_messages(&request.prompt, &request.attachments)?;
    let params = &request.prompt.entity.data.parameters;
    let profile = responses_profile(adapter, &request.model);

    // D-20: the request's own cap only. The configured `max_tokens` of 4096 is a chat default.
    let max_output_tokens = params.max_tokens;
    sampling::check_max_tokens(OPENAI_PROVIDER, &request.model, &profile, max_output_tokens)?;

    let in_force = reasoning::in_force(
        OPENAI_PROVIDER,
        request.reasoning,
        request.reasoning_fallback,
        adapter.config.reasoning_effort,
        adapter.config.reasoning_fallback,
    );
    let resolved = reasoning::admit(
        OPENAI_PROVIDER,
        &request.model,
        &profile,
        in_force.effort,
        in_force.fallback,
        max_output_tokens,
        in_force.source_key.as_deref(),
        &adapter.substitutions,
    )?;
    let effort = match &resolved {
        Some(resolved) => map_reasoning(&request.model, resolved)?,
        None => None,
    };

    let applied = sampling::apply(&profile, params);
    let params_omitted = adapter
        .omissions
        .record(OPENAI_PROVIDER, &request.model, &applied);

    let unprofiled_model = adapter
        .model_registry
        .note_unprofiled(&request.model)
        .then(|| request.model.clone());

    let body = ResponsesRequest {
        model: request.model.clone(),
        input: messages
            .into_iter()
            .map(|message| ResponsesInputMessage {
                role: message.role,
                content: message.content,
            })
            .collect(),
        store: false,
        stream,
        max_output_tokens,
        temperature: applied.temperature,
        top_p: applied.top_p,
        reasoning: effort.map(|level| ResponsesReasoning {
            effort: Some(level),
        }),
    };
    let notes = RequestNotes {
        params_omitted,
        format_adjusted: None,
        unprofiled_model,
        reasoning_requested: resolved.map(|r| r.requested.to_string()),
        reasoning_effective: resolved.map(|r| r.effective.to_string()),
    };
    Ok((body, notes))
}
