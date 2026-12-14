//! OpenAI GPT adapter.
//!
//! Implements [`LlmPort`] for the OpenAI Chat Completions API.
//! Supports GPT-3.5-Turbo, GPT-4, GPT-4o, and other compatible models.

use async_trait::async_trait;
use futures::{Stream, StreamExt};
use paladin_core::platform::container::content::{ContentItem, ContentType};
use paladin_core::platform::container::prompt::{PromptItem, PromptRole, PromptType};
use paladin_ports::output::llm_port::{
    FinishReason, LlmError, LlmPort, LlmRequest, LlmResponse, ModelProfile, ParamSupport,
    ProviderCapabilities, ResponseFormat, StopSupport, StreamingResponse, TokenUsage,
};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::env;
use std::pin::Pin;
use std::sync::Mutex;
use std::time::Duration;

use crate::reasoning::{self, SubstitutionLog, WireCaps, mask_effort};
use crate::reasoning_budget::{self, BudgetLog, BudgetVerdict, ReasoningBudget};
use crate::redaction::RedactedKey;
use crate::registry::{
    DEFAULT_MAX_RETRIES, ModelOverride, ModelRegistry, config_knob_builders, is_http_url, seeded,
};
use crate::response_guards::{CompletionFacts, StreamCompletion, bill, classify_completion};
use crate::sampling::{self, FormatLog, OmissionLog, RequestNotes};
use crate::sse::SseLines;
use crate::usage_reconcile::{USAGE_UNRECONCILED_METADATA_KEY, UsageLog};
use paladin_ports::output::llm_port::{ReasoningEffort, ReasoningFallback};
use paladin_ports::output::model_profile::ResolvedEffort;
use paladin_ports::output::rate_limit_hints::RateLimitHints;

use super::http::{
    authed_post, map_chat_status_error, map_status_error, run_with_retries,
    snapshot_rate_limit_hints,
};
use super::responses;
use super::wire::{chat_timeout_override, wire_for};
use crate::registry::OpenAiWire;

/// The provider name this adapter reports through [`LlmPort::get_provider_name`]
/// and stamps on every [`LlmError::ProviderError`] it emits.
pub(super) const OPENAI_PROVIDER: &str = "openai";

/// The `max_tokens` [`OpenAIConfig::new`] and [`OpenAIConfig::from_env`] configure: a compiled
/// default, not a fabricated sampling value (ADR-0061 permits a documented configuration
/// default). It is the cap OpenAI users have always had, now the documented
/// [`OpenAIConfig::max_tokens`] knob (D-13). The effective value is checked against the model's
/// profiled maximum output like any other.
///
/// Paladin calls the knob `max_tokens`; the OpenAI wire key is `max_completion_tokens` for every
/// model (owner decision 2026-10-17, G-50-5b, UAT test 5). Acceptance of that key was measured
/// for `gpt-5.4-nano` and `gpt-4o-mini` (2026-10-15) and for the 17 further ids seeded on
/// 2026-10-20 (`registry/seeded.rs`); no other OpenAI id has been measured.
pub(crate) const OPENAI_DEFAULT_MAX_TOKENS: u32 = 4096;

/// The default model an [`OpenAIConfig`] names when the caller states none:
/// [`OpenAIConfig::from_env`], and the layered path when neither the model argument nor the
/// block names one.
///
/// `gpt-5.4-nano` is the provider default the Phase 50 plan 50-17 probe chose and the operator
/// kept (Phase 50 D-08, Phase 50.1 D-17). It is a label for the adapter's default model only:
/// each request's own `LlmRequest.model` still decides what is sent, and this value changes no
/// adapter-wide limit (the context window stays [`OpenAIConfig::context_window`] or 128,000).
pub const OPENAI_DEFAULT_MODEL: &str = "gpt-5.4-nano";

/// The endpoint [`OpenAIConfig::new`], [`OpenAIConfig::from_env`] (when `OPENAI_BASE_URL` is
/// unset) and the layered path use: the OpenAI API. Replace it with
/// [`OpenAIConfig::with_base_url`].
pub const OPENAI_DEFAULT_BASE_URL: &str = "https://api.openai.com/v1";

/// The most stop sequences the OpenAI chat-completions API accepts (`stop` is an array with
/// `maxItems: 4` in the openai-openapi specification). A longer list is omitted and recorded,
/// never truncated (ADR-0061 (a)).
const OPENAI_MAX_STOP_SEQUENCES: u32 = 4;

/// Configuration for the OpenAI adapter.
///
/// Marked `#[non_exhaustive]` (owner decision, Phase 50 plan 50-08, option-a): build one with
/// [`OpenAIConfig::new`] or [`OpenAIConfig::from_env`] and set fields or call the `with_*`
/// builders, so a later field is not another break for callers.
#[derive(Clone)]
#[non_exhaustive]
pub struct OpenAIConfig {
    /// OpenAI API key.
    pub api_key: String,
    /// Base URL for the API ([`OPENAI_DEFAULT_BASE_URL`] unless replaced with
    /// [`with_base_url`](Self::with_base_url) or `OPENAI_BASE_URL`).
    pub base_url: String,
    /// The adapter's default model: what [`OpenAIConfig::new`] was given, what
    /// [`OpenAIConfig::from_env`] sets ([`OPENAI_DEFAULT_MODEL`]), or what
    /// `LlmProviderFactory::create_from_config` resolved. Each request's own model decides
    /// what is sent on the wire, and this field changes no adapter-wide limit: the context
    /// window stays [`context_window`](Self::context_window) or the compiled 128,000.
    pub model: String,
    /// Optional organisation ID.
    pub organization: Option<String>,
    /// Request timeout in seconds (default: 300).
    pub timeout_seconds: u64,
    /// Maximum retry attempts (default: 3).
    pub max_retries: u32,
    /// Default output budget (`max_tokens`) sent when a request sets none. [`OpenAIConfig::new`]
    /// and [`OpenAIConfig::from_env`] set `Some(4096)`, the cap this adapter has always sent;
    /// `None` sends no output-cap key. The value is checked against the model's profiled
    /// maximum output exactly as a request's own `max_tokens` is (ADR-0061 (i)): above it, the
    /// request is refused before any HTTP call.
    ///
    /// Paladin names the knob `max_tokens`; on the wire the adapter sends it as
    /// `max_completion_tokens` for every model (owner decision 2026-10-17, G-50-5b), the key
    /// `gpt-5.4-nano` requires. Acceptance of that key was measured for `gpt-5.4-nano` and
    /// `gpt-4o-mini` (2026-10-15) and for the 17 further ids seeded on 2026-10-20; a server
    /// behind `base_url` that accepts only the old `max_tokens` key belongs on the
    /// `openai-compatible` preset instead.
    pub max_tokens: Option<u32>,
    /// Adapter-wide context window in tokens, the operator's statement for every model. `None`
    /// (the default) keeps the compiled windows. When set it replaces the adapter's declared
    /// window, the fallback profile's window and every seeded model's window; a
    /// `context_window` in [`model_overrides`](Self::model_overrides) still wins for that model.
    /// Construction fails when it is below a model's maximum output.
    pub context_window: Option<u32>,
    /// Per-model overrides (D-06), keyed by exact model id and laid over each model's seeded
    /// entry field by field. Empty by default. Validated at construction; an invalid override
    /// fails it with an error naming the provider and the model.
    pub model_overrides: BTreeMap<String, ModelOverride>,
    /// The provider-level default reasoning effort (Phase 51, D-00e): sent for a request that
    /// sets none of its own, resolved per request against that request's own model. A request's
    /// (or an agent's) own effort always wins. `None` (the default, and the only compiled-in
    /// value, D-00i) sends nothing. Set it only where every model this provider serves supports
    /// it, or those requests are refused before any HTTP call naming this setting.
    /// Set with [`with_reasoning_effort`](Self::with_reasoning_effort).
    pub reasoning_effort: Option<ReasoningEffort>,
    /// The provider-level default fallback (Phase 51, D-05) applied when the effort in force is
    /// not one the request's model accepts; a request's own fallback wins. `None` (the default)
    /// means refuse. Set with [`with_reasoning_fallback`](Self::with_reasoning_fallback).
    pub reasoning_fallback: Option<ReasoningFallback>,
    /// The provider-level reasoning-budget policy and floor (Phase 67, REASON-08, D-02): YAML keys
    /// `llm.openai.reasoning_budget_policy` and `llm.openai.reasoning_budget_floor`. A per-model
    /// value in [`model_overrides`](Self::model_overrides) wins over it, field by field. Paladin ships
    /// no floor (D-01), so the default is inert: nothing fires until an operator sets a floor. Set
    /// with [`with_reasoning_budget`](Self::with_reasoning_budget).
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin_llm::openai::adapter::{OPENAI_DEFAULT_MODEL, OpenAIConfig};
    /// use paladin_llm::reasoning_budget::{ReasoningBudget, ReasoningBudgetPolicy};
    ///
    /// let budget = ReasoningBudget::new(Some(ReasoningBudgetPolicy::Refuse), Some(2048));
    /// let config = OpenAIConfig::new("sk-example".to_string(), OPENAI_DEFAULT_MODEL.to_string())
    ///     .with_reasoning_budget(budget);
    /// assert_eq!(config.reasoning_budget, budget);
    /// ```
    pub reasoning_budget: ReasoningBudget,
}

/// Prints every field except the API key, which is shown as `<redacted>` (D-00a): the key is a
/// public `String`, so a derived `Debug` would put it into any log line or panic message that
/// formats the config.
impl std::fmt::Debug for OpenAIConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenAIConfig")
            .field("api_key", &RedactedKey(&self.api_key))
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("organization", &self.organization)
            .field("timeout_seconds", &self.timeout_seconds)
            .field("max_retries", &self.max_retries)
            .field("max_tokens", &self.max_tokens)
            .field("context_window", &self.context_window)
            .field("model_overrides", &self.model_overrides)
            .field("reasoning_effort", &self.reasoning_effort)
            .field("reasoning_fallback", &self.reasoning_fallback)
            .field("reasoning_budget", &self.reasoning_budget)
            .finish()
    }
}

config_knob_builders!(OpenAIConfig, organization);

impl OpenAIConfig {
    /// Load configuration from environment variables.
    ///
    /// Required:
    /// - `OPENAI_API_KEY`
    ///
    /// Optional:
    /// - `OPENAI_BASE_URL` (default: `https://api.openai.com/v1`)
    /// - `OPENAI_ORGANIZATION`
    /// - `OPENAI_TIMEOUT_SECONDS` (default: 300)
    /// - `OPENAI_MAX_RETRIES` (default: 3)
    ///
    /// [`model`](Self::model) is the compiled default, [`OPENAI_DEFAULT_MODEL`]; no variable
    /// names it.
    pub fn from_env() -> Result<Self, String> {
        let api_key = env::var("OPENAI_API_KEY")
            .map_err(|_| "OPENAI_API_KEY environment variable not set")?;

        let base_url =
            env::var("OPENAI_BASE_URL").unwrap_or_else(|_| OPENAI_DEFAULT_BASE_URL.to_string());

        let organization = env::var("OPENAI_ORGANIZATION").ok();

        let timeout_seconds = env::var("OPENAI_TIMEOUT_SECONDS")
            .unwrap_or_else(|_| "300".to_string())
            .parse()
            .map_err(|_| "Invalid OPENAI_TIMEOUT_SECONDS value")?;

        let max_retries = env::var("OPENAI_MAX_RETRIES")
            .unwrap_or_else(|_| "3".to_string())
            .parse()
            .map_err(|_| "Invalid OPENAI_MAX_RETRIES value")?;

        Ok(Self {
            api_key,
            base_url,
            model: OPENAI_DEFAULT_MODEL.to_string(),
            organization,
            timeout_seconds,
            max_retries,
            max_tokens: Some(OPENAI_DEFAULT_MAX_TOKENS),
            context_window: None,
            model_overrides: BTreeMap::new(),
            reasoning_effort: None,
            reasoning_fallback: None,
            reasoning_budget: ReasoningBudget::default(),
        })
    }

    /// Create a configuration from an OpenAI API key and the adapter's default model.
    ///
    /// `api_key` is the OpenAI key, never a URL: the endpoint is [`OPENAI_DEFAULT_BASE_URL`]
    /// (replace it with [`with_base_url`](Self::with_base_url)). `model` is the adapter's
    /// default model, stored in [`model`](Self::model); each request's own model still decides
    /// what is sent, and the value changes no adapter-wide limit. The timeout is 300 s,
    /// `max_tokens` is `Some(4096)` and the retry budget is the shared default; set any of them
    /// with the `with_*` builders.
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin_llm::openai::adapter::{
    ///     OPENAI_DEFAULT_BASE_URL, OPENAI_DEFAULT_MODEL, OpenAIConfig,
    /// };
    ///
    /// let config = OpenAIConfig::new("sk-example".to_string(), OPENAI_DEFAULT_MODEL.to_string())
    ///     .with_timeout_seconds(60);
    /// assert_eq!(config.model, OPENAI_DEFAULT_MODEL);
    /// assert_eq!(config.base_url, OPENAI_DEFAULT_BASE_URL);
    /// assert_eq!(config.timeout_seconds, 60);
    /// assert_eq!(config.max_tokens, Some(4096));
    /// ```
    pub fn new(api_key: String, model: String) -> Self {
        Self {
            api_key,
            base_url: OPENAI_DEFAULT_BASE_URL.to_string(),
            model,
            organization: None,
            timeout_seconds: 300,
            max_retries: DEFAULT_MAX_RETRIES,
            max_tokens: Some(OPENAI_DEFAULT_MAX_TOKENS),
            context_window: None,
            model_overrides: BTreeMap::new(),
            reasoning_effort: None,
            reasoning_fallback: None,
            reasoning_budget: ReasoningBudget::default(),
        }
    }

    /// Validate the configuration fields.
    pub fn validate(&self) -> Result<(), String> {
        if self.api_key.is_empty() {
            return Err("API key cannot be empty".to_string());
        }
        if self.base_url.is_empty() {
            return Err("Base URL cannot be empty".to_string());
        }
        if !is_http_url(&self.base_url) {
            return Err("Base URL must start with http:// or https://".to_string());
        }
        if self.model.is_empty() {
            return Err("Model name cannot be empty".to_string());
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Internal API structures
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
struct OpenAIRequest {
    model: String,
    messages: Vec<OpenAIMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    /// The output-token cap. Paladin calls it `max_tokens` (the field, [`OpenAIConfig::max_tokens`]
    /// and `PromptParameters::max_tokens` keep that name); on the wire it is
    /// `max_completion_tokens` for every OpenAI model, because `gpt-5.4-nano` rejects
    /// `max_tokens` with HTTP 400 `unsupported_parameter` (owner decision 2026-10-17, G-50-5b,
    /// option (a)). Acceptance of the new key was measured for `gpt-5.4-nano` and `gpt-4o-mini`
    /// (2026-10-15) and for the 17 further ids seeded on 2026-10-20; there is deliberately no
    /// per-model switch.
    #[serde(
        rename = "max_completion_tokens",
        skip_serializing_if = "Option::is_none"
    )]
    max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    top_p: Option<f32>,
    /// The caller's stop sequences, in declared order with duplicates kept, when the model's
    /// profile admits their count (ADR-0061 (a), D-11a). Absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    stop: Option<Vec<String>>,
    stream: bool,
    /// `LlmRequest.response_format` on the wire (RT-FR-17, D-28). Omitted
    /// entirely when the caller sets no hint, keeping the body byte
    /// -identical to a pre-0.10 request (X-03).
    #[serde(skip_serializing_if = "Option::is_none")]
    response_format: Option<OpenAIResponseFormat>,
    /// Requests the trailing `usage` frame on a streaming call (D-13/D-15).
    /// `Some({"include_usage": true})` on every streaming request; omitted
    /// entirely on a non-streaming one, keeping that body byte-identical to
    /// a pre-0.10 request (X-03).
    #[serde(skip_serializing_if = "Option::is_none")]
    stream_options: Option<OpenAIStreamOptions>,
    /// `LlmRequest.reasoning` as a listed level (`minimal` ... `xhigh`), or `none` for `Off`, on
    /// the wire as the top-level `reasoning_effort` (Phase 51, D-00f). Omitted entirely when no
    /// effort is set and for `Auto` (the vendor's own default needs no field), keeping an unset
    /// request's body byte-identical (D-00i). Placed last so the existing field order is
    /// untouched.
    #[serde(skip_serializing_if = "Option::is_none")]
    reasoning_effort: Option<&'static str>,
}

/// What OpenAI Chat Completions' request body can carry of a profile's effort data (Phase 51,
/// D-00f): a listed level and `off` (spelled `none`) through `reasoning_effort`, and `auto` as the
/// absence of the field. It has no field for a reasoning-token budget, so a budget is masked out
/// of the profile this adapter reports and is never sent.
///
/// Confirmed against the dated probe (plan 51-12, D-04; owner decision of 2026-10-22 at plan
/// 51-11's checkpoint): `51-EFFORT-PROBE.md`'s verdict table marks OpenAI's `top_level_effort`
/// confirmed (the invalid value drew 400 on 17 of 17 models, so the field is parsed; the highest
/// accepted level reports more reasoning tokens than the lowest on 14 of 17). The documented
/// capabilities therefore stand; they are not `WireCaps::NONE`.
const OPENAI_REASONING_WIRE: WireCaps = WireCaps {
    levels: true,
    off: true,
    auto: true,
    budget: false,
};

/// Turn an admitted effort into OpenAI's single `reasoning_effort` value.
///
/// A level is its own spelling, an on-wire `Off` is `none`, and `Auto` is no field at all (the
/// vendor's default depth). An effort this wire cannot carry is refused; profile masking and
/// `admit` already stop those, so this is the last line of defence and can never put an
/// unrequested value on the wire.
///
/// # Errors
///
/// [`LlmError::UnsupportedParameter`] for an effort with no wire form here (a budget).
pub(super) fn map_reasoning(
    model: &str,
    resolved: &ResolvedEffort,
) -> Result<Option<&'static str>, LlmError> {
    if !resolved.on_wire {
        return Ok(None);
    }
    if let Some(level) = reasoning::level_spelling(resolved.effective) {
        return Ok(Some(level));
    }
    match resolved.effective {
        ReasoningEffort::Off => Ok(Some("none")),
        ReasoningEffort::Auto => Ok(None),
        other => Err(LlmError::unsupported_parameter(
            "reasoning_effort",
            other.to_string(),
            OPENAI_PROVIDER,
            model,
            "this adapter has no wire form for that effort",
        )),
    }
}

/// `OpenAIRequest.stream_options`'s only shape this adapter sends (D-15).
#[derive(Debug, Serialize)]
struct OpenAIStreamOptions {
    include_usage: bool,
}

/// OpenAI's own two native JSON-mode wire shapes (RT-FR-17, D-28).
///
/// `{"type":"json_object"}` for [`ResponseFormat::JsonObject`], or
/// `{"type":"json_schema","json_schema":{"name":..,"schema":..,"strict":..}}`
/// for [`ResponseFormat::JsonSchema`] — OpenAI's documented `json_schema`
/// response-format shape.
#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum OpenAIResponseFormat {
    JsonObject,
    JsonSchema { json_schema: OpenAIJsonSchemaSpec },
}

#[derive(Debug, Serialize)]
struct OpenAIJsonSchemaSpec {
    name: String,
    schema: serde_json::Value,
    strict: bool,
}

/// Convert the provider-agnostic [`ResponseFormat`] hint into OpenAI's wire
/// shape.
///
/// `ResponseFormat` is `#[non_exhaustive]` (D-28), so a future variant this
/// match has not been taught degrades to the plain JSON-object form rather
/// than silently dropping the field — EDGE(RT-05/wire shape) requires
/// `response_format` is never omitted once the caller asked for JSON.
fn to_openai_response_format(format: &ResponseFormat) -> OpenAIResponseFormat {
    match format {
        ResponseFormat::JsonObject => OpenAIResponseFormat::JsonObject,
        ResponseFormat::JsonSchema {
            name,
            schema,
            strict,
        } => OpenAIResponseFormat::JsonSchema {
            json_schema: OpenAIJsonSchemaSpec {
                name: name.clone(),
                schema: schema.clone(),
                strict: *strict,
            },
        },
        _ => OpenAIResponseFormat::JsonObject,
    }
}

/// A message on the REQUEST path: always a role and a plain string.
///
/// `pub(super)` so the Responses wire (`openai/responses/`) reads the same converted turn the
/// chat builder does, rather than converting a prompt a second way.
#[derive(Debug, Serialize)]
pub(super) struct OpenAIMessage {
    pub(super) role: String,
    pub(super) content: String,
}

/// The assistant message on the RESPONSE path.
///
/// Distinct from [`OpenAIMessage`] because the two shapes differ: a response `content` may be
/// `null` or absent (a refusal carries `content: null` and a `refusal` string, and a tool call
/// carries no text), where a request `content` is always a string. Sharing one type made a
/// refusal a parse failure (D-09).
#[derive(Debug, Deserialize)]
struct OpenAIResponseMessage {
    #[allow(dead_code)]
    #[serde(default)]
    role: Option<String>,
    /// `null`, absent and `""` all mean "no text".
    #[serde(default)]
    content: Option<String>,
    /// The vendor's dedicated refusal text; `null` and absent mean the model did not refuse.
    #[serde(default)]
    refusal: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OpenAIResponse {
    #[allow(dead_code)]
    id: String,
    model: String,
    choices: Vec<OpenAIChoice>,
    usage: OpenAIUsage,
}

#[derive(Debug, Deserialize)]
struct OpenAIChoice {
    #[allow(dead_code)]
    index: u32,
    message: OpenAIResponseMessage,
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OpenAIUsage {
    prompt_tokens: u32,
    completion_tokens: u32,
    /// OpenAI's own reported total (G-50-5a). Parsed and handed to the
    /// reconciliation ([`crate::usage_reconcile`]), never copied:
    /// `TokenUsage::new` derives `total_tokens` as `prompt_tokens +
    /// completion_tokens` (D-02), and a disagreement is recorded under
    /// [`USAGE_UNRECONCILED_METADATA_KEY`]. `None` when the key is absent --
    /// a usage object without it still parses, and nothing is fabricated.
    #[serde(default)]
    total_tokens: Option<u32>,
    /// `prompt_tokens_details.cached_tokens` (D-20). Absent on a response
    /// that reports no cache split -- `None` in that case (D-03), never a
    /// fabricated `Some(0)`.
    #[serde(default)]
    prompt_tokens_details: Option<OpenAIPromptTokensDetails>,
    /// `completion_tokens_details.reasoning_tokens` (D-20).
    #[serde(default)]
    completion_tokens_details: Option<OpenAICompletionTokensDetails>,
}

/// `OpenAIUsage.prompt_tokens_details` (D-20).
#[derive(Debug, Deserialize)]
struct OpenAIPromptTokensDetails {
    #[serde(default)]
    cached_tokens: Option<u32>,
}

/// `OpenAIUsage.completion_tokens_details` (D-20).
#[derive(Debug, Deserialize)]
struct OpenAICompletionTokensDetails {
    #[serde(default)]
    reasoning_tokens: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct OpenAIStreamChunk {
    /// `#[serde(default)]` because the trailing empty-`choices` usage frame
    /// (D-14/D-15) is not guaranteed to repeat the stream's `id`.
    #[allow(dead_code)]
    #[serde(default)]
    id: String,
    choices: Vec<OpenAIStreamChoice>,
    /// Present only on the trailing empty-`choices` frame a
    /// `stream_options: {"include_usage": true}` request elicits (D-14/D-15).
    #[serde(default)]
    usage: Option<OpenAIUsage>,
}

#[derive(Debug, Deserialize)]
struct OpenAIStreamChoice {
    #[allow(dead_code)]
    index: u32,
    delta: OpenAIStreamDelta,
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OpenAIStreamDelta {
    #[allow(dead_code)]
    role: Option<String>,
    content: Option<String>,
    /// A fragment of the vendor's refusal text (D-09); `null` and absent mean none.
    #[serde(default)]
    refusal: Option<String>,
}

// ---------------------------------------------------------------------------
// Adapter
// ---------------------------------------------------------------------------

/// OpenAI LLM adapter implementing [`LlmPort`].
pub struct OpenAIAdapter {
    pub(crate) config: OpenAIConfig,
    pub(crate) client: Client,
    /// Resolves the request model to the profile that decides what reaches the wire (ADR-0061).
    pub(super) model_registry: ModelRegistry,
    /// Which (model, parameter) omissions this instance has already warned about.
    pub(super) omissions: OmissionLog,
    /// Which (model, adjustment) `response_format` changes this instance has already warned
    /// about. `pub(super)` so the Responses builder records its format adjustments in the same
    /// log, once per (model, adjustment) per instance.
    pub(super) format_log: FormatLog,
    /// Which (model, check) usage findings this instance has already warned about (G-50-5a).
    pub(super) usage_log: UsageLog,
    /// Which (model, requested, effective) effort substitutions this instance has already warned
    /// about (Phase 51, D-06).
    pub(super) substitutions: SubstitutionLog,
    /// Which (model, cap) reasoning-budget `warn` verdicts this instance has already logged
    /// (Phase 67, D-05); `raise` lines are never deduplicated.
    pub(super) budget_log: BudgetLog,
    /// The models this instance has already warned are running on the unmeasured built-in
    /// Responses timeout (Phase 66, D-02): one warning per model per instance.
    pub(super) responses_timeout_warned: Mutex<HashSet<String>>,
}

/// What this adapter's request builder carries today, stated once so [`OpenAIAdapter::new`]'s
/// adapter-wide fallback profile and [`LlmPort::get_capabilities`] cannot drift apart.
fn declared_capabilities(context_window: Option<u32>) -> ProviderCapabilities {
    ProviderCapabilities {
        supports_streaming: true,
        // `LlmRequest` carries no field through which a tool definition could
        // travel, and this adapter neither sends `tools` nor parses `tool_calls`
        // out of a response. The flag describes what this adapter does, not what
        // the vendor's API offers (WEB-03, D-14). This adapter's `generate()` also
        // hard-codes the absent function call in the response it builds, so the
        // function-calling flag describes what this adapter does rather than what
        // the vendor's API offers (WEB-03, D-12).
        supports_tool_calling: false,
        supports_function_calling: false,
        supports_vision: true,
        // The operator's adapter-wide window (PARITY-03) replaces the compiled 128,000.
        max_context_tokens: context_window.or(Some(128000)),
        supports_embeddings: true,
        supports_system_messages: true,
        temperature_range: Some((0.0, 1.0)),
    }
}

/// The adapter-wide fallback profile, derived from what this adapter's request builder sends
/// (ADR-0061, D-05): a field it sends maps to `Range`, a field it never sends maps to `NotSent`.
///
/// - `temperature`: `Range` over the declared `temperature_range`; `top_p`: `Range(0.0, 1.0)`.
/// - penalties: `NotSent` -- [`OpenAIRequest`] has no penalty field.
/// - `stop`: `Supported { max: Some(4) }` (the openai-openapi `maxItems: 4`).
/// - `json_object` and `json_schema`: both true -- this adapter sends both formats.
fn fallback_profile(context_window: Option<u32>) -> ModelProfile {
    let caps = declared_capabilities(context_window);
    let (low, high) = caps.temperature_range.unwrap_or((0.0, 1.0));
    let mut profile = ModelProfile::new()
        .with_temperature(ParamSupport::Range(low, high))
        .with_top_p(ParamSupport::Range(0.0, 1.0))
        .with_frequency_penalty(ParamSupport::NotSent)
        .with_presence_penalty(ParamSupport::NotSent)
        .with_stop_sequences(StopSupport::Supported {
            max: Some(OPENAI_MAX_STOP_SEQUENCES),
        })
        .with_json_object(true)
        .with_json_schema(true);
    if let Some(window) = caps.max_context_tokens {
        profile = profile.with_context_window(window);
    }
    profile
}

impl OpenAIAdapter {
    /// Create a new adapter from explicit configuration.
    pub fn new(config: OpenAIConfig) -> Result<Self, String> {
        config.validate()?;
        let client = Client::builder()
            .timeout(Duration::from_secs(config.timeout_seconds))
            // CR-02 (`25-REVIEW.md`): `OPENAI_BASE_URL` is
            // operator-configurable and every request carries the
            // `Authorization: Bearer` credential header. Refusing redirects
            // means a `3xx` from whatever host it resolves to can never
            // replay that header to a different, attacker-influenced host —
            // matches every `CompatEngine`-based preset and the bespoke
            // Gemini adapter (T-17-18/T-17-52). A refused redirect surfaces
            // via `Self::map_error`'s `300..=399` arm.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| format!("Failed to create HTTP client: {}", e))?;
        // PARITY-03: the operator's adapter-wide window, then the per-model overrides, are laid
        // over the seeded table; either one failing construction names the provider and model.
        let model_registry = ModelRegistry::new(
            OPENAI_PROVIDER,
            seeded::OPENAI,
            fallback_profile(config.context_window),
        )
        .with_context_window(config.context_window)
        .and_then(|registry| registry.with_overrides(config.model_overrides.clone()))
        .map_err(|e| format!("Invalid OpenAI configuration: {e}"))?;
        Ok(Self {
            config,
            client,
            // The dated OpenAI table (`seeded::OPENAI`, probed 2026-10-15 and 2026-10-20): each
            // measured model resolves to its own entry, every other model to the adapter-wide
            // fallback.
            model_registry,
            omissions: OmissionLog::new(),
            format_log: FormatLog::new(),
            usage_log: UsageLog::new(),
            substitutions: SubstitutionLog::new(),
            budget_log: BudgetLog::new(),
            responses_timeout_warned: Mutex::new(HashSet::new()),
        })
    }

