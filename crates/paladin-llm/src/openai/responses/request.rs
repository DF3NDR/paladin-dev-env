//! The Responses wire's request body and the profile its builder judges a request against.
//!
//! [`ResponsesRequest`] has a field for exactly what this adapter sends and nothing else: no
//! chaining field (`previous_response_id`, `conversation`), no `background`, no `tools`, no
//! `stop`, no `stream_options`. A request that must not be retained or chained cannot be built
//! into one that is, because the type has nowhere to put it (RESP-03).

use paladin_ports::output::llm_port::{
    LlmError, LlmRequest, ModelProfile, ResponseFormat, StopSupport,
};
use paladin_ports::output::model_profile::ParamSupport;
use serde::Serialize;

use crate::reasoning;
use crate::reasoning_budget::{self, BudgetVerdict, ReasoningBudget};
use crate::registry::{ProfileOrigin, ReasoningSummary};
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

/// The `reasoning` object of a Responses request: the effort and the summary level, each only
/// when set. The object itself is sent only when at least one of them is (D-13, D-14).
#[derive(Debug, Serialize)]
pub(crate) struct ResponsesReasoning {
    /// A listed level, or `none` for an effort of off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) effort: Option<&'static str>,
    /// The summary level the operator opted into for this model
    /// (`llm.openai.models.<id>.reasoning_summary`), in the enum's own spelling (`auto`,
    /// `concise`, `detailed`). Absent unless configured: a summary is never requested by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) summary: Option<ReasoningSummary>,
}

/// The `text.format` object of a Responses request, in the Responses wire's own flat shape.
///
/// Unlike Chat Completions, which nests the schema under a `json_schema` key
/// (`response_format: {type: json_schema, json_schema: {name, schema, strict}}`), the Responses
/// wire puts `name`, `schema` and `strict` beside `type` (RESP-07).
#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum ResponsesFormat {
    /// `{type: json_schema, name, schema, strict}`.
    JsonSchema {
        /// The schema's name.
        name: String,
        /// The JSON Schema the answer must conform to.
        schema: serde_json::Value,
        /// Whether the vendor enforces the schema strictly.
        strict: bool,
    },
    /// `{type: json_object}`.
    JsonObject,
}

impl ResponsesFormat {
    /// Convert the effective provider-agnostic format into this wire's shape.
    ///
    /// `ResponseFormat` is `#[non_exhaustive]`; a variant added later degrades to the plain JSON
    /// object rather than being dropped, as the chat builder does (EDGE RT-05).
    fn from_effective(format: &ResponseFormat) -> Self {
        match format {
            ResponseFormat::JsonSchema {
                name,
                schema,
                strict,
            } => Self::JsonSchema {
                name: name.clone(),
                schema: schema.clone(),
                strict: *strict,
            },
            _ => Self::JsonObject,
        }
    }
}

/// The `text` object of a Responses request: only the structured-output `format`.
#[derive(Debug, Serialize)]
pub(crate) struct ResponsesText {
    /// The structured-output format.
    pub(crate) format: ResponsesFormat,
}

/// The body POSTed to `<base>/responses`.
///
/// Every `Option` is skipped when `None`, so an unset parameter is absent from the bytes. `store`
/// is always present and always `false`: OpenAI keeps a stored response server-side for 30 days
/// by default, and this adapter never wants that (D-05).
///
/// The type has no field for tools, tool choice, chaining (`previous_response_id`,
/// `conversation`), `background`, stream options or stop, so none of those can be serialized.
/// That is how the plan's "no wire-level tools" truth holds by construction (D-12 as ruled by
/// D-18): `LlmRequest` carries no tool definitions, an Arsenal's tools reach a Responses-wire
/// model as prompt text exactly as they do on every other adapter (ADR-0042), and there is
/// nothing to refuse and nothing to drop. Sending tools as wire-level definitions is RESP-12.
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
    /// The structured-output format, when the caller asked for one and the profile admits it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) text: Option<ResponsesText>,
}

/// The profile a Responses-wire request is judged against: the adapter's wire profile for
/// `model` with stop sequences set to `NotSent`, because this wire has no `stop` field, and
/// `temperature` and `top_p` set to `NotSent` for an id with no seeded row whose override leaves
/// the field unset.
///
/// A caller's stop sequences are therefore omitted and recorded through the same omission path a
/// chat model that rejects them uses, never silently dropped and never sent.
///
/// Sampling mask (FA-02, owner ruling 2026-12-10, `66-SEED-PROBE.md` `## Owner rulings` item 8,
/// reply "approve recommendations"): the dated probe's P-08 rows show `gpt-5.5-pro`,
/// `gpt-5.4-pro` and `gpt-5.2-pro` each refusing `top_p` 0.50 and every `temperature` but 1.00
/// with a 400 `unsupported_parameter`, and the adapter-wide fallback admits both (a `Range`,
/// because the chat builder sends both). So an id on the Responses wire that `seeded::OPENAI` has
/// no row for (the exact id, as everywhere in the registry) would send a value the vendor refused
/// on every id measured. For such an id `temperature` and `top_p` are `NotSent`, and the values
/// are omitted and recorded in `paladin.params_omitted`. An operator who knows better sets
/// `llm.openai.models.<id>.temperature` (or `top_p`) and that override wins for the field it
/// sets; the other field stays masked. A seeded id, with or without an override, is never
/// masked here: its row says what it takes.
pub(crate) fn responses_profile(adapter: &OpenAIAdapter, model: &str) -> ModelProfile {
    let mut profile = adapter
        .wire_profile(model)
        .with_stop_sequences(StopSupport::NotSent);
    let seeded = matches!(
        adapter.model_registry.resolve(model).1,
        ProfileOrigin::Seeded { .. } | ProfileOrigin::SeededWithOverride { .. }
    );
    if !seeded {
        let over = adapter.config.model_overrides.get(model);
        if over.is_none_or(|over| over.temperature.is_none()) {
            profile = profile.with_temperature(ParamSupport::NotSent);
        }
        if over.is_none_or(|over| over.top_p.is_none()) {
            profile = profile.with_top_p(ParamSupport::NotSent);
        }
    }
    profile
}