    /// The request model's profile as this adapter's wire can honour it: the effort data has
    /// whatever OpenAI's body cannot carry removed ([`OPENAI_REASONING_WIRE`]), so a caller
    /// reading [`LlmPort::model_profile`] judges exactly what `build_request` will send.
    pub(super) fn wire_profile(&self, model: &str) -> ModelProfile {
        let mut profile = self.model_registry.profile(model);
        profile.effort = mask_effort(std::mem::take(&mut profile.effort), OPENAI_REASONING_WIRE);
        profile
    }

    /// The profile of `model` on the wire that will serve it: the Responses profile (no stop
    /// sequences) for a Responses-wire model, [`wire_profile`](Self::wire_profile) otherwise.
    /// What [`LlmPort::model_profile`] and [`LlmPort::check_reasoning`] judge, so both agree with
    /// the builder of the wire the call actually takes.
    fn profile_on_its_wire(&self, model: &str) -> ModelProfile {
        if wire_for(&self.config.model_overrides, model) == OpenAiWire::Responses {
            responses::request::responses_profile(self, model)
        } else {
            self.wire_profile(model)
        }
    }

    /// Build the outgoing request body for `request`, plus the notes the buffered path records
    /// on its response.
    ///
    /// What reaches the wire is decided by the request model's [`ModelProfile`] (ADR-0061, D-01):
    /// [`sampling::apply`] sends `temperature`, `top_p` and `stop` only when the caller set them
    /// **and** the profile admits them, so an unset parameter is absent from the body -- this
    /// adapter no longer invents a `temperature` of 0.7 or a `top_p` of 1.0 -- and a set but
    /// inadmissible one is omitted and recorded, never clamped or swapped. `max_tokens` keeps
    /// the configured [`OpenAIConfig::max_tokens`] (4096 from `new`/`from_env`, the cap this
    /// adapter has always sent) and the effective value is checked against the
    /// profile's maximum output before anything is sent. It reaches the wire as
    /// `max_completion_tokens` for every model (owner decision 2026-10-17, G-50-5b; measured
    /// accepted on `gpt-5.4-nano` and `gpt-4o-mini` on 2026-10-15 and on the 17 further seeded
    /// ids on 2026-10-20). The `response_format` follows the profile through
    /// [`sampling::apply_response_format`].
    ///
    /// Shared by [`LlmPort::generate`] and [`LlmPort::generate_stream`], so the two paths cannot
    /// drift.
    fn build_request(
        &self,
        request: &LlmRequest,
        stream: bool,
    ) -> Result<(OpenAIRequest, RequestNotes), LlmError> {
        let messages = self.convert_to_messages(&request.prompt, &request.attachments)?;
        let params = &request.prompt.entity.data.parameters;
        let profile = self.wire_profile(&request.model);

        // The caller's value, else the configured default (`Some(4096)` from `new`/`from_env`);
        // `None` sends no output-cap key. Either is held to the model's maximum output. The wire
        // name is `max_completion_tokens` (the `OpenAIRequest` field's serde rename).
        let max_tokens = params.max_tokens.or(self.config.max_tokens);

        // Phase 67 (REASON-08): the operator's reasoning floor is judged on the effective cap
        // before the profile's maximum is checked, so a `raise` is itself held to that maximum.
        // The provider-level statement is `OpenAIConfig::reasoning_budget`; a per-model value
        // overrides it field by field. With no floor in force nothing fires and the body, the
        // log and the metadata are unchanged.
        let model_budget = self
            .config
            .model_overrides
            .get(&request.model)
            .map_or_else(ReasoningBudget::default, |over| over.reasoning_budget());
        let budget = reasoning_budget::resolve(
            OPENAI_PROVIDER,
            &request.model,
            self.config.reasoning_budget,
            model_budget,
        );
        let mut max_tokens_requested = None;
        let mut max_tokens_effective = None;
        let max_tokens = match reasoning_budget::judge(
            &budget,
            OPENAI_PROVIDER,
            &request.model,
            &profile,
            max_tokens,
        )? {
            BudgetVerdict::Pass => max_tokens,
            BudgetVerdict::Warn { cap, floor } => {
                self.budget_log
                    .record_warn(OPENAI_PROVIDER, &request.model, cap, floor);
                max_tokens
            }
            BudgetVerdict::Raise {
                requested,
                effective,
            } => {
                self.budget_log
                    .record_raise(OPENAI_PROVIDER, &request.model, requested, effective);
                max_tokens_requested = Some(requested.to_string());
                max_tokens_effective = Some(effective.to_string());
                Some(effective)
            }
        };
        sampling::check_max_tokens(OPENAI_PROVIDER, &request.model, &profile, max_tokens)?;

        // Phase 51 (D-00f): an explicit effort is sent exactly or refused here, before any HTTP
        // call and before any retry loop -- never routed through the omit-and-log path below.
        // The request's own effort and fallback win; otherwise the provider-level default applies
        // (D-00e), judged here against this request's own model.
        let in_force = reasoning::in_force(
            OPENAI_PROVIDER,
            request.reasoning,
            request.reasoning_fallback,
            self.config.reasoning_effort,
            self.config.reasoning_fallback,
        );
        let resolved = reasoning::admit(
            OPENAI_PROVIDER,
            &request.model,
            &profile,
            in_force.effort,
            in_force.fallback,
            max_tokens,
            in_force.source_key.as_deref(),
            &self.substitutions,
        )?;
        let reasoning_effort = match &resolved {
            Some(resolved) => map_reasoning(&request.model, resolved)?,
            None => None,
        };

        let applied = sampling::apply(&profile, params);
        let params_omitted = self
            .omissions
            .record(OPENAI_PROVIDER, &request.model, &applied);

        let (effective_format, adjustment) =
            sampling::apply_response_format(&profile, request.response_format.as_ref());
        let format_adjusted = self
            .format_log
            .record(OPENAI_PROVIDER, &request.model, adjustment);

        let unprofiled_model = self
            .model_registry
            .note_unprofiled(&request.model)
            .then(|| request.model.clone());

        let body = OpenAIRequest {
            model: request.model.clone(),
            messages,
            temperature: applied.temperature,
            max_tokens,
            top_p: applied.top_p,
            stop: applied.stop,
            stream,
            response_format: effective_format.as_ref().map(to_openai_response_format),
            stream_options: stream.then_some(OpenAIStreamOptions {
                include_usage: true,
            }),
            reasoning_effort,
        };
        let notes = RequestNotes {
            params_omitted,
            format_adjusted,
            unprofiled_model,
            reasoning_requested: resolved.map(|r| r.requested.to_string()),
            reasoning_effective: resolved.map(|r| r.effective.to_string()),
            max_tokens_requested,
            max_tokens_effective,
        };
        Ok((body, notes))
    }

    /// Map a non-2xx OpenAI response to [`LlmError`] with no rate-limit headers.
    ///
    /// A thin wrapper over [`Self::map_error_with_hints`], kept so the status-mapping unit
    /// tests read the same as before PACE-01. Production paths call the hints variant.
    #[cfg(test)]
    fn map_error(&self, status: u16, body: &str) -> LlmError {
        self.map_error_with_hints(status, body, None)
    }

    /// Map a non-2xx OpenAI response to [`LlmError`], carrying the parsed rate-limit headers
    /// of a `429` (PACE-01).
    ///
    /// `300..=399` is named explicitly (mirroring
    /// `CompatEngine::map_error`/`GeminiAdapter::map_error`) because this
    /// client's redirect policy is `none` (see [`Self::new`]), so a `3xx`
    /// response is never followed — it arrives here as an ordinary
    /// non-success status instead.
    ///
    /// A `429` whose body names `insufficient_quota` is an account-level quota wall, not a
    /// rate limit (research Pitfall 6): it maps to the permanent
    /// [`LlmError::UsageLimitExceeded`] so it is neither retried nor paced. Everything else is
    /// the crate-wide [`map_http_status_with_hints`] (Phase 25 D-03, FT-FR-01).
    fn map_error_with_hints(
        &self,
        status: u16,
        body: &str,
        hints: Option<RateLimitHints>,
    ) -> LlmError {
        map_status_error(&self.config.api_key, status, body, hints)
    }

    /// [`Self::map_error_with_hints`] for a chat-wire request to `model`: the same mapping, except
    /// that a `404` carrying OpenAI's Responses-only wording becomes the typed
    /// [`LlmError::UnsupportedParameter`] naming `llm.openai.models.<model>.wire: responses`
    /// (RESP-06, D-11). Used by the two chat request paths only.
    fn map_chat_error_with_hints(
        &self,
        model: &str,
        status: u16,
        body: &str,
        hints: Option<RateLimitHints>,
    ) -> LlmError {
        map_chat_status_error(&self.config.api_key, model, status, body, hints)
    }

    /// Create an adapter by loading configuration from environment variables.
    pub fn from_env() -> Result<Self, String> {
        Self::new(OpenAIConfig::from_env()?)
    }

    /// Convert a [`PromptItem`] and optional attachments into OpenAI messages.
    pub(super) fn convert_to_messages(
        &self,
        prompt: &PromptItem,
        attachments: &[ContentItem],
    ) -> Result<Vec<OpenAIMessage>, LlmError> {
        let mut messages = Vec::new();

        match prompt.prompt_type() {
            PromptType::System(system_prompt) => {
                let mut content = system_prompt.instructions.clone();
                if let Some(constraints) = &system_prompt.constraints
                    && !constraints.is_empty()
                {
                    content.push_str("\n\nConstraints:\n");
                    for constraint in constraints {
                        content.push_str(&format!("- {}\n", constraint));
                    }
                }
                messages.push(OpenAIMessage {
                    role: "system".to_string(),
                    content,
                });
            }
            PromptType::User(user_prompt) => {
                messages.push(OpenAIMessage {
                    role: "user".to_string(),
                    content: crate::turn::user_turn_text(user_prompt),
                });
            }
            PromptType::Assistant(assistant_prompt) => {
                let mut content = assistant_prompt.response.clone();
                if let Some(reasoning) = &assistant_prompt.reasoning {
                    content.push_str(&format!("\n\nReasoning: {}", reasoning));
                }
                messages.push(OpenAIMessage {
                    role: "assistant".to_string(),
                    content,
                });
            }
            PromptType::Text(text_prompt) => {
                let role = match text_prompt.role {
                    PromptRole::System => "system",
                    PromptRole::User => "user",
                    PromptRole::Assistant => "assistant",
                    PromptRole::Function => "function",
                };
                messages.push(OpenAIMessage {
                    role: role.to_string(),
                    content: text_prompt.content.clone(),
                });
            }
            PromptType::Function(function_prompt) => {
                messages.push(OpenAIMessage {
                    role: "function".to_string(),
                    content: function_prompt.function_name.clone(),
                });
            }
        }

        for content in attachments {
            if let Ok(content_text) = self.convert_content_to_text(content)
                && !content_text.is_empty()
            {
                messages.push(OpenAIMessage {
                    role: "user".to_string(),
                    content: format!("Content to analyze:\n{}", content_text),
                });
            }
        }

        Ok(messages)
    }

    fn convert_content_to_text(&self, content: &ContentItem) -> Result<String, LlmError> {
        match content.content() {
            ContentType::Text(text_content) => {
                Ok(text_content.content.as_deref().unwrap_or("").to_string())
            }
            ContentType::Video(video_content) => Ok(format!(
                "Video: {} (Duration: {}s)",
                content.title().unwrap_or(&"Untitled".to_string()),
                video_content.duration
            )),
            ContentType::Audio(audio_content) => Ok(format!(
                "Audio: {} (Duration: {}s)",
                content.title().unwrap_or(&"Untitled".to_string()),
                audio_content.duration
            )),
            ContentType::Image(image_content) => Ok(format!(
                "Image: {} ({}x{})",
                content.title().unwrap_or(&"Untitled".to_string()),
                image_content.resolution.0,
                image_content.resolution.1
            )),
        }
    }

    /// Map OpenAI's finish-reason string to [`FinishReason`], for the buffered and the streaming
    /// path alike so the two cannot drift.
    ///
    /// `tool_calls` (what the current API sends when the model wants a tool) and the legacy
    /// `function_call` both map to [`FinishReason::FunctionCall`] (RESEARCH Pitfall 6); an
    /// unrecognised string stays [`FinishReason::Error`], never silently `Stop`.
    fn convert_finish_reason(reason: Option<&str>) -> FinishReason {
        match reason {
            Some("stop") => FinishReason::Stop,
            Some("length") => FinishReason::Length,
            Some("content_filter") => FinishReason::ContentFilter,
            Some("function_call") | Some("tool_calls") => FinishReason::FunctionCall,
            Some(other) => FinishReason::Error(format!("Unknown: {}", other)),
            None => FinishReason::Stop,
        }
    }

    /// Map a wire-reported [`OpenAIUsage`] into [`TokenUsage`], applying the
    /// D-20 cache/reasoning sub-count builders only when the payload
    /// actually carried the figure (D-03: an absent figure is `None`, never
    /// a fabricated `Some(0)`). Shared by both the non-streaming
    /// usage-construction site and the streaming terminal-chunk usage, so
    /// the two paths cannot drift.
    ///
    /// Returns the mapped usage together with OpenAI's own `total_tokens`
    /// (when reported), which the caller reconciles rather than copies (D-02,
    /// G-50-5a).
    ///
    /// Reasoning is read inside `completion_tokens`, OpenAI's documented
    /// contract. Not live-measured: the 2026-10-18 probe
    /// (`50-USAGE-PROBE.md`, plan 50-24) got no reasoning count above 0 from
    /// gpt-5.4-nano or gpt-4o-mini (`indeterminate`), though both vendor
    /// totals agreed with prompt + completion (26 + 4 = 30, 27 + 1 = 28).
    fn map_usage(usage: OpenAIUsage) -> (TokenUsage, Option<u32>) {
        let mut mapped = TokenUsage::new(usage.prompt_tokens, usage.completion_tokens);
        if let Some(cached) = usage
            .prompt_tokens_details
            .and_then(|details| details.cached_tokens)
        {
            mapped = mapped.with_cache_read(cached);
        }
        if let Some(reasoning) = usage
            .completion_tokens_details
            .and_then(|details| details.reasoning_tokens)
        {
            mapped = mapped.with_reasoning(reasoning);
        }
        (mapped, usage.total_tokens)
    }

    /// Send `request`, retrying transient failures with jittered exponential back-off.
    ///
    /// Network, timeout and 5xx failures are retried up to `max_retries` times. An
    /// authentication failure, a rate limit ([`LlmError::RateLimitExceeded`]), a spend cap
    /// ([`LlmError::UsageLimitExceeded`]) and the typed Responses-only refusal
    /// ([`LlmError::UnsupportedParameter`], D-11) are NOT: they return on the first attempt, with no
    /// sleep and no second request (D-02, PACE-02). Retrying a 429 inside this loop would
    /// multiply the attempts `RetryPolicy` and `FallbackLlmAdapter` count above the adapter;
    /// the Cadence decorator paces the next call instead.
    async fn make_request_with_retries(
        &self,
        request: &OpenAIRequest,
    ) -> Result<OpenAIResponse, LlmError> {
        run_with_retries(
            self.config.max_retries,
            || self.make_single_request(request),
            |e| {
                !matches!(
                    e,
                    LlmError::AuthenticationError(_)
                        | LlmError::RateLimitExceeded { .. }
                        | LlmError::UsageLimitExceeded { .. }
                        // The Responses-only 404 (D-11) is a configuration fault that no second
                        // attempt can change.
                        | LlmError::UnsupportedParameter { .. }
                )
            },
        )
        .await
    }

    /// The authenticated `POST` to `url` for a chat-wire call to `model`. When the model has a
    /// `timeout_seconds` override it is applied as the request's own total timeout (FA-10);
    /// without one nothing is added and the client-wide timeout applies, as before Phase 66.
    fn chat_post(&self, url: &str, model: &str) -> reqwest::RequestBuilder {
        let builder = authed_post(
            &self.client,
            url,
            &self.config.api_key,
            self.config.organization.as_deref(),
        );
        match chat_timeout_override(&self.config, model) {
            Some(timeout) => builder.timeout(timeout),
            None => builder,
        }
    }

    async fn make_single_request(
        &self,
        request: &OpenAIRequest,
    ) -> Result<OpenAIResponse, LlmError> {
        let url = format!("{}/chat/completions", self.config.base_url);

        let response = self
            .chat_post(&url, &request.model)
            .json(request)
            .send()
            .await
            .map_err(|e| LlmError::NetworkError(format!("Request failed: {}", e)))?;

        let status = response.status();
        // Snapshot the 429 headers BEFORE `.text()` consumes the response (research Pitfall 2).
        let hints = snapshot_rate_limit_hints(status, response.headers());
        let response_text = response
            .text()
            .await
            .map_err(|e| LlmError::ProcessingError(format!("Failed to read response: {}", e)))?;

        if !status.is_success() {
            // Shared status-to-variant mapping for every adapter (D-03,
            // FT-FR-01), with a `300..=399` pre-check (CR-02) since this
            // client refuses to follow redirects.
            return Err(self.map_chat_error_with_hints(
                &request.model,
                status.as_u16(),
                &response_text,
                hints,
            ));
        }

        serde_json::from_str::<OpenAIResponse>(&response_text)
            .map_err(|e| LlmError::ProcessingError(format!("Failed to parse response: {}", e)))
    }