/// The Responses wire's minimum `max_output_tokens`. The vendor counts reasoning tokens inside
/// it, so a smaller cap can never yield an answer (RESEARCH R-03, D-20).
pub(crate) const MIN_OUTPUT_TOKENS: u32 = 16;

/// Build the Responses body for `request`, plus the notes the buffered path records on its
/// response.
///
/// What reaches the wire follows the same rules as the chat builder: `temperature` and `top_p`
/// only when the caller set them and the profile admits them, an explicit reasoning effort sent
/// exactly or refused before any HTTP call (ADR-0062). The output cap differs: it is the
/// request's own `max_tokens` only (D-20), at least 16, checked against the model's profiled
/// maximum, and the adapter-wide configured default is never applied here. Structured output goes
/// out as the flat `text.format` the profile admits (RESP-07).
///
/// # Errors
///
/// [`LlmError::UnsupportedParameter`] naming `max_output_tokens` for a `max_tokens` below 16;
/// [`LlmError::InvalidPrompt`] for a `max_tokens` above the model's maximum output and for a turn
/// whose role is not `system`, `user` or `assistant`; and the effort refusals [`reasoning::admit`] and the reasoning mapper return.
pub(crate) fn build(
    adapter: &OpenAIAdapter,
    request: &LlmRequest,
    stream: bool,
) -> Result<(ResponsesRequest, RequestNotes), LlmError> {
    let params = &request.prompt.entity.data.parameters;

    let profile = responses_profile(adapter, &request.model);

    // D-20: the request's own cap only. The configured `max_tokens` of 4096 is a chat default, and
    // a request that set no cap sends none.
    //
    // Phase 67 (REASON-08): the operator's reasoning floor is judged on that cap first, exactly as
    // the chat builder judges it. An absent cap never fires (66 D-20), so a floor can never add a
    // `max_output_tokens` to a request that sent none, under any policy. The effective cap then
    // goes through the checks below, so a raised cap is held to the wire minimum and the profile's
    // maximum like any other.
    let model_budget = adapter
        .config
        .model_overrides
        .get(&request.model)
        .map_or_else(ReasoningBudget::default, |over| over.reasoning_budget());
    let budget = reasoning_budget::resolve(
        OPENAI_PROVIDER,
        &request.model,
        adapter.config.reasoning_budget,
        model_budget,
    );
    let mut max_tokens_requested = None;
    let mut max_tokens_effective = None;
    let max_output_tokens = match reasoning_budget::judge(
        &budget,
        OPENAI_PROVIDER,
        &request.model,
        &profile,
        params.max_tokens,
    )? {
        BudgetVerdict::Pass => params.max_tokens,
        BudgetVerdict::Warn { cap, floor } => {
            adapter
                .budget_log
                .record_warn(OPENAI_PROVIDER, &request.model, cap, floor);
            params.max_tokens
        }
        BudgetVerdict::Raise {
            requested,
            effective,
        } => {
            adapter
                .budget_log
                .record_raise(OPENAI_PROVIDER, &request.model, requested, effective);
            max_tokens_requested = Some(requested.to_string());
            max_tokens_effective = Some(effective.to_string());
            Some(effective)
        }
    };

    // D-20: a cap below the wire's minimum is refused before anything is built, so no HTTP call
    // is made for a request the vendor would reject (or, worse, accept and bill for nothing).
    if let Some(cap) = max_output_tokens
        && cap < MIN_OUTPUT_TOKENS
    {
        return Err(LlmError::unsupported_parameter(
            "max_output_tokens",
            cap.to_string(),
            OPENAI_PROVIDER,
            &request.model,
            "the Responses wire's minimum output budget is 16 tokens (D-20)",
        ));
    }

    let messages = adapter.convert_to_messages(&request.prompt, &request.attachments)?;
    // The Responses `input` takes `system`, `user` and `assistant` turns. The chat `function`
    // role has no equivalent here, and remapping it would change what the model is told, so any
    // other role is refused by name before HTTP.
    if let Some(message) = messages
        .iter()
        .find(|message| !matches!(message.role.as_str(), "system" | "user" | "assistant"))
    {
        return Err(LlmError::InvalidPrompt(format!(
            "model '{}' on provider '{OPENAI_PROVIDER}' is served over the Responses wire, whose \
             input takes only system, user and assistant turns; a '{}'-role message is not \
             accepted. Send the content as a user or assistant turn",
            request.model, message.role
        )));
    }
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

    // RESP-07: the same profile decision as chat (`json_schema` sent, downgraded to `json_object`,
    // or omitted), recorded through the adapter's format log, then shaped for this wire.
    let (effective_format, adjustment) =
        sampling::apply_response_format(&profile, request.response_format.as_ref());
    let format_adjusted = adapter
        .format_log
        .record(OPENAI_PROVIDER, &request.model, adjustment);

    let unprofiled_model = adapter
        .model_registry
        .note_unprofiled(&request.model)
        .then(|| request.model.clone());

    // D-13: a summary is requested only when the operator set one for this model; D-14 keeps an
    // unprobed level out of configuration, so what is read here is always a probed spelling.
    let summary = adapter
        .config
        .model_overrides
        .get(&request.model)
        .and_then(|over| over.reasoning_summary);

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
        reasoning: (effort.is_some() || summary.is_some())
            .then_some(ResponsesReasoning { effort, summary }),
        text: effective_format.as_ref().map(|format| ResponsesText {
            format: ResponsesFormat::from_effective(format),
        }),
    };
    let notes = RequestNotes {
        params_omitted,
        format_adjusted,
        unprofiled_model,
        reasoning_requested: resolved.map(|r| r.requested.to_string()),
        reasoning_effective: resolved.map(|r| r.effective.to_string()),
        max_tokens_requested,
        max_tokens_effective,
        output_cap: max_output_tokens,
    };
    Ok((body, notes))
}

#[cfg(test)]
mod tests {
    use super::super::generate;
    use super::*;
    use crate::openai::adapter::{OPENAI_DEFAULT_MODEL, OpenAIConfig};
    use crate::reasoning_budget::ReasoningBudgetPolicy;
    use crate::registry::ModelOverride;
    use crate::registry::ReasoningSummary;
    use crate::sampling::RESPONSE_FORMAT_ADJUSTED_METADATA_KEY;
    use mockito::Server;
    use paladin_core::platform::container::prompt::{
        FunctionPrompt, PromptItem, PromptRole, PromptType, TextPrompt, UserPrompt,
    };
    use paladin_ports::output::llm_port::{LlmPort, ReasoningEffort, ResponseFormat};
    use paladin_ports::output::model_profile::{EffortLevels, EffortSupport};
    use serde_json::{Value, json};
    use std::collections::BTreeMap;
    use std::sync::{Arc, Mutex};

    const PRO: &str = "gpt-5.5-pro";
    /// A pro id on the Responses-only list that the 2026-12-10 probe did not run, so it has no
    /// seeded profile: the fixture for what an unprofiled Responses id does.
    const UNPROFILED_PRO: &str = "gpt-5-pro";

    type Captured = Arc<Mutex<Vec<String>>>;

    fn adapter_with_overrides(
        base_url: &str,
        overrides: BTreeMap<String, ModelOverride>,
    ) -> OpenAIAdapter {
        let mut config = OpenAIConfig::new("sk-test-key".to_string(), OPENAI_DEFAULT_MODEL.into())
            .with_model_overrides(overrides);
        config.base_url = base_url.to_string();
        config.timeout_seconds = 5;
        config.max_retries = 0;
        OpenAIAdapter::new(config).expect("the test config builds an adapter")
    }

    fn adapter_at(base_url: &str) -> OpenAIAdapter {
        adapter_with_overrides(base_url, BTreeMap::new())
    }

    fn override_for(model: &str, entry: ModelOverride) -> BTreeMap<String, ModelOverride> {
        BTreeMap::from([(model.to_string(), entry)])
    }

    /// A request whose own parameters are all unset, so a test sees only what it sets.
    fn bare_request(model: &str) -> LlmRequest {
        let mut request = LlmRequest::new(
            model,
            PromptItem::new(PromptType::User(UserPrompt {
                query: "Hello".to_string(),
                context: None,
            }))
            .expect("a user prompt must build"),
        );
        let params = &mut request.prompt.entity.data.parameters;
        params.max_tokens = None;
        params.temperature = None;
        params.top_p = None;
        params.frequency_penalty = None;
        params.presence_penalty = None;
        params.stop_sequences = None;
        request
    }

    fn completed_body(text: &str) -> String {
        json!({
            "id": "resp_1",
            "object": "response",
            "status": "completed",
            "model": "gpt-5.5-pro-2026-04-23",
            "output": [
                {"type": "message", "role": "assistant", "content": [
                    {"type": "output_text", "text": text}
                ]}
            ],
            "usage": {"input_tokens": 10, "output_tokens": 20, "total_tokens": 30}
        })
        .to_string()
    }