    async fn make_streaming_request(
        &self,
        request: &OpenAIRequest,
        stream_metadata: HashMap<String, String>,
        request_facts: CompletionFacts,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<StreamingResponse, LlmError>> + Send>>, LlmError>
    {
        let url = format!("{}/chat/completions", self.config.base_url);

        let response = self
            .chat_post(&url, &request.model)
            .json(request)
            .send()
            .await
            .map_err(|e| LlmError::NetworkError(format!("Request failed: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            // Same header snapshot as the generate path, taken before the body read consumes
            // the response (research Pitfall 2).
            let hints = snapshot_rate_limit_hints(status, response.headers());
            let error_text = response.text().await.unwrap_or_default();
            // Same shared mapping as the generate path, so a status yields
            // the same typed variant whether or not the call streams.
            return Err(self.map_chat_error_with_hints(
                &request.model,
                status.as_u16(),
                &error_text,
                hints,
            ));
        }

        // `flat_map` rather than `map`: a single network chunk can carry more
        // than one complete SSE `data: {...}` event (this is common when a
        // mock transport, or a provider whose TCP framing does not align to
        // event boundaries, writes the whole body at once) -- every `data:`
        // line found is emitted as its own stream item, mirroring
        // `CompatEngine::generate_stream` (D-14/plan 31-03 Task 1).
        //
        // D-14 hold-and-emit terminal-chunk contract: the `finish_reason`
        // frame and the trailing empty-`choices` usage frame can arrive on
        // separate SSE frames, both strictly before `[DONE]`. Both are held
        // in state captured by this `move` closure (a `Stream::map`/
        // `flat_map` closure is `FnMut`, so ordinary mutable locals persist
        // correctly across calls) and emitted together on the ONE `[DONE]`
        // terminal chunk.
        let mut held_finish_reason: Option<FinishReason> = None;
        let mut held_usage: Option<TokenUsage> = None;
        // The vendor's own total from the held usage frame, reconciled at the terminal chunk
        // (G-50-5a). A clone shares this instance's usage log.
        let mut held_vendor_total: Option<u32> = None;
        let usage_log = self.usage_log.clone();

        // D-09 / D-11a on the streaming path: the terminal chunk is decided by the same
        // `classify_completion` the buffered path uses, over what the stream accumulated.
        let provider = self.get_provider_name();
        let model = request.model.clone();
        let api_key = self.config.api_key.clone();
        let mut completion = StreamCompletion::default();

        // A network read can end inside a `data:` line (or inside a multi-byte character), so the
        // bytes are reassembled into whole lines before any line is parsed (CR-02).
        let mut sse = SseLines::default();
        let stream = response
            .bytes_stream()
            .map(Some)
            .chain(futures::stream::iter([None]))
            .flat_map(move |chunk_option| {
                // `None` is the end of the body: it releases a final line that had no newline.
                let chunk_result = match chunk_option {
                    Some(read) => read.map(|bytes| sse.push(&bytes)),
                    None => Ok(sse.finish()),
                };
                let items: Vec<Result<StreamingResponse, LlmError>> = match chunk_result {
                    Ok(lines) => {
                        let mut items = Vec::new();

                        for line in &lines {
                            let Some(data) = line.strip_prefix("data: ") else {
                                continue;
                            };

                            if data.trim() == "[DONE]" {
                                let finish_reason =
                                    held_finish_reason.take().unwrap_or(FinishReason::Stop);
                                // REASON-09: the same facts the buffered path reports, with
                                // the reasoning count from the held usage frame.
                                let facts = request_facts.with_reasoning_tokens(
                                    held_usage.as_ref().and_then(|u| u.reasoning_tokens),
                                );
                                match completion.finish(
                                    provider,
                                    &model,
                                    &finish_reason,
                                    &api_key,
                                    &facts,
                                ) {
                                    Ok(()) => {
                                        let mut terminal =
                                            StreamingResponse::terminal(finish_reason);
                                        if let Some(usage) = held_usage.take() {
                                            // G-50-5a: only the `Ok` terminal chunk carries a
                                            // finding; an `Err` terminal carries no metadata.
                                            if let Some(value) = usage_log.record(
                                                provider,
                                                &model,
                                                &usage,
                                                held_vendor_total.take(),
                                            ) {
                                                terminal = terminal.with_metadata(
                                                    USAGE_UNRECONCILED_METADATA_KEY,
                                                    value,
                                                );
                                            }
                                            terminal = terminal.with_usage(usage);
                                        }
                                        for (key, value) in &stream_metadata {
                                            terminal = terminal
                                                .with_metadata(key.as_str(), value.as_str());
                                        }
                                        items.push(Ok(terminal));
                                    }
                                    // A refusal or an empty answer replaces the terminal chunk;
                                    // deltas already yielded stay yielded. G-50-5a: the error
                                    // carries the usage frame's bill on the request model,
                                    // `None` when the stream reported none.
                                    Err(error) => {
                                        items.push(Err(bill(error, &model, held_usage.take())))
                                    }
                                }
                                continue;
                            }

                            match serde_json::from_str::<OpenAIStreamChunk>(data) {
                                Ok(chunk) => {
                                    if let Some(usage) = chunk.usage {
                                        let (mapped, vendor_total) = Self::map_usage(usage);
                                        held_usage = Some(mapped);
                                        held_vendor_total = vendor_total;
                                    }
                                    if let Some(choice) = chunk.choices.first() {
                                        if let Some(reason) = &choice.finish_reason {
                                            held_finish_reason =
                                                Some(Self::convert_finish_reason(Some(reason)));
                                        }
                                        let delta =
                                            choice.delta.content.clone().unwrap_or_default();
                                        completion.observe_content(&delta);
                                        if let Some(refusal) = &choice.delta.refusal {
                                            completion.observe_refusal(refusal);
                                        }
                                        items.push(Ok(StreamingResponse::delta(delta)));
                                    }
                                }
                                Err(e) => {
                                    items.push(Err(LlmError::ProcessingError(format!(
                                        "Failed to parse stream chunk: {}",
                                        e
                                    ))));
                                }
                            }
                        }

                        items
                    }
                    Err(e) => vec![Err(LlmError::NetworkError(format!("Stream error: {}", e)))],
                };

                futures::stream::iter(items)
            });

        Ok(Box::pin(stream))
    }
}

#[async_trait]
impl LlmPort for OpenAIAdapter {
    async fn generate(&self, request: LlmRequest) -> Result<LlmResponse, LlmError> {
        // The wire is a per-model decision (Phase 66, D-09, D-10): the operator's `wire` override,
        // else the measured Responses-only list, else chat. The chat branch below is the
        // pre-Phase-66 body, untouched.
        if wire_for(&self.config.model_overrides, &request.model) == OpenAiWire::Responses {
            return responses::generate(self, request).await;
        }
        let (openai_request, notes) = self.build_request(&request, false)?;

        let response = self.make_request_with_retries(&openai_request).await?;

        // G-50-5a: usage is mapped BEFORE the no-choices check and the guard, so a call OpenAI
        // billed but that is classified as empty or refused carries the same folded, reconciled
        // usage a success would have, on the served model (else the request model, A3-50-26).
        let (usage, vendor_total) = Self::map_usage(response.usage);
        let billed_model = if response.model.is_empty() {
            request.model.as_str()
        } else {
            response.model.as_str()
        };

        // WR-04: a body with no choices is an `EmptyCompletion` carrying the bill, as on the
        // compat engine and Gemini -- not a `ProcessingError`, which dropped the usage and
        // read as `Transience::Unknown` to the retry loop (a billed request re-sent).
        let Some(choice) = response.choices.first() else {
            return Err(bill(
                LlmError::empty_completion("Response contained no choices".to_string()),
                billed_model,
                Some(usage),
            ));
        };
        let finish_reason = Self::convert_finish_reason(choice.finish_reason.as_deref());
        let content = choice.message.content.clone().unwrap_or_default();

        // One rule for refusal, content filter, function call and empty text on any finish
        // reason -- OpenAI included (PARITY-05, D-09/D-11a). It used to return `Ok("")`.
        // REASON-09: the effort in force, the cap this request sent and the vendor's own
        // reasoning count enrich a length-truncated empty answer.
        let facts = CompletionFacts::for_request(
            notes.reasoning_effective.as_deref(),
            openai_request.max_tokens,
        )
        .with_reasoning_tokens(usage.reasoning_tokens);
        classify_completion(
            self.get_provider_name(),
            &request.model,
            &content,
            &finish_reason,
            choice.message.refusal.as_deref(),
            &self.config.api_key,
            &facts,
        )
        .map_err(|err| bill(err, billed_model, Some(usage.clone())))?;
        // G-50-5a: OpenAI's own total is the check on the mapping -- a disagreement is warned
        // once and recorded, never written over the mapped total (D-02).
        let unreconciled = self.usage_log.record(
            self.get_provider_name(),
            &request.model,
            &usage,
            vendor_total,
        );

        let mut llm_response =
            LlmResponse::new(request.id, response.model, content, finish_reason, usage);
        llm_response.metadata = notes.into_metadata();
        if let Some(value) = unreconciled {
            llm_response
                .metadata
                .insert(USAGE_UNRECONCILED_METADATA_KEY.to_string(), value);
        }
        Ok(llm_response)
    }

    /// Streams the completion. A stream that ends refused or with no text ends with
    /// `Err(LlmError::Refusal)` / `Err(LlmError::EmptyCompletion)` in place of the terminal
    /// chunk, and that error item carries the usage frame's figures as its billed usage
    /// ([`LlmError::billed_usage`], G-50-5a) on the request model, or `None` when the stream
    /// reported no usage. Deltas already yielded stay yielded.
    async fn generate_stream(
        &self,
        request: LlmRequest,
    ) -> Result<Box<dyn Stream<Item = Result<StreamingResponse, LlmError>> + Send>, LlmError> {
        // The wire is a per-model decision, as for `generate` (Phase 66, RESP-02). The chat
        // branch below is the pre-Phase-66 body, untouched.
        if wire_for(&self.config.model_overrides, &request.model) == OpenAiWire::Responses {
            return Ok(Box::new(
                responses::stream::generate_stream(self, request).await?,
            ));
        }
        // ADR-0061 (h), owner reading R-1 (option-b): the omissions, format changes and
        // unprofiled model `build_request` `warn!`s about are also stamped on the stream's
        // terminal chunk (only that chunk), as the buffered path stamps `LlmResponse.metadata`.
        let (openai_request, notes) = self.build_request(&request, true)?;
        let facts = CompletionFacts::for_request(
            notes.reasoning_effective.as_deref(),
            openai_request.max_tokens,
        );

        let stream = self
            .make_streaming_request(&openai_request, notes.into_metadata(), facts)
            .await?;
        Ok(Box::new(stream))
    }

    async fn validate_model(&self, model: &str) -> Result<bool, LlmError> {
        let available_models = self.get_available_models().await?;
        Ok(available_models.contains(&model.to_string()))
    }

    async fn get_available_models(&self) -> Result<Vec<String>, LlmError> {
        let url = format!("{}/models", self.config.base_url);

        let mut req = self
            .client
            .get(&url)
            .header("Authorization", format!("Bearer {}", self.config.api_key));

        if let Some(org) = &self.config.organization {
            req = req.header("OpenAI-Organization", org);
        }

        let response = req
            .send()
            .await
            .map_err(|e| LlmError::NetworkError(format!("Failed to fetch models: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            let hints = snapshot_rate_limit_hints(status, response.headers());
            let error_text = response.text().await.unwrap_or_default();
            return Err(self.map_error_with_hints(status.as_u16(), &error_text, hints));
        }

        let response_text = response
            .text()
            .await
            .map_err(|e| LlmError::ProcessingError(format!("Failed to read response: {}", e)))?;

        let models_response: serde_json::Value = serde_json::from_str(&response_text)
            .map_err(|e| LlmError::ProcessingError(format!("Failed to parse response: {}", e)))?;

        let models = models_response["data"]
            .as_array()
            .ok_or_else(|| LlmError::ProcessingError("Invalid models response format".to_string()))?
            .iter()
            .filter_map(|model| model["id"].as_str().map(String::from))
            .collect();

        Ok(models)
    }

    fn get_provider_name(&self) -> &'static str {
        OPENAI_PROVIDER
    }

    fn get_capabilities(&self) -> ProviderCapabilities {
        declared_capabilities(self.config.context_window)
    }

    fn model_profile(&self, model: &str) -> Option<ModelProfile> {
        Some(self.profile_on_its_wire(model))
    }

    /// The pre-judging twin of the send-time `in_force` + `admit` in `build_request`:
    /// same precedence over this adapter's `reasoning_effort` / `reasoning_fallback`, same
    /// `wire_profile`, same verdict (D-09).
    fn check_reasoning(
        &self,
        model: &str,
        effort: Option<ReasoningEffort>,
        fallback: Option<ReasoningFallback>,
    ) -> Result<(), LlmError> {
        reasoning::check(
            OPENAI_PROVIDER,
            model,
            || self.profile_on_its_wire(model),
            effort,
            fallback,
            self.config.reasoning_effort,
            self.config.reasoning_fallback,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WR-03: the documented `with_base_url` guarantee is an `http://` or `https://` URL. A value
    /// that merely starts with `http` (`httpx://x`, a scheme-less `http-gateway...`) must fail
    /// construction like any other non-HTTP value.
    #[test]
    fn a_builder_set_non_http_base_url_fails_openai_construction() {
        for bad in [
            "ftp://x",
            "",
            "api.example.com/v1",
            "httpx://x",
            "http-gateway.internal/v1",
            "httpfoo:",
        ] {
            let config =
                OpenAIConfig::new("k".to_string(), "gpt-5.4-nano".to_string()).with_base_url(bad);
            assert!(
                config.validate().is_err(),
                "base URL {bad:?} must fail validation"
            );
            assert!(
                OpenAIAdapter::new(config).is_err(),
                "base URL {bad:?} must fail adapter construction"
            );
        }
        for good in ["http://localhost:1", "https://gateway.example/v1"] {
            let config =
                OpenAIConfig::new("k".to_string(), "gpt-5.4-nano".to_string()).with_base_url(good);
            assert!(
                config.validate().is_ok(),
                "base URL {good:?} must pass validation"
            );
        }
    }

    #[test]
    fn test_config_creation() {
        let config = OpenAIConfig::new("test-key".to_string(), OPENAI_DEFAULT_MODEL.to_string());
        assert_eq!(config.api_key, "test-key");
        assert_eq!(config.base_url, "https://api.openai.com/v1");
        assert_eq!(config.timeout_seconds, 300);
        assert_eq!(config.max_retries, 3);
    }

    #[test]
    fn test_config_validation() {
        let valid_config =
            OpenAIConfig::new("test-key".to_string(), OPENAI_DEFAULT_MODEL.to_string());
        assert!(valid_config.validate().is_ok());

        let invalid_config = OpenAIConfig {
            api_key: String::new(),
            base_url: "https://api.openai.com/v1".to_string(),
            organization: None,
            timeout_seconds: 300,
            max_retries: 3,
            max_tokens: Some(4096),
            context_window: None,
            model: OPENAI_DEFAULT_MODEL.to_string(),
            model_overrides: BTreeMap::new(),
            reasoning_effort: None,
            reasoning_fallback: None,
            reasoning_budget: ReasoningBudget::default(),
        };
        assert!(invalid_config.validate().is_err());
    }

    #[test]
    fn openai_config_debug_prints_the_model_and_redacts_the_key() {
        let config = OpenAIConfig::new(
            "sk-secret-key-123".to_string(),
            OPENAI_DEFAULT_MODEL.to_string(),
        );
        let printed = format!("{config:?}");
        assert!(printed.contains(OPENAI_DEFAULT_MODEL), "{printed}");
        assert!(printed.contains("<redacted>"), "{printed}");
        assert!(!printed.contains("sk-secret-key-123"), "{printed}");
    }

    #[test]
    fn openai_config_validate_rejects_an_empty_model() {
        let mut config =
            OpenAIConfig::new("test-key".to_string(), OPENAI_DEFAULT_MODEL.to_string());
        config.model = String::new();
        let error = config.validate().unwrap_err();
        assert!(error.contains("Model"), "{error}");
    }

    #[test]
    fn openai_config_model_changes_no_adapter_wide_limit() {
        // D-06 as locked (plan 50.1-02 checkpoint, `proceed-as-locked`): `model` is a stored
        // default-model label. It must not move the adapter-wide window.
        let small = OpenAIConfig::new("test-key".to_string(), "gpt-4o-mini".to_string());
        let nano = OpenAIConfig::new("test-key".to_string(), "gpt-5.4-nano".to_string());
        let small = OpenAIAdapter::new(small).unwrap().get_capabilities();
        let nano = OpenAIAdapter::new(nano).unwrap().get_capabilities();
        assert_eq!(small.max_context_tokens, Some(128_000));
        assert_eq!(small.max_context_tokens, nano.max_context_tokens);
    }

    #[test]
    fn openai_config_with_organization_sets_the_field() {
        let config = OpenAIConfig::new("test-key".to_string(), OPENAI_DEFAULT_MODEL.to_string())
            .with_organization("org-x");
        assert_eq!(config.organization, Some("org-x".to_string()));
        assert_eq!(
            OpenAIConfig::new("k".to_string(), OPENAI_DEFAULT_MODEL.to_string()).organization,
            None
        );
    }

    #[test]
    fn openai_config_new_takes_key_and_model_and_defaults_the_endpoint() {
        let config = OpenAIConfig::new("test-key".to_string(), "gpt-4o-mini".to_string());
        assert_eq!(config.api_key, "test-key");
        assert_eq!(config.model, "gpt-4o-mini");
        assert_eq!(config.base_url, OPENAI_DEFAULT_BASE_URL);
        assert_eq!(config.timeout_seconds, 300);
        assert_eq!(config.max_tokens, Some(4096));
        assert_eq!(OPENAI_DEFAULT_MODEL, "gpt-5.4-nano");
        assert_eq!(OPENAI_DEFAULT_BASE_URL, "https://api.openai.com/v1");
    }

    #[test]
    fn test_adapter_creation() {
        let config = OpenAIConfig::new("test-key".to_string(), OPENAI_DEFAULT_MODEL.to_string());
        let adapter = OpenAIAdapter::new(config);
        assert!(adapter.is_ok());
    }

    #[test]
    fn test_get_provider_name() {
        let config = OpenAIConfig::new("test-key".to_string(), OPENAI_DEFAULT_MODEL.to_string());
        let adapter = OpenAIAdapter::new(config).unwrap();
        assert_eq!(adapter.get_provider_name(), "openai");
    }

    #[test]
    fn test_get_capabilities() {
        let config = OpenAIConfig::new("test-key".to_string(), OPENAI_DEFAULT_MODEL.to_string());
        let adapter = OpenAIAdapter::new(config).unwrap();
        let caps = adapter.get_capabilities();
        assert!(caps.supports_streaming);
        // `LlmRequest` has no field through which a tool definition could travel, and
        // this adapter neither sends `tools` nor parses `tool_calls` (WEB-03, D-14).
        assert!(!caps.supports_tool_calling);
        // This adapter hard-codes the absent function call in the response it
        // builds, so the flag describes what this adapter does rather than what
        // the vendor's API offers (WEB-03, D-12).
        assert!(!caps.supports_function_calling);
        assert!(caps.supports_vision);
        assert_eq!(caps.max_context_tokens, Some(128000));
        assert_eq!(caps.temperature_range, Some((0.0, 1.0)));
    }

    /// OpenAI has no adapter-level default model (the model arrives per request), so the
    /// operator-identified current model from the 2026-10-15 probe, `gpt-5.4-nano`, is the one
    /// checked here. `max_context_tokens` stays the adapter-wide 128,000 for the same reason:
    /// no default model's window exists to follow.
    #[test]
    fn openai_default_model_is_seeded() {
        let adapter = OpenAIAdapter::new(OpenAIConfig::new(
            "test-key".to_string(),
            OPENAI_DEFAULT_MODEL.to_string(),
        ))
        .unwrap();
        for (model, window) in [("gpt-5.4-nano", 400_000), ("gpt-4o-mini", 128_000)] {
            let (profile, origin) = adapter.model_registry.resolve(model);
            assert_eq!(
                origin,
                crate::registry::ProfileOrigin::Seeded {
                    verified_on: "2026-10-15"
                },
                "{model}"
            );
            assert_eq!(profile.context_window, Some(window), "{model}");
        }
        let (_, origin) = adapter.model_registry.resolve("gpt-4o");
        assert_eq!(origin, crate::registry::ProfileOrigin::AdapterDefault);
    }

    #[test]
    fn test_config_with_organization() {
        let mut config =
            OpenAIConfig::new("test-key".to_string(), OPENAI_DEFAULT_MODEL.to_string());
        config.organization = Some("org-123".to_string());
        assert_eq!(config.organization, Some("org-123".to_string()));
    }

    #[test]
    fn test_config_validation_empty_base_url() {
        let config = OpenAIConfig {
            api_key: "test-key".to_string(),
            base_url: String::new(),
            organization: None,
            timeout_seconds: 300,
            max_retries: 3,
            max_tokens: Some(4096),
            context_window: None,
            model: OPENAI_DEFAULT_MODEL.to_string(),
            model_overrides: BTreeMap::new(),
            reasoning_effort: None,
            reasoning_fallback: None,
            reasoning_budget: ReasoningBudget::default(),
        };
        assert!(config.validate().is_err());
    }

    // ── CR-02 (`25-REVIEW.md`): refused-redirect mapping ───────────────────

    #[test]
    fn map_error_maps_a_redirect_status_to_an_actionable_provider_error() {
        let config = OpenAIConfig::new("test-key".to_string(), OPENAI_DEFAULT_MODEL.to_string());
        let adapter = OpenAIAdapter::new(config).unwrap();

        for expected in [301u16, 302, 307] {
            match adapter.map_error(expected, "moved") {
                LlmError::ProviderError {
                    provider,
                    status,
                    message,
                } => {
                    assert_eq!(provider, "openai");
                    assert_eq!(status, expected, "typed status field must carry the code");
                    assert!(
                        message.contains("redirect"),
                        "status {expected}: message must name the refused redirect, got: {message}"
                    );
                }
                other => panic!("status {expected}: expected ProviderError, got {other:?}"),
            }
        }
    }

    // ── Phase 25 (FT-FR-01, D-03): non-2xx routes through map_http_status ──

    mod status_mapping {
        use super::*;
        use mockito::Server;
        use paladin_core::platform::container::prompt::{PromptItem, PromptType, UserPrompt};

        /// `max_retries: 0` so a retryable status surfaces after one attempt
        /// instead of sleeping through the adapter's 1s-base backoff.
        fn adapter_at(base_url: &str) -> OpenAIAdapter {
            OpenAIAdapter::new(OpenAIConfig {
                api_key: "test-key".to_string(),
                base_url: base_url.to_string(),
                organization: None,
                timeout_seconds: 5,
                max_retries: 0,
                max_tokens: Some(4096),
                context_window: None,
                model: OPENAI_DEFAULT_MODEL.to_string(),
                model_overrides: BTreeMap::new(),
                reasoning_effort: None,
                reasoning_fallback: None,
                reasoning_budget: ReasoningBudget::default(),
            })
            .expect("test config must build a valid adapter")
        }

        fn build_request(stream: bool) -> LlmRequest {
            LlmRequest::new(
                "gpt-4o",
                PromptItem::new(PromptType::User(UserPrompt {
                    query: "Hello".to_string(),
                    context: None,
                }))
                .expect("a user prompt must build"),
            )
            .with_stream(stream)
        }

        #[tokio::test]
        async fn openai_non_2xx_routes_through_the_shared_mapper() {
            let mut server = Server::new_async().await;
            server
                .mock("POST", "/chat/completions")
                .with_status(503)
                .with_body(r#"{"error":{"message":"overloaded"}}"#)
                .create_async()
                .await;

            let result = adapter_at(&server.url())
                .generate(build_request(false))
                .await;
            match result {
                Err(LlmError::ProviderError {
                    provider, status, ..
                }) => {
                    assert_eq!(provider, "openai");
                    assert_eq!(status, 503);
                }
                other => panic!("expected ProviderError {{ status: 503 }}, got {other:?}"),
            }
        }

        #[tokio::test]
        async fn openai_dedicated_status_mappings_are_unchanged() {
            for (status, body, expect) in [
                (401u16, r#"{"error":"invalid key"}"#, "AuthenticationError"),
                (429, r#"{"error":"slow down"}"#, "RateLimitExceeded"),
                (400, r#"{"error":"bad request"}"#, "InvalidPrompt"),
                (
                    400,
                    r#"{"error":"This model's maximum context length is 8192 tokens"}"#,
                    "TokenLimitExceeded",
                ),
            ] {
                let mut server = Server::new_async().await;
                server
                    .mock("POST", "/chat/completions")
                    .with_status(status.into())
                    .with_body(body)
                    .create_async()
                    .await;

                let err = adapter_at(&server.url())
                    .generate(build_request(false))
                    .await
                    .expect_err("non-2xx must be an error");
                let ok = matches!(
                    (expect, &err),
                    ("AuthenticationError", LlmError::AuthenticationError(_))
                        | ("RateLimitExceeded", LlmError::RateLimitExceeded { .. })
                        | ("InvalidPrompt", LlmError::InvalidPrompt(_))
                        | ("TokenLimitExceeded", LlmError::TokenLimitExceeded)
                );
                assert!(ok, "status {status}: expected {expect}, got {err:?}");
            }
        }

        /// D-02, PACE-02: with `max_retries: 3` a 429 is surfaced on the FIRST attempt -- the
        /// mock is hit exactly once and no back-off sleep is spent.
        #[tokio::test]
        async fn openai_429_is_surfaced_on_the_first_attempt() {
            let mut server = Server::new_async().await;
            let mock = server
                .mock("POST", "/chat/completions")
                .with_status(429)
                .with_body(r#"{"error":{"message":"slow down"}}"#)
                .expect(1)
                .create_async()
                .await;
            let adapter = OpenAIAdapter::new(OpenAIConfig {
                api_key: "test-key".to_string(),
                base_url: server.url(),
                organization: None,
                timeout_seconds: 5,
                max_retries: 3,
                max_tokens: Some(4096),
                context_window: None,
                model: OPENAI_DEFAULT_MODEL.to_string(),
                model_overrides: BTreeMap::new(),
                reasoning_effort: None,
                reasoning_fallback: None,
                reasoning_budget: ReasoningBudget::default(),
            })
            .expect("test config must build a valid adapter");

            let started = std::time::Instant::now();
            let result = adapter.generate(build_request(false)).await;

            assert!(
                matches!(result, Err(LlmError::RateLimitExceeded { .. })),
                "expected RateLimitExceeded, got {result:?}"
            );
            assert!(
                started.elapsed() < Duration::from_millis(900),
                "a surfaced 429 must not sleep through the retry back-off ({:?})",
                started.elapsed()
            );
            mock.assert_async().await;
        }

        #[tokio::test]
        async fn openai_client_refuses_to_follow_a_redirect() {
            // CR-02 (`25-REVIEW.md`) end-to-end regression: a `302` from the
            // configured base URL must surface as a refused-redirect
            // `ProviderError`, and the redirect target must never receive a
            // request — proving the `Authorization` header was never
            // replayed rather than merely asserting on the returned error
            // shape.
            let mut server = Server::new_async().await;
            let redirect_target = server
                .mock("POST", "/redirected")
                .expect(0)
                .create_async()
                .await;
            server
                .mock("POST", "/chat/completions")
                .with_status(302)
                .with_header("Location", "/redirected")
                .with_body("moved")
                .create_async()
                .await;

            let result = adapter_at(&server.url())
                .generate(build_request(false))
                .await;

            match result {
                Err(LlmError::ProviderError {
                    provider,
                    status,
                    message,
                }) => {
                    assert_eq!(provider, "openai");
                    assert_eq!(status, 302);
                    assert!(message.contains("redirect"), "got: {message}");
                }
                other => panic!("expected ProviderError {{ status: 302 }}, got {other:?}"),
            }
            redirect_target.assert_async().await;
        }

        #[tokio::test]
        async fn streaming_non_2xx_routes_through_the_shared_mapper() {
            let mut server = Server::new_async().await;
            server
                .mock("POST", "/chat/completions")
                .with_status(503)
                .with_body(r#"{"error":{"message":"overloaded"}}"#)
                .create_async()
                .await;

            let result = adapter_at(&server.url())
                .generate_stream(build_request(true))
                .await;
            // `Ok` carries a boxed `dyn Stream` with no `Debug`, so match by hand.
            match &result {
                Err(LlmError::ProviderError {
                    provider, status, ..
                }) => {
                    assert_eq!(provider, "openai");
                    assert_eq!(*status, 503);
                }
                Ok(_) => panic!("expected Err(ProviderError), got Ok(<stream>)"),
                Err(other) => panic!("expected ProviderError {{ status: 503 }}, got {other:?}"),
            }
        }
    }

    // ── Phase 43 (PACE-01, D-02, Pitfall 6): 429 headers and quota-class bodies ──

    mod rate_limit_wiring {
        use super::*;
        use mockito::Server;
        use paladin_core::platform::container::prompt::{PromptItem, PromptType, UserPrompt};
        use paladin_ports::output::rate_limit_hints::{RateLimitDimensionKind, RetryDelaySource};

        /// `max_retries: 3` on purpose: a 429 mock with `.expect(1)` then proves the adapter's
        /// own loop never re-asks, and the back-off would make a regression visibly slow.
        fn adapter_at(base_url: &str) -> OpenAIAdapter {
            OpenAIAdapter::new(OpenAIConfig {
                api_key: "test-key".to_string(),
                base_url: base_url.to_string(),
                organization: None,
                timeout_seconds: 5,
                max_retries: 3,
                max_tokens: Some(4096),
                context_window: None,
                model: OPENAI_DEFAULT_MODEL.to_string(),
                model_overrides: BTreeMap::new(),
                reasoning_effort: None,
                reasoning_fallback: None,
                reasoning_budget: ReasoningBudget::default(),
            })
            .expect("test config must build a valid adapter")
        }

        fn build_request(stream: bool) -> LlmRequest {
            LlmRequest::new(
                "gpt-4o",
                PromptItem::new(PromptType::User(UserPrompt {
                    query: "Hello".to_string(),
                    context: None,
                }))
                .expect("a user prompt must build"),
            )
            .with_stream(stream)
        }

        const SECS: fn(u64) -> Duration = Duration::from_secs;

        fn with_ratelimit_headers(mock: mockito::Mock, retry_after: Option<&str>) -> mockito::Mock {
            let mock = mock
                .with_header("x-ratelimit-limit-requests", "60")
                .with_header("x-ratelimit-remaining-requests", "0")
                .with_header("x-ratelimit-reset-requests", "6m0s")
                .with_header("x-ratelimit-limit-tokens", "150000")
                .with_header("x-ratelimit-remaining-tokens", "149984")
                .with_header("x-ratelimit-reset-tokens", "1s");
            match retry_after {
                Some(v) => mock.with_header("Retry-After", v),
                None => mock,
            }
        }

        fn assert_dimensions(err: &LlmError) {
            let hints = err.rate_limit_hints().expect("the 429 headers were parsed");
            let requests = hints.dimension(RateLimitDimensionKind::Requests);
            assert_eq!(requests.limit(), Some(60));
            assert_eq!(requests.remaining(), Some(0));
            assert_eq!(requests.reset_after(), Some(SECS(360)));
            let tokens = hints.dimension(RateLimitDimensionKind::Tokens);
            assert_eq!(tokens.limit(), Some(150_000));
            assert_eq!(tokens.remaining(), Some(149_984));
            assert_eq!(tokens.reset_after(), Some(SECS(1)));
        }

        #[tokio::test]
        async fn openai_429_carries_retry_after_and_ratelimit_dimensions() {
            let mut server = Server::new_async().await;
            let mock = with_ratelimit_headers(
                server
                    .mock("POST", "/chat/completions")
                    .with_status(429)
                    .with_body(r#"{"error":{"message":"Rate limit reached","code":"rate_limit_exceeded"}}"#),
                Some("7"),
            )
            .expect(1)
            .create_async()
            .await;

            let err = adapter_at(&server.url())
                .generate(build_request(false))
                .await
                .expect_err("a 429 is an error");

            assert!(matches!(err, LlmError::RateLimitExceeded { .. }), "{err:?}");
            assert_eq!(err.retry_after(), Some(SECS(7)));
            assert_eq!(
                err.rate_limit_hints()
                    .and_then(|h| h.explicit_retry_after()),
                Some((SECS(7), RetryDelaySource::RetryAfter))
            );
            assert_dimensions(&err);
            // The raw header strings never reach a rendered error (T-43-10): only the parsed
            // numbers do, so the Go-duration text `6m0s` must not appear anywhere.
            for rendered in [format!("{err}"), format!("{err:?}")] {
                assert!(!rendered.contains("6m0s"), "{rendered}");
            }
            mock.assert_async().await;
        }

        #[tokio::test]
        async fn openai_429_without_retry_after_falls_back_to_the_exhausted_reset() {
            let mut server = Server::new_async().await;
            let mock = with_ratelimit_headers(
                server
                    .mock("POST", "/chat/completions")
                    .with_status(429)
                    .with_body(r#"{"error":{"message":"Rate limit reached"}}"#),
                None,
            )
            .expect(1)
            .create_async()
            .await;

            let err = adapter_at(&server.url())
                .generate(build_request(false))
                .await
                .expect_err("a 429 is an error");

            // 6m0s on the exhausted requests dimension, tagged as derived from a reset.
            assert_eq!(err.retry_after(), Some(SECS(360)));
            let hints = err.rate_limit_hints().expect("hints");
            assert_eq!(hints.explicit_retry_after(), None);
            assert_eq!(
                hints.effective_retry_after(),
                Some((SECS(360), RetryDelaySource::ResetHeader))
            );
            mock.assert_async().await;
        }

        #[tokio::test]
        async fn openai_429_with_no_rate_limit_header_carries_no_hints() {
            let mut server = Server::new_async().await;
            let mock = server
                .mock("POST", "/chat/completions")
                .with_status(429)
                .with_body(r#"{"error":{"message":"slow down"}}"#)
                .expect(1)
                .create_async()
                .await;

            let err = adapter_at(&server.url())
                .generate(build_request(false))
                .await
                .expect_err("a 429 is an error");

            assert!(matches!(err, LlmError::RateLimitExceeded { .. }), "{err:?}");
            assert_eq!(err.retry_after(), None);
            assert!(err.rate_limit_hints().is_none());
            mock.assert_async().await;
        }

        #[tokio::test]
        async fn openai_stream_429_carries_the_same_hints() {
            let mut server = Server::new_async().await;
            let mock = with_ratelimit_headers(
                server
                    .mock("POST", "/chat/completions")
                    .with_status(429)
                    .with_body(r#"{"error":{"message":"Rate limit reached"}}"#),
                Some("7"),
            )
            .expect(1)
            .create_async()
            .await;

            let result = adapter_at(&server.url())
                .generate_stream(build_request(true))
                .await;
            let err = match result {
                Err(err) => err,
                Ok(_) => panic!("expected Err(RateLimitExceeded), got Ok(<stream>)"),
            };

            assert!(matches!(err, LlmError::RateLimitExceeded { .. }), "{err:?}");
            assert_eq!(err.retry_after(), Some(SECS(7)));
            assert_dimensions(&err);
            mock.assert_async().await;
        }

        #[tokio::test]
        async fn openai_insufficient_quota_429_maps_to_usage_limit_exceeded_once() {
            // Both spellings OpenAI uses for the same condition: the `code` and the `type`.
            for body in [
                r#"{"error":{"message":"You exceeded your current quota","type":"insufficient_quota","code":"insufficient_quota"}}"#,
                r#"{"error":{"message":"You exceeded your current quota","type":"insufficient_quota"}}"#,
                r#"{"error":{"message":"You exceeded your current quota","code":"insufficient_quota"}}"#,
            ] {
                let mut server = Server::new_async().await;
                // A Retry-After on a quota error must not turn it into a paced rate limit.
                let mock = server
                    .mock("POST", "/chat/completions")
                    .with_status(429)
                    .with_header("Retry-After", "7")
                    .with_body(body)
                    .expect(1)
                    .create_async()
                    .await;

                let err = adapter_at(&server.url())
                    .generate(build_request(false))
                    .await
                    .expect_err("a quota 429 is an error");

                match &err {
                    LlmError::UsageLimitExceeded {
                        provider,
                        regain_hint,
                    } => {
                        assert_eq!(provider, "openai");
                        assert_eq!(*regain_hint, None);
                    }
                    other => panic!("expected UsageLimitExceeded for {body}, got {other:?}"),
                }
                assert!(err.retry_after().is_none());
                mock.assert_async().await;
            }
        }

        #[tokio::test]
        async fn openai_stream_insufficient_quota_429_maps_to_usage_limit_exceeded() {
            let mut server = Server::new_async().await;
            let mock = server
                .mock("POST", "/chat/completions")
                .with_status(429)
                .with_body(r#"{"error":{"type":"insufficient_quota","code":"insufficient_quota"}}"#)
                .expect(1)
                .create_async()
                .await;

            let result = adapter_at(&server.url())
                .generate_stream(build_request(true))
                .await;
            assert!(
                matches!(&result, Err(LlmError::UsageLimitExceeded { .. })),
                "expected UsageLimitExceeded, got {:?}",
                result.as_ref().err()
            );
            mock.assert_async().await;
        }

        #[tokio::test]
        async fn openai_ordinary_rate_limit_codes_are_not_mistaken_for_a_quota() {
            for body in [
                r#"{"error":{"code":"rate_limit_exceeded","type":"requests"}}"#,
                r#"{"error":{"message":"mentions insufficient_quota in prose only"}}"#,
                "not json at all",
                "",
                r#"{"error":"insufficient_quota"}"#,
            ] {
                let mut server = Server::new_async().await;
                let mock = server
                    .mock("POST", "/chat/completions")
                    .with_status(429)
                    .with_body(body)
                    .expect(1)
                    .create_async()
                    .await;
                let err = adapter_at(&server.url())
                    .generate(build_request(false))
                    .await
                    .expect_err("a 429 is an error");
                assert!(
                    matches!(err, LlmError::RateLimitExceeded { .. }),
                    "body {body:?}: {err:?}"
                );
                mock.assert_async().await;
            }
        }

        #[tokio::test]
        async fn openai_non_429_errors_ignore_rate_limit_headers() {
            let mut server = Server::new_async().await;
            let mock = with_ratelimit_headers(
                server
                    .mock("POST", "/chat/completions")
                    .with_status(401)
                    .with_body(r#"{"error":"invalid key"}"#),
                Some("7"),
            )
            .expect(1)
            .create_async()
            .await;
            let err = adapter_at(&server.url())
                .generate(build_request(false))
                .await
                .expect_err("a 401 is an error");
            assert!(matches!(err, LlmError::AuthenticationError(_)), "{err:?}");
            assert!(err.rate_limit_hints().is_none());
            mock.assert_async().await;
        }
    }

    // ── Phase 26 (RT-05, D-28): response_format reaches the wire ──────────

    mod response_format_wiring {
        use super::*;
        use mockito::Server;
        use paladin_core::platform::container::prompt::{PromptItem, PromptType, UserPrompt};
        use serde_json::Value;
        use std::collections::BTreeSet;
        use std::sync::{Arc, Mutex};

        fn adapter_at(base_url: &str) -> OpenAIAdapter {
            OpenAIAdapter::new(OpenAIConfig {
                api_key: "test-key".to_string(),
                base_url: base_url.to_string(),
                organization: None,
                timeout_seconds: 5,
                max_retries: 0,
                max_tokens: Some(4096),
                context_window: None,
                model: OPENAI_DEFAULT_MODEL.to_string(),
                model_overrides: BTreeMap::new(),
                reasoning_effort: None,
                reasoning_fallback: None,
                reasoning_budget: ReasoningBudget::default(),
            })
            .expect("test config must build a valid adapter")
        }

        fn build_request() -> LlmRequest {
            LlmRequest::new(
                "gpt-4o",
                PromptItem::new(PromptType::User(UserPrompt {
                    query: "Hello".to_string(),
                    context: None,
                }))
                .expect("a user prompt must build"),
            )
        }

        /// Runs `generate()` against a mock `/chat/completions` endpoint,
        /// capturing the raw outgoing request body as parsed JSON — mirrors
        /// `CompatEngine`'s `generate_and_capture_body` test helper
        /// (`compat/engine.rs`). Asserting on the parsed JSON rather than a
        /// raw-string substring keeps this immune to key-ordering changes.
        async fn generate_and_capture_body(request: LlmRequest) -> Value {
            let mut server = Server::new_async().await;
            let captured: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
            let captured_clone = Arc::clone(&captured);

            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_body_from_request(move |req| {
                    let body_text = req.utf8_lossy_body().unwrap_or_default().into_owned();
                    *captured_clone.lock().unwrap() = Some(body_text);
                    serde_json::json!({
                        "id": "cmpl-1",
                        "model": "gpt-4o",
                        "choices": [{
                            "index": 0,
                            "message": {"role": "assistant", "content": "ok"},
                            "finish_reason": "stop"
                        }],
                        "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
                    })
                    .to_string()
                    .into_bytes()
                })
                .create_async()
                .await;

            let result = adapter_at(&server.url()).generate(request).await;
            assert!(
                result.is_ok(),
                "mock server returned a well-formed response: {result:?}"
            );

            let body_text = captured
                .lock()
                .unwrap()
                .take()
                .expect("mock must have been called exactly once");
            serde_json::from_str(&body_text).expect("captured body must be valid JSON")
        }

        #[tokio::test]
        async fn openai_request_carries_response_format_json_object() {
            let request = build_request().with_response_format(ResponseFormat::JsonObject);
            let body = generate_and_capture_body(request).await;

            assert_eq!(
                body.get("response_format"),
                Some(&serde_json::json!({"type": "json_object"}))
            );
        }

        #[tokio::test]
        async fn openai_request_carries_response_format_json_schema() {
            let schema = serde_json::json!({
                "type": "object",
                "properties": {"answer": {"type": "string"}}
            });
            let request = build_request().with_response_format(ResponseFormat::JsonSchema {
                name: "answer_schema".to_string(),
                schema: schema.clone(),
                strict: true,
            });

            let body = generate_and_capture_body(request).await;

            assert_eq!(body["response_format"]["type"], "json_schema");
            assert_eq!(
                body["response_format"]["json_schema"]["name"],
                "answer_schema"
            );
            assert_eq!(body["response_format"]["json_schema"]["schema"], schema);
            assert_eq!(body["response_format"]["json_schema"]["strict"], true);
        }

        #[tokio::test]
        async fn openai_request_without_response_format_is_byte_identical_to_today() {
            let body = generate_and_capture_body(build_request()).await;
            let obj = body.as_object().expect("body must be a JSON object");

            assert!(
                !obj.contains_key("response_format"),
                "absent response_format must not appear on the wire, got: {obj:?}"
            );
            // The full key set must be exactly what a pre-0.10 request
            // produced -- proving this is an additive, X-03-compliant change
            // rather than an accidental reshape of the existing fields.
            let keys: BTreeSet<&str> = obj.keys().map(String::as_str).collect();
            assert_eq!(
                keys,
                BTreeSet::from([
                    "model",
                    "messages",
                    "temperature",
                    "max_completion_tokens",
                    "top_p",
                    "stream"
                ])
            );
        }
    }

    // ── Phase 50 (PARITY-08, handoff B-4): the user turn carries the query ─

    mod user_turn_wiring {
        use super::*;
        use mockito::Server;
        use paladin_core::platform::container::prompt::{PromptItem, PromptType, UserPrompt};
        use serde_json::Value;
        use std::sync::{Arc, Mutex};

        fn adapter_at(base_url: &str) -> OpenAIAdapter {
            OpenAIAdapter::new(OpenAIConfig {
                api_key: "test-key".to_string(),
                base_url: base_url.to_string(),
                organization: None,
                timeout_seconds: 5,
                max_retries: 0,
                max_tokens: Some(4096),
                context_window: None,
                model: OPENAI_DEFAULT_MODEL.to_string(),
                model_overrides: BTreeMap::new(),
                reasoning_effort: None,
                reasoning_fallback: None,
                reasoning_budget: ReasoningBudget::default(),
            })
            .expect("test config must build a valid adapter")
        }

        /// A request whose prompt is a `UserPrompt` with the given query and context.
        fn user_request(query: &str, context: Option<&str>) -> LlmRequest {
            LlmRequest::new(
                "gpt-4o",
                PromptItem::new(PromptType::User(UserPrompt {
                    query: query.to_string(),
                    context: context.map(str::to_string),
                }))
                .expect("a user prompt must build"),
            )
        }

        /// Sends `request` to a mock endpoint and returns the content of the last user message
        /// in the captured request body.
        async fn user_content_on_the_wire(request: LlmRequest) -> String {
            let mut server = Server::new_async().await;
            let captured: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
            let captured_clone = Arc::clone(&captured);
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_body_from_request(move |req| {
                    let body_text = req.utf8_lossy_body().unwrap_or_default().into_owned();
                    *captured_clone.lock().unwrap() = Some(body_text);
                    serde_json::json!({
                        "id": "cmpl-1",
                        "model": "gpt-4o",
                        "choices": [{
                            "index": 0,
                            "message": {"role": "assistant", "content": "ok"},
                            "finish_reason": "stop"
                        }],
                        "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
                    })
                    .to_string()
                    .into_bytes()
                })
                .create_async()
                .await;

            let result = adapter_at(&server.url()).generate(request).await;
            assert!(
                result.is_ok(),
                "mock returned a well-formed response: {result:?}"
            );

            let body_text = captured
                .lock()
                .unwrap()
                .take()
                .expect("mock must have been called");
            let body: Value = serde_json::from_str(&body_text).expect("body must be JSON");
            body["messages"]
                .as_array()
                .and_then(|messages| {
                    messages
                        .iter()
                        .rev()
                        .find(|m| m["role"] == "user")
                        .and_then(|m| m["content"].as_str().map(str::to_string))
                })
                .expect("the body must carry a user message with string content")
        }

        /// B-4: the execution service builds `UserPrompt { query, context: None }`; the adapter
        /// used to read only `context`, so the user message went out empty.
        #[tokio::test]
        async fn openai_user_turn_carries_query_on_the_execution_service_path() {
            let content = user_content_on_the_wire(user_request("What is 2+2?", None)).await;
            assert_eq!(content, "What is 2+2?");

            let content =
                user_content_on_the_wire(user_request("What is 2+2?", Some("Extra context.")))
                    .await;
            assert_eq!(content, "What is 2+2?\n\nExtra context.");
        }
    }

    // ── Phase 31 (D-13, D-14, D-15, D-20): streaming usage terminal-chunk
    //    contract, and cache/reasoning sub-count mapping on both paths ────

    mod streaming_usage_wiring {
        use super::*;
        use futures::StreamExt;
        use mockito::Server;
        use paladin_core::platform::container::prompt::{PromptItem, PromptType, UserPrompt};
        use serde_json::{Value, json};
        use std::sync::{Arc, Mutex};

        fn adapter_at(base_url: &str) -> OpenAIAdapter {
            OpenAIAdapter::new(OpenAIConfig {
                api_key: "test-key".to_string(),
                base_url: base_url.to_string(),
                organization: None,
                timeout_seconds: 5,
                max_retries: 0,
                max_tokens: Some(4096),
                context_window: None,
                model: OPENAI_DEFAULT_MODEL.to_string(),
                model_overrides: BTreeMap::new(),
                reasoning_effort: None,
                reasoning_fallback: None,
                reasoning_budget: ReasoningBudget::default(),
            })
            .expect("test config must build a valid adapter")
        }

        fn build_request() -> LlmRequest {
            LlmRequest::new(
                "gpt-4o",
                PromptItem::new(PromptType::User(UserPrompt {
                    query: "Hello".to_string(),
                    context: None,
                }))
                .expect("a user prompt must build"),
            )
        }

        /// Distinct, non-round figures so a swapped or dropped field cannot
        /// pass by coincidence (house style, `table_herald.rs`/`json_herald.rs`).
        fn detail_bearing_usage_json() -> Value {
            json!({
                "prompt_tokens": 800,
                "completion_tokens": 900,
                "total_tokens": 1700,
                "prompt_tokens_details": {"cached_tokens": 128},
                "completion_tokens_details": {"reasoning_tokens": 640}
            })
        }

        #[tokio::test]
        async fn generate_maps_cache_and_reasoning_when_the_payload_carries_them() {
            let mut server = Server::new_async().await;
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_body(
                    json!({
                        "id": "cmpl-1",
                        "model": "gpt-4o",
                        "choices": [{
                            "index": 0,
                            "message": {"role": "assistant", "content": "ok"},
                            "finish_reason": "stop"
                        }],
                        "usage": detail_bearing_usage_json()
                    })
                    .to_string(),
                )
                .create_async()
                .await;

            let response = adapter_at(&server.url())
                .generate(build_request())
                .await
                .unwrap();

            assert_eq!(response.usage.cache_read_tokens, Some(128));
            assert_eq!(response.usage.reasoning_tokens, Some(640));
            assert_eq!(response.usage.cache_write_tokens, None);
        }

        #[tokio::test]
        async fn generate_leaves_cache_and_reasoning_none_when_the_payload_omits_them() {
            let mut server = Server::new_async().await;
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_body(
                    json!({
                        "id": "cmpl-1",
                        "model": "gpt-4o",
                        "choices": [{
                            "index": 0,
                            "message": {"role": "assistant", "content": "ok"},
                            "finish_reason": "stop"
                        }],
                        "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
                    })
                    .to_string(),
                )
                .create_async()
                .await;

            let response = adapter_at(&server.url())
                .generate(build_request())
                .await
                .unwrap();

            assert_eq!(response.usage.cache_read_tokens, None);
            assert_eq!(response.usage.cache_write_tokens, None);
            assert_eq!(response.usage.reasoning_tokens, None);
        }

        #[tokio::test]
        async fn streaming_request_carries_stream_options_include_usage() {
            let mut server = Server::new_async().await;
            let captured: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
            let captured_clone = Arc::clone(&captured);

            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_header("content-type", "text/event-stream")
                .with_body_from_request(move |req| {
                    let body_text = req.utf8_lossy_body().unwrap_or_default().into_owned();
                    *captured_clone.lock().unwrap() = Some(body_text);
                    b"data: [DONE]\n\n".to_vec()
                })
                .create_async()
                .await;

            let stream = adapter_at(&server.url())
                .generate_stream(build_request())
                .await
                .unwrap();
            let mut stream = Box::into_pin(stream);
            while stream.next().await.is_some() {}

            let body_text = captured
                .lock()
                .unwrap()
                .clone()
                .expect("request must have been captured");
            let body: Value = serde_json::from_str(&body_text).unwrap();
            assert_eq!(
                body.get("stream_options"),
                Some(&json!({"include_usage": true}))
            );
        }

        #[tokio::test]
        async fn streaming_terminal_chunk_carries_the_same_usage_as_the_non_streaming_body() {
            let mut server = Server::new_async().await;
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_body(
                    json!({
                        "id": "cmpl-1",
                        "model": "gpt-4o",
                        "choices": [{
                            "index": 0,
                            "message": {"role": "assistant", "content": "Hello world"},
                            "finish_reason": "stop"
                        }],
                        "usage": detail_bearing_usage_json()
                    })
                    .to_string(),
                )
                .create_async()
                .await;
            let non_streaming = adapter_at(&server.url())
                .generate(build_request())
                .await
                .unwrap();

            let mut stream_server = Server::new_async().await;
            let sse_body = format!(
                "data: {{\"id\":\"1\",\"choices\":[{{\"index\":0,\"delta\":{{\"content\":\"Hel\"}},\"finish_reason\":null}}]}}\n\n\
                 data: {{\"id\":\"1\",\"choices\":[{{\"index\":0,\"delta\":{{\"content\":\"lo\"}},\"finish_reason\":null}}]}}\n\n\
                 data: {{\"id\":\"1\",\"choices\":[{{\"index\":0,\"delta\":{{\"content\":\"\"}},\"finish_reason\":\"stop\"}}]}}\n\n\
                 data: {{\"id\":\"1\",\"choices\":[],\"usage\":{}}}\n\n\
                 data: [DONE]\n\n",
                detail_bearing_usage_json()
            );
            stream_server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_header("content-type", "text/event-stream")
                .with_body(sse_body)
                .create_async()
                .await;

            let stream = adapter_at(&stream_server.url())
                .generate_stream(build_request())
                .await
                .unwrap();
            let mut stream = Box::into_pin(stream);

            let mut chunks = Vec::new();
            while let Some(item) = stream.next().await {
                chunks.push(item.unwrap());
            }

            let finish_indices: Vec<usize> = chunks
                .iter()
                .enumerate()
                .filter(|(_, c)| c.finish_reason.is_some())
                .map(|(i, _)| i)
                .collect();
            let usage_indices: Vec<usize> = chunks
                .iter()
                .enumerate()
                .filter(|(_, c)| c.usage.is_some())
                .map(|(i, _)| i)
                .collect();
            assert_eq!(finish_indices.len(), 1);
            assert_eq!(usage_indices.len(), 1);
            assert_eq!(
                finish_indices, usage_indices,
                "the finish-reason chunk and the usage chunk must be the SAME chunk"
            );
            assert_eq!(chunks[usage_indices[0]].usage, Some(non_streaming.usage));

            let assembled: String = chunks.iter().map(|c| c.delta.as_str()).collect();
            assert_eq!(assembled, "Hello");
        }
    }

    // ── Phase 50 (PARITY-02, ADR-0061, D-01): the per-model parameter policy ──

    mod parameter_policy {
        use super::*;
        use crate::registry::{ModelOverride, ModelRegistry, UNPROFILED_MODEL_METADATA_KEY};
        use crate::sampling::{PARAMS_OMITTED_METADATA_KEY, RESPONSE_FORMAT_ADJUSTED_METADATA_KEY};
        use mockito::Server;
        use paladin_core::platform::container::prompt::{
            PromptItem, PromptParameters, PromptType, UserPrompt,
        };
        use serde_json::{Value, json};
        use std::collections::{BTreeMap, HashMap};
        use std::sync::{Arc, Mutex};

        fn adapter_at(base_url: &str) -> OpenAIAdapter {
            OpenAIAdapter::new(OpenAIConfig {
                api_key: "test-key".to_string(),
                base_url: base_url.to_string(),
                organization: None,
                timeout_seconds: 5,
                max_retries: 0,
                max_tokens: Some(4096),
                context_window: None,
                model: OPENAI_DEFAULT_MODEL.to_string(),
                model_overrides: BTreeMap::new(),
                reasoning_effort: None,
                reasoning_fallback: None,
                reasoning_budget: ReasoningBudget::default(),
            })
            .expect("test config must build a valid adapter")
        }

        /// A request whose prompt carries exactly `parameters` -- unlike
        /// `PromptParameters::default()`, nothing here is pre-set.
        fn request_with(parameters: PromptParameters) -> LlmRequest {
            let mut request = LlmRequest::new(
                "gpt-4o",
                PromptItem::new(PromptType::User(UserPrompt {
                    query: "Hello".to_string(),
                    context: None,
                }))
                .expect("a user prompt must build"),
            );
            request.prompt.entity.data.parameters = parameters;
            request
        }

        fn unset() -> PromptParameters {
            PromptParameters {
                max_tokens: None,
                temperature: None,
                top_p: None,
                frequency_penalty: None,
                presence_penalty: None,
                stop_sequences: None,
            }
        }

        fn completion_json() -> Vec<u8> {
            json!({
                "id": "cmpl-1",
                "model": "gpt-4o",
                "choices": [{
                    "index": 0,
                    "message": {"role": "assistant", "content": "ok"},
                    "finish_reason": "stop"
                }],
                "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
            })
            .to_string()
            .into_bytes()
        }

        /// Runs `generate()` against a mock endpoint, returning the outgoing JSON body and the
        /// response metadata.
        async fn generate_on(
            adapter_for: impl FnOnce(&str) -> OpenAIAdapter,
            request: LlmRequest,
        ) -> (Value, HashMap<String, String>) {
            let mut server = Server::new_async().await;
            let captured: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
            let slot = Arc::clone(&captured);
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_body_from_request(move |req| {
                    *slot.lock().unwrap() =
                        Some(req.utf8_lossy_body().unwrap_or_default().into_owned());
                    completion_json()
                })
                .create_async()
                .await;

            let response = adapter_for(&server.url())
                .generate(request)
                .await
                .expect("the mock answers a well-formed completion");
            let body = captured
                .lock()
                .unwrap()
                .take()
                .expect("the mock must have been called once");
            (
                serde_json::from_str(&body).expect("the body must be JSON"),
                response.metadata,
            )
        }

        async fn generate_capture(request: LlmRequest) -> (Value, HashMap<String, String>) {
            generate_on(adapter_at, request).await
        }

        /// Runs `generate_stream()` against a mock endpoint and returns the outgoing JSON body.
        async fn stream_capture(request: LlmRequest) -> Value {
            let mut server = Server::new_async().await;
            let captured: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
            let slot = Arc::clone(&captured);
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_header("content-type", "text/event-stream")
                .with_body_from_request(move |req| {
                    *slot.lock().unwrap() =
                        Some(req.utf8_lossy_body().unwrap_or_default().into_owned());
                    b"data: [DONE]\n\n".to_vec()
                })
                .create_async()
                .await;

            let stream = adapter_at(&server.url())
                .generate_stream(request)
                .await
                .expect("the stream must open");
            let mut stream = Box::into_pin(stream);
            while stream.next().await.is_some() {}

            let body = captured
                .lock()
                .unwrap()
                .take()
                .expect("the mock must have been called once");
            serde_json::from_str(&body).expect("the body must be JSON")
        }

        #[tokio::test]
        async fn openai_unset_sampling_values_are_absent() {
            let (body, metadata) = generate_capture(request_with(unset())).await;
            let obj = body.as_object().expect("body must be a JSON object");

            assert!(
                !obj.contains_key("temperature"),
                "no fabricated temperature: {obj:?}"
            );
            assert!(!obj.contains_key("top_p"), "no fabricated top_p: {obj:?}");
            assert!(
                !obj.contains_key("stop"),
                "no stop when none was set: {obj:?}"
            );
            assert_eq!(
                body["max_completion_tokens"], 4096,
                "the output cap keeps its documented compiled default"
            );
            assert!(
                !obj.contains_key("max_tokens"),
                "the old wire key is never sent: {obj:?}"
            );
            assert!(
                !metadata.contains_key(PARAMS_OMITTED_METADATA_KEY),
                "an unset parameter is not an omission: {metadata:?}"
            );
        }

        #[tokio::test]
        async fn openai_sends_what_the_caller_set_and_the_profile_admits() {
            let mut parameters = unset();
            parameters.temperature = Some(0.5);
            parameters.top_p = Some(0.9);
            parameters.max_tokens = Some(777);
            let (body, metadata) = generate_capture(request_with(parameters)).await;

            assert_eq!(body["temperature"], 0.5);
            assert!((body["top_p"].as_f64().unwrap() - 0.9).abs() < 1e-6);
            assert_eq!(
                body["max_completion_tokens"], 777,
                "the caller's max_tokens wins"
            );
            assert!(body.get("max_tokens").is_none(), "{body}");
            assert!(!metadata.contains_key(PARAMS_OMITTED_METADATA_KEY));
        }

        #[tokio::test]
        async fn openai_out_of_range_temperature_is_omitted_and_recorded() {
            let mut parameters = unset();
            parameters.temperature = Some(1.5);
            let (body, metadata) = generate_capture(request_with(parameters)).await;

            assert!(
                body.get("temperature").is_none(),
                "an out-of-range temperature is omitted, never clamped: {body}"
            );
            assert_eq!(
                metadata
                    .get(PARAMS_OMITTED_METADATA_KEY)
                    .map(String::as_str),
                Some("temperature")
            );
        }

        #[tokio::test]
        async fn openai_penalties_are_never_sent_and_are_recorded() {
            // `PromptParameters::default()` carries penalties of 0.0; this adapter has no
            // penalty field, so the fallback profile states them `NotSent` and the omission is
            // visible rather than silent.
            let (body, metadata) =
                generate_capture(request_with(PromptParameters::default())).await;

            assert!(body.get("frequency_penalty").is_none(), "{body}");
            assert!(body.get("presence_penalty").is_none(), "{body}");
            assert_eq!(
                metadata
                    .get(PARAMS_OMITTED_METADATA_KEY)
                    .map(String::as_str),
                Some("frequency_penalty,presence_penalty")
            );
        }

        #[tokio::test]
        async fn openai_stop_sequences_keep_declared_order() {
            let mut parameters = unset();
            // A duplicate, deliberately: order and duplicates are the caller's.
            parameters.stop_sequences = Some(vec![
                "b".to_string(),
                "a".to_string(),
                "b".to_string(),
                "c".to_string(),
            ]);
            let (body, metadata) = generate_capture(request_with(parameters)).await;

            assert_eq!(body["stop"], json!(["b", "a", "b", "c"]));
            assert!(!metadata.contains_key(PARAMS_OMITTED_METADATA_KEY));
        }

        #[tokio::test]
        async fn openai_stop_sequences_past_the_maximum_are_omitted_not_truncated() {
            let mut parameters = unset();
            parameters.stop_sequences = Some(
                ["a", "b", "c", "d", "e"]
                    .iter()
                    .map(|s| (*s).to_string())
                    .collect(),
            );
            let (body, metadata) = generate_capture(request_with(parameters)).await;

            assert!(
                body.get("stop").is_none(),
                "five sequences exceed the maximum of four and are omitted whole: {body}"
            );
            assert_eq!(
                metadata
                    .get(PARAMS_OMITTED_METADATA_KEY)
                    .map(String::as_str),
                Some("stop")
            );
        }

        #[tokio::test]
        async fn openai_stream_follows_the_profile() {
            let mut parameters = unset();
            parameters.temperature = Some(1.5);
            parameters.top_p = Some(0.9);
            parameters.stop_sequences = Some(vec!["END".to_string(), "STOP".to_string()]);
            let body = stream_capture(request_with(parameters)).await;

            assert!(
                body.get("temperature").is_none(),
                "the streaming body omits an inadmissible temperature: {body}"
            );
            assert!((body["top_p"].as_f64().unwrap() - 0.9).abs() < 1e-6);
            assert_eq!(body["stop"], json!(["END", "STOP"]));
            assert_eq!(body["max_completion_tokens"], 4096);
            assert!(body.get("max_tokens").is_none(), "{body}");
            assert_eq!(body["stream"], true);

            let mut over = unset();
            over.stop_sequences = Some((0..5).map(|n| n.to_string()).collect());
            let body = stream_capture(request_with(over)).await;
            assert!(
                body.get("stop").is_none(),
                "a streamed over-long stop list is omitted whole: {body}"
            );
        }

        /// Phase 50, owner reading R-1 (option-b): a streamed call stamps the visibility keys
        /// the buffered path would, on the terminal chunk only.
        #[tokio::test]
        async fn openai_stream_terminal_chunk_carries_metadata() {
            let mut server = Server::new_async().await;
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_header("content-type", "text/event-stream")
                .with_body(
                    "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"Hi\"},\"finish_reason\":null}]}\n\n\
                     data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"\"},\"finish_reason\":\"stop\"}]}\n\n\
                     data: [DONE]\n\n",
                )
                .create_async()
                .await;

            let mut parameters = unset();
            parameters.temperature = Some(1.5); // above the profile's (0.0, 1.0)
            let stream = adapter_at(&server.url())
                .generate_stream(request_with(parameters))
                .await
                .expect("the stream must open");
            let mut stream = Box::into_pin(stream);
            let mut chunks = Vec::new();
            while let Some(item) = stream.next().await {
                chunks.push(item.expect("every scripted item is Ok"));
            }

            let terminal = chunks.last().expect("a terminal chunk");
            assert!(terminal.finish_reason.is_some());
            assert_eq!(
                terminal
                    .metadata
                    .get(PARAMS_OMITTED_METADATA_KEY)
                    .map(String::as_str),
                Some("temperature")
            );
            assert_eq!(
                terminal
                    .metadata
                    .get(UNPROFILED_MODEL_METADATA_KEY)
                    .map(String::as_str),
                Some("gpt-4o")
            );
            for content in &chunks[..chunks.len() - 1] {
                assert!(content.metadata.is_empty(), "content chunk: {content:?}");
            }
        }

        #[tokio::test]
        async fn openai_unprofiled_model_is_stamped() {
            let (_, metadata) = generate_capture(request_with(unset())).await;
            assert_eq!(
                metadata
                    .get(UNPROFILED_MODEL_METADATA_KEY)
                    .map(String::as_str),
                Some("gpt-4o"),
                "no seeded entry exists yet, so the model runs on the adapter-wide fallback"
            );
        }

        #[test]
        fn openai_model_profile_is_always_some_and_matches_what_the_wire_sends() {
            let adapter = adapter_at("http://localhost:1");
            let profile = adapter
                .model_profile("any-model")
                .expect("openai profiles every model");
            assert_eq!(profile.temperature, ParamSupport::Range(0.0, 1.0));
            assert_eq!(profile.top_p, ParamSupport::Range(0.0, 1.0));
            assert_eq!(profile.frequency_penalty, ParamSupport::NotSent);
            assert_eq!(profile.presence_penalty, ParamSupport::NotSent);
            assert_eq!(
                profile.stop_sequences,
                StopSupport::Supported { max: Some(4) }
            );
            assert_eq!(profile.context_window, Some(128_000));
            assert!(profile.json_object && profile.json_schema);
        }

        #[tokio::test]
        async fn openai_json_schema_still_reaches_the_wire_as_json_schema() {
            let request = request_with(unset()).with_response_format(ResponseFormat::JsonSchema {
                name: "answer".to_string(),
                schema: json!({"type": "object"}),
                strict: true,
            });
            let (body, metadata) = generate_capture(request).await;

            assert_eq!(body["response_format"]["type"], "json_schema");
            assert!(
                !metadata.contains_key(RESPONSE_FORMAT_ADJUSTED_METADATA_KEY),
                "nothing changed on the wire, so nothing is recorded: {metadata:?}"
            );
        }

        #[tokio::test]
        async fn openai_max_tokens_default_is_checked_against_the_profile() {
            let mut server = Server::new_async().await;
            let mock = server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_body(completion_json())
                .expect(0)
                .create_async()
                .await;

            let mut adapter = adapter_at(&server.url());
            let over = ModelOverride {
                max_output_tokens: Some(1000),
                ..ModelOverride::default()
            };
            adapter.model_registry =
                ModelRegistry::new(OPENAI_PROVIDER, &[], fallback_profile(None))
                    .with_overrides(BTreeMap::from([("gpt-4o".to_string(), over)]))
                    .expect("a plain max_output_tokens override is valid");

            // No max_tokens on the request: the 4096 default is what would be sent, and the
            // profile says the model produces at most 1000.
            let err = adapter
                .generate(request_with(unset()))
                .await
                .expect_err("4096 is above the profiled maximum of 1000");
            match err {
                LlmError::InvalidPrompt(message) => {
                    assert!(message.contains("openai"), "{message}");
                    assert!(message.contains("gpt-4o"), "{message}");
                    assert!(message.contains("max_tokens"), "{message}");
                }
                other => panic!("expected InvalidPrompt, got {other:?}"),
            }
            mock.assert_async().await;

            // The streaming path refuses it too.
            let streamed = adapter.generate_stream(request_with(unset())).await;
            assert!(matches!(streamed, Err(LlmError::InvalidPrompt(_))));
        }
    }

    // ── Phase 51 (REASON-02, REASON-03, D-00f): an explicit effort reaches the wire or is refused ──

    mod reasoning_effort {
        use super::*;
        use crate::reasoning::{
            REASONING_EFFECTIVE_METADATA_KEY, REASONING_REQUESTED_METADATA_KEY,
        };
        use crate::registry::ModelOverride;
        use mockito::Server;
        use paladin_core::platform::container::prompt::UserPrompt;
        use paladin_core::platform::container::transience::Transience;
        use paladin_ports::output::llm_port::ReasoningEffort::{
            Auto, High, Low, Max, Medium, Minimal, Off, XHigh,
        };
        use paladin_ports::output::llm_port::{ReasoningEffort, ReasoningFallback};
        use paladin_ports::output::model_profile::{BudgetBounds, EffortLevels, EffortSupport};
        use serde_json::json;
        use std::sync::{Arc, Mutex};

        const ASTRA: &str = "gpt-6-astra";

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

        fn ok_body() -> Vec<u8> {
            json!({
                "id": "cmpl-1",
                "model": ASTRA,
                "choices": [{
                    "index": 0,
                    "message": {"role": "assistant", "content": "ok"},
                    "finish_reason": "stop"
                }],
                "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
            })
            .to_string()
            .into_bytes()
        }

        /// Five levels, `auto`, and `off` exactly as `off` says.
        fn astra(off: bool) -> EffortSupport {
            EffortSupport::Supported(
                EffortLevels::new([Minimal, Low, Medium, High, XHigh])
                    .with_auto(true)
                    .with_off(off),
            )
        }

        fn adapter_over(base_url: &str, effort: EffortSupport) -> OpenAIAdapter {
            let over = ModelOverride {
                effort: Some(effort),
                ..ModelOverride::default()
            };
            let config =
                OpenAIConfig::new("test-key".to_string(), OPENAI_DEFAULT_MODEL.to_string())
                    .with_base_url(base_url)
                    .with_model_overrides(BTreeMap::from([(ASTRA.to_string(), over)]));
            OpenAIAdapter::new(config).expect("a valid override builds")
        }

        // The cap in the three tests below is 1000: the `max_tokens` a default prompt carries,
        // which wins over the adapter's configured 4096.
        fn length_body(usage: serde_json::Value) -> Vec<u8> {
            json!({
                "id": "cmpl-1",
                "model": ASTRA,
                "choices": [{
                    "index": 0,
                    "message": {"role": "assistant", "content": ""},
                    "finish_reason": "length"
                }],
                "usage": usage
            })
            .to_string()
            .into_bytes()
        }

        /// REASON-09: a `finish_reason=length` empty answer names the effort in force, the
        /// vendor's reasoning count and the cap this request sent.
        #[tokio::test]
        async fn a_length_truncated_empty_answer_names_effort_reasoning_tokens_and_the_cap() {
            let mut server = Server::new_async().await;
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_body(length_body(json!({
                    "prompt_tokens": 9,
                    "completion_tokens": 4096,
                    "total_tokens": 4105,
                    "completion_tokens_details": {"reasoning_tokens": 4096}
                })))
                .create_async()
                .await;

            let err = adapter_over(&server.url(), astra(false))
                .generate(request_for(ASTRA).with_reasoning(High))
                .await
                .expect_err("an empty length-truncated answer is an error");
            let LlmError::EmptyCompletion { detail, .. } = err else {
                panic!("expected EmptyCompletion, got {err:?}");
            };
            assert!(
                detail.contains("(effort: high; reasoning_tokens: 4096; max_tokens: 1000)"),
                "{detail}"
            );
            assert!(detail.contains("larger max_tokens"), "{detail}");
        }

        /// A vendor that sent no reasoning count is reported as `not reported`, and a request
        /// with no effort says the vendor default applied.
        #[tokio::test]
        async fn a_length_truncated_empty_answer_without_a_reasoning_count_says_not_reported() {
            let mut server = Server::new_async().await;
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_body(length_body(
                    json!({"prompt_tokens": 9, "completion_tokens": 4096, "total_tokens": 4105}),
                ))
                .create_async()
                .await;

            let err = adapter_over(&server.url(), astra(false))
                .generate(request_for(ASTRA))
                .await
                .expect_err("an empty length-truncated answer is an error");
            let LlmError::EmptyCompletion { detail, .. } = err else {
                panic!("expected EmptyCompletion, got {err:?}");
            };
            assert!(
                detail.contains(
                    "(effort: not set (vendor default); reasoning_tokens: not reported; \
                     max_tokens: 1000)"
                ),
                "{detail}"
            );
        }

        /// The streamed terminal reports the same facts, with the count from the usage frame.
        #[tokio::test]
        async fn a_streamed_length_truncated_empty_answer_reports_the_same_facts() {
            use futures::StreamExt;
            let mut server = Server::new_async().await;
            let sse = format!(
                "data: {}\n\ndata: {}\n\ndata: [DONE]\n\n",
                json!({"choices": [{"index": 0, "delta": {"content": ""}, "finish_reason": "length"}]}),
                json!({"choices": [], "usage": {
                    "prompt_tokens": 9,
                    "completion_tokens": 4096,
                    "total_tokens": 4105,
                    "completion_tokens_details": {"reasoning_tokens": 4096}
                }}),
            );
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_body(sse)
                .create_async()
                .await;

            let stream = adapter_over(&server.url(), astra(false))
                .generate_stream(request_for(ASTRA).with_reasoning(High))
                .await
                .expect("the stream opens");
            let mut stream = Box::into_pin(stream);
            let mut detail = None;
            while let Some(item) = stream.next().await {
                if let Err(LlmError::EmptyCompletion { detail: d, .. }) = item {
                    detail = Some(d);
                }
            }
            let detail = detail.expect("the terminal item is an EmptyCompletion");
            assert!(
                detail.contains("(effort: high; reasoning_tokens: 4096; max_tokens: 1000)"),
                "{detail}"
            );
        }

        /// D-09: `check_reasoning` answers with this adapter's own `llm.openai.reasoning_*`
        /// defaults, and agrees with what `generate` does for the same effort.
        #[tokio::test]
        async fn openai_check_reasoning_consults_the_provider_defaults() {
            const PROBE: &str = "probe-model";
            let mut server = Server::new_async().await;
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_body(ok_body())
                .expect_at_least(0)
                .create_async()
                .await;
            let over = ModelOverride {
                effort: Some(EffortSupport::Supported(EffortLevels::new([Low, High]))),
                ..ModelOverride::default()
            };
            let adapter = |effort: Option<ReasoningEffort>, fallback: Option<ReasoningFallback>| {
                let mut config =
                    OpenAIConfig::new("test-key".to_string(), OPENAI_DEFAULT_MODEL.to_string())
                        .with_base_url(server.url())
                        .with_model_overrides(BTreeMap::from([(PROBE.to_string(), over.clone())]));
                if let Some(effort) = effort {
                    config = config.with_reasoning_effort(effort);
                }
                if let Some(fallback) = fallback {
                    config = config.with_reasoning_fallback(fallback);
                }
                OpenAIAdapter::new(config).expect("a valid override builds")
            };

            // A provider fallback substitutes an agent effort the model lacks.
            let substituting = adapter(None, Some(ReasoningFallback::NearestLower));
            assert!(
                substituting
                    .check_reasoning(PROBE, Some(Medium), None)
                    .is_ok()
            );
            assert!(
                substituting
                    .generate(request_for(PROBE).with_reasoning(Medium))
                    .await
                    .is_ok()
            );

            // A provider default effort the model lacks is refused for a caller who sets none.
            let defaulted = adapter(Some(Medium), None);
            let LlmError::UnsupportedParameter {
                reason: checked, ..
            } = defaulted.check_reasoning(PROBE, None, None).unwrap_err()
            else {
                panic!("expected UnsupportedParameter");
            };
            let LlmError::UnsupportedParameter {
                reason: sent,
                param,
                ..
            } = defaulted.generate(request_for(PROBE)).await.unwrap_err()
            else {
                panic!("expected UnsupportedParameter");
            };
            assert_eq!(param, "reasoning_effort");
            assert_eq!(checked, sent);
            assert!(
                checked.ends_with("(set by `llm.openai.reasoning_effort`)"),
                "{checked}"
            );

            // A listed request effort is served under either default.
            for port in [&substituting, &defaulted] {
                assert!(port.check_reasoning(PROBE, Some(High), None).is_ok());
                assert!(
                    port.generate(request_for(PROBE).with_reasoning(High))
                        .await
                        .is_ok()
                );
            }

            // Nothing in force anywhere: nothing judged.
            assert!(
                adapter(None, None)
                    .check_reasoning(PROBE, None, None)
                    .is_ok()
            );
        }

        /// Send `request` through an adapter over a fresh mock; returns the raw request body
        /// (`None` when no HTTP call was made) and the result.
        async fn send_raw(
            effort: EffortSupport,
            request: LlmRequest,
        ) -> (Option<String>, Result<LlmResponse, LlmError>) {
            let mut server = Server::new_async().await;
            let captured: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
            let slot = Arc::clone(&captured);
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_body_from_request(move |req| {
                    *slot.lock().unwrap() =
                        Some(req.utf8_lossy_body().unwrap_or_default().into_owned());
                    ok_body()
                })
                .create_async()
                .await;
            let result = adapter_over(&server.url(), effort).generate(request).await;
            let body = captured.lock().unwrap().take();
            (body, result)
        }

        fn json_of(body: Option<String>) -> serde_json::Value {
            serde_json::from_str(&body.expect("a request reached the wire")).unwrap()
        }

        /// The transcript date every probed OpenAI model carries (run 1).
        const PROBED_ON: &str = "2026-10-22";

        /// `(model, levels, off, auto)` as `51-EFFORT-PROBE.md` evidences them (run 1): levels
        /// accepted through the top-level `reasoning_effort`; `off` = `none` accepted (200, 0
        /// reasoning tokens); `auto` = the default call reported more than 0 reasoning tokens.
        #[allow(clippy::type_complexity)]
        fn transcript() -> Vec<(&'static str, Vec<ReasoningEffort>, bool, bool)> {
            let lmhx = vec![Low, Medium, High, XHigh];
            let mlmh = vec![Minimal, Low, Medium, High];
            vec![
                ("gpt-5.4-nano", lmhx.clone(), true, false),
                ("gpt-6.1-sol", lmhx.clone(), false, true),
                ("gpt-6-sol", lmhx.clone(), true, true),
                ("gpt-6-luna", lmhx.clone(), true, true),
                ("gpt-6-astra", lmhx.clone(), false, true),
                ("gpt-5.6-sol", lmhx.clone(), true, false),
                ("gpt-5.6-luna", lmhx.clone(), true, true),
                ("gpt-5.6-terra", lmhx.clone(), true, true),
                ("gpt-5.5", lmhx.clone(), true, true),
                ("gpt-5.4", lmhx.clone(), true, false),
                ("gpt-5.4-mini", lmhx.clone(), true, false),
                ("gpt-5.2", lmhx.clone(), true, false),
                // xhigh and max drew 400 on gpt-5.1.
                ("gpt-5.1", vec![Low, Medium, High], true, false),
                ("gpt-5", mlmh.clone(), false, true),
                ("gpt-5-mini", mlmh.clone(), false, false),
                ("gpt-5-nano", mlmh, false, true),
                // o3 accepted low, medium, high and xhigh; `none` drew 400; default 0 tokens.
                ("o3", lmhx, false, false),
            ]
        }

        fn expected(levels: &[ReasoningEffort], off: bool, auto: bool) -> EffortSupport {
            EffortSupport::Supported(
                EffortLevels::new(levels.iter().copied())
                    .with_off(off)
                    .with_auto(auto),
            )
        }

        fn seeded_adapter(base_url: &str) -> OpenAIAdapter {
            let config =
                OpenAIConfig::new("test-key".to_string(), OPENAI_DEFAULT_MODEL.to_string())
                    .with_base_url(base_url);
            OpenAIAdapter::new(config).expect("a plain config builds")
        }

        /// Send `request` through an adapter with no override at all (the seeded rows only).
        async fn send_seeded(
            request: LlmRequest,
        ) -> (Option<String>, Result<LlmResponse, LlmError>) {
            let mut server = Server::new_async().await;
            let captured: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
            let slot = Arc::clone(&captured);
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_body_from_request(move |req| {
                    *slot.lock().unwrap() =
                        Some(req.utf8_lossy_body().unwrap_or_default().into_owned());
                    ok_body()
                })
                .create_async()
                .await;
            let result = seeded_adapter(&server.url()).generate(request).await;
            let body = captured.lock().unwrap().take();
            (body, result)
        }

        #[test]
        fn openai_effort_seed_matches_the_transcript() {
            let adapter = seeded_adapter("https://example.invalid/v1");
            for (model, levels, off, auto) in transcript() {
                let profile = adapter
                    .model_profile(model)
                    .unwrap_or_else(|| panic!("{model}: no profile"));
                assert_eq!(profile.effort, expected(&levels, off, auto), "{model}");
                assert_eq!(
                    profile.effort_verified_on.as_deref(),
                    Some(PROBED_ON),
                    "{model}"
                );
            }
            // Not probed (the planner excluded them): D-02, the owner's answer "unmeasured".
            for model in ["gpt-4o-mini", "chat-latest"] {
                let profile = adapter.model_profile(model).unwrap();
                assert_eq!(profile.effort, EffortSupport::Unmeasured, "{model}");
                assert_eq!(profile.effort_verified_on, None, "{model}");
            }
        }

        #[tokio::test]
        async fn each_evidenced_level_sends_that_reasoning_effort_spelling() {
            for (model, levels, ..) in transcript() {
                for level in levels {
                    let (body, result) =
                        send_seeded(request_for(model).with_reasoning(level)).await;
                    result.unwrap_or_else(|e| panic!("{model}/{level}: {e}"));
                    let body = json_of(body);
                    assert_eq!(body["reasoning_effort"], level.to_string(), "{model}");
                }
            }
        }

        #[tokio::test]
        async fn off_sends_none_only_where_none_was_accepted() {
            for (model, _, off, _) in transcript() {
                let (body, result) = send_seeded(request_for(model).with_reasoning(Off)).await;
                if off {
                    result.unwrap_or_else(|e| panic!("{model}: {e}"));
                    assert_eq!(json_of(body)["reasoning_effort"], "none", "{model}");
                } else {
                    assert!(
                        body.is_none(),
                        "{model}: a rejected `none` reached the wire"
                    );
                    assert!(
                        matches!(result, Err(LlmError::UnsupportedParameter { .. })),
                        "{model}: {result:?}"
                    );
                }
            }
        }

        #[tokio::test]
        async fn auto_is_seeded_only_where_the_default_call_reasoned() {
            for (model, _, _, auto) in transcript() {
                let (body, result) = send_seeded(request_for(model).with_reasoning(Auto)).await;
                if auto {
                    let response = result.unwrap_or_else(|e| panic!("{model}: {e}"));
                    assert!(json_of(body).get("reasoning_effort").is_none(), "{model}");
                    assert_eq!(response.metadata[REASONING_EFFECTIVE_METADATA_KEY], "auto");
                } else {
                    assert!(body.is_none(), "{model}");
                    assert!(
                        matches!(result, Err(LlmError::UnsupportedParameter { .. })),
                        "{model}: {result:?}"
                    );
                }
            }
        }

        #[tokio::test]
        async fn a_level_the_probe_rejected_and_every_budget_refuse_before_http() {
            for (model, levels, ..) in transcript() {
                let mut refused: Vec<ReasoningEffort> = ReasoningEffort::LEVELS
                    .into_iter()
                    .filter(|level| !levels.contains(level))
                    .collect();
                refused.push(ReasoningEffort::Budget(2048));
                for effort in refused {
                    let (body, result) =
                        send_seeded(request_for(model).with_reasoning(effort)).await;
                    assert!(body.is_none(), "{model}/{effort}: reached the wire");
                    assert!(
                        matches!(result, Err(LlmError::UnsupportedParameter { .. })),
                        "{model}/{effort}: {result:?}"
                    );
                }
            }
        }

        #[tokio::test]
        async fn an_unprobed_seeded_model_refuses_an_explicit_effort() {
            for model in ["gpt-4o-mini", "chat-latest"] {
                let (body, result) = send_seeded(request_for(model).with_reasoning(High)).await;
                assert!(body.is_none(), "{model}");
                assert!(
                    matches!(result, Err(LlmError::UnsupportedParameter { .. })),
                    "{model}: {result:?}"
                );
            }
        }

        #[tokio::test]
        async fn a_listed_level_adds_exactly_the_top_level_effort_field() {
            let (unset, _) = send_raw(astra(false), request_for(ASTRA)).await;
            let (set, result) =
                send_raw(astra(false), request_for(ASTRA).with_reasoning(High)).await;
            let metadata = result.expect("a listed level is accepted").metadata;

            let unset = unset.unwrap();
            let prefix = unset.strip_suffix('}').expect("a JSON object");
            assert_eq!(
                set.unwrap(),
                format!("{prefix},\"reasoning_effort\":\"high\"}}")
            );
            assert_eq!(metadata[REASONING_REQUESTED_METADATA_KEY], "high");
            assert_eq!(metadata[REASONING_EFFECTIVE_METADATA_KEY], "high");
        }

        #[tokio::test]
        async fn an_unset_effort_sends_no_field_and_stamps_nothing() {
            let (body, result) = send_raw(astra(true), request_for(ASTRA)).await;
            let metadata = result.expect("accepted").metadata;
            assert!(!body.unwrap().contains("reasoning_effort"));
            assert!(!metadata.contains_key(REASONING_REQUESTED_METADATA_KEY));
            assert!(!metadata.contains_key(REASONING_EFFECTIVE_METADATA_KEY));
        }

        #[tokio::test]
        async fn off_is_refused_before_http_when_the_model_cannot_turn_reasoning_off() {
            let (body, result) =
                send_raw(astra(false), request_for(ASTRA).with_reasoning(Off)).await;
            assert!(body.is_none(), "no HTTP call: {body:?}");
            let error = result.expect_err("off is not offered");
            assert_eq!(error.transience(), Transience::Permanent);
            assert!(matches!(error, LlmError::UnsupportedParameter { .. }));
        }

        #[tokio::test]
        async fn off_sends_none_when_the_model_can_turn_reasoning_off() {
            let (body, result) =
                send_raw(astra(true), request_for(ASTRA).with_reasoning(Off)).await;
            let metadata = result.expect("accepted").metadata;
            assert_eq!(json_of(body)["reasoning_effort"], "none");
            assert_eq!(metadata[REASONING_REQUESTED_METADATA_KEY], "off");
            assert_eq!(metadata[REASONING_EFFECTIVE_METADATA_KEY], "off");
        }

        #[tokio::test]
        async fn auto_sends_no_field_but_is_stamped() {
            let (body, result) =
                send_raw(astra(false), request_for(ASTRA).with_reasoning(Auto)).await;
            let metadata = result.expect("accepted").metadata;
            assert!(json_of(body).get("reasoning_effort").is_none());
            assert_eq!(metadata[REASONING_REQUESTED_METADATA_KEY], "auto");
            assert_eq!(metadata[REASONING_EFFECTIVE_METADATA_KEY], "auto");
        }

        #[tokio::test]
        async fn a_substituting_fallback_sends_the_nearest_level_and_records_both() {
            let (body, result) = send_raw(
                astra(false),
                request_for(ASTRA)
                    .with_reasoning(Max)
                    .with_reasoning_fallback(ReasoningFallback::NearestLower),
            )
            .await;
            let metadata = result.expect("substituted").metadata;
            assert_eq!(json_of(body)["reasoning_effort"], "xhigh");
            assert_eq!(metadata[REASONING_REQUESTED_METADATA_KEY], "max");
            assert_eq!(metadata[REASONING_EFFECTIVE_METADATA_KEY], "xhigh");
        }

        #[tokio::test]
        async fn a_missing_level_without_a_fallback_and_a_budget_are_refused_before_http() {
            let with_budget = EffortSupport::Supported(
                EffortLevels::new([High]).with_budget(BudgetBounds::new(1, 4096)),
            );
            let (body, result) = send_raw(
                with_budget,
                request_for(ASTRA).with_reasoning(
                    paladin_ports::output::llm_port::ReasoningEffort::Budget(1000),
                ),
            )
            .await;
            assert!(body.is_none());
            assert!(matches!(result, Err(LlmError::UnsupportedParameter { .. })));

            let (body, result) =
                send_raw(astra(false), request_for(ASTRA).with_reasoning(Max)).await;
            assert!(body.is_none());
            assert!(matches!(result, Err(LlmError::UnsupportedParameter { .. })));
        }

        #[tokio::test]
        async fn an_unmeasured_model_names_the_override_key() {
            let (body, result) =
                send_raw(astra(false), request_for("gpt-other").with_reasoning(High)).await;
            assert!(body.is_none());
            match result {
                Err(LlmError::UnsupportedParameter { reason, .. }) => {
                    assert!(
                        reason.contains("llm.openai.models.gpt-other.effort"),
                        "{reason}"
                    );
                }
                other => panic!("expected UnsupportedParameter, got {other:?}"),
            }
        }

        #[test]
        fn the_reported_profile_offers_no_budget() {
            let with_budget = EffortSupport::Supported(
                EffortLevels::new([High]).with_budget(BudgetBounds::new(1, 4096)),
            );
            let adapter = adapter_over("http://localhost:1", with_budget);
            let EffortSupport::Supported(levels) = adapter.model_profile(ASTRA).unwrap().effort
            else {
                panic!("a level-carrying wire keeps the override Supported");
            };
            assert_eq!(levels.budget, None);
        }

        async fn stream_body_and_chunks(
            request: LlmRequest,
        ) -> (Option<String>, Result<Vec<StreamingResponse>, LlmError>) {
            let mut server = Server::new_async().await;
            let captured: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
            let slot = Arc::clone(&captured);
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_header("content-type", "text/event-stream")
                .with_body_from_request(move |req| {
                    *slot.lock().unwrap() =
                        Some(req.utf8_lossy_body().unwrap_or_default().into_owned());
                    concat!(
                        "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"Hi\"},\"finish_reason\":null}]}\n\n",
                        "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"\"},\"finish_reason\":\"stop\"}]}\n\n",
                        "data: [DONE]\n\n",
                    )
                    .as_bytes()
                    .to_vec()
                })
                .create_async()
                .await;
            let adapter = adapter_over(&server.url(), astra(false));
            let outcome = match adapter.generate_stream(request).await {
                Err(error) => Err(error),
                Ok(stream) => {
                    let mut stream = Box::into_pin(stream);
                    let mut chunks = Vec::new();
                    while let Some(item) = stream.next().await {
                        chunks.push(item.expect("every scripted item is Ok"));
                    }
                    Ok(chunks)
                }
            };
            let body = captured.lock().unwrap().take();
            (body, outcome)
        }

        #[tokio::test]
        async fn the_stream_sends_the_same_field_and_stamps_only_the_terminal_chunk() {
            let (body, chunks) =
                stream_body_and_chunks(request_for(ASTRA).with_reasoning(High)).await;
            let body = json_of(body);
            assert_eq!(body["reasoning_effort"], "high");
            assert_eq!(body["stream"], true);

            let chunks = chunks.expect("the stream opens");
            let (terminal, earlier) = chunks.split_last().expect("a terminal chunk");
            assert_eq!(terminal.metadata[REASONING_REQUESTED_METADATA_KEY], "high");
            assert_eq!(terminal.metadata[REASONING_EFFECTIVE_METADATA_KEY], "high");
            for chunk in earlier {
                assert!(chunk.metadata.is_empty(), "earlier chunk: {chunk:?}");
            }
        }

        #[tokio::test]
        async fn a_refused_effort_fails_the_stream_before_any_http_call() {
            let (body, outcome) =
                stream_body_and_chunks(request_for(ASTRA).with_reasoning(Max)).await;
            assert!(body.is_none());
            assert!(matches!(
                outcome,
                Err(LlmError::UnsupportedParameter { .. })
            ));
        }
    }

    // ── Phase 67 (REASON-08, D-01..D-05): the operator's reasoning-budget policy and floor ──

    mod reasoning_budget_wiring {
        use super::*;
        use crate::registry::ModelOverride;
        use crate::sampling::{
            MAX_TOKENS_EFFECTIVE_METADATA_KEY, MAX_TOKENS_REQUESTED_METADATA_KEY,
        };
        use mockito::Server;
        use paladin_core::platform::container::prompt::UserPrompt;
        use serde_json::json;
        use std::sync::{Arc, Mutex};

        const MODEL: &str = "gpt-4o-mini";
        const FLOOR_KEY: &str = "llm.openai.models.gpt-4o-mini.reasoning_budget_floor";

        fn ok_body() -> Vec<u8> {
            json!({
                "id": "cmpl-1",
                "model": MODEL,
                "choices": [{
                    "index": 0,
                    "message": {"role": "assistant", "content": "ok"},
                    "finish_reason": "stop"
                }],
                "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
            })
            .to_string()
            .into_bytes()
        }

        /// A `ModelOverride` read from YAML text, through the loader application settings use.
        fn override_from(yaml: &str) -> ModelOverride {
            config::Config::builder()
                .add_source(config::File::from_str(yaml, config::FileFormat::Yaml))
                .build()
                .expect("the YAML builds")
                .try_deserialize()
                .expect("the block deserializes")
        }

        fn request_capped(max_tokens: Option<u32>) -> LlmRequest {
            let mut request = LlmRequest::new(
                MODEL,
                PromptItem::new(PromptType::User(UserPrompt {
                    query: "Hello".to_string(),
                    context: None,
                }))
                .expect("a user prompt must build"),
            );
            request.prompt.entity.data.parameters.max_tokens = max_tokens;
            request
        }

        /// Send a request with `max_tokens` through an adapter whose `gpt-4o-mini` block is
        /// `yaml`. Returns the raw body (`None` when no HTTP request was made) and the result.
        async fn send(
            yaml: &str,
            max_tokens: Option<u32>,
        ) -> (Option<String>, Result<LlmResponse, LlmError>) {
            send_with_provider_budget(yaml, ReasoningBudget::default(), max_tokens).await
        }

        /// [`send`] with a provider-level budget on the adapter config as well (plan 67-05).
        async fn send_with_provider_budget(
            yaml: &str,
            provider_budget: ReasoningBudget,
            max_tokens: Option<u32>,
        ) -> (Option<String>, Result<LlmResponse, LlmError>) {
            let mut server = Server::new_async().await;
            let captured: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
            let slot = Arc::clone(&captured);
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_body_from_request(move |req| {
                    *slot.lock().unwrap() =
                        Some(req.utf8_lossy_body().unwrap_or_default().into_owned());
                    ok_body()
                })
                .expect_at_least(0)
                .create_async()
                .await;
            let config =
                OpenAIConfig::new("test-key".to_string(), OPENAI_DEFAULT_MODEL.to_string())
                    .with_base_url(server.url())
                    .with_reasoning_budget(provider_budget)
                    .with_model_overrides(BTreeMap::from([(
                        MODEL.to_string(),
                        override_from(yaml),
                    )]));
            let adapter = OpenAIAdapter::new(config).expect("a valid override builds");
            let result = adapter.generate(request_capped(max_tokens)).await;
            let body = captured.lock().unwrap().take();
            (body, result)
        }

        fn sent_cap(body: Option<String>) -> serde_json::Value {
            let body: serde_json::Value =
                serde_json::from_str(&body.expect("a request reached the wire")).unwrap();
            body["max_completion_tokens"].clone()
        }

        fn block(policy: &str, floor: u32) -> String {
            format!(
                "reasoning: true\nreasoning_budget_policy: {policy}\nreasoning_budget_floor: {floor}\n"
            )
        }

        #[tokio::test]
        async fn refuse_fails_before_http_naming_the_model_cap_floor_and_key() {
            let (body, result) = send(&block("refuse", 2048), Some(1000)).await;
            assert!(body.is_none(), "a refused call sends no HTTP request");
            let error = result.expect_err("1000 is below the floor of 2048");
            assert!(
                matches!(&error, LlmError::UnsupportedParameter { param, .. } if param == "max_tokens"),
                "{error:?}"
            );
            let text = error.to_string();
            for needle in ["max_tokens", MODEL, "1000", "2048", FLOOR_KEY] {
                assert!(text.contains(needle), "`{needle}` missing from: {text}");
            }
        }

        // ── Plan 67-05 (D-02): the provider-level statement, with a per-model override ──

        const PROVIDER_FLOOR_KEY: &str = "llm.openai.reasoning_budget_floor";

        fn provider_refuse(floor: u32) -> ReasoningBudget {
            use crate::reasoning_budget::ReasoningBudgetPolicy;
            ReasoningBudget::new(Some(ReasoningBudgetPolicy::Refuse), Some(floor))
        }

        #[tokio::test]
        async fn a_provider_level_floor_applies_to_a_reasoning_model_and_names_its_own_key() {
            let (body, result) =
                send_with_provider_budget("reasoning: true\n", provider_refuse(2048), Some(1000))
                    .await;
            assert!(body.is_none(), "a refused call sends no HTTP request");
            let text = result
                .expect_err("1000 is below the provider-level floor of 2048")
                .to_string();
            for needle in [MODEL, "1000", "2048", PROVIDER_FLOOR_KEY] {
                assert!(text.contains(needle), "`{needle}` missing from: {text}");
            }
        }

        #[tokio::test]
        async fn a_per_model_policy_overrides_the_provider_level_policy_field_by_field() {
            // The per-model `ignore` wins for the policy; the floor still comes from the provider.
            let (body, result) = send_with_provider_budget(
                "reasoning: true\nreasoning_budget_policy: ignore\n",
                provider_refuse(2048),
                Some(1000),
            )
            .await;
            result.expect("the per-model `ignore` lets the request through");
            assert_eq!(sent_cap(body), 1000);

            // A per-model floor replaces the provider floor: 500 is below 1000 but a cap of 1000
            // meets it.
            let (body, result) = send_with_provider_budget(
                "reasoning: true\nreasoning_budget_floor: 500\n",
                provider_refuse(2048),
                Some(1000),
            )
            .await;
            result.expect("the per-model floor of 500 is met");
            assert_eq!(sent_cap(body), 1000);
        }

        #[tokio::test]
        async fn a_provider_level_floor_leaves_a_non_reasoning_model_alone() {
            let (body, result) =
                send_with_provider_budget("reasoning: false\n", provider_refuse(2048), Some(1000))
                    .await;
            result.expect("a model that does not reason is not judged");
            assert_eq!(sent_cap(body), 1000);
        }

        #[tokio::test]
        async fn refuse_lets_a_cap_equal_to_the_floor_through() {
            let (body, result) = send(&block("refuse", 2048), Some(2048)).await;
            result.expect("a cap equal to the floor does not fire");
            assert_eq!(sent_cap(body), 2048);
        }

        #[tokio::test]
        async fn raise_sends_the_floor_and_records_both_values() {
            let (body, result) = send(&block("raise", 2048), Some(1000)).await;
            let response = result.expect("a raised call succeeds");
            assert_eq!(sent_cap(body), 2048);
            assert_eq!(response.metadata[MAX_TOKENS_REQUESTED_METADATA_KEY], "1000");
            assert_eq!(response.metadata[MAX_TOKENS_EFFECTIVE_METADATA_KEY], "2048");
        }

        #[tokio::test]
        async fn warn_and_ignore_send_the_explicit_cap_unchanged_and_add_no_metadata() {
            for policy in ["warn", "ignore"] {
                let (body, result) = send(&block(policy, 2048), Some(1000)).await;
                let response = result.expect("the call is sent");
                assert_eq!(sent_cap(body), 1000, "{policy}");
                assert!(
                    !response
                        .metadata
                        .contains_key(MAX_TOKENS_REQUESTED_METADATA_KEY)
                        && !response
                            .metadata
                            .contains_key(MAX_TOKENS_EFFECTIVE_METADATA_KEY),
                    "{policy}: {:?}",
                    response.metadata
                );
            }
        }

        #[tokio::test]
        async fn an_unset_policy_defaults_to_warn() {
            let (body, result) = send(
                "reasoning: true\nreasoning_budget_floor: 2048\n",
                Some(1000),
            )
            .await;
            result.expect("warn sends the request");
            assert_eq!(sent_cap(body), 1000);
        }

        #[tokio::test]
        async fn with_no_floor_every_policy_is_inert() {
            for policy in ["ignore", "warn", "refuse", "raise"] {
                let yaml = format!("reasoning: true\nreasoning_budget_policy: {policy}\n");
                let (body, result) = send(&yaml, Some(1000)).await;
                let response = result.expect("no floor, nothing fires");
                assert_eq!(sent_cap(body), 1000, "{policy}");
                assert!(
                    !response
                        .metadata
                        .contains_key(MAX_TOKENS_REQUESTED_METADATA_KEY),
                    "{policy}"
                );
            }
        }

        #[tokio::test]
        async fn raise_lifts_the_compiled_default_only_when_the_floor_is_above_it() {
            // No cap on the request: the 4096 default is the effective cap.
            let (body, result) = send(&block("raise", 8000), None).await;
            let response = result.expect("raised");
            assert_eq!(sent_cap(body), 8000);
            assert_eq!(response.metadata[MAX_TOKENS_REQUESTED_METADATA_KEY], "4096");
            assert_eq!(response.metadata[MAX_TOKENS_EFFECTIVE_METADATA_KEY], "8000");

            let (body, result) = send(&block("raise", 3000), None).await;
            let response = result.expect("not raised");
            assert_eq!(sent_cap(body), 4096);
            assert!(
                !response
                    .metadata
                    .contains_key(MAX_TOKENS_REQUESTED_METADATA_KEY)
            );
        }

        #[tokio::test]
        async fn a_non_reasoning_model_is_never_judged() {
            let yaml =
                "reasoning: false\nreasoning_budget_policy: refuse\nreasoning_budget_floor: 2048\n";
            let (body, result) = send(yaml, Some(1000)).await;
            result.expect("a model that does not reason is not judged");
            assert_eq!(sent_cap(body), 1000);
        }

        #[tokio::test]
        async fn raise_to_a_floor_above_the_profile_maximum_is_refused_before_http() {
            let yaml = format!("{}max_output_tokens: 3000\n", block("raise", 5000));
            let (body, result) = send(&yaml, Some(1000)).await;
            assert!(body.is_none(), "no HTTP request");
            let text = result.expect_err("5000 cannot be reached").to_string();
            for needle in ["5000", "3000", FLOOR_KEY] {
                assert!(text.contains(needle), "`{needle}` missing from: {text}");
            }
        }

        #[tokio::test]
        async fn the_effective_cap_is_still_held_to_the_profile_maximum_after_the_judgement() {
            // A cap above the floor is not the policy's business, but the profile maximum still
            // refuses it afterwards (`check_max_tokens`).
            let yaml = format!("{}max_output_tokens: 3000\n", block("raise", 2000));
            let (body, result) = send(&yaml, Some(5000)).await;
            assert!(body.is_none(), "no HTTP request");
            assert!(
                matches!(result, Err(LlmError::InvalidPrompt(_))),
                "{result:?}"
            );

            // A raise to a floor at or under the maximum is sent.
            let (body, result) = send(&yaml, Some(100)).await;
            result.expect("raised within the maximum");
            assert_eq!(sent_cap(body), 2000);
        }
    }

    // ── Shared conformance suite (D-19, plan 31-04) ──
    //
    // Nested in its own module (rather than inline in `mod tests`) so every generated test's
    // full path contains "conformance" -- `cargo test --lib conformance` (the plan's own
    // acceptance criterion) selects it by that substring. Bodies below mirror the
    // `streaming_usage_wiring` module's own hand-written tests above, adapted to
    // `ConformanceFixture`'s shape.
    mod conformance_suite {
        use super::*;
        use serde_json::json;
        use std::sync::Arc;

        struct OpenAiFixture;

        impl crate::conformance::ConformanceFixture for OpenAiFixture {
            /// The top-level `reasoning_effort`.
            fn effort_wire_value(body: &serde_json::Value) -> Option<String> {
                crate::conformance::chat_effort_wire_value(body)
            }

            const WIRE: crate::conformance::Wire = crate::conformance::Wire::OpenAiChat;

            // OpenAI has no adapter-level default model (the model arrives per request), so the
            // capability cases measure the adapter-wide declaration the way it applies to an
            // unseeded id: `gpt-4o` resolves to the adapter-wide fallback profile, whose window is
            // the declared 128,000 `get_capabilities` returns. (A seeded id such as `gpt-5.4-nano`
            // legitimately differs from the adapter-wide figure, see
            // `openai_default_model_is_seeded`.)
            fn default_model() -> &'static str {
                "gpt-4o"
            }

            fn provider_name() -> &'static str {
                "openai"
            }

            fn adapter(base_url: &str) -> Arc<dyn LlmPort> {
                Arc::new(
                    OpenAIAdapter::new(OpenAIConfig {
                        api_key: "test-key".to_string(),
                        base_url: base_url.to_string(),
                        organization: None,
                        timeout_seconds: 5,
                        max_retries: 0,
                        max_tokens: Some(4096),
                        context_window: None,
                        model: OPENAI_DEFAULT_MODEL.to_string(),
                        model_overrides: BTreeMap::new(),
                        reasoning_effort: None,
                        reasoning_fallback: None,
                        reasoning_budget: ReasoningBudget::default(),
                    })
                    .expect("test config must build a valid adapter"),
                )
            }

            /// The chat adapter of [`Self::adapter`], with a `gpt-4o` override that makes the
            /// model reasoning and carries the reasoning-budget policy and floor.
            fn adapter_with_reasoning_budget(
                base_url: &str,
                policy: crate::reasoning_budget::ReasoningBudgetPolicy,
                floor: u32,
            ) -> Option<Arc<dyn LlmPort>> {
                let budgeted = crate::registry::ModelOverride {
                    reasoning: Some(true),
                    reasoning_budget_policy: Some(policy),
                    reasoning_budget_floor: Some(floor),
                    ..crate::registry::ModelOverride::default()
                };
                Some(Arc::new(
                    OpenAIAdapter::new(OpenAIConfig {
                        api_key: "test-key".to_string(),
                        base_url: base_url.to_string(),
                        organization: None,
                        timeout_seconds: 5,
                        max_retries: 0,
                        max_tokens: Some(4096),
                        context_window: None,
                        model: OPENAI_DEFAULT_MODEL.to_string(),
                        model_overrides: BTreeMap::from([(
                            Self::default_model().to_string(),
                            budgeted,
                        )]),
                        reasoning_effort: None,
                        reasoning_fallback: None,
                        reasoning_budget: ReasoningBudget::default(),
                    })
                    .expect("test config must build a valid adapter"),
                ))
            }

            fn success_body() -> String {
                json!({
                    "id": "cmpl-1",
                    "model": "gpt-4o",
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": "Hi there"},
                        "finish_reason": "stop"
                    }],
                    "usage": {"prompt_tokens": 5, "completion_tokens": 3, "total_tokens": 8}
                })
                .to_string()
            }

            fn stream_body() -> String {
                // D-19: the trailing empty-`choices` usage frame carries the SAME figures as
                // `success_body()` above -- the shared parity case asserts equality.
                // `OpenAIStreamChoice.index` is a required (non-`Option`) field on this
                // adapter's OWN stream struct (unlike `CompatEngine`'s shape), so every choice
                // object below carries it.
                concat!(
                    "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"Hel\"},\"finish_reason\":null}]}\n\n",
                    "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"lo \"},\"finish_reason\":null}]}\n\n",
                    "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"world\"},\"finish_reason\":\"stop\"}]}\n\n",
                    "data: {\"id\":\"1\",\"choices\":[],\"usage\":{\"prompt_tokens\":5,\"completion_tokens\":3,\"total_tokens\":8}}\n\n",
                    "data: [DONE]\n\n",
                )
                .to_string()
            }

            fn error_body(status: u16) -> String {
                json!({"error": {"message": format!("mock error for status {status}"), "type": "mock_error"}})
                    .to_string()
            }
        }

        crate::llm_conformance_suite!(OpenAiFixture);
    }

    // ── Shared conformance suite on the Responses wire (Phase 66, plan 66-11) ──
    //
    // The same fixed case list as `conformance_suite`, with the adapter's seeded ids, the suite's
    // request model and its unprofiled id all moved onto the Responses wire by a `wire:
    // responses` override, so every case is measured against `/responses` rather than silently
    // re-measuring the chat wire. The per-wire expectations (post-send statuses are `Permanent`,
    // a frame past the terminal event is never read, the unset body is its own golden file) are
    // stated in `conformance.rs` against `Wire::OpenAiResponses`, never skipped.
    mod responses_conformance_suite {
        use super::*;
        use crate::registry::{ModelOverride, seeded};
        use serde_json::json;
        use std::sync::Arc;

        struct OpenAiResponsesFixture;

        /// The Responses body every non-streaming case answers: `"Hi there"` with usage 5/3/8.
        fn completed_body() -> String {
            json!({
                "id": "resp_1",
                "object": "response",
                "status": "completed",
                "model": "gpt-5.5-pro",
                "output": [{"type": "message", "role": "assistant", "content": [
                    {"type": "output_text", "text": "Hi there"}
                ]}],
                "usage": {"input_tokens": 5, "output_tokens": 3, "total_tokens": 8}
            })
            .to_string()
        }

        /// One SSE event as the vendor frames it: `event:` then `data:` carrying the same `type`.
        fn event(data: serde_json::Value) -> String {
            let name = data["type"].as_str().unwrap_or("unknown").to_string();
            format!("event: {name}\ndata: {data}\n\n")
        }

        fn text_delta(text: &str) -> String {
            event(json!({
                "type": "response.output_text.delta",
                "output_index": 0,
                "delta": text
            }))
        }

        impl crate::conformance::ConformanceFixture for OpenAiResponsesFixture {
            const WIRE: crate::conformance::Wire = crate::conformance::Wire::OpenAiResponses;

            /// The level sits at `reasoning.effort` on this wire.
            fn effort_wire_value(body: &serde_json::Value) -> Option<String> {
                body.get("reasoning")
                    .and_then(|reasoning| reasoning.get("effort"))
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_string)
            }

            /// A pro model: served over `/responses` with no override at all.
            fn default_model() -> &'static str {
                "gpt-5.5-pro"
            }

            fn provider_name() -> &'static str {
                "openai"
            }

            /// The Responses wire's unset-effort body is its own golden file; `openai.json` pins
            /// the chat wire and is never touched.
            fn golden_name() -> &'static str {
                "openai-responses"
            }

            /// The parser stops reading at the terminal event (plan 66-10), so a malformed frame
            /// appended to a complete stream is past the end, not an error.
            fn malformed_frame() -> crate::conformance::MalformedFrame {
                crate::conformance::MalformedFrame::IgnoredAfterTerminal
            }

            fn adapter(base_url: &str) -> Arc<dyn LlmPort> {
                let responses = ModelOverride {
                    wire: Some(OpenAiWire::Responses),
                    ..ModelOverride::default()
                };
                let model_overrides: BTreeMap<String, ModelOverride> = seeded::OPENAI
                    .iter()
                    .map(|row| row.model)
                    .chain([
                        crate::conformance::REQUEST_MODEL,
                        crate::conformance::UNPROFILED_MODEL,
                    ])
                    .map(|id| (id.to_string(), responses.clone()))
                    .collect();
                Arc::new(
                    OpenAIAdapter::new(OpenAIConfig {
                        api_key: "test-key".to_string(),
                        base_url: base_url.to_string(),
                        organization: None,
                        timeout_seconds: 5,
                        max_retries: 0,
                        max_tokens: Some(4096),
                        context_window: None,
                        model: OPENAI_DEFAULT_MODEL.to_string(),
                        model_overrides,
                        reasoning_effort: None,
                        reasoning_fallback: None,
                        reasoning_budget: ReasoningBudget::default(),
                    })
                    .expect("test config must build a valid adapter"),
                )
            }

            /// The Responses adapter of [`Self::adapter`], with the default model made reasoning
            /// and carrying the reasoning-budget policy and floor (plan 67-12).
            fn adapter_with_reasoning_budget(
                base_url: &str,
                policy: crate::reasoning_budget::ReasoningBudgetPolicy,
                floor: u32,
            ) -> Option<Arc<dyn LlmPort>> {
                let responses = ModelOverride {
                    wire: Some(OpenAiWire::Responses),
                    ..ModelOverride::default()
                };
                let mut model_overrides: BTreeMap<String, ModelOverride> = seeded::OPENAI
                    .iter()
                    .map(|row| row.model)
                    .chain([
                        crate::conformance::REQUEST_MODEL,
                        crate::conformance::UNPROFILED_MODEL,
                    ])
                    .map(|id| (id.to_string(), responses.clone()))
                    .collect();
                model_overrides.insert(
                    Self::default_model().to_string(),
                    ModelOverride {
                        reasoning: Some(true),
                        reasoning_budget_policy: Some(policy),
                        reasoning_budget_floor: Some(floor),
                        ..responses
                    },
                );
                Some(Arc::new(
                    OpenAIAdapter::new(OpenAIConfig {
                        api_key: "test-key".to_string(),
                        base_url: base_url.to_string(),
                        organization: None,
                        timeout_seconds: 5,
                        max_retries: 0,
                        max_tokens: Some(4096),
                        context_window: None,
                        model: OPENAI_DEFAULT_MODEL.to_string(),
                        model_overrides,
                        reasoning_effort: None,
                        reasoning_fallback: None,
                        reasoning_budget: ReasoningBudget::default(),
                    })
                    .expect("test config must build a valid adapter"),
                ))
            }

            fn success_body() -> String {
                completed_body()
            }

            fn stream_body() -> String {
                // D-19: the terminal event carries the SAME usage figures (5/3/8) as
                // `success_body()` -- the shared parity case asserts equality.
                [
                    event(json!({"type": "response.created",
                        "response": {"status": "in_progress", "usage": null}})),
                    text_delta("Hel"),
                    text_delta("lo "),
                    text_delta("world"),
                    event(json!({"type": "response.completed", "response": {
                        "status": "completed",
                        "model": "gpt-5.5-pro",
                        "output": [],
                        "usage": {"input_tokens": 5, "output_tokens": 3, "total_tokens": 8}
                    }})),
                ]
                .concat()
            }

            fn error_body(status: u16) -> String {
                json!({"error": {"message": format!("mock error for status {status}"), "type": "mock_error"}})
                    .to_string()
            }
        }

        crate::llm_conformance_suite!(OpenAiResponsesFixture);

        /// The Responses wire's unset-effort golden body is pinned: it asks the vendor not to
        /// store the response, carries no `reasoning` key (no effort was requested), and carries
        /// the request's own output cap under the Responses name -- never the chat wire's name and
        /// never the adapter-wide 4096 default (D-20).
        #[test]
        fn the_unset_golden_carries_store_false_the_requests_cap_and_no_reasoning() {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/golden/reasoning_unset/openai-responses.json");
            let text = std::fs::read_to_string(&path).expect("the Responses golden body exists");
            assert_eq!(text.matches("\"store\":false").count(), 1, "{text}");
            let body: serde_json::Value = serde_json::from_str(&text).expect("the golden is JSON");
            assert!(body.get("reasoning").is_none(), "{body}");
            assert_eq!(body["max_output_tokens"], 1000, "{body}");
            assert!(body.get("max_completion_tokens").is_none(), "{body}");
            assert!(body.get("max_tokens").is_none(), "{body}");
        }

        // ---- Composition across the request, response and stream plans (66-06, 66-07, 66-08,
        // 66-10): the pieces each plan tested alone, run end to end through the public port. ----

        use futures::StreamExt;
        use mockito::Server;
        use paladin_core::platform::container::prompt::{PromptItem, PromptType, UserPrompt};
        use paladin_ports::output::llm_port::StreamingResponse;
        use std::sync::Mutex as StdMutex;

        const PRO: &str = "gpt-5.5-pro";

        /// An adapter at `base_url` with `max_retries: 3`, so a second request would show, and
        /// `overrides` as its per-model table.
        fn adapter_with(
            base_url: &str,
            overrides: BTreeMap<String, ModelOverride>,
        ) -> OpenAIAdapter {
            OpenAIAdapter::new(OpenAIConfig {
                api_key: "test-key".to_string(),
                base_url: base_url.to_string(),
                organization: None,
                timeout_seconds: 5,
                max_retries: 3,
                max_tokens: Some(4096),
                context_window: None,
                model: OPENAI_DEFAULT_MODEL.to_string(),
                model_overrides: overrides,
                reasoning_effort: None,
                reasoning_fallback: None,
                reasoning_budget: ReasoningBudget::default(),
            })
            .expect("test config must build a valid adapter")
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

        type Captured = Arc<StdMutex<Vec<String>>>;

        /// A `/responses` mock answering `body` with `content_type`, recording every request
        /// body, expected to be hit exactly `expect` times.
        async fn responses_mock(
            server: &mut mockito::ServerGuard,
            content_type: &str,
            body: String,
            expect: usize,
        ) -> (mockito::Mock, Captured) {
            let captured: Captured = Arc::new(StdMutex::new(Vec::new()));
            let writer = Arc::clone(&captured);
            let mock = server
                .mock("POST", "/responses")
                .with_status(200)
                .with_header("content-type", content_type)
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

        async fn no_chat(server: &mut mockito::ServerGuard) -> mockito::Mock {
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .expect(0)
                .create_async()
                .await
        }

        fn only_body(captured: &Captured) -> serde_json::Value {
            let bodies = captured.lock().expect("capture lock");
            assert_eq!(bodies.len(), 1, "exactly one request: {bodies:?}");
            serde_json::from_str(&bodies[0]).expect("the captured body is JSON")
        }

        fn summary_overrides() -> BTreeMap<String, ModelOverride> {
            BTreeMap::from([(
                PRO.to_string(),
                ModelOverride {
                    reasoning_summary: Some(crate::registry::ReasoningSummary::Auto),
                    ..ModelOverride::default()
                },
            )])
        }

        /// RESP-08 across plans 66-06 (the request carries `reasoning.summary`), 66-07 (the
        /// buffered summary reaches `LlmResponse.reasoning`) and 66-10 (a streamed summary
        /// reaches `StreamingResponse.reasoning`), end to end through `generate` and
        /// `generate_stream`.
        #[tokio::test]
        async fn a_summary_opt_in_round_trips_buffered_and_streamed() {
            // Buffered: the summary text of the `reasoning` item comes back typed.
            let buffered_body = json!({
                "id": "resp_1",
                "object": "response",
                "status": "completed",
                "model": PRO,
                "output": [
                    {"type": "reasoning", "summary": [
                        {"type": "summary_text", "text": "Weighed two readings."}
                    ]},
                    {"type": "message", "role": "assistant", "content": [
                        {"type": "output_text", "text": "Hi there"}
                    ]}
                ],
                "usage": {"input_tokens": 5, "output_tokens": 3, "total_tokens": 8}
            })
            .to_string();
            let mut server = Server::new_async().await;
            let (mock, captured) =
                responses_mock(&mut server, "application/json", buffered_body, 1).await;
            let chat = no_chat(&mut server).await;

            let response = adapter_with(&server.url(), summary_overrides())
                .generate(request_for(PRO))
                .await
                .expect("an opted-in buffered call succeeds");

            mock.assert_async().await;
            chat.assert_async().await;
            assert_eq!(only_body(&captured)["reasoning"]["summary"], "auto");
            assert_eq!(response.content, "Hi there");
            assert_eq!(response.reasoning.as_deref(), Some("Weighed two readings."));

            // Streamed: two summary deltas in order, then the text, then the terminal item.
            let stream_body = [
                event(json!({"type": "response.created",
                    "response": {"status": "in_progress", "usage": null}})),
                event(json!({"type": "response.reasoning_summary_text.delta",
                    "delta": "Weighed "})),
                event(json!({"type": "response.reasoning_summary_text.delta",
                    "delta": "two readings."})),
                text_delta("Hi there"),
                event(json!({"type": "response.completed", "response": {
                    "status": "completed",
                    "model": PRO,
                    "output": [],
                    "usage": {"input_tokens": 5, "output_tokens": 3, "total_tokens": 8}
                }})),
            ]
            .concat();
            let mut server = Server::new_async().await;
            let (mock, captured) =
                responses_mock(&mut server, "text/event-stream", stream_body, 1).await;
            let chat = no_chat(&mut server).await;

            let stream = adapter_with(&server.url(), summary_overrides())
                .generate_stream(request_for(PRO))
                .await
                .expect("an opted-in stream opens");
            let items: Vec<Result<StreamingResponse, LlmError>> =
                Box::into_pin(stream).collect().await;

            mock.assert_async().await;
            chat.assert_async().await;
            assert_eq!(only_body(&captured)["reasoning"]["summary"], "auto");
            let chunks: Vec<&StreamingResponse> = items
                .iter()
                .map(|item| item.as_ref().expect("no stream item is an error"))
                .collect();
            let fragments: Vec<&str> = chunks
                .iter()
                .filter_map(|chunk| chunk.reasoning.as_deref())
                .collect();
            assert_eq!(fragments, ["Weighed ", "two readings."]);
            let text: String = chunks.iter().map(|chunk| chunk.delta.as_str()).collect();
            assert_eq!(text, "Hi there");
        }

        /// D-14 (owner ruling, 2026-12-10, 66-SEED-PROBE.md P-09): each probe-accepted level,
        /// written as `llm.openai.models.gpt-5.5-pro.reasoning_summary` in YAML, loads through
        /// `openai_from_layers` and reaches the wire as `reasoning.summary` on a mock
        /// `/responses`, buffered and streamed.
        #[tokio::test]
        async fn a_yaml_summary_level_loads_and_reaches_the_wire() {
            for level in ["auto", "concise", "detailed"] {
                let yaml = format!(
                    "llm:\n  openai:\n    api_key: \"sk-block\"\n    models:\n      {PRO}:\n        \
                     reasoning_summary: {level}\n"
                );
                let llm = config::Config::builder()
                    .add_source(config::File::from_str(&yaml, config::FileFormat::Yaml))
                    .build()
                    .expect("the YAML must parse")
                    .get::<crate::config::llm::LlmConfig>("llm")
                    .expect("the llm section must deserialize");
                let block = llm.openai.expect("the openai block");
                let mut config = crate::config::bridge::openai_from_layers(
                    Some(&block),
                    Some(PRO),
                    &|_: &str| None,
                )
                .unwrap_or_else(|error| panic!("{level}: the level must load: {error}"));

                // Buffered.
                let mut server = Server::new_async().await;
                let (mock, captured) =
                    responses_mock(&mut server, "application/json", completed_body(), 1).await;
                let chat = no_chat(&mut server).await;
                config.base_url = server.url();
                OpenAIAdapter::new(config.clone())
                    .expect("the loaded config builds an adapter")
                    .generate(request_for(PRO))
                    .await
                    .unwrap_or_else(|error| panic!("{level}: buffered call failed: {error:?}"));
                mock.assert_async().await;
                chat.assert_async().await;
                assert_eq!(only_body(&captured)["reasoning"]["summary"], level);

                // Streamed.
                let body = [
                    event(json!({"type": "response.created",
                        "response": {"status": "in_progress", "usage": null}})),
                    text_delta("Hi"),
                    event(json!({"type": "response.completed", "response": {
                        "status": "completed",
                        "output": [],
                        "usage": {"input_tokens": 5, "output_tokens": 3, "total_tokens": 8}
                    }})),
                ]
                .concat();
                let mut server = Server::new_async().await;
                let (mock, captured) =
                    responses_mock(&mut server, "text/event-stream", body, 1).await;
                let chat = no_chat(&mut server).await;
                config.base_url = server.url();
                let stream = OpenAIAdapter::new(config)
                    .expect("the loaded config builds an adapter")
                    .generate_stream(request_for(PRO))
                    .await
                    .unwrap_or_else(|error| panic!("{level}: the stream must open: {error:?}"));
                let items: Vec<Result<StreamingResponse, LlmError>> =
                    Box::into_pin(stream).collect().await;
                assert!(items.iter().all(Result::is_ok), "{level}: {items:?}");
                mock.assert_async().await;
                chat.assert_async().await;
                assert_eq!(only_body(&captured)["reasoning"]["summary"], level);
            }
        }

        /// D-10: the four measured pro ids reach `/responses` once, buffered and streamed, with
        /// no override at all, and never reach `/chat/completions`.
        #[tokio::test]
        async fn the_pro_ids_never_reach_chat_without_an_override() {
            for id in crate::openai::wire::RESPONSES_ONLY_MODELS {
                let mut server = Server::new_async().await;
                let (mock, _) =
                    responses_mock(&mut server, "application/json", completed_body(), 1).await;
                let chat = no_chat(&mut server).await;
                adapter_with(&server.url(), BTreeMap::new())
                    .generate(request_for(id))
                    .await
                    .unwrap_or_else(|error| panic!("{id}: buffered call failed: {error:?}"));
                mock.assert_async().await;
                chat.assert_async().await;

                let mut server = Server::new_async().await;
                let body = [
                    event(json!({"type": "response.created",
                        "response": {"status": "in_progress", "usage": null}})),
                    text_delta("Hi"),
                    event(json!({"type": "response.completed", "response": {
                        "status": "completed",
                        "output": [],
                        "usage": {"input_tokens": 5, "output_tokens": 3, "total_tokens": 8}
                    }})),
                ]
                .concat();
                let (mock, _) = responses_mock(&mut server, "text/event-stream", body, 1).await;
                let chat = no_chat(&mut server).await;
                let stream = adapter_with(&server.url(), BTreeMap::new())
                    .generate_stream(request_for(id))
                    .await
                    .unwrap_or_else(|error| panic!("{id}: the stream must open: {error:?}"));
                let items: Vec<Result<StreamingResponse, LlmError>> =
                    Box::into_pin(stream).collect().await;
                assert!(items.iter().all(Result::is_ok), "{id}: {items:?}");
                mock.assert_async().await;
                chat.assert_async().await;
            }
        }

        /// Plan 66-08's vision path settles through the shared `finish` and plan 66-07's refusal
        /// handling: a `refusal` content part is a `Refusal` that carries what the call billed,
        /// never an `Ok` answer.
        #[cfg(feature = "vision")]
        #[tokio::test]
        async fn a_responses_vision_refusal_carries_its_bill() {
            use paladin_core::platform::container::token_usage::TokenUsage;
            use paladin_core::platform::container::vision::{
                ImageDetail, VisionContent, VisionRequest,
            };
            use paladin_ports::output::vision_llm_port::VisionCapableLlm;

            let body = json!({
                "id": "resp_v",
                "object": "response",
                "status": "completed",
                "model": "gpt-5.5-pro-2026-04-23",
                "output": [{"type": "message", "role": "assistant", "content": [
                    {"type": "refusal", "refusal": "I can't describe that image."}
                ]}],
                "usage": {
                    "input_tokens": 81,
                    "input_tokens_details": {"cached_tokens": 40},
                    "output_tokens": 20,
                    "output_tokens_details": {"reasoning_tokens": 12},
                    "total_tokens": 101
                }
            })
            .to_string();
            let mut server = Server::new_async().await;
            let (mock, _) = responses_mock(&mut server, "application/json", body, 1).await;
            let chat = no_chat(&mut server).await;
            let vision = VisionRequest::new(
                "What is shown?".to_string(),
                vec![VisionContent::ImageUrl {
                    url: "https://example.com/a.png".to_string(),
                    detail: ImageDetail::Auto,
                }],
            )
            .expect("a valid vision request");

            let error = adapter_with(&server.url(), BTreeMap::new())
                .generate_with_vision(request_for(PRO), vision)
                .await
                .expect_err("a refusal is never an Ok answer");

            mock.assert_async().await;
            chat.assert_async().await;
            assert!(matches!(error, LlmError::Refusal { .. }), "{error:?}");
            let billed = error.billed_usage().expect("the bill rides on the refusal");
            assert_eq!(
                billed.usage,
                TokenUsage::new(81, 20)
                    .with_cache_read(40)
                    .with_reasoning(12)
            );
            assert_eq!(billed.model, "gpt-5.5-pro-2026-04-23");
        }
    }

    /// PARITY-05: refusal, empty output and `tool_calls` on the buffered and streaming paths,
    /// all decided by the shared `classify_completion` (D-09, D-11a).
    mod response_guard_wiring {
        use super::*;
        use futures::StreamExt;
        use mockito::Server;
        use paladin_core::platform::container::prompt::{PromptItem, PromptType, UserPrompt};
        use serde_json::{Value, json};

        fn adapter_at(base_url: &str) -> OpenAIAdapter {
            OpenAIAdapter::new(OpenAIConfig {
                api_key: "test-key".to_string(),
                base_url: base_url.to_string(),
                organization: None,
                timeout_seconds: 5,
                max_retries: 0,
                max_tokens: Some(4096),
                context_window: None,
                model: OPENAI_DEFAULT_MODEL.to_string(),
                model_overrides: BTreeMap::new(),
                reasoning_effort: None,
                reasoning_fallback: None,
                reasoning_budget: ReasoningBudget::default(),
            })
            .expect("test config must build a valid adapter")
        }

        fn build_request() -> LlmRequest {
            LlmRequest::new(
                "gpt-4o",
                PromptItem::new(PromptType::User(UserPrompt {
                    query: "Hello".to_string(),
                    context: None,
                }))
                .unwrap(),
            )
        }

        fn body(message: Value, finish_reason: &str) -> String {
            json!({
                "id": "cmpl-1",
                "model": "gpt-4o",
                "choices": [{"index": 0, "message": message, "finish_reason": finish_reason}],
                "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
            })
            .to_string()
        }

        async fn generate_from(body: String) -> Result<LlmResponse, LlmError> {
            let mut server = Server::new_async().await;
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_body(body)
                .create_async()
                .await;
            adapter_at(&server.url()).generate(build_request()).await
        }

        async fn stream_from(sse: &str) -> Vec<Result<StreamingResponse, LlmError>> {
            let mut server = Server::new_async().await;
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_body(sse)
                .create_async()
                .await;
            let stream = adapter_at(&server.url())
                .generate_stream(build_request())
                .await
                .unwrap();
            let mut stream = Box::into_pin(stream);
            let mut items = Vec::new();
            while let Some(item) = stream.next().await {
                items.push(item);
            }
            items
        }

        #[tokio::test]
        async fn openai_refusal_is_typed_not_a_parse_failure() {
            let result = generate_from(body(
                json!({"role": "assistant", "content": null, "refusal": "I can't help with that."}),
                "stop",
            ))
            .await;
            match result {
                Err(LlmError::Refusal {
                    provider,
                    model,
                    detail,
                    ..
                }) => {
                    assert_eq!(provider, "openai");
                    assert_eq!(model, "gpt-4o");
                    assert_eq!(detail, "I can't help with that.");
                }
                other => panic!("expected Refusal, got {other:?}"),
            }
        }

        #[tokio::test]
        async fn openai_refusal_detail_is_redacted_before_bounding() {
            let long = format!("{} test-key {}", "a".repeat(500), "b".repeat(100));
            let result = generate_from(body(
                json!({"role": "assistant", "content": null, "refusal": long}),
                "stop",
            ))
            .await;
            match result {
                Err(LlmError::Refusal { detail, .. }) => {
                    assert!(!detail.contains("test-key"), "{detail}");
                    assert!(detail.contains("truncated"), "{detail}");
                }
                other => panic!("expected Refusal, got {other:?}"),
            }
        }

        #[tokio::test]
        async fn openai_empty_stop_completion_is_empty_completion() {
            for content in [json!(""), json!("   "), json!(null)] {
                let result = generate_from(body(
                    json!({"role": "assistant", "content": content}),
                    "stop",
                ))
                .await;
                assert!(
                    matches!(result, Err(LlmError::EmptyCompletion { .. })),
                    "got {result:?}"
                );
            }
        }

        /// WR-04: a no-choices body OpenAI billed is an `EmptyCompletion` carrying the bill
        /// on the served model (as the compat engine and Gemini do), not a `ProcessingError`
        /// that drops the usage and reads as `Transience::Unknown` to the retry loop.
        #[tokio::test]
        async fn openai_no_choices_body_is_a_billed_empty_completion() {
            let err = generate_from(
                json!({
                    "id": "cmpl-1",
                    "model": "gpt-4o-served-test",
                    "choices": [],
                    "usage": {"prompt_tokens": 40, "completion_tokens": 0, "total_tokens": 40}
                })
                .to_string(),
            )
            .await
            .expect_err("a body with no choices is an error");
            let LlmError::EmptyCompletion { detail, .. } = &err else {
                panic!("expected EmptyCompletion, got {err:?}");
            };
            assert!(detail.contains("no choices"), "{detail}");
            let billed = err
                .billed_usage()
                .expect("a billed no-choices body carries its usage");
            assert_eq!(billed.model, "gpt-4o-served-test");
            assert_eq!(billed.usage.total_tokens, 40);
            assert_eq!(billed.cost, None, "pricing is the decorator's job");
        }

        #[tokio::test]
        async fn openai_content_filter_with_empty_text_stays_ok() {
            let response = generate_from(body(
                json!({"role": "assistant", "content": ""}),
                "content_filter",
            ))
            .await
            .expect("a content filter is a finish reason, not an error");
            assert!(matches!(
                response.finish_reason,
                FinishReason::ContentFilter
            ));
        }

        #[tokio::test]
        async fn openai_tool_calls_finish_maps_to_function_call() {
            let response = generate_from(body(
                json!({"role": "assistant", "content": null}),
                "tool_calls",
            ))
            .await
            .expect("a tool-call finish carries no text legitimately");
            assert!(matches!(response.finish_reason, FinishReason::FunctionCall));
        }

        #[test]
        fn openai_unknown_finish_reason_stays_an_error_finish() {
            assert!(matches!(
                OpenAIAdapter::convert_finish_reason(Some("mystery")),
                FinishReason::Error(_)
            ));
        }

        #[tokio::test]
        async fn openai_stream_refusal_is_the_last_item() {
            let sse = concat!(
                "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"refusal\":\"I can't \"},\"finish_reason\":null}]}\n\n",
                "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"refusal\":\"help.\"},\"finish_reason\":\"stop\"}]}\n\n",
                "data: [DONE]\n\n",
            );
            let items = stream_from(sse).await;
            match items.last().unwrap() {
                Err(LlmError::Refusal {
                    provider,
                    model,
                    detail,
                    ..
                }) => {
                    assert_eq!(provider, "openai");
                    assert_eq!(model, "gpt-4o");
                    assert_eq!(detail, "I can't help.");
                }
                other => panic!("expected Refusal as the last item, got {other:?}"),
            }
        }

        /// D-11a on the streaming path ("OpenAI included").
        #[tokio::test]
        async fn openai_empty_stream_is_empty_completion() {
            let sse = concat!(
                "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"role\":\"assistant\",\"content\":\"\"},\"finish_reason\":null}]}\n\n",
                "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"  \"},\"finish_reason\":\"stop\"}]}\n\n",
                "data: [DONE]\n\n",
            );
            let items = stream_from(sse).await;
            let (last, yielded) = items.split_last().unwrap();
            assert!(
                matches!(last, Err(LlmError::EmptyCompletion { .. })),
                "got {last:?}"
            );
            assert!(yielded.iter().all(|item| item.is_ok()));
            assert!(
                items
                    .iter()
                    .all(|item| !matches!(item, Ok(chunk) if chunk.finish_reason.is_some())),
                "no Ok terminal chunk is emitted"
            );
        }

        #[tokio::test]
        async fn openai_stream_with_text_is_unchanged() {
            let sse = concat!(
                "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"Hi\"},\"finish_reason\":\"stop\"}]}\n\n",
                "data: [DONE]\n\n",
            );
            let items = stream_from(sse).await;
            let chunks: Vec<StreamingResponse> =
                items.into_iter().map(|item| item.unwrap()).collect();
            assert_eq!(chunks[0].delta, "Hi");
            assert!(matches!(
                chunks.last().unwrap().finish_reason,
                Some(FinishReason::Stop)
            ));
        }

        #[tokio::test]
        async fn openai_content_filter_stream_with_no_text_stays_ok() {
            let sse = concat!(
                "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"content_filter\"}]}\n\n",
                "data: [DONE]\n\n",
            );
            let items = stream_from(sse).await;
            let terminal = items.last().unwrap().as_ref().expect("no error item");
            assert!(matches!(
                terminal.finish_reason,
                Some(FinishReason::ContentFilter)
            ));
        }
    }

    // ── Phase 50 (G-50-5b, owner option (a)): the output cap's wire name ──

    /// The OpenAI adapter sends its output cap as `max_completion_tokens` for every model
    /// (owner decision 2026-10-17, UAT test 5). `gpt-5.4-nano` -- the first seeded model --
    /// rejects `max_tokens` with HTTP 400 `unsupported_parameter` (probe 11), and accepts the
    /// new key (probe 12, `50-SEED-PROBE.md`).
    /// Plan 50-23 (G-50-5a): OpenAI's own `total_tokens` is read and reconciled against the
    /// mapped `prompt + completion` on both paths, never copied (D-02).
    mod usage_reconciliation {
        use super::*;
        use crate::usage_reconcile::USAGE_UNRECONCILED_METADATA_KEY;
        use futures::StreamExt;
        use mockito::Server;
        use paladin_core::platform::container::prompt::{PromptItem, PromptType, UserPrompt};
        use serde_json::{Value, json};

        fn adapter_at(base_url: &str) -> OpenAIAdapter {
            OpenAIAdapter::new(OpenAIConfig {
                api_key: "test-key".to_string(),
                base_url: base_url.to_string(),
                organization: None,
                timeout_seconds: 5,
                max_retries: 0,
                max_tokens: Some(4096),
                context_window: None,
                model: OPENAI_DEFAULT_MODEL.to_string(),
                model_overrides: BTreeMap::new(),
                reasoning_effort: None,
                reasoning_fallback: None,
                reasoning_budget: ReasoningBudget::default(),
            })
            .expect("test config must build a valid adapter")
        }

        fn build_request() -> LlmRequest {
            LlmRequest::new(
                "gpt-4o",
                PromptItem::new(PromptType::User(UserPrompt {
                    query: "Hello".to_string(),
                    context: None,
                }))
                .expect("a user prompt must build"),
            )
        }

        async fn generate_with_usage(usage: Value) -> LlmResponse {
            let mut server = Server::new_async().await;
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_body(
                    json!({
                        "id": "cmpl-1",
                        "model": "gpt-4o",
                        "choices": [{
                            "index": 0,
                            "message": {"role": "assistant", "content": "ok"},
                            "finish_reason": "stop"
                        }],
                        "usage": usage
                    })
                    .to_string(),
                )
                .create_async()
                .await;
            adapter_at(&server.url())
                .generate(build_request())
                .await
                .expect("a well-formed body must parse")
        }

        /// G-50-5a (plan 50-24): the live-measured gpt-5.4-nano usage object
        /// (`50-USAGE-PROBE.md`, 2026-10-18: prompt 26 with 0 cached, completion 4, reasoning
        /// 0, total 30) maps as reported and reconciles with OpenAI's own total.
        #[tokio::test]
        async fn openai_measured_usage_reconciles() {
            let response = generate_with_usage(json!({
                "prompt_tokens": 26,
                "completion_tokens": 4,
                "total_tokens": 30,
                "prompt_tokens_details": {"cached_tokens": 0},
                "completion_tokens_details": {"reasoning_tokens": 0}
            }))
            .await;
            let usage = &response.usage;
            assert_eq!(usage.prompt_tokens, 26);
            assert_eq!(usage.cache_read_tokens, Some(0));
            assert_eq!(usage.completion_tokens, 4);
            assert_eq!(usage.reasoning_tokens, Some(0));
            assert_eq!(usage.total_tokens, 30);
            assert!(
                !response
                    .metadata
                    .contains_key(USAGE_UNRECONCILED_METADATA_KEY),
                "{:?}",
                response.metadata
            );
        }

        #[tokio::test]
        async fn openai_agreeing_total_records_no_finding() {
            let response = generate_with_usage(
                json!({"prompt_tokens": 800, "completion_tokens": 900, "total_tokens": 1700}),
            )
            .await;
            assert_eq!(response.usage.total_tokens, 1700);
            assert!(
                !response
                    .metadata
                    .contains_key(USAGE_UNRECONCILED_METADATA_KEY)
            );
        }

        #[tokio::test]
        async fn openai_disagreeing_total_is_recorded_and_not_copied() {
            let response = generate_with_usage(
                json!({"prompt_tokens": 800, "completion_tokens": 900, "total_tokens": 1707}),
            )
            .await;
            assert_eq!(response.usage, TokenUsage::new(800, 900));
            assert_eq!(
                response
                    .metadata
                    .get(USAGE_UNRECONCILED_METADATA_KEY)
                    .map(String::as_str),
                Some("total:vendor=1707,mapped=1700")
            );
        }

        #[tokio::test]
        async fn openai_usage_without_a_total_parses_with_no_finding() {
            let response =
                generate_with_usage(json!({"prompt_tokens": 800, "completion_tokens": 900})).await;
            assert_eq!(response.usage, TokenUsage::new(800, 900));
            assert!(
                !response
                    .metadata
                    .contains_key(USAGE_UNRECONCILED_METADATA_KEY)
            );
        }

        #[tokio::test]
        async fn openai_stream_terminal_records_a_disagreeing_total() {
            let sse = concat!(
                "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"Hi\"},\"finish_reason\":\"stop\"}]}\n\n",
                "data: {\"id\":\"1\",\"choices\":[],\"usage\":{\"prompt_tokens\":5,\"completion_tokens\":3,\"total_tokens\":15}}\n\n",
                "data: [DONE]\n\n",
            );
            let mut server = Server::new_async().await;
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_body(sse)
                .create_async()
                .await;
            let stream = adapter_at(&server.url())
                .generate_stream(build_request())
                .await
                .unwrap();
            let mut stream = Box::into_pin(stream);
            let mut chunks = Vec::new();
            while let Some(item) = stream.next().await {
                chunks.push(item.expect("every item must be Ok"));
            }

            let (terminal, earlier) = chunks.split_last().expect("a terminal chunk");
            assert_eq!(terminal.usage, Some(TokenUsage::new(5, 3)));
            assert_eq!(
                terminal
                    .metadata
                    .get(USAGE_UNRECONCILED_METADATA_KEY)
                    .map(String::as_str),
                Some("total:vendor=15,mapped=8")
            );
            assert!(
                earlier
                    .iter()
                    .all(|chunk| !chunk.metadata.contains_key(USAGE_UNRECONCILED_METADATA_KEY))
            );
        }
    }

    mod max_completion_tokens_wiring {
        use super::*;
        use crate::test_support::{mock_completion, server};
        use futures::StreamExt;
        use paladin_core::platform::container::prompt::{PromptItem, PromptType, UserPrompt};
        use serde_json::{Value, json};
        use std::sync::{Arc, Mutex};

        /// A default `PromptItem` for the seeded OpenAI model: nothing about the parameters is
        /// overridden, so the `PromptParameters` default (1000) is the caller's value.
        fn nano_request() -> LlmRequest {
            LlmRequest::new(
                "gpt-5.4-nano",
                PromptItem::new(PromptType::User(UserPrompt {
                    query: "Hello".to_string(),
                    context: None,
                }))
                .expect("a user prompt must build"),
            )
        }

        fn config_at(base_url: &str) -> OpenAIConfig {
            let mut config =
                OpenAIConfig::new("test-key".to_string(), OPENAI_DEFAULT_MODEL.to_string());
            config.base_url = base_url.to_string();
            config
        }

        #[tokio::test]
        async fn openai_gpt_5_4_nano_bodies_carry_max_completion_tokens() {
            let mut mock_server = server().await;
            let captured = mock_completion(&mut mock_server).await;
            let adapter = OpenAIAdapter::new(config_at(&mock_server.url())).unwrap();

            adapter.generate(nano_request()).await.unwrap();
            let body = captured
                .lock()
                .unwrap()
                .take()
                .expect("the mock endpoint received a request");
            assert_eq!(body["model"], "gpt-5.4-nano");
            assert_eq!(body["max_completion_tokens"], 1000, "{body}");
            assert!(body.get("max_tokens").is_none(), "{body}");

            // The streamed body goes through the same `build_request` constructor.
            let mut mock_server = server().await;
            let captured: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
            let slot = Arc::clone(&captured);
            mock_server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_header("content-type", "text/event-stream")
                .with_body_from_request(move |req| {
                    *slot.lock().unwrap() =
                        Some(req.utf8_lossy_body().unwrap_or_default().into_owned());
                    b"data: [DONE]\n\n".to_vec()
                })
                .create_async()
                .await;
            let adapter = OpenAIAdapter::new(config_at(&mock_server.url())).unwrap();
            let stream = adapter.generate_stream(nano_request()).await.unwrap();
            let mut stream = Box::into_pin(stream);
            while stream.next().await.is_some() {}
            let text = captured
                .lock()
                .unwrap()
                .take()
                .expect("the mock endpoint received a streamed request");
            let body: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(body["stream"], true, "{body}");
            assert_eq!(body["max_completion_tokens"], 1000, "{body}");
            assert!(body.get("max_tokens").is_none(), "{body}");

            // And so does a structured (json_schema) body.
            let mut mock_server = server().await;
            let captured = mock_completion(&mut mock_server).await;
            let adapter = OpenAIAdapter::new(config_at(&mock_server.url())).unwrap();
            let request = nano_request().with_response_format(ResponseFormat::JsonSchema {
                name: "answer".to_string(),
                schema: json!({"type": "object"}),
                strict: true,
            });
            adapter.generate(request).await.unwrap();
            let body = captured
                .lock()
                .unwrap()
                .take()
                .expect("the mock endpoint received a structured request");
            assert_eq!(body["response_format"]["type"], "json_schema", "{body}");
            assert_eq!(body["max_completion_tokens"], 1000, "{body}");
            assert!(body.get("max_tokens").is_none(), "{body}");
        }
    }

    // ── Phase 66 plan 66-02 (RESP-01): the pre-Responses chat request bytes ──
    //
    // Pins, byte for byte, the Chat Completions body this adapter sends for every id in
    // `seeded::OPENAI` plus one unprofiled id, on both delivery paths, and a structured-output
    // body for two ids. The files were captured from the adapter as it stood before the shared
    // HTTP plumbing moved into `openai/http.rs` and before any Responses code existed. The
    // comparison is on the raw body text, so a reordered or reformatted serialization fails it.
    mod golden {
        use super::*;
        use mockito::Server;
        use paladin_core::platform::container::prompt::{
            PromptItem, PromptParameters, PromptType, SystemPrompt, UserPrompt,
        };
        use serde_json::json;
        use std::path::{Path, PathBuf};
        use std::sync::{Arc, Mutex};

        /// An id no seeded table lists: the wire body the adapter-wide fallback profile yields.
        const UNPROFILED: &str = "golden-unprofiled-model";

        /// The two ids that also pin a structured-output (`response_format`) body.
        const FORMAT_IDS: [&str; 2] = ["gpt-5.4-nano", UNPROFILED];

        /// The switch that writes the golden files instead of comparing against them.
        const BLESS_SWITCH: &str = "UPDATE_OPENAI_CHAT_GOLDEN";

        fn golden_dir() -> PathBuf {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/openai_chat_requests")
        }

        /// The conformance fixture's config shape: the shape every other wire test in this file
        /// builds, with the base URL pointing at the mock.
        fn adapter_at(base_url: &str) -> OpenAIAdapter {
            OpenAIAdapter::new(OpenAIConfig {
                api_key: "test-key".to_string(),
                base_url: base_url.to_string(),
                organization: None,
                timeout_seconds: 5,
                max_retries: 0,
                max_tokens: Some(4096),
                context_window: None,
                model: OPENAI_DEFAULT_MODEL.to_string(),
                model_overrides: BTreeMap::new(),
                reasoning_effort: None,
                reasoning_fallback: None,
                reasoning_budget: ReasoningBudget::default(),
            })
            .expect("test config must build a valid adapter")
        }

        /// Shape A: a user turn (query plus context) carrying temperature, top-p and one stop
        /// sequence, with no output cap of its own and no `response_format`.
        fn shape_a(model: &str) -> LlmRequest {
            let mut request = LlmRequest::new(
                model,
                PromptItem::new(PromptType::User(UserPrompt {
                    query: "Summarise the garrison report.".to_string(),
                    context: Some("The report covers three battalions.".to_string()),
                }))
                .expect("a user prompt must build"),
            );
            request.prompt.entity.data.parameters = PromptParameters {
                max_tokens: None,
                temperature: Some(0.5),
                top_p: Some(0.9),
                frequency_penalty: None,
                presence_penalty: None,
                stop_sequences: Some(vec!["END".to_string()]),
            };
            request
        }

        /// Shape B: a system turn (instructions plus constraints), shape A's parameters with an
        /// output cap of 256, and a JSON-schema `response_format`.
        fn shape_b(model: &str) -> LlmRequest {
            let mut request = LlmRequest::new(
                model,
                PromptItem::new(PromptType::System(SystemPrompt {
                    instructions: "Answer as a JSON object.".to_string(),
                    constraints: Some(vec!["Keep it short.".to_string()]),
                }))
                .expect("a system prompt must build"),
            )
            .with_response_format(ResponseFormat::JsonSchema {
                name: "answer_schema".to_string(),
                schema: json!({
                    "type": "object",
                    "properties": {"answer": {"type": "string"}},
                    "required": ["answer"],
                    "additionalProperties": false
                }),
                strict: true,
            });
            request.prompt.entity.data.parameters = PromptParameters {
                max_tokens: Some(256),
                temperature: Some(0.5),
                top_p: Some(0.9),
                frequency_penalty: None,
                presence_penalty: None,
                stop_sequences: Some(vec!["END".to_string()]),
            };
            request
        }

        fn chat_success() -> Vec<u8> {
            json!({
                "id": "cmpl-golden",
                "model": "golden",
                "choices": [{
                    "index": 0,
                    "message": {"role": "assistant", "content": "ok"},
                    "finish_reason": "stop"
                }],
                "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
            })
            .to_string()
            .into_bytes()
        }

        fn stream_success() -> Vec<u8> {
            concat!(
                "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"ok\"},",
                "\"finish_reason\":\"stop\"}]}\n\n",
                "data: [DONE]\n\n",
            )
            .as_bytes()
            .to_vec()
        }

        /// The exact UTF-8 request body one `generate` call puts on `POST /chat/completions`.
        async fn capture_buffered(request: LlmRequest) -> String {
            let mut server = Server::new_async().await;
            let slot: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
            let writer = Arc::clone(&slot);
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_header("content-type", "application/json")
                .with_body_from_request(move |req| {
                    *writer.lock().expect("the capture slot is never poisoned") =
                        Some(req.utf8_lossy_body().unwrap_or_default().into_owned());
                    chat_success()
                })
                .create_async()
                .await;

            let model = request.model.clone();
            adapter_at(&server.url())
                .generate(request)
                .await
                .unwrap_or_else(|error| panic!("{model}: generate must succeed: {error:?}"));
            let body = slot
                .lock()
                .expect("the capture slot is never poisoned")
                .take();
            body.unwrap_or_else(|| panic!("{model}: the adapter sent no request body"))
        }

        /// The exact UTF-8 request body one `generate_stream` call puts on the wire; the stream
        /// is drained so the request has certainly been made and answered.
        async fn capture_stream(request: LlmRequest) -> String {
            let mut server = Server::new_async().await;
            let slot: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
            let writer = Arc::clone(&slot);
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_header("content-type", "text/event-stream")
                .with_body_from_request(move |req| {
                    *writer.lock().expect("the capture slot is never poisoned") =
                        Some(req.utf8_lossy_body().unwrap_or_default().into_owned());
                    stream_success()
                })
                .create_async()
                .await;

            let model = request.model.clone();
            let stream = adapter_at(&server.url())
                .generate_stream(request)
                .await
                .unwrap_or_else(|error| panic!("{model}: the stream must open: {error:?}"));
            let mut stream = Box::into_pin(stream);
            while let Some(chunk) = stream.next().await {
                chunk.unwrap_or_else(|error| panic!("{model}: a stream chunk failed: {error:?}"));
            }
            let body = slot
                .lock()
                .expect("the capture slot is never poisoned")
                .take();
            body.unwrap_or_else(|| panic!("{model}: the adapter sent no request body"))
        }

        /// Compare `actual` with the golden file `file`, or write it under the bless switch.
        /// One trailing newline in the file is ignored (the end-of-file hook adds one).
        fn check(file: &str, actual: &str, failures: &mut Vec<String>) {
            let path = golden_dir().join(file);
            if std::env::var(BLESS_SWITCH).is_ok_and(|v| v == "1") {
                std::fs::create_dir_all(golden_dir()).expect("create the golden directory");
                std::fs::write(&path, format!("{actual}\n")).expect("write the golden body");
                return;
            }
            let golden = match std::fs::read_to_string(&path) {
                Ok(text) => text,
                Err(error) => {
                    failures.push(format!("{file}: cannot read {}: {error}", path.display()));
                    return;
                }
            };
            let golden = golden.strip_suffix('\n').unwrap_or(&golden);
            if actual != golden {
                failures.push(format!(
                    "{file}: the chat request body changed.\n  golden: {golden}\n  actual: {actual}"
                ));
            }
        }

        #[tokio::test]
        async fn chat_request_bytes_match_the_pre_phase_66_golden_files() {
            let ids: Vec<&str> = seeded::OPENAI
                .iter()
                .map(|row| row.model)
                .chain(std::iter::once(UNPROFILED))
                // The golden files pin the chat wire; an id the selector sends elsewhere has no
                // chat body to pin (all of them are chat today, see `wire::tests`).
                .filter(|id| wire_for(&BTreeMap::new(), id) == OpenAiWire::Chat)
                .collect();
            let mut failures = Vec::new();

            for id in &ids {
                let buffered = capture_buffered(shape_a(id)).await;
                check(&format!("{id}.buffered.json"), &buffered, &mut failures);

                let streamed = capture_stream(shape_a(id).with_stream(true)).await;
                check(&format!("{id}.stream.json"), &streamed, &mut failures);

                if FORMAT_IDS.contains(id) {
                    let formatted = capture_buffered(shape_b(id)).await;
                    check(
                        &format!("{id}.format.buffered.json"),
                        &formatted,
                        &mut failures,
                    );
                }
            }

            assert!(
                failures.is_empty(),
                "{} golden file(s) differ (RESP-01: no existing chat model's request may change). \
                 Golden directory {} (bless switch {BLESS_SWITCH}=1, allowed only from an \
                 unmodified adapter, never to make this test pass after an edit):\n{}",
                failures.len(),
                golden_dir().display(),
                failures.join("\n")
            );
        }
    }

    /// RESP-06 / D-11 / D-17: an explicit `wire: chat` reaches `/chat/completions`, and when OpenAI
    /// answers that request with its Responses-only 404 the typed error names the fix.
    mod wire_chat_override {
        use super::*;
        use crate::registry::ModelOverride;
        use mockito::Server;
        use paladin_core::platform::container::prompt::{PromptItem, PromptType, UserPrompt};
        use serde_json::json;

        const PRO: &str = "gpt-5.5-pro";
        const SNAPSHOT: &str = "gpt-5.5-pro-2026-04-23";

        const NOT_A_CHAT_MODEL: &str = r#"{"error":{"message":"This is not a chat model and thus not supported in the v1/chat/completions endpoint. Did you mean to use v1/completions?","type":"invalid_request_error","param":"model","code":null}}"#;
        const ONLY_IN_RESPONSES: &str = r#"{"error":{"message":"This model is only supported in v1/responses and not in v1/chat/completions.","type":"invalid_request_error","param":"model","code":null}}"#;

        /// An adapter at `base_url` that forces `wire: chat` on every id in `forced`. Two retries are
        /// allowed so a request wrongly retried shows up as a second hit on a mock that expects one.
        fn adapter_at(base_url: &str, forced: &[&str], max_retries: u32) -> OpenAIAdapter {
            let mut config =
                OpenAIConfig::new("test-key".to_string(), OPENAI_DEFAULT_MODEL.to_string());
            config.base_url = base_url.to_string();
            config.timeout_seconds = 5;
            config.max_retries = max_retries;
            for id in forced {
                config.model_overrides.insert(
                    (*id).to_string(),
                    ModelOverride {
                        wire: Some(OpenAiWire::Chat),
                        ..ModelOverride::default()
                    },
                );
            }
            OpenAIAdapter::new(config).expect("test config must build a valid adapter")
        }

        fn request_for(model: &str, stream: bool) -> LlmRequest {
            LlmRequest::new(
                model,
                PromptItem::new(PromptType::User(UserPrompt {
                    query: "Hello".to_string(),
                    context: None,
                }))
                .expect("a user prompt must build"),
            )
            .with_stream(stream)
        }

        fn assert_names_the_fix(error: LlmError, model: &str) {
            match error {
                LlmError::UnsupportedParameter {
                    param,
                    value,
                    provider,
                    model: error_model,
                    reason,
                    ..
                } => {
                    assert_eq!(param, "wire");
                    assert_eq!(value, "chat");
                    assert_eq!(provider, "openai");
                    assert_eq!(error_model, model);
                    assert!(
                        reason.contains(&format!("llm.openai.models.{model}.wire: responses")),
                        "{reason}"
                    );
                }
                other => panic!("expected UnsupportedParameter, got {other:?}"),
            }
        }

        #[tokio::test]
        async fn an_explicit_wire_chat_override_is_honoured_and_the_responses_only_404_names_the_fix()
         {
            // Both measured bodies, on the listed pro id forced to chat (the override) and on an
            // unlisted dated snapshot (no override: it is chat by default).
            for (model, body) in [
                (PRO, NOT_A_CHAT_MODEL),
                (PRO, ONLY_IN_RESPONSES),
                (SNAPSHOT, NOT_A_CHAT_MODEL),
                (SNAPSHOT, ONLY_IN_RESPONSES),
            ] {
                let mut server = Server::new_async().await;
                let chat = server
                    .mock("POST", "/chat/completions")
                    .with_status(404)
                    .with_header("content-type", "application/json")
                    .with_body(body)
                    .expect(1)
                    .create_async()
                    .await;
                let responses = server
                    .mock("POST", "/responses")
                    .with_status(200)
                    .expect(0)
                    .create_async()
                    .await;

                let adapter = adapter_at(&server.url(), &[PRO], 2);
                let error = adapter
                    .generate(request_for(model, false))
                    .await
                    .expect_err("the chat 404 must be an error");
                assert_names_the_fix(error, model);

                chat.assert_async().await;
                responses.assert_async().await;
            }
        }

        #[tokio::test]
        async fn the_responses_only_404_names_the_fix_through_generate_stream() {
            for (model, body) in [
                (PRO, NOT_A_CHAT_MODEL),
                (PRO, ONLY_IN_RESPONSES),
                (SNAPSHOT, ONLY_IN_RESPONSES),
            ] {
                let mut server = Server::new_async().await;
                let chat = server
                    .mock("POST", "/chat/completions")
                    .with_status(404)
                    .with_header("content-type", "application/json")
                    .with_body(body)
                    .expect(1)
                    .create_async()
                    .await;
                let responses = server
                    .mock("POST", "/responses")
                    .with_status(200)
                    .expect(0)
                    .create_async()
                    .await;

                let adapter = adapter_at(&server.url(), &[PRO], 2);
                let error = match adapter.generate_stream(request_for(model, true)).await {
                    Ok(_) => panic!("{model}: the chat 404 must fail the stream open"),
                    Err(error) => error,
                };
                assert_names_the_fix(error, model);

                chat.assert_async().await;
                responses.assert_async().await;
            }
        }

        /// A forced `wire: chat` on a built-in Responses-only id is not refused before HTTP: the
        /// request is sent to `/chat/completions` and its answer is returned.
        #[tokio::test]
        async fn a_forced_chat_wire_on_a_pro_id_reaches_the_chat_endpoint() {
            let mut server = Server::new_async().await;
            let chat = server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_header("content-type", "application/json")
                .with_body(
                    json!({
                        "id": "cmpl-1",
                        "model": PRO,
                        "choices": [{
                            "index": 0,
                            "message": {"role": "assistant", "content": "chat answer"},
                            "finish_reason": "stop"
                        }],
                        "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
                    })
                    .to_string(),
                )
                .expect(1)
                .create_async()
                .await;
            let responses = server
                .mock("POST", "/responses")
                .with_status(200)
                .expect(0)
                .create_async()
                .await;

            let adapter = adapter_at(&server.url(), &[PRO], 0);
            let response = adapter
                .generate(request_for(PRO, false))
                .await
                .expect("a forced chat call to a serving endpoint succeeds");
            assert_eq!(response.content, "chat answer");

            chat.assert_async().await;
            responses.assert_async().await;
        }

        /// A 404 that does not carry the measured phrases in `error.message` stays
        /// `ModelNotAvailable`: empty body, not JSON, a generic `model_not_found`, the phrase only
        /// in `error.code`, or a different letter case.
        #[tokio::test]
        async fn a_404_without_the_measured_phrases_stays_model_not_available() {
            for body in [
                "",
                "not json",
                r#"{"error":{"message":"The model x does not exist","code":"model_not_found"}}"#,
                r#"{"error":{"message":"nope","code":"not a chat model"}}"#,
                r#"{"error":{"message":"This is Not A Chat Model"}}"#,
            ] {
                let mut server = Server::new_async().await;
                server
                    .mock("POST", "/chat/completions")
                    .with_status(404)
                    .with_body(body)
                    .create_async()
                    .await;

                let adapter = adapter_at(&server.url(), &[PRO], 0);
                let error = adapter
                    .generate(request_for(PRO, false))
                    .await
                    .expect_err("a 404 is an error");
                assert!(
                    matches!(error, LlmError::ModelNotAvailable(_)),
                    "{body:?}: {error:?}"
                );

                let error = match adapter.generate_stream(request_for(PRO, true)).await {
                    Ok(_) => panic!("{body:?}: a 404 must fail the stream open"),
                    Err(error) => error,
                };
                assert!(
                    matches!(error, LlmError::ModelNotAvailable(_)),
                    "{body:?}: {error:?}"
                );
            }
        }
    }
}

/// The PARITY-03 knobs on `OpenAIConfig` (plan 50-08, D-12): each one is read by the adapter.
#[cfg(test)]
mod knob_tests {
    use super::*;
    use crate::test_support::{
        attempts_against_a_failing_endpoint, mock_completion, send_with_max_tokens, server,
    };
    use crate::window::effective_capabilities;

    const UNSEEDED: &str = "gpt-unseeded-test-model";

    fn config(base_url: &str) -> OpenAIConfig {
        let mut config =
            OpenAIConfig::new("test-key".to_string(), OPENAI_DEFAULT_MODEL.to_string());
        config.base_url = base_url.to_string();
        config
    }

    fn window_override(window: u32) -> ModelOverride {
        ModelOverride {
            context_window: Some(window),
            ..ModelOverride::default()
        }
    }

    fn error_of(config: OpenAIConfig) -> String {
        match OpenAIAdapter::new(config) {
            Err(error) => error,
            Ok(_) => panic!("construction must fail"),
        }
    }

    #[test]
    fn openai_config_keeps_the_4096_output_cap_by_default() {
        let config = OpenAIConfig::new("test-key".to_string(), OPENAI_DEFAULT_MODEL.to_string());
        assert_eq!(config.max_tokens, Some(4096));
        assert_eq!(config.max_retries, 3);
        assert_eq!(config.timeout_seconds, 300);
        assert_eq!(config.context_window, None);
        assert!(config.model_overrides.is_empty());
    }

    #[tokio::test]
    async fn openai_max_tokens_default_reaches_the_wire() {
        let mut server = server().await;
        let captured = mock_completion(&mut server).await;
        let url = server.url();

        // The default `new()` gives: 4096 when the request sets none.
        let adapter = OpenAIAdapter::new(config(&url)).unwrap();
        let body = send_with_max_tokens(&adapter, &captured, UNSEEDED, None)
            .await
            .unwrap();
        assert_eq!(body["max_completion_tokens"], 4096, "{body}");
        assert!(body.get("max_tokens").is_none(), "{body}");
        // A request's own value wins.
        let body = send_with_max_tokens(&adapter, &captured, UNSEEDED, Some(512))
            .await
            .unwrap();
        assert_eq!(body["max_completion_tokens"], 512, "{body}");
        assert!(body.get("max_tokens").is_none(), "{body}");

        // The builder replaces the default ...
        let adapter = OpenAIAdapter::new(config(&url).with_max_tokens(2048)).unwrap();
        let body = send_with_max_tokens(&adapter, &captured, UNSEEDED, None)
            .await
            .unwrap();
        assert_eq!(body["max_completion_tokens"], 2048, "{body}");
        assert!(body.get("max_tokens").is_none(), "{body}");

        // ... and `None` sends neither output-cap key at all.
        let mut unbounded = config(&url);
        unbounded.max_tokens = None;
        let adapter = OpenAIAdapter::new(unbounded).unwrap();
        let body = send_with_max_tokens(&adapter, &captured, UNSEEDED, None)
            .await
            .unwrap();
        assert!(body.get("max_completion_tokens").is_none(), "{body}");
        assert!(body.get("max_tokens").is_none(), "{body}");
    }

    #[tokio::test]
    async fn openai_max_retries_is_read_by_the_adapter() {
        // The loop retries up to `max_retries` times after the first attempt.
        for retries in [0_u32, 1] {
            let server = server().await;
            let adapter =
                OpenAIAdapter::new(config(&server.url()).with_max_retries(retries)).unwrap();
            attempts_against_a_failing_endpoint(server, &adapter, UNSEEDED, retries as usize + 1)
                .await;
        }
    }

    #[test]
    fn openai_context_window_override_is_declared() {
        let adapter =
            OpenAIAdapter::new(config("https://example.invalid/v1").with_context_window(500_000))
                .unwrap();
        assert_eq!(adapter.get_capabilities().max_context_tokens, Some(500_000));
        assert_eq!(
            adapter.model_profile(UNSEEDED).unwrap().context_window,
            Some(500_000)
        );
    }

    #[test]
    fn context_window_override_beats_a_seeded_window_on_openai() {
        let base = || config("https://example.invalid/v1");
        let seeded = OpenAIAdapter::new(base()).unwrap();
        assert_eq!(
            seeded.model_profile("gpt-5.4-nano").unwrap().context_window,
            Some(400_000)
        );

        // The operator's adapter-wide statement beats the compiled seeded fact ...
        let adapter = OpenAIAdapter::new(base().with_context_window(500_000)).unwrap();
        assert_eq!(
            adapter
                .model_profile("gpt-5.4-nano")
                .unwrap()
                .context_window,
            Some(500_000)
        );
        assert_eq!(
            effective_capabilities(&adapter, "gpt-5.4-nano").max_context_tokens,
            Some(500_000)
        );

        // ... and a per-model override beats both.
        let adapter = OpenAIAdapter::new(base().with_context_window(500_000).with_model_overrides(
            BTreeMap::from([("gpt-5.4-nano".to_string(), window_override(900_000))]),
        ))
        .unwrap();
        assert_eq!(
            adapter
                .model_profile("gpt-5.4-nano")
                .unwrap()
                .context_window,
            Some(900_000)
        );

        // A window below the seeded maximum output is refused, never clamped.
        let message = error_of(base().with_context_window(100_000));
        for needle in ["openai", "gpt-5.4-nano", "100000", "128000"] {
            assert!(
                message.contains(needle),
                "'{needle}' missing from: {message}"
            );
        }
    }

    #[test]
    fn openai_invalid_override_fails_construction_naming_provider_and_model() {
        let with_override = |over: ModelOverride| {
            config("https://example.invalid/v1")
                .with_model_overrides(BTreeMap::from([(UNSEEDED.to_string(), over)]))
        };
        let adapter = OpenAIAdapter::new(with_override(window_override(900_000))).unwrap();
        assert_eq!(
            adapter.model_profile(UNSEEDED).unwrap().context_window,
            Some(900_000)
        );

        let invalid = [
            window_override(0),
            ModelOverride {
                context_window: Some(1_000),
                max_output_tokens: Some(2_000_000),
                ..ModelOverride::default()
            },
        ];
        for over in invalid {
            let message = error_of(with_override(over));
            assert!(
                message.contains("openai") && message.contains(UNSEEDED),
                "the error must name the provider and the model: {message}"
            );
        }
    }

    #[test]
    fn openai_config_debug_redacts_the_api_key() {
        let config = config("https://api.example.invalid/v1");
        let debug = format!("{config:?}");
        assert!(!debug.contains("test-key"), "{debug}");
        assert!(debug.contains("<redacted>"), "{debug}");
        for needle in [
            "https://api.example.invalid/v1",
            "timeout_seconds",
            "max_retries",
            "max_tokens",
        ] {
            assert!(debug.contains(needle), "'{needle}' missing from {debug}");
        }
    }
}