    /// A `/responses` mock answering `answer` as the completed text and recording every body.
    async fn capturing_mock(
        server: &mut Server,
        answer: &str,
        expect: usize,
    ) -> (mockito::Mock, Captured) {
        let captured: Captured = Arc::new(Mutex::new(Vec::new()));
        let writer = Arc::clone(&captured);
        let body = completed_body(answer);
        let mock = server
            .mock("POST", "/responses")
            .with_status(200)
            .with_header("content-type", "application/json")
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

    fn sent_body(captured: &Captured) -> Value {
        let bodies = captured.lock().expect("capture lock");
        serde_json::from_str(bodies.first().expect("one body was sent")).expect("body is JSON")
    }

    // ---- Task 1: structured output as the flat `text.format` ----

    #[tokio::test]
    async fn a_json_schema_response_format_reaches_the_responses_wire_flat() {
        let mut server = Server::new_async().await;
        let (mock, captured) = capturing_mock(&mut server, r#"{"answer": 42}"#, 1).await;
        let adapter = adapter_at(&server.url());
        let schema = json!({
            "type": "object",
            "properties": {"answer": {"type": "integer"}},
            "required": ["answer"],
            "additionalProperties": false
        });
        let request = bare_request(PRO).with_response_format(ResponseFormat::JsonSchema {
            name: "the_answer".to_string(),
            schema: schema.clone(),
            strict: true,
        });

        let response = generate(&adapter, request).await.unwrap();

        mock.assert_async().await;
        assert_eq!(response.content, r#"{"answer": 42}"#);
        let body = sent_body(&captured);
        assert_eq!(
            body["text"]["format"],
            json!({
                "type": "json_schema",
                "name": "the_answer",
                "schema": schema,
                "strict": true
            }),
            "{body}"
        );
        assert!(
            body["text"]["format"].get("json_schema").is_none(),
            "the chat wire's nested object must not reach the Responses body: {body}"
        );
        assert!(body.get("response_format").is_none(), "{body}");
    }

    #[tokio::test]
    async fn a_json_object_response_format_reaches_the_responses_wire_flat() {
        let mut server = Server::new_async().await;
        let (mock, captured) = capturing_mock(&mut server, "{}", 1).await;
        let adapter = adapter_at(&server.url());
        let request = bare_request(PRO).with_response_format(ResponseFormat::JsonObject);

        let response = generate(&adapter, request).await.unwrap();

        mock.assert_async().await;
        assert_eq!(response.content, "{}");
        let body = sent_body(&captured);
        assert_eq!(
            body["text"]["format"],
            json!({"type": "json_object"}),
            "{body}"
        );
        assert!(body.get("response_format").is_none(), "{body}");
    }

    #[tokio::test]
    async fn no_response_format_sends_no_text_key() {
        let mut server = Server::new_async().await;
        let (mock, captured) = capturing_mock(&mut server, "hi", 1).await;
        let adapter = adapter_at(&server.url());

        generate(&adapter, bare_request(PRO)).await.unwrap();

        mock.assert_async().await;
        let body = sent_body(&captured);
        assert!(body.get("text").is_none(), "{body}");
    }

    #[tokio::test]
    async fn a_format_the_profile_cannot_honour_is_adjusted_and_recorded() {
        // An override that states the model has no JSON-schema mode: the request is downgraded to
        // a JSON object exactly as on the chat wire, and the adjustment is recorded.
        let mut server = Server::new_async().await;
        let (mock, captured) = capturing_mock(&mut server, "{}", 1).await;
        let adapter = adapter_with_overrides(
            &server.url(),
            override_for(
                PRO,
                ModelOverride {
                    json_schema: Some(false),
                    ..ModelOverride::default()
                },
            ),
        );
        let request = bare_request(PRO).with_response_format(ResponseFormat::JsonSchema {
            name: "n".to_string(),
            schema: json!({"type": "object"}),
            strict: false,
        });

        let response = generate(&adapter, request).await.unwrap();

        mock.assert_async().await;
        let body = sent_body(&captured);
        assert_eq!(
            body["text"]["format"],
            json!({"type": "json_object"}),
            "{body}"
        );
        assert_eq!(
            response
                .metadata
                .get(RESPONSE_FORMAT_ADJUSTED_METADATA_KEY)
                .map(String::as_str),
            Some("json_object"),
            "{:?}",
            response.metadata
        );
    }

    #[tokio::test]
    async fn a_format_with_no_json_mode_at_all_is_omitted_and_recorded() {
        let mut server = Server::new_async().await;
        let (mock, captured) = capturing_mock(&mut server, "hi", 1).await;
        let adapter = adapter_with_overrides(
            &server.url(),
            override_for(
                PRO,
                ModelOverride {
                    json_schema: Some(false),
                    json_object: Some(false),
                    ..ModelOverride::default()
                },
            ),
        );
        let request = bare_request(PRO).with_response_format(ResponseFormat::JsonObject);

        let response = generate(&adapter, request).await.unwrap();

        mock.assert_async().await;
        assert!(sent_body(&captured).get("text").is_none());
        assert_eq!(
            response
                .metadata
                .get(RESPONSE_FORMAT_ADJUSTED_METADATA_KEY)
                .map(String::as_str),
            Some("omitted")
        );
    }

    // ---- Task 2: output budget floor, what the profile admits, effort ----

    /// Build a body without sending it: a refusal here is a refusal before any HTTP call.
    fn built(
        adapter: &OpenAIAdapter,
        request: &LlmRequest,
    ) -> Result<(Value, RequestNotes), LlmError> {
        let (body, notes) = build(adapter, request, false)?;
        Ok((
            serde_json::to_value(&body).expect("the body serializes"),
            notes,
        ))
    }

    fn offline_adapter(overrides: BTreeMap<String, ModelOverride>) -> OpenAIAdapter {
        adapter_with_overrides("http://127.0.0.1:1", overrides)
    }

    fn with_max_tokens(model: &str, max_tokens: u32) -> LlmRequest {
        let mut request = bare_request(model);
        request.prompt.entity.data.parameters.max_tokens = Some(max_tokens);
        request
    }

    fn with_sampling(model: &str, temperature: f32, top_p: f32) -> LlmRequest {
        let mut request = bare_request(model);
        let params = &mut request.prompt.entity.data.parameters;
        params.temperature = Some(temperature);
        params.top_p = Some(top_p);
        request
    }

    #[test]
    fn a_max_tokens_below_the_floor_is_refused_before_http() {
        let adapter = offline_adapter(BTreeMap::new());

        let err = built(&adapter, &with_max_tokens(PRO, 15)).expect_err("15 is below the floor");

        match &err {
            LlmError::UnsupportedParameter {
                param,
                value,
                reason,
                ..
            } => {
                assert_eq!(param, "max_output_tokens");
                assert_eq!(value, "15");
                assert!(
                    reason.contains("16"),
                    "the reason names the minimum: {reason}"
                );
            }
            other => panic!("expected UnsupportedParameter, got {other:?}"),
        }
        assert_eq!(
            err.transience(),
            paladin_core::platform::container::transience::Transience::Permanent
        );
        let err_zero = built(&adapter, &with_max_tokens(PRO, 0)).expect_err("0 is below the floor");
        assert!(matches!(err_zero, LlmError::UnsupportedParameter { .. }));
    }

    #[test]
    fn the_floor_boundary_16_and_17_are_sent_as_given() {
        let adapter = offline_adapter(BTreeMap::new());
        for value in [16_u32, 17] {
            let (body, _) = built(&adapter, &with_max_tokens(PRO, value)).unwrap();
            assert_eq!(body["max_output_tokens"], value, "{body}");
        }
    }

    #[test]
    fn no_max_tokens_sends_no_max_output_tokens() {
        let adapter = offline_adapter(BTreeMap::new());
        let (body, _) = built(&adapter, &bare_request(PRO)).unwrap();
        assert!(body.get("max_output_tokens").is_none(), "{body}");
    }

    // ---- Phase 67 (REASON-08): the operator's reasoning-budget policy ----

    const BUDGET_FLOOR_KEY: &str = "llm.openai.models.gpt-5.5-pro.reasoning_budget_floor";

    fn budgeted_adapter(policy: ReasoningBudgetPolicy, floor: u32) -> OpenAIAdapter {
        offline_adapter(override_for(
            PRO,
            ModelOverride {
                reasoning: Some(true),
                reasoning_budget_policy: Some(policy),
                reasoning_budget_floor: Some(floor),
                ..ModelOverride::default()
            },
        ))
    }

    #[test]
    fn an_absent_cap_never_gains_one_under_any_policy() {
        // 66 D-20 / T-67-26: a request that set no cap sends none, whatever the policy and floor.
        for policy in [
            ReasoningBudgetPolicy::Ignore,
            ReasoningBudgetPolicy::Warn,
            ReasoningBudgetPolicy::Refuse,
            ReasoningBudgetPolicy::Raise,
        ] {
            let adapter = budgeted_adapter(policy, 256);
            let (body, notes) = built(&adapter, &bare_request(PRO)).unwrap();
            assert!(
                body.get("max_output_tokens").is_none(),
                "`{policy}` added a cap: {body}"
            );
            assert!(notes.max_tokens_requested.is_none() && notes.max_tokens_effective.is_none());
        }
    }

    #[test]
    fn raise_lifts_an_explicit_cap_to_the_floor_and_records_both_values() {
        let adapter = budgeted_adapter(ReasoningBudgetPolicy::Raise, 256);
        let (body, notes) = built(&adapter, &with_max_tokens(PRO, 64)).unwrap();
        assert_eq!(body["max_output_tokens"], 256, "{body}");
        assert_eq!(notes.max_tokens_requested.as_deref(), Some("64"));
        assert_eq!(notes.max_tokens_effective.as_deref(), Some("256"));
    }

    #[test]
    fn raise_lifts_a_cap_below_the_wire_minimum_instead_of_refusing_it() {
        // The minimum-16 check runs on the effective cap, so a floor of at least 16 rescues a cap
        // of 10 that would otherwise be refused.
        let adapter = budgeted_adapter(ReasoningBudgetPolicy::Raise, 256);
        let (body, _) = built(&adapter, &with_max_tokens(PRO, 10)).unwrap();
        assert_eq!(body["max_output_tokens"], 256, "{body}");
    }

    #[test]
    fn a_raised_cap_is_still_held_to_the_wire_minimum() {
        // A floor below 16 can only be met by a cap that already passed 16 when it is raised from
        // a lower one; here the cap 15 is lifted to floor 20, and floor 5 never fires on 15.
        let adapter = budgeted_adapter(ReasoningBudgetPolicy::Raise, 20);
        let (body, _) = built(&adapter, &with_max_tokens(PRO, 15)).unwrap();
        assert_eq!(body["max_output_tokens"], 20, "{body}");
        let low = budgeted_adapter(ReasoningBudgetPolicy::Raise, 5);
        let err = built(&low, &with_max_tokens(PRO, 4)).expect_err("4 raised to 5 is under 16");
        assert!(
            matches!(&err, LlmError::UnsupportedParameter { param, .. } if param == "max_output_tokens"),
            "{err:?}"
        );
    }

    #[test]
    fn refuse_names_the_cap_the_floor_and_the_key_before_any_body_is_built() {
        let adapter = budgeted_adapter(ReasoningBudgetPolicy::Refuse, 256);
        let err = built(&adapter, &with_max_tokens(PRO, 64)).expect_err("64 is below 256");
        let text = err.to_string();
        for needle in ["max_tokens", PRO, "64", "256", BUDGET_FLOOR_KEY] {
            assert!(text.contains(needle), "`{needle}` missing from: {text}");
        }
        assert!(matches!(
            err,
            LlmError::UnsupportedParameter { ref param, .. } if param == "max_tokens"
        ));
    }

    #[test]
    fn warn_and_ignore_send_the_cap_unchanged_and_record_nothing() {
        for policy in [ReasoningBudgetPolicy::Warn, ReasoningBudgetPolicy::Ignore] {
            let adapter = budgeted_adapter(policy, 256);
            let (body, notes) = built(&adapter, &with_max_tokens(PRO, 64)).unwrap();
            assert_eq!(body["max_output_tokens"], 64, "`{policy}`: {body}");
            assert!(notes.max_tokens_requested.is_none() && notes.max_tokens_effective.is_none());
        }
    }

    #[test]
    fn the_provider_level_budget_applies_when_the_model_sets_none() {
        let mut config = OpenAIConfig::new("sk-test-key".to_string(), OPENAI_DEFAULT_MODEL.into())
            .with_reasoning_budget(ReasoningBudget::new(
                Some(ReasoningBudgetPolicy::Raise),
                Some(512),
            ))
            .with_model_overrides(override_for(
                PRO,
                ModelOverride {
                    reasoning: Some(true),
                    ..ModelOverride::default()
                },
            ));
        config.base_url = "http://127.0.0.1:1".to_string();
        let adapter = OpenAIAdapter::new(config).expect("the test config builds an adapter");
        let (body, _) = built(&adapter, &with_max_tokens(PRO, 64)).unwrap();
        assert_eq!(body["max_output_tokens"], 512, "{body}");
    }

    #[test]
    fn a_max_tokens_above_the_profile_maximum_is_refused_by_the_shared_check() {
        let adapter = offline_adapter(override_for(
            PRO,
            ModelOverride {
                max_output_tokens: Some(100),
                ..ModelOverride::default()
            },
        ));

        let (body, _) = built(&adapter, &with_max_tokens(PRO, 100)).unwrap();
        assert_eq!(body["max_output_tokens"], 100);
        let err = built(&adapter, &with_max_tokens(PRO, 101)).expect_err("101 is above 100");
        assert!(matches!(err, LlmError::InvalidPrompt(_)), "{err:?}");
        assert!(err.to_string().contains("100"), "{err}");
    }

    /// FA-02, owner ruling 2026-12-10 (`66-SEED-PROBE.md` P-08, item 8): an id with no seeded row
    /// sends neither `temperature` nor `top_p` on the Responses wire unless its override sets the
    /// field, because the vendor refused both on every probed pro id.
    #[test]
    fn unprofiled_responses_sampling_is_masked_unless_the_override_sets_it() {
        // `gpt-5-pro` (the probe did not run it) has no seeded row: both explicit values are
        // omitted and recorded, never sent.
        let adapter = offline_adapter(BTreeMap::new());
        let (body, notes) = built(&adapter, &with_sampling(UNPROFILED_PRO, 0.5, 0.9)).unwrap();
        assert!(body.get("temperature").is_none(), "{body}");
        assert!(body.get("top_p").is_none(), "{body}");
        let omitted = notes.params_omitted.expect("the omissions are recorded");
        assert!(omitted.contains("temperature"), "{omitted}");
        assert!(omitted.contains("top_p"), "{omitted}");

        // Nothing set by the caller: nothing sent and nothing recorded.
        let (body, notes) = built(&adapter, &bare_request(UNPROFILED_PRO)).unwrap();
        assert!(body.get("temperature").is_none(), "{body}");
        assert!(body.get("top_p").is_none(), "{body}");
        assert_eq!(notes.params_omitted, None);

        // An override that sets `temperature` lifts the mask for it alone: a value inside the
        // range is sent, one outside it is omitted, and `top_p` stays masked.
        let adapter = offline_adapter(override_for(
            UNPROFILED_PRO,
            ModelOverride {
                temperature: Some(ParamSupport::Range(0.0, 1.0)),
                ..ModelOverride::default()
            },
        ));
        let (body, notes) = built(&adapter, &with_sampling(UNPROFILED_PRO, 0.5, 0.9)).unwrap();
        assert_eq!(body["temperature"], 0.5, "{body}");
        assert!(body.get("top_p").is_none(), "{body}");
        let omitted = notes.params_omitted.expect("top_p is recorded");
        assert!(omitted.contains("top_p"), "{omitted}");
        assert!(!omitted.contains("temperature"), "{omitted}");
        let (body, notes) = built(&adapter, &with_sampling(UNPROFILED_PRO, 1.5, 0.9)).unwrap();
        assert!(body.get("temperature").is_none(), "{body}");
        assert!(notes.params_omitted.is_some());

        // An override that sets `top_p` lifts the mask for it alone.
        let adapter = offline_adapter(override_for(
            UNPROFILED_PRO,
            ModelOverride {
                top_p: Some(ParamSupport::Range(0.0, 1.0)),
                ..ModelOverride::default()
            },
        ));
        let (body, notes) = built(&adapter, &with_sampling(UNPROFILED_PRO, 0.5, 0.9)).unwrap();
        assert!(body.get("temperature").is_none(), "{body}");
        assert!(
            body["top_p"]
                .as_f64()
                .is_some_and(|v| (v - 0.9).abs() < 1e-6),
            "{body}"
        );
        let omitted = notes.params_omitted.expect("temperature is recorded");
        assert!(omitted.contains("temperature"), "{omitted}");
        assert!(!omitted.contains("top_p"), "{omitted}");

        // An override that names the other fields only (here the maximum output) leaves both
        // sampling fields unset, so both stay masked.
        let adapter = offline_adapter(override_for(
            UNPROFILED_PRO,
            ModelOverride {
                max_output_tokens: Some(4096),
                ..ModelOverride::default()
            },
        ));
        let (body, _) = built(&adapter, &with_sampling(UNPROFILED_PRO, 0.5, 0.9)).unwrap();
        assert!(body.get("temperature").is_none(), "{body}");
        assert!(body.get("top_p").is_none(), "{body}");
    }

    /// The reported profile of an unprofiled Responses id agrees with the builder: both
    /// sampling fields read `NotSent`, and a seeded pro id still reads its own row.
    #[test]
    fn the_reported_profile_of_an_unprofiled_responses_id_carries_the_mask() {
        let adapter = offline_adapter(BTreeMap::new());
        let profile = responses_profile(&adapter, UNPROFILED_PRO);
        assert_eq!(profile.temperature, ParamSupport::NotSent);
        assert_eq!(profile.top_p, ParamSupport::NotSent);
        let seeded = responses_profile(&adapter, PRO);
        assert_eq!(seeded.temperature, ParamSupport::Fixed(1.0));
        assert_eq!(seeded.top_p, ParamSupport::NotSent);
    }

    #[test]
    fn a_seeded_chat_id_moved_to_the_responses_wire_keeps_its_seeded_sampling() {
        // `gpt-5.5` is seeded `temperature: Fixed(1.0)` and `top_p: NotSent`; moving it with
        // `wire: responses` changes the wire, not what the model admits.
        let adapter = offline_adapter(override_for(
            "gpt-5.5",
            ModelOverride {
                wire: Some(crate::registry::OpenAiWire::Responses),
                ..ModelOverride::default()
            },
        ));

        let (body, notes) = built(&adapter, &with_sampling("gpt-5.5", 0.5, 0.9)).unwrap();
        assert!(body.get("temperature").is_none(), "{body}");
        assert!(body.get("top_p").is_none(), "{body}");
        let omitted = notes.params_omitted.expect("both omissions are recorded");
        assert!(
            omitted.contains("temperature") && omitted.contains("top_p"),
            "{omitted}"
        );

        let (body, notes) = built(&adapter, &with_sampling("gpt-5.5", 1.0, 0.9)).unwrap();
        assert_eq!(body["temperature"], 1.0, "{body}");
        assert!(body.get("top_p").is_none(), "{body}");
        assert!(notes.params_omitted.is_some());
    }

    #[tokio::test]
    async fn a_vendor_400_refusing_a_sent_temperature_surfaces_once_and_is_never_re_sent() {
        let mut server = Server::new_async().await;
        let refusal = json!({"error": {
            "message": "Unsupported parameter: 'temperature' is not supported with this model.",
            "type": "invalid_request_error",
            "param": "temperature",
            "code": "unsupported_parameter"
        }})
        .to_string();
        let mock = server
            .mock("POST", "/responses")
            .with_status(400)
            .with_header("content-type", "application/json")
            .with_body(refusal)
            .expect(1)
            .create_async()
            .await;
        let mut config = OpenAIConfig::new("sk-test-key".to_string(), OPENAI_DEFAULT_MODEL.into());
        config.base_url = server.url();
        config.timeout_seconds = 5;
        config.max_retries = 3;
        let adapter = OpenAIAdapter::new(config).unwrap();

        let err = generate(&adapter, with_sampling(PRO, 0.5, 0.9))
            .await
            .expect_err("the vendor refused the request");

        mock.assert_async().await;
        assert!(!matches!(err, LlmError::PostSendFailure { .. }), "{err:?}");
        assert_eq!(
            err.transience(),
            paladin_core::platform::container::transience::Transience::Permanent,
            "{err:?}"
        );
        assert!(!err.to_string().contains("sk-test-key"));
    }

    #[test]
    fn a_stop_list_is_omitted_and_recorded() {
        let adapter = offline_adapter(BTreeMap::new());
        let mut request = bare_request(PRO);
        request.prompt.entity.data.parameters.stop_sequences = Some(vec!["END".to_string()]);

        let (body, notes) = built(&adapter, &request).unwrap();

        assert!(body.get("stop").is_none(), "{body}");
        let omitted = notes.params_omitted.expect("the stop omission is recorded");
        assert!(omitted.contains("stop"), "{omitted}");
    }

    #[test]
    fn a_seeded_pro_id_sends_only_the_probed_sampling() {
        // 66-SEED-PROBE.md P-08: only `temperature` 1.00 was accepted and `top_p` was refused, on
        // all three probed pro ids. The seeded row (`Fixed(1.0)`, `NotSent`) therefore omits a
        // caller's 0.5 and 0.9 and records both, where an unprofiled id would send them.
        let adapter = offline_adapter(BTreeMap::new());
        for model in [PRO, "gpt-5.4-pro", "gpt-5.2-pro"] {
            let (body, notes) = built(&adapter, &with_sampling(model, 0.5, 0.9)).unwrap();
            assert!(body.get("temperature").is_none(), "{model}: {body}");
            assert!(body.get("top_p").is_none(), "{model}: {body}");
            let omitted = notes.params_omitted.expect("the omissions are recorded");
            assert!(omitted.contains("temperature"), "{model}: {omitted}");
            assert!(omitted.contains("top_p"), "{model}: {omitted}");

            // The framework's own defaults (`temperature` 0.7, `top_p` 1.0) are omitted and
            // recorded too: the probe shows the vendor refuses both on these ids.
            let defaults = LlmRequest::new(
                model,
                PromptItem::new(PromptType::User(UserPrompt {
                    query: "Hello".to_string(),
                    context: None,
                }))
                .expect("a user prompt must build"),
            );
            let (body, notes) = built(&adapter, &defaults).unwrap();
            assert!(body.get("temperature").is_none(), "{model}: {body}");
            assert!(body.get("top_p").is_none(), "{model}: {body}");
            assert!(notes.params_omitted.is_some(), "{model}");

            // The one measured value is sent as asked.
            let mut request = bare_request(model);
            request.prompt.entity.data.parameters.temperature = Some(1.0);
            let (body, notes) = built(&adapter, &request).unwrap();
            assert_eq!(body["temperature"], 1.0, "{model}: {body}");
            assert_eq!(notes.params_omitted, None, "{model}");
        }
    }

    #[test]
    fn a_seeded_pro_id_admits_only_the_probed_efforts() {
        // 66-SEED-PROBE.md P-05: `medium`, `high` and `xhigh` answered 200; `none`, `minimal`,
        // `low` and `max` answered 400 `unsupported_value`.
        let adapter = offline_adapter(BTreeMap::new());
        for model in [PRO, "gpt-5.4-pro", "gpt-5.2-pro"] {
            for (effort, wire) in [
                (ReasoningEffort::Medium, "medium"),
                (ReasoningEffort::High, "high"),
                (ReasoningEffort::XHigh, "xhigh"),
            ] {
                let (body, _) =
                    built(&adapter, &bare_request(model).with_reasoning(effort)).unwrap();
                assert_eq!(body["reasoning"]["effort"], wire, "{model}: {body}");
            }
            for effort in [
                ReasoningEffort::Off,
                ReasoningEffort::Minimal,
                ReasoningEffort::Low,
                ReasoningEffort::Max,
            ] {
                let err = built(&adapter, &bare_request(model).with_reasoning(effort))
                    .expect_err("a level the probe saw refused is refused before HTTP");
                assert!(
                    matches!(err, LlmError::UnsupportedParameter { .. }),
                    "{model} {effort:?}: {err:?}"
                );
            }
        }
    }

    #[test]
    fn an_explicit_effort_on_an_unprofiled_pro_id_is_refused_before_http() {
        let adapter = offline_adapter(BTreeMap::new());
        let request = bare_request(UNPROFILED_PRO).with_reasoning(ReasoningEffort::High);

        let err = built(&adapter, &request).expect_err("exact-or-refuse (ADR-0062)");

        assert!(
            matches!(err, LlmError::UnsupportedParameter { .. }),
            "{err:?}"
        );
    }

    #[test]
    fn an_override_effort_reaches_the_body_with_the_chat_spelling() {
        let adapter = offline_adapter(override_for(
            PRO,
            ModelOverride {
                effort: Some(EffortSupport::Supported(EffortLevels::new([
                    ReasoningEffort::Low,
                    ReasoningEffort::High,
                ]))),
                ..ModelOverride::default()
            },
        ));
        let request = bare_request(PRO).with_reasoning(ReasoningEffort::High);

        let (body, notes) = built(&adapter, &request).unwrap();

        assert_eq!(body["reasoning"]["effort"], "high", "{body}");
        assert_eq!(notes.reasoning_requested.as_deref(), Some("high"));
        assert_eq!(notes.reasoning_effective.as_deref(), Some("high"));
    }

    // ---- Task 3: reasoning summary, roles, and the absence of wire-level tools ----

    fn summary_override(summary: Option<ReasoningSummary>, effort: bool) -> ModelOverride {
        ModelOverride {
            reasoning_summary: summary,
            effort: effort.then(|| {
                EffortSupport::Supported(EffortLevels::new([
                    ReasoningEffort::Low,
                    ReasoningEffort::High,
                ]))
            }),
            ..ModelOverride::default()
        }
    }

    #[test]
    fn a_configured_summary_reaches_the_body_beside_the_effort() {
        for (level, spelling) in [
            (ReasoningSummary::Auto, "auto"),
            (ReasoningSummary::Concise, "concise"),
            (ReasoningSummary::Detailed, "detailed"),
        ] {
            let adapter = offline_adapter(override_for(PRO, summary_override(Some(level), true)));
            let request = bare_request(PRO).with_reasoning(ReasoningEffort::High);
            let (body, _) = built(&adapter, &request).unwrap();
            assert_eq!(body["reasoning"]["summary"], spelling, "{body}");
            assert_eq!(body["reasoning"]["effort"], "high", "{body}");
        }
    }

    #[test]
    fn a_summary_with_no_effort_sends_only_the_summary() {
        let adapter = offline_adapter(override_for(
            PRO,
            summary_override(Some(ReasoningSummary::Concise), false),
        ));
        let (body, _) = built(&adapter, &bare_request(PRO)).unwrap();
        assert_eq!(body["reasoning"], json!({"summary": "concise"}), "{body}");
    }

    #[test]
    fn an_effort_with_no_summary_sends_no_summary_key() {
        let adapter = offline_adapter(override_for(PRO, summary_override(None, true)));
        let request = bare_request(PRO).with_reasoning(ReasoningEffort::Low);
        let (body, _) = built(&adapter, &request).unwrap();
        assert_eq!(body["reasoning"], json!({"effort": "low"}), "{body}");
    }

    #[test]
    fn neither_effort_nor_summary_sends_no_reasoning_key() {
        let adapter = offline_adapter(BTreeMap::new());
        let (body, _) = built(&adapter, &bare_request(PRO)).unwrap();
        assert!(body.get("reasoning").is_none(), "{body}");
    }

    #[test]
    fn a_summary_belongs_to_its_own_model_only() {
        let adapter = offline_adapter(override_for(
            PRO,
            summary_override(Some(ReasoningSummary::Detailed), false),
        ));
        let (body, _) = built(&adapter, &bare_request("gpt-5.4-pro")).unwrap();
        assert!(body.get("reasoning").is_none(), "{body}");
    }

    fn text_request(role: PromptRole) -> LlmRequest {
        let mut request = bare_request(PRO);
        request.prompt = PromptItem::new(PromptType::Text(TextPrompt {
            content: "turn text".to_string(),
            role,
        }))
        .expect("a text prompt must build");
        request.prompt.entity.data.parameters.max_tokens = None;
        request
    }

    #[test]
    fn system_user_and_assistant_roles_reach_input_unchanged() {
        let adapter = offline_adapter(BTreeMap::new());
        for (role, name) in [
            (PromptRole::System, "system"),
            (PromptRole::User, "user"),
            (PromptRole::Assistant, "assistant"),
        ] {
            let (body, _) = built(&adapter, &text_request(role)).unwrap();
            assert_eq!(body["input"][0]["role"], name, "{body}");
            assert_eq!(body["input"][0]["content"], "turn text", "{body}");
        }
    }

    #[test]
    fn a_function_role_turn_is_refused_before_http_naming_the_role() {
        let adapter = offline_adapter(BTreeMap::new());

        let err = built(&adapter, &text_request(PromptRole::Function))
            .expect_err("the Responses input does not take the chat `function` role");
        match &err {
            LlmError::InvalidPrompt(message) => {
                assert!(message.contains("function"), "{message}");
                assert!(message.contains(PRO), "{message}");
            }
            other => panic!("expected InvalidPrompt, got {other:?}"),
        }

        let mut function_prompt = bare_request(PRO);
        function_prompt.prompt = PromptItem::new(PromptType::Function(FunctionPrompt {
            function_name: "lookup".to_string(),
            arguments: BTreeMap::new(),
            description: None,
        }))
        .expect("a function prompt must build");
        let err = built(&adapter, &function_prompt).expect_err("a function prompt is refused too");
        assert!(matches!(err, LlmError::InvalidPrompt(_)), "{err:?}");
    }

    const FORBIDDEN_KEYS: [&str; 9] = [
        "tools",
        "tool_choice",
        "parallel_tool_calls",
        "function_call",
        "previous_response_id",
        "conversation",
        "background",
        "stream_options",
        "stop",
    ];

    #[test]
    fn no_body_this_builder_produces_carries_a_forbidden_key() {
        let schema = ResponseFormat::JsonSchema {
            name: "n".to_string(),
            schema: json!({"type": "object"}),
            strict: true,
        };
        let adapter = offline_adapter(override_for(
            PRO,
            summary_override(Some(ReasoningSummary::Auto), true),
        ));
        let mut stopping = bare_request(PRO);
        stopping.prompt.entity.data.parameters.stop_sequences = Some(vec!["END".to_string()]);

        let requests = [
            bare_request(PRO),
            bare_request(PRO).with_response_format(ResponseFormat::JsonObject),
            bare_request(PRO).with_response_format(schema),
            bare_request(PRO).with_reasoning(ReasoningEffort::High),
            with_sampling(PRO, 0.5, 0.9),
            with_max_tokens(PRO, 64),
            stopping,
        ];
        for stream in [false, true] {
            for request in &requests {
                let (body, _) = build(&adapter, request, stream).unwrap();
                let body = serde_json::to_value(&body).unwrap();
                for key in FORBIDDEN_KEYS {
                    assert!(
                        body.get(key).is_none(),
                        "{key} must never reach a Responses body (stream = {stream}): {body}"
                    );
                }
                assert_eq!(body["store"], false, "{body}");
                assert_eq!(body["stream"], stream, "{body}");
            }
        }
    }

    #[tokio::test]
    async fn the_body_on_the_wire_carries_no_forbidden_key() {
        let mut server = Server::new_async().await;
        let (mock, captured) = capturing_mock(&mut server, "hi", 1).await;
        let adapter = adapter_at(&server.url());

        generate(&adapter, with_sampling(PRO, 0.5, 0.9))
            .await
            .unwrap();

        mock.assert_async().await;
        let body = sent_body(&captured);
        for key in FORBIDDEN_KEYS {
            assert!(body.get(key).is_none(), "{key} reached the wire: {body}");
        }
    }

    #[test]
    fn a_responses_model_reports_no_tool_or_function_calling() {
        let adapter = offline_adapter(BTreeMap::new());

        let capabilities = adapter.get_capabilities();
        assert!(!capabilities.supports_tool_calling);
        assert!(!capabilities.supports_function_calling);
        // The profile has no tool field at all; reading it must still work for a pro id.
        assert!(adapter.model_profile(PRO).is_some());
    }

    #[test]
    fn an_arsenal_is_never_a_reason_to_refuse_the_request() {
        // Arsenal tools travel as prompt text (ADR-0042, D-18): a prompt that carries a tool
        // envelope is an ordinary user turn, and the body has nowhere to put a tool definition.
        let adapter = offline_adapter(BTreeMap::new());
        let mut request = bare_request(PRO);
        request.prompt = PromptItem::new(PromptType::User(UserPrompt {
            query: "Use the tool.\n<tool_call>{\"name\": \"search\"}</tool_call>".to_string(),
            context: None,
        }))
        .expect("a user prompt must build");
        request.prompt.entity.data.parameters.max_tokens = None;

        let (body, _) = built(&adapter, &request).unwrap();

        assert!(
            body["input"][0]["content"]
                .as_str()
                .unwrap()
                .contains("tool_call")
        );
        assert!(body.get("tools").is_none(), "{body}");
    }
}
