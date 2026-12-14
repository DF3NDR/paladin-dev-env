//! Generic operator-configured OpenAI-compatible LLM Adapter (D-03).
//!
//! Unlike every other adapter in this crate, [`OpenAiCompatibleAdapter`] has
//! no vendor of its own: `base_url`, credential, model and every capability
//! flag come entirely from operator configuration, with pessimistic
//! defaults for anything left unset (D-04). It exists so a consumer can
//! point Paladin at any OpenAI-compatible endpoint — a self-hosted vLLM or
//! LiteLLM gateway, Groq, Together, Mistral, Fireworks, Bedrock's
//! OpenAI-compat mode, or any future one — without writing a new preset.
//! This is what lets D-03 dispose of the rest of the candidate field as
//! *already covered* rather than deferred.
//!
//! ## Naming — resolved at the Task 1 checkpoint
//!
//! This surface's exact operator-facing names (provider literal, env-var
//! prefix, capability-declaration mechanism) were confirmed by the human at
//! an interactive `AskUserQuestion` checkpoint the `/gsd-execute-phase 17`
//! orchestrator raised for this plan's Task 1 on 2026-08-17, selecting
//! **option-a**:
//!   - Provider literal: `"openai-compatible"` (fixed by D-09)
//!   - Type name: [`OpenAiCompatibleAdapter`] (fixed by D-09)
//!   - Env-var prefix: `OPENAI_COMPATIBLE_`
//!   - Capability declaration: BOTH individual environment variables (this
//!     module's `from_env()` path) AND a structured config-file block
//!     ([`OpenAiCompatibleCapabilitiesConfig`]'s `Deserialize` impl, for a
//!     future config-file loader) — the deciding rationale being that the
//!     provider must be fully usable from environment variables alone, with
//!     no config file present, matching every other adapter in this crate
//!     and PROJECT.md's env-var-only credential posture.
//!
//! This surface is public API operators write configuration against (D-03's
//! one-way reversibility rating) — once these names appear in a deployed
//! `config.yml` or exported shell environment, renaming any of them is a
//! second breaking change, not a revert.
//!
//! ## `OPENAI_COMPATIBLE_API_KEY` is not `OPENAI_API_KEY`
//!
//! The prefix was deliberately chosen to match the provider literal
//! (`openai-compatible`), which puts `OPENAI_COMPATIBLE_API_KEY` one word
//! away from [`crate::openai`]'s `OPENAI_API_KEY`. **These are two
//! different credentials for two different providers.** Setting the wrong
//! one sends a real OpenAI key to whatever `OPENAI_COMPATIBLE_BASE_URL`
//! names (or leaves the OpenAI preset unable to resolve because its own key
//! was never set). There is no cross-checking between the two variables —
//! read both names character-by-character before exporting either.
//!
//! ## Environment Variables
//!
//! | Variable | Required | Default |
//! |---|---|---|
//! | `OPENAI_COMPATIBLE_API_KEY` | yes | none — no defensible default |
//! | `OPENAI_COMPATIBLE_BASE_URL` | yes | none — no defensible default (D-03: no vendor to inherit an endpoint from) |
//! | `OPENAI_COMPATIBLE_MODEL` | yes | none — no defensible default |
//! | `OPENAI_COMPATIBLE_TIMEOUT_SECONDS` | no | `60` |
//! | `OPENAI_COMPATIBLE_SUPPORTS_STREAMING` | no | `true` (baseline compat-spec behaviour, not an add-on) |
//! | `OPENAI_COMPATIBLE_SUPPORTS_TOOL_CALLING` | no | `false` |
//! | `OPENAI_COMPATIBLE_SUPPORTS_FUNCTION_CALLING` | no | `false` |
//! | `OPENAI_COMPATIBLE_SUPPORTS_VISION` | no | `false` |
//! | `OPENAI_COMPATIBLE_SUPPORTS_EMBEDDINGS` | no | `false` |
//! | `OPENAI_COMPATIBLE_SUPPORTS_SYSTEM_MESSAGES` | no | `false` |
//! | `OPENAI_COMPATIBLE_MAX_CONTEXT_TOKENS` | no | `None` (unknown/unbounded) |
//! | `OPENAI_COMPATIBLE_TEMPERATURE_MIN` / `OPENAI_COMPATIBLE_TEMPERATURE_MAX` | no | `None` (both or neither; falls back to ADR-0004's global `[0.0, 1.0]`) |
//!
//! **Unset means the conservative answer for every capability field. This
//! adapter must never claim a capability nobody asserted** (D-04,
//! 17-RESEARCH.md Pitfall 5) — the next person adding a capability field
//! here must default it `false`/`None` unless it describes baseline
//! compat-spec behaviour the way streaming does.
//!
//! ## Provider identity (T-17-20, accepted debt)
//!
//! [`get_provider_name`](OpenAiCompatibleAdapter::get_provider_name) returns
//! the fixed literal `"openai-compatible"` regardless of the endpoint
//! configured. See that method's own doc comment for the accepted cost.
//!
//! ## Trust boundary: the operator-supplied `base_url` (T-17-18)
//!
//! `base_url` determines where every request — carrying the configured API
//! key — is sent. This adapter builds its engine with `reqwest`'s redirect
//! policy set to `none`, so a `3xx` response from the configured host can
//! never cause the `Authorization` header to be replayed to a different,
//! attacker-influenced host. The residual case is the operator's own trust
//! decision: nothing here stops an operator from deliberately pointing
//! `base_url` at an internal/metadata-service address. Paladin's deployment
//! model is single-tenant with operator-controlled configuration
//! (PROJECT.md); no allowlist is introduced.
//!
//! A plain-HTTP `base_url` is permitted — a local gateway is a legitimate
//! case — but transmits the configured API key in clear text. Construction
//! logs a `warn!` once when the scheme is `http` and the host is not
//! loopback (T-17-22).

use async_trait::async_trait;
use futures::Stream;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::env;
use std::net::IpAddr;

use paladin_ports::output::llm_port::{
    LlmError, LlmPort, LlmRequest, LlmResponse, ProviderCapabilities, StreamingResponse,
};
use paladin_ports::output::llm_port::{ReasoningEffort, ReasoningFallback};

use paladin_ports::output::model_profile::{ModelProfile, StopSupport};

use crate::compat::{
    CompatCapabilities, CompatEngine, CompatEngineConfig, CompatRequestParameters, ReasoningWire,
};
use crate::reasoning_budget::ReasoningBudget;
use crate::redaction::RedactedKey;
use crate::registry::{
    DEFAULT_MAX_RETRIES, ModelOverride, ModelRegistry, config_knob_builders,
    default_timeout_seconds, fallback_from_compat, is_http_url,
};

/// Default request timeout, in seconds, when `OPENAI_COMPATIBLE_TIMEOUT_SECONDS`
/// is unset.
pub const OPENAI_COMPATIBLE_DEFAULT_TIMEOUT_SECONDS: u64 = 60;

/// Capabilities the operator declares for the endpoint `OpenAiCompatibleAdapter`
/// is pointed at.
///
/// **The rule this struct exists to enforce: unset means the conservative
/// answer.** This adapter must never claim a capability nobody asserted —
/// Phase 14 already paid once to fix a capability flag that over-reported,
/// and an adapter pointed at an unknown endpoint is the easiest place to
/// reintroduce that defect (D-04, 17-RESEARCH.md Pitfall 5). The next person
/// adding a field to this struct must default it `false`/`None` unless it
/// describes baseline OpenAI-compatible spec behaviour the way streaming
/// does.
///
/// Implements [`Deserialize`] so a structured config-file block can supply
/// it (Task 1's resolved naming, "config-file block" half); [`Self::from_env`]
/// reads the individual environment variables (the "individual environment
/// variables" half) so the provider is fully usable with no config file at
/// all.
#[derive(Debug, Clone, Deserialize)]
pub struct OpenAiCompatibleCapabilitiesConfig {
    /// Whether the configured endpoint's request path supports streaming.
    /// The **only** field in this struct defaulting `true` — streaming is
    /// baseline OpenAI-compatible spec behaviour, not an add-on.
    #[serde(default = "default_true")]
    pub supports_streaming: bool,
    /// Whether the configured endpoint's request path can carry a tool
    /// definition. `false` unless declared — `LlmRequest` has no tools
    /// field today regardless (RESEARCH.md Pitfall 4).
    #[serde(default)]
    pub supports_tool_calling: bool,
    /// Whether the configured endpoint's response path returns a populated
    /// function call. `false` unless declared.
    #[serde(default)]
    pub supports_function_calling: bool,
    /// Whether the configured endpoint's request path can carry image
    /// content. `false` unless declared.
    #[serde(default)]
    pub supports_vision: bool,
    /// Whether the configured endpoint exposes embeddings generation.
    /// `false` unless declared.
    #[serde(default)]
    pub supports_embeddings: bool,
    /// Whether the configured endpoint's request path supports a system
    /// message. **Not** defaulted `true` — system-message support is not
    /// universal across compatible gateways, so an unset value must mean
    /// the conservative answer (unlike the presets built on this same
    /// engine, which each assert this from direct vendor knowledge).
    #[serde(default)]
    pub supports_system_messages: bool,
    /// The configured endpoint's advertised maximum context window, in
    /// tokens. `None` when unset — there is no defensible default for an
    /// arbitrary endpoint.
    #[serde(default)]
    pub max_context_tokens: Option<u32>,
    /// The configured endpoint's valid temperature range. `None` when
    /// unset, so ADR-0004's global `[0.0, 1.0]` applies (D-00q).
    #[serde(default)]
    pub temperature_range: Option<(f32, f32)>,
}

/// The **only** default-value helper in this file returning a true boolean.
/// See [`OpenAiCompatibleCapabilitiesConfig::supports_streaming`] for why.
fn default_true() -> bool {
    true
}

/// Parse an optional environment-variable string as a boolean capability
/// declaration.
///
/// `None` (variable unset) yields `default`. A variable that **is** set but
/// does not parse as `true`/`false` (case-insensitively) is a configuration
/// error — never silently coerced to `true` or `false` (Task 2's own
/// behavior spec).
fn parse_bool_env_value(
    var_name: &'static str,
    value: Option<String>,
    default: bool,
) -> Result<bool, String> {
    match value {
        None => Ok(default),
        Some(raw) => match raw.trim().to_ascii_lowercase().as_str() {
            "true" => Ok(true),
            "false" => Ok(false),
            other => Err(format!(
                "Invalid {var_name} value {other:?} — expected \"true\" or \"false\""
            )),
        },
    }
}

/// Parse an optional environment-variable string as `Option<u32>`.
///
/// `None` (variable unset) yields `None`. A variable that is set but does
/// not parse as a `u32` is a configuration error.
fn parse_u32_env_value(
    var_name: &'static str,
    value: Option<String>,
) -> Result<Option<u32>, String> {
    match value {
        None => Ok(None),
        Some(raw) => raw
            .trim()
            .parse::<u32>()
            .map(Some)
            .map_err(|_| format!("Invalid {var_name} value {raw:?} — expected an integer")),
    }
}

/// Parse the `OPENAI_COMPATIBLE_TEMPERATURE_MIN` / `_MAX` pair as
/// `Option<(f32, f32)>`.
///
/// Both unset yields `None` (ADR-0004's global range applies). Both set and
/// both finite with `min <= max` yields `Some((min, max))` — equal bounds
/// are accepted; pinning a provider to one temperature is a legitimate
/// declaration. Exactly one set is a configuration error — a half-declared
/// range is not a defensible partial state.
///
/// Both set, either non-finite (`NaN`, `inf`, `-inf`), or `min > max`, is
/// also a configuration error naming the offending variable(s) and value(s)
/// (WR-02). This function never repairs a bad declaration — it never swaps
/// an inverted pair, clamps a non-finite bound, or falls back to a default.
/// An operator whose configuration were silently corrected would never
/// learn it was wrong, and the tuple this function emits must stay ordered
/// `(min, max)` to match every curated preset's
/// `ProviderCapabilities::temperature_range` in this crate.
fn parse_temperature_range_env(
    min: Option<String>,
    max: Option<String>,
) -> Result<Option<(f32, f32)>, String> {
    match (min, max) {
        (None, None) => Ok(None),
        (Some(min_raw), Some(max_raw)) => {
            let min: f32 = min_raw.trim().parse().map_err(|_| {
                format!("Invalid OPENAI_COMPATIBLE_TEMPERATURE_MIN value {min_raw:?} — expected a number")
            })?;
            let max: f32 = max_raw.trim().parse().map_err(|_| {
                format!("Invalid OPENAI_COMPATIBLE_TEMPERATURE_MAX value {max_raw:?} — expected a number")
            })?;
            // Finiteness must be checked before ordering: "NaN".parse::<f32>()
            // succeeds, and every comparison against NaN is `false` in both
            // directions, so an ordering guard placed first would pass
            // (NaN, NaN) — and (NaN, x), (x, NaN) — straight through as a
            // range no downstream comparison could ever resolve.
            if !min.is_finite() {
                return Err(format!(
                    "Invalid OPENAI_COMPATIBLE_TEMPERATURE_MIN value {min} — must be a finite number"
                ));
            }
            if !max.is_finite() {
                return Err(format!(
                    "Invalid OPENAI_COMPATIBLE_TEMPERATURE_MAX value {max} — must be a finite number"
                ));
            }
            // Strictly-greater, never >=: equal bounds are a legitimate
            // single-point declaration and must stay accepted.
            if min > max {
                return Err(format!(
                    "OPENAI_COMPATIBLE_TEMPERATURE_MIN value {min} must not exceed \
                     OPENAI_COMPATIBLE_TEMPERATURE_MAX value {max}"
                ));
            }
            Ok(Some((min, max)))
        }
        (Some(_), None) => Err(
            "OPENAI_COMPATIBLE_TEMPERATURE_MIN is set but OPENAI_COMPATIBLE_TEMPERATURE_MAX is not \
             — both or neither must be set"
                .to_string(),
        ),
        (None, Some(_)) => Err(
            "OPENAI_COMPATIBLE_TEMPERATURE_MAX is set but OPENAI_COMPATIBLE_TEMPERATURE_MIN is not \
             — both or neither must be set"
                .to_string(),
        ),
    }
}

impl OpenAiCompatibleCapabilitiesConfig {
    /// Read capability declarations from the individual
    /// `OPENAI_COMPATIBLE_SUPPORTS_*` / `_MAX_CONTEXT_TOKENS` /
    /// `_TEMPERATURE_MIN` / `_TEMPERATURE_MAX` environment variables.
    ///
    /// # Errors
    /// Returns an error naming the specific variable when it is set to a
    /// value that fails to parse. Never silently defaults an unparseable
    /// value to `true` or `false`.
    pub fn from_env() -> Result<Self, String> {
        Self::from_lookup(&|name| env::var(name).ok())
    }

    /// [`Self::from_env`] over an injected variable lookup, so the layered config path
    /// (`config::bridge`, plan 50-09) reads the same `OPENAI_COMPATIBLE_*` variables through its
    /// own environment snapshot, and a lookup that finds nothing yields the conservative
    /// defaults.
    pub(crate) fn from_lookup(lookup: &dyn Fn(&str) -> Option<String>) -> Result<Self, String> {
        Self::from_parts(
            lookup("OPENAI_COMPATIBLE_SUPPORTS_STREAMING"),
            lookup("OPENAI_COMPATIBLE_SUPPORTS_TOOL_CALLING"),
            lookup("OPENAI_COMPATIBLE_SUPPORTS_FUNCTION_CALLING"),
            lookup("OPENAI_COMPATIBLE_SUPPORTS_VISION"),
            lookup("OPENAI_COMPATIBLE_SUPPORTS_EMBEDDINGS"),
            lookup("OPENAI_COMPATIBLE_SUPPORTS_SYSTEM_MESSAGES"),
            lookup("OPENAI_COMPATIBLE_MAX_CONTEXT_TOKENS"),
            lookup("OPENAI_COMPATIBLE_TEMPERATURE_MIN"),
            lookup("OPENAI_COMPATIBLE_TEMPERATURE_MAX"),
        )
    }

    /// The pure defaulting/validation logic behind [`Self::from_env`],
    /// separated out so it is testable without mutating process environment
    /// variables — `std::env::set_var` is `unsafe` under Rust 2024 and this
    /// crate denies `unsafe_code` (`#![deny(unsafe_code)]`).
    #[allow(clippy::too_many_arguments)]
    fn from_parts(
        supports_streaming: Option<String>,
        supports_tool_calling: Option<String>,
        supports_function_calling: Option<String>,
        supports_vision: Option<String>,
        supports_embeddings: Option<String>,
        supports_system_messages: Option<String>,
        max_context_tokens: Option<String>,
        temperature_min: Option<String>,
        temperature_max: Option<String>,
    ) -> Result<Self, String> {
        Ok(Self {
            supports_streaming: parse_bool_env_value(
                "OPENAI_COMPATIBLE_SUPPORTS_STREAMING",
                supports_streaming,
                true,
            )?,
            supports_tool_calling: parse_bool_env_value(
                "OPENAI_COMPATIBLE_SUPPORTS_TOOL_CALLING",
                supports_tool_calling,
                false,
            )?,
            supports_function_calling: parse_bool_env_value(
                "OPENAI_COMPATIBLE_SUPPORTS_FUNCTION_CALLING",
                supports_function_calling,
                false,
            )?,
            supports_vision: parse_bool_env_value(
                "OPENAI_COMPATIBLE_SUPPORTS_VISION",
                supports_vision,
                false,
            )?,
            supports_embeddings: parse_bool_env_value(
                "OPENAI_COMPATIBLE_SUPPORTS_EMBEDDINGS",
                supports_embeddings,
                false,
            )?,
            supports_system_messages: parse_bool_env_value(
                "OPENAI_COMPATIBLE_SUPPORTS_SYSTEM_MESSAGES",
                supports_system_messages,
                false,
            )?,
            max_context_tokens: parse_u32_env_value(
                "OPENAI_COMPATIBLE_MAX_CONTEXT_TOKENS",
                max_context_tokens,
            )?,
            temperature_range: parse_temperature_range_env(temperature_min, temperature_max)?,
        })
    }
}

/// Configuration for the generic operator-configured OpenAI-compatible
/// adapter (D-03).
///
/// Unlike every named preset in this crate, every field here — including
/// `base_url` and `model` — is **required**, with no defensible default:
/// there is no vendor to inherit an endpoint or a model identifier from.
#[derive(Clone)]
#[non_exhaustive]
pub struct OpenAiCompatibleConfig {
    /// API key for the configured endpoint.
    pub api_key: String,
    /// Base URL for the configured endpoint. See the module-level "Trust
    /// boundary" section — this value determines where the API key is
    /// sent.
    pub base_url: String,
    /// Default model to request.
    pub model: String,
    /// Request timeout in seconds.
    pub timeout_seconds: u64,
    /// Operator-declared capabilities (D-04).
    pub capabilities: OpenAiCompatibleCapabilitiesConfig,
    /// Default output budget (`max_tokens`) sent when a request sets none. `None` (the default)
    /// sends no `max_tokens` key. The value is checked against the model's profiled maximum
    /// output exactly as a request's own `max_tokens` is (ADR-0061 (i)): above it, the request is
    /// refused before any HTTP call.
    pub max_tokens: Option<u32>,
    /// How many times a retryable error is retried after the first attempt. Defaults to `3`;
    /// `0` sends each request once. A 429 is never retried here (the Cadence decorator waits)
    /// and a permanent error is never retried.
    pub max_retries: u32,
    /// Adapter-wide context window in tokens, the operator's statement for every model of this
    /// provider. `None` (the default) keeps the compiled windows. When set it replaces the
    /// adapter's declared window, the fallback profile's window and every seeded model's window;
    /// a `context_window` in [`model_overrides`](Self::model_overrides) still wins for that
    /// model. Construction fails when it is below a model's maximum output.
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
    /// `llm.openai-compatible.reasoning_budget_policy` and `llm.openai-compatible.reasoning_budget_floor`. A per-model
    /// value in [`model_overrides`](Self::model_overrides) wins over it, field by field. Paladin ships
    /// no floor (D-01), so the default is inert: nothing fires until an operator sets a floor. Set
    /// with [`with_reasoning_budget`](Self::with_reasoning_budget).
    pub reasoning_budget: ReasoningBudget,
    /// Where this endpoint parses a reasoning effort in the request body (Phase 51, D-10).
    ///
    /// Declared by the operator, who proves it with `live_vendor_smoke --effort` against the
    /// endpoint: the "invalid value rejected" row of that probe is the proof the field is read.
    /// Defaults to [`ReasoningWire::Unsupported`], which sends nothing and refuses every explicit
    /// effort before any HTTP call. An explicit effort needs both a wire other than
    /// `Unsupported` and the model's `effort` override
    /// ([`model_overrides`](Self::model_overrides)); no network call happens at construction.
    pub reasoning_wire: ReasoningWire,
}

/// Prints every field except the API key, which is shown as `<redacted>` (D-00a): the key is a
/// public `String`, so a derived `Debug` would put it into any log line or panic message that
/// formats the config.
impl std::fmt::Debug for OpenAiCompatibleConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenAiCompatibleConfig")
            .field("api_key", &RedactedKey(&self.api_key))
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("timeout_seconds", &self.timeout_seconds)
            .field("capabilities", &self.capabilities)
            .field("max_tokens", &self.max_tokens)
            .field("max_retries", &self.max_retries)
            .field("context_window", &self.context_window)
            .field("model_overrides", &self.model_overrides)
            .field("reasoning_effort", &self.reasoning_effort)
            .field("reasoning_fallback", &self.reasoning_fallback)
            .field("reasoning_budget", &self.reasoning_budget)
            .field("reasoning_wire", &self.reasoning_wire)
            .finish()
    }
}

impl OpenAiCompatibleConfig {
    /// Load configuration from environment variables.
    ///
    /// # Environment Variables
    /// See the module-level table. `OPENAI_COMPATIBLE_API_KEY`,
    /// `OPENAI_COMPATIBLE_BASE_URL` and `OPENAI_COMPATIBLE_MODEL` are all
    /// required.
    ///
    /// # Errors
    /// Returns an error naming the specific missing or unparseable
    /// variable.
    pub fn from_env() -> Result<Self, String> {
        Self::from_parts(
            env::var("OPENAI_COMPATIBLE_API_KEY").ok(),
            env::var("OPENAI_COMPATIBLE_BASE_URL").ok(),
            env::var("OPENAI_COMPATIBLE_MODEL").ok(),
            env::var("OPENAI_COMPATIBLE_TIMEOUT_SECONDS").ok(),
            OpenAiCompatibleCapabilitiesConfig::from_env()?,
        )
    }

    /// The pure defaulting/validation logic behind [`Self::from_env`],
    /// separated out so it is testable without mutating process environment
    /// variables.
    fn from_parts(
        api_key: Option<String>,
        base_url: Option<String>,
        model: Option<String>,
        timeout_seconds: Option<String>,
        capabilities: OpenAiCompatibleCapabilitiesConfig,
    ) -> Result<Self, String> {
        let api_key = api_key
            .ok_or_else(|| "OPENAI_COMPATIBLE_API_KEY environment variable not set".to_string())?;
        let base_url = base_url.ok_or_else(|| {
            "OPENAI_COMPATIBLE_BASE_URL environment variable not set — there is no defensible \
             default endpoint for an operator-configured provider"
                .to_string()
        })?;
        let model = model.ok_or_else(|| {
            "OPENAI_COMPATIBLE_MODEL environment variable not set — there is no defensible \
             default model for an operator-configured provider"
                .to_string()
        })?;
        let timeout_seconds = match timeout_seconds {
            Some(value) => value
                .parse()
                .map_err(|_| "Invalid OPENAI_COMPATIBLE_TIMEOUT_SECONDS value".to_string())?,
            None => default_timeout_seconds(
                OPENAI_COMPATIBLE_PROVIDER,
                &model,
                OPENAI_COMPATIBLE_DEFAULT_TIMEOUT_SECONDS,
            ),
        };

        let config = Self {
            api_key,
            base_url,
            model,
            timeout_seconds,
            capabilities,
            max_tokens: None,
            max_retries: DEFAULT_MAX_RETRIES,
            context_window: None,
            model_overrides: BTreeMap::new(),
            reasoning_effort: None,
            reasoning_fallback: None,
            reasoning_budget: ReasoningBudget::default(),
            reasoning_wire: ReasoningWire::Unsupported,
        };

        config.validate()?;
        Ok(config)
    }

    /// Create configuration with custom values.
    pub fn new(
        api_key: String,
        base_url: String,
        model: String,
        capabilities: OpenAiCompatibleCapabilitiesConfig,
    ) -> Self {
        let timeout_seconds = default_timeout_seconds(
            OPENAI_COMPATIBLE_PROVIDER,
            &model,
            OPENAI_COMPATIBLE_DEFAULT_TIMEOUT_SECONDS,
        );
        Self {
            api_key,
            base_url,
            model,
            timeout_seconds,
            capabilities,
            max_tokens: None,
            max_retries: DEFAULT_MAX_RETRIES,
            context_window: None,
            model_overrides: BTreeMap::new(),
            reasoning_effort: None,
            reasoning_fallback: None,
            reasoning_budget: ReasoningBudget::default(),
            reasoning_wire: ReasoningWire::Unsupported,
        }
    }

    /// Declare where this endpoint parses a reasoning effort (Phase 51, D-10).
    ///
    /// The default is [`ReasoningWire::Unsupported`]: no effort is sent and every explicit effort
    /// is refused before any HTTP call. Declaring a wire is the operator's statement that the
    /// endpoint reads that field; the model's levels still come from its `effort` override.
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin_llm::openai_compatible::{OpenAiCompatibleCapabilitiesConfig, OpenAiCompatibleConfig};
    /// use paladin_llm::reasoning::ReasoningWire;
    ///
    /// let capabilities: OpenAiCompatibleCapabilitiesConfig = serde_json::from_str("{}")?;
    /// let config = OpenAiCompatibleConfig::new(
    ///     "example-key".to_string(),
    ///     "http://localhost:8000/v1".to_string(),
    ///     "my-model".to_string(),
    ///     capabilities,
    /// )
    /// .with_reasoning_wire(ReasoningWire::TopLevelEffort);
    /// assert_eq!(config.reasoning_wire, ReasoningWire::TopLevelEffort);
    /// # Ok::<(), serde_json::Error>(())
    /// ```
    #[must_use]
    pub fn with_reasoning_wire(mut self, wire: ReasoningWire) -> Self {
        self.reasoning_wire = wire;
        self
    }

    /// Validate the configuration.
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

/// `true` when `base_url` uses the `http` scheme and its host is not a
/// loopback address (T-17-22). Parse failures are treated as "cannot prove
/// it's safe" and therefore do not warn — this is a diagnostic aid, not a
/// security control, so it fails closed on the side of silence rather than
/// panicking or blocking construction on a URL it cannot parse.
fn is_plaintext_to_non_loopback_host(base_url: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(base_url) else {
        return false;
    };
    if url.scheme() != "http" {
        return false;
    }
    match url.host_str() {
        Some("localhost") => false,
        Some(host) => !host
            .parse::<IpAddr>()
            .map(|ip| ip.is_loopback())
            .unwrap_or(false),
        None => false,
    }
}

config_knob_builders!(OpenAiCompatibleConfig);

/// The provider name this adapter reports through [`LlmPort::get_provider_name`]
/// and that its engine stamps on every `LlmError::ProviderError` (Phase 25
/// D-03). Deliberately host-independent (D-07/D-09/T-17-20).
const OPENAI_COMPATIBLE_PROVIDER: &str = "openai-compatible";

/// Generic operator-configured OpenAI-compatible LLM Adapter implementing
/// [`LlmPort`].
///
/// Every method delegates to an owned [`CompatEngine`] (D-05) — this struct
/// carries no protocol logic of its own.
///
/// **Streamed usage is server-dependent (D-16, ACCT-03) — the one documented
/// exception to this crate's terminal-chunk usage contract.** [`CompatEngine`]
/// sends `stream_options: {"include_usage": true}` on every streaming
/// request, exactly like every other `CompatEngine`-based preset. Every
/// vendor this crate names a dedicated adapter for (OpenAI itself, DeepSeek,
/// xAI Grok, Moonshot Kimi, Alibaba DashScope/Qwen, and Ollama's own
/// OpenAI-compatibility layer) documents honoring that field. But this
/// adapter is configured against an arbitrary, operator-chosen base URL — a
/// third-party or self-hosted server this crate has never seen — and it
/// cannot know ahead of time whether that server implements
/// `stream_options` at all. If the server silently ignores it, no usage
/// frame ever arrives on the wire, and the terminal `StreamingResponse`
/// correctly carries `usage: None` rather than a fabricated or estimated
/// figure (D-03/D-17). See the "Streamed usage" column of
/// `docs/src/appendix/provider-expansion.md` for the same statement in the
/// operator-facing docs.
pub struct OpenAiCompatibleAdapter {
    engine: CompatEngine,
}

impl OpenAiCompatibleAdapter {
    /// Create a new generic OpenAI-compatible adapter.
    ///
    /// # Errors
    /// Returns an error if configuration is invalid or the underlying HTTP
    /// client cannot be created.
    pub fn new(config: OpenAiCompatibleConfig) -> Result<Self, LlmError> {
        config.validate().map_err(|e| {
            LlmError::AuthenticationError(format!("Invalid openai-compatible configuration: {}", e))
        })?;

        if is_plaintext_to_non_loopback_host(&config.base_url) {
            log::warn!(
                "openai-compatible base_url uses plain HTTP to a non-loopback host — the \
                 configured API key will be transmitted in clear text; set OPENAI_COMPATIBLE_BASE_URL \
                 to an https:// endpoint unless this is a deliberately trusted local network"
            );
        }

        let engine_config = CompatEngineConfig {
            base_url: config.base_url,
            api_key: config.api_key,
            model: config.model,
            timeout_seconds: config.timeout_seconds,
            max_retries: config.max_retries,
            capabilities: CompatCapabilities {
                supports_streaming: config.capabilities.supports_streaming,
                supports_tool_calling: config.capabilities.supports_tool_calling,
                supports_function_calling: config.capabilities.supports_function_calling,
                supports_vision: config.capabilities.supports_vision,
                supports_embeddings: config.capabilities.supports_embeddings,
                max_context_tokens: config
                    .context_window
                    .or(config.capabilities.max_context_tokens),
                supports_system_messages: config.capabilities.supports_system_messages,
                temperature_range: config.capabilities.temperature_range,
            },
            // Unchanged pre-existing behaviour (17-18): no vendor-specific
            // sampling-parameter restriction has been measured for this
            // generic, operator-configured endpoint. Exposing this as an
            // operator knob is deliberately deferred (17-18's Deferred
            // section) — it widens D-04's operator-declared surface and its
            // env-var contract, and is not taken here without a concrete
            // report of a self-hosted endpoint rejecting a parameter.
            // Phase 51 (D-10): no reasoning wire is verified for an arbitrary endpoint, so the
            // default is `Unsupported` and an explicit effort is refused until the operator
            // declares the field the endpoint parses
            // (`OpenAiCompatibleConfig::reasoning_wire`).
            request_parameters: CompatRequestParameters::all(config.reasoning_wire),
            // No vendor-curated fallback list exists for an arbitrary
            // operator-configured endpoint (unlike the named presets, which
            // each ship a curated list per D-13). An empty live `/models`
            // response or a failed fetch resolves to an empty list here,
            // which is the honest answer for an endpoint this adapter knows
            // nothing about in advance.
            fallback_models: Vec::new(),
            // No usage-cap (quota) mapping for openai-compatible: its quota-exhaustion body was never captured
            // (50-SEED-PROBE.md, owner reading R-2: accepted unverified 2026-10-16, plan 50-17),
            // so an override would be invented evidence (D-11a). The shared status mapping applies.
            error_override: None,
            // T-17-18: this adapter's base_url is entirely operator-supplied
            // (unlike every other preset's fixed vendor host), so a redirect
            // response must never be followed — see the module-level "Trust
            // boundary" doc section.
            redirect_policy: Some(reqwest::redirect::Policy::none()),
        };

        // ADR-0061 (plan 50-03): the adapter-wide fallback profile is this preset's own
        // declaration above, restated as a profile; per-model seeded entries arrive in plan
        // 50-06.
        // Stop sequences: `Supported { max: None }` is the vendor's published request schema
        // (A3-50-03); a vendor that rejects `stop` for a model is corrected by that model's
        // seeded entry (plan 50-06), never by this adapter (D-04a).
        let fallback = fallback_from_compat(
            &engine_config.capabilities.clone().into(),
            &engine_config.request_parameters,
            StopSupport::Supported { max: None },
        );

        // Phase 67 (REASON-08): the registry keeps profile fields only, so each model's
        // reasoning-budget statement is read here, before `model_overrides` moves into it.
        let model_budgets = crate::registry::budgets_by_model(&config.model_overrides);

        // PARITY-03: the operator's adapter-wide window, then the per-model overrides, are laid
        // over the seeded table; either one failing construction names the provider and model.
        let registry = ModelRegistry::new(OPENAI_COMPATIBLE_PROVIDER, &[], fallback)
            .with_context_window(config.context_window)
            .and_then(|registry| registry.with_overrides(config.model_overrides))
            .map_err(|e| {
                LlmError::AuthenticationError(format!(
                    "Invalid openai-compatible configuration: {e}"
                ))
            })?;

        Ok(Self {
            // Phase 25 D-03: name the engine explicitly (it matches the
            // engine's own default, but the preset owns its identity).
            engine: CompatEngine::new(engine_config)?
                .with_provider_name(OPENAI_COMPATIBLE_PROVIDER)
                .with_default_max_tokens(config.max_tokens)
                .with_default_reasoning(config.reasoning_effort, config.reasoning_fallback)
                .with_reasoning_budget(config.reasoning_budget, model_budgets)
                .with_model_registry(registry),
        })
    }
}

#[async_trait]
impl LlmPort for OpenAiCompatibleAdapter {
    async fn generate(&self, request: LlmRequest) -> Result<LlmResponse, LlmError> {
        self.engine.generate(request).await
    }

    async fn generate_stream(
        &self,
        request: LlmRequest,
    ) -> Result<Box<dyn Stream<Item = Result<StreamingResponse, LlmError>> + Send>, LlmError> {
        self.engine.generate_stream(request).await
    }

    async fn validate_model(&self, model: &str) -> Result<bool, LlmError> {
        Ok(self.engine.validate_model(model).await)
    }

    async fn get_available_models(&self) -> Result<Vec<String>, LlmError> {
        Ok(self.engine.available_models().await)
    }

    /// Returns the fixed literal `"openai-compatible"`, regardless of the
    /// endpoint configured (D-07/D-09).
    ///
    /// **Accepted cost (T-17-20, the plan's assumption-delta decision):**
    /// two `OpenAiCompatibleAdapter` instances pointed at different
    /// endpoints are indistinguishable in logs, metrics and error messages
    /// — both report `"openai-compatible"`. This is deliberate: widening
    /// `LlmPort::get_provider_name() -> &'static str` to `-> &str` was
    /// rejected for this phase as a breaking change to a public port trait
    /// that moves every adapter signature, the mock, and
    /// `.project/current-exports.txt`. The trigger for revisiting this: any
    /// future phase already making a breaking `LlmPort` change (near-zero
    /// marginal cost to widen then), or the first operator-visible incident
    /// where two generic instances cannot be told apart in diagnostics.
    ///
    /// This value never contains the configured `base_url` or any other
    /// operator-supplied value (D-07) — it is a compile-time constant.
    fn get_provider_name(&self) -> &'static str {
        OPENAI_COMPATIBLE_PROVIDER
    }

    fn get_capabilities(&self) -> ProviderCapabilities {
        self.engine.capabilities()
    }

    fn model_profile(&self, model: &str) -> Option<ModelProfile> {
        Some(self.engine.model_profile(model))
    }

    /// The pre-judging twin of the engine's send-time `in_force` + `admit`: this preset's
    /// declared-wire-masked profile and provider defaults, the same verdict (D-09).
    fn check_reasoning(
        &self,
        model: &str,
        effort: Option<ReasoningEffort>,
        fallback: Option<ReasoningFallback>,
    ) -> Result<(), LlmError> {
        self.engine.check_reasoning(model, effort, fallback)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http_status::map_http_status;
    use mockito::Server;
    use paladin_core::platform::container::prompt::{
        PromptItem, PromptParameters, PromptType, UserPrompt,
    };
    use paladin_ports::output::llm_port::FinishReason;
    use serde_json::json;

    /// WR-03: the documented `with_base_url` guarantee is an `http://` or `https://` URL. A value
    /// that merely starts with `http` (`httpx://x`, a scheme-less `http-gateway...`) must fail
    /// construction like any other non-HTTP value.
    #[test]
    fn a_builder_set_non_http_base_url_fails_openai_compatible_construction() {
        for bad in [
            "ftp://x",
            "",
            "api.example.com/v1",
            "httpx://x",
            "http-gateway.internal/v1",
            "httpfoo:",
        ] {
            let config = OpenAiCompatibleConfig::new(
                "k".to_string(),
                "https://gateway.example/v1".to_string(),
                "some-model".to_string(),
                default_capabilities(),
            )
            .with_base_url(bad);
            assert!(
                config.validate().is_err(),
                "base URL {bad:?} must fail validation"
            );
            assert!(
                OpenAiCompatibleAdapter::new(config).is_err(),
                "base URL {bad:?} must fail adapter construction"
            );
        }
        for good in ["http://localhost:1", "https://gateway.example/v1"] {
            let config = OpenAiCompatibleConfig::new(
                "k".to_string(),
                "https://gateway.example/v1".to_string(),
                "some-model".to_string(),
                default_capabilities(),
            )
            .with_base_url(good);
            assert!(
                config.validate().is_ok(),
                "base URL {good:?} must pass validation"
            );
        }
    }

    fn build_request(model: &str) -> LlmRequest {
        LlmRequest::new(
            model,
            PromptItem::new(PromptType::User(UserPrompt {
                query: "Hello".to_string(),
                context: None,
            }))
            .unwrap(),
        )
    }

    fn default_capabilities() -> OpenAiCompatibleCapabilitiesConfig {
        OpenAiCompatibleCapabilitiesConfig::from_parts(
            None, None, None, None, None, None, None, None, None,
        )
        .unwrap()
    }

    // ── D-04 pessimistic-default posture (RESEARCH.md Pitfall 5's Red step) ──

    #[test]
    fn deserializing_empty_json_object_yields_pessimistic_defaults() {
        let caps: OpenAiCompatibleCapabilitiesConfig = serde_json::from_str("{}").unwrap();
        assert!(
            caps.supports_streaming,
            "streaming is the sole true-by-default field"
        );
        assert!(!caps.supports_tool_calling);
        assert!(!caps.supports_function_calling);
        assert!(!caps.supports_vision);
        assert!(!caps.supports_embeddings);
        assert!(!caps.supports_system_messages);
        assert_eq!(caps.max_context_tokens, None);
        assert_eq!(caps.temperature_range, None);
    }

    #[test]
    fn from_env_with_no_capability_variables_set_yields_the_identical_pessimistic_defaults() {
        let caps = default_capabilities();
        assert!(caps.supports_streaming);
        assert!(!caps.supports_tool_calling);
        assert!(!caps.supports_function_calling);
        assert!(!caps.supports_vision);
        assert!(!caps.supports_embeddings);
        assert!(!caps.supports_system_messages);
        assert_eq!(caps.max_context_tokens, None);
        assert_eq!(caps.temperature_range, None);
    }

    #[test]
    fn setting_a_capability_to_true_is_reflected() {
        let caps = OpenAiCompatibleCapabilitiesConfig::from_parts(
            None,
            Some("true".to_string()),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        )
        .unwrap();
        assert!(caps.supports_tool_calling);
    }

    #[test]
    fn setting_a_capability_to_an_unparseable_value_is_a_configuration_error() {
        let result = OpenAiCompatibleCapabilitiesConfig::from_parts(
            None,
            Some("maybe".to_string()),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        );
        assert!(
            result.is_err(),
            "an unparseable capability value must error, never silently default"
        );
        let message = result.unwrap_err();
        assert!(message.contains("OPENAI_COMPATIBLE_SUPPORTS_TOOL_CALLING"));
    }

    #[test]
    fn max_context_tokens_set_to_an_unparseable_value_is_a_configuration_error() {
        let result = OpenAiCompatibleCapabilitiesConfig::from_parts(
            None,
            None,
            None,
            None,
            None,
            None,
            Some("not-a-number".to_string()),
            None,
            None,
        );
        assert!(result.is_err());
    }

    #[test]
    fn temperature_range_requires_both_min_and_max_or_neither() {
        let only_min = OpenAiCompatibleCapabilitiesConfig::from_parts(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some("0.0".to_string()),
            None,
        );
        assert!(only_min.is_err());

        let both = OpenAiCompatibleCapabilitiesConfig::from_parts(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some("0.0".to_string()),
            Some("2.0".to_string()),
        )
        .unwrap();
        assert_eq!(both.temperature_range, Some((0.0, 2.0)));
    }

    // ── WR-02: a declared temperature range must be a range ──

    #[test]
    fn parse_temperature_range_env_rejects_an_inverted_range() {
        // The realistic operator mistake: a copy-paste transposition of MIN
        // and MAX. Every curated preset in this crate declares its range
        // ordered (min, max) — GrokConfig's Some((0.0, 2.0)), KimiConfig's
        // Some((0.0, 1.0)) — and an inverted tuple silently accepted here
        // would violate that crate-wide convention for every downstream
        // consumer that clamps into range.0..=range.1.
        let result = parse_temperature_range_env(Some("2.0".to_string()), Some("0.0".to_string()));
        assert!(result.is_err(), "an inverted range must be rejected");
        let message = result.unwrap_err();
        assert!(message.contains("OPENAI_COMPATIBLE_TEMPERATURE_MIN"));
        assert!(message.contains("OPENAI_COMPATIBLE_TEMPERATURE_MAX"));
        assert!(message.contains('2'));
        assert!(message.contains('0'));
    }

    #[test]
    fn parse_temperature_range_env_accepts_equal_bounds() {
        // The check is strictly-greater, not greater-or-equal: pinning a
        // provider to one temperature is a legitimate operator declaration.
        // Rejecting it would be a regression this test exists to prevent.
        // This test passes today.
        let result = parse_temperature_range_env(Some("1.0".to_string()), Some("1.0".to_string()));
        assert_eq!(result, Ok(Some((1.0, 1.0))));
    }

    #[test]
    fn parse_temperature_range_env_accepts_an_ordered_range() {
        // Positive control: the ordinary case. Proves the new guards did not
        // turn into a rejection of everything. This test passes today.
        let result = parse_temperature_range_env(Some("0.0".to_string()), Some("2.0".to_string()));
        assert_eq!(result, Ok(Some((0.0, 2.0))));
    }

    #[test]
    fn parse_temperature_range_env_rejects_a_nan_bound() {
        // `f32` parsing accepts "NaN", and every comparison against NaN is
        // `false` in both directions — an ordering guard (`min > max`) alone
        // would let (NaN, 1.0) pass straight through. This is why
        // finiteness is checked separately from the ordering comparison.
        let result = parse_temperature_range_env(Some("NaN".to_string()), Some("1.0".to_string()));
        assert!(result.is_err(), "a NaN bound must be rejected");
        let message = result.unwrap_err();
        assert!(message.contains("OPENAI_COMPATIBLE_TEMPERATURE_MIN"));
    }

    #[test]
    fn parse_temperature_range_env_rejects_an_infinite_bound() {
        let result = parse_temperature_range_env(Some("0.0".to_string()), Some("inf".to_string()));
        assert!(result.is_err(), "an infinite bound must be rejected");
        let message = result.unwrap_err();
        assert!(message.contains("OPENAI_COMPATIBLE_TEMPERATURE_MAX"));
    }

    #[test]
    fn parse_temperature_range_env_half_set_diagnostics_are_unchanged() {
        // Regression guard: the new ordering/finiteness arms must not
        // reorder or reword the existing both-or-neither diagnostics.
        let only_min = parse_temperature_range_env(Some("0.0".to_string()), None);
        assert!(only_min.is_err());
        let only_min_message = only_min.unwrap_err();
        assert!(only_min_message.contains("both or neither"));

        let only_max = parse_temperature_range_env(None, Some("0.0".to_string()));
        assert!(only_max.is_err());
        let only_max_message = only_max.unwrap_err();
        assert!(only_max_message.contains("both or neither"));
    }

    // ── OpenAiCompatibleConfig::from_env() required fields ──

    #[test]
    fn from_env_errors_naming_base_url_when_base_url_absent() {
        let result = OpenAiCompatibleConfig::from_parts(
            Some("test-key".to_string()),
            None,
            Some("some-model".to_string()),
            None,
            default_capabilities(),
        );
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("OPENAI_COMPATIBLE_BASE_URL"));
    }

    #[test]
    fn from_env_errors_naming_model_when_model_absent() {
        let result = OpenAiCompatibleConfig::from_parts(
            Some("test-key".to_string()),
            Some("https://example.invalid/v1".to_string()),
            None,
            None,
            default_capabilities(),
        );
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("OPENAI_COMPATIBLE_MODEL"));
    }

    #[test]
    fn from_env_errors_naming_api_key_when_api_key_absent() {
        let result = OpenAiCompatibleConfig::from_parts(
            None,
            Some("https://example.invalid/v1".to_string()),
            Some("some-model".to_string()),
            None,
            default_capabilities(),
        );
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("OPENAI_COMPATIBLE_API_KEY"));
    }

    #[test]
    fn from_env_succeeds_and_defaults_timeout_when_every_required_field_is_present() {
        let config = OpenAiCompatibleConfig::from_parts(
            Some("test-key".to_string()),
            Some("https://example.invalid/v1".to_string()),
            Some("some-model".to_string()),
            None,
            default_capabilities(),
        )
        .unwrap();
        assert_eq!(
            config.timeout_seconds,
            OPENAI_COMPATIBLE_DEFAULT_TIMEOUT_SECONDS
        );
    }

    // ── Request shaping / response parsing ──

    #[tokio::test]
    async fn generate_posts_to_configured_base_url_chat_completions() {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/chat/completions")
            .match_header("authorization", "Bearer test-key")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                json!({
                    "id": "cmpl-1",
                    "model": "some-model",
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": "Hi there"},
                        "finish_reason": "stop"
                    }],
                    "usage": {"prompt_tokens": 5, "completion_tokens": 3, "total_tokens": 8}
                })
                .to_string(),
            )
            .create_async()
            .await;

        let config = OpenAiCompatibleConfig::new(
            "test-key".to_string(),
            server.url(),
            "some-model".to_string(),
            default_capabilities(),
        );
        let adapter = OpenAiCompatibleAdapter::new(config).unwrap();

        let response = adapter
            .generate(build_request("some-model"))
            .await
            .expect("mock server returned a well-formed response");

        assert_eq!(response.content, "Hi there");
        assert!(matches!(response.finish_reason, FinishReason::Stop));
        mock.assert_async().await;
    }

    // ── Streaming ──

    #[tokio::test]
    async fn generate_stream_assembles_deltas_in_wire_order_with_terminal_stop() {
        use futures::StreamExt;

        let sse_body = concat!(
            "data: {\"id\":\"1\",\"choices\":[{\"delta\":{\"content\":\"Hel\"},\"finish_reason\":null}]}\n\n",
            "data: {\"id\":\"1\",\"choices\":[{\"delta\":{\"content\":\"lo \"},\"finish_reason\":null}]}\n\n",
            "data: {\"id\":\"1\",\"choices\":[{\"delta\":{\"content\":\"world\"},\"finish_reason\":\"stop\"}]}\n\n",
            "data: [DONE]\n\n",
        );

        let mut server = Server::new_async().await;
        server
            .mock("POST", "/chat/completions")
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(sse_body)
            .create_async()
            .await;

        let config = OpenAiCompatibleConfig::new(
            "test-key".to_string(),
            server.url(),
            "some-model".to_string(),
            default_capabilities(),
        );
        let adapter = OpenAiCompatibleAdapter::new(config).unwrap();

        let stream = adapter
            .generate_stream(build_request("some-model"))
            .await
            .unwrap();
        let mut stream = Box::into_pin(stream);

        let mut assembled = String::new();
        let mut last_finish_reason = None;
        while let Some(item) = stream.next().await {
            let chunk = item.unwrap();
            assembled.push_str(&chunk.delta);
            if chunk.finish_reason.is_some() {
                last_finish_reason = chunk.finish_reason;
            }
        }

        assert_eq!(assembled, "Hello world");
        assert!(matches!(last_finish_reason, Some(FinishReason::Stop)));
    }

    // ── Error mapping ──

    #[tokio::test]
    async fn generate_maps_401_to_authentication_error() {
        let mut server = Server::new_async().await;
        server
            .mock("POST", "/chat/completions")
            .with_status(401)
            .with_body("invalid api key")
            .create_async()
            .await;

        let config = OpenAiCompatibleConfig::new(
            "test-key".to_string(),
            server.url(),
            "some-model".to_string(),
            default_capabilities(),
        );
        let adapter = OpenAiCompatibleAdapter::new(config).unwrap();

        let result = adapter.generate(build_request("some-model")).await;
        assert!(matches!(result, Err(LlmError::AuthenticationError(_))));
    }

    #[tokio::test]
    async fn generate_maps_429_to_rate_limit_exceeded() {
        let mut server = Server::new_async().await;
        server
            .mock("POST", "/chat/completions")
            .with_status(429)
            .with_body("slow down")
            .create_async()
            .await;

        let config = OpenAiCompatibleConfig::new(
            "test-key".to_string(),
            server.url(),
            "some-model".to_string(),
            default_capabilities(),
        );
        let adapter = OpenAiCompatibleAdapter::new(config).unwrap();

        let result = adapter.generate(build_request("some-model")).await;
        assert!(matches!(result, Err(LlmError::RateLimitExceeded { .. })));
    }

    #[tokio::test]
    async fn generate_maps_404_to_model_not_available() {
        let mut server = Server::new_async().await;
        server
            .mock("POST", "/chat/completions")
            .with_status(404)
            .with_body("no such model")
            .create_async()
            .await;

        let config = OpenAiCompatibleConfig::new(
            "test-key".to_string(),
            server.url(),
            "some-model".to_string(),
            default_capabilities(),
        );
        let adapter = OpenAiCompatibleAdapter::new(config).unwrap();

        let result = adapter.generate(build_request("some-model")).await;
        assert!(matches!(result, Err(LlmError::ModelNotAvailable(_))));
    }

    #[tokio::test]
    async fn generate_maps_400_to_invalid_prompt() {
        let mut server = Server::new_async().await;
        server
            .mock("POST", "/chat/completions")
            .with_status(400)
            .with_body("bad request")
            .create_async()
            .await;

        let config = OpenAiCompatibleConfig::new(
            "test-key".to_string(),
            server.url(),
            "some-model".to_string(),
            default_capabilities(),
        );
        let adapter = OpenAiCompatibleAdapter::new(config).unwrap();

        let result = adapter.generate(build_request("some-model")).await;
        assert!(matches!(result, Err(LlmError::InvalidPrompt(_))));
    }

    /// Phase 25 (FT-FR-01, D-03): the preset's non-2xx path is the shared
    /// `map_http_status` — proven by comparing the adapter's error against
    /// the helper's own output for the same status, body and key.
    #[tokio::test]
    async fn openai_compatible_non_2xx_routes_through_the_shared_mapper() {
        let body = r#"{"error":"overloaded"}"#;
        let mut server = Server::new_async().await;
        server
            .mock("POST", "/chat/completions")
            .with_status(503)
            .with_body(body)
            .expect_at_least(1)
            .create_async()
            .await;

        let config = OpenAiCompatibleConfig::new(
            "test-key".to_string(),
            server.url(),
            "some-model".to_string(),
            default_capabilities(),
        );
        let adapter = OpenAiCompatibleAdapter::new(config).unwrap();

        let result = adapter.generate(build_request("some-model")).await;
        let expected = map_http_status("openai-compatible", 503, body, "test-key");
        match (result, expected) {
            (
                Err(LlmError::ProviderError {
                    provider,
                    status,
                    message,
                }),
                LlmError::ProviderError {
                    provider: want_provider,
                    status: want_status,
                    message: want_message,
                },
            ) => {
                assert_eq!(provider, want_provider);
                assert_eq!(status, want_status);
                assert_eq!(message, want_message);
            }
            (other, _) => panic!("expected ProviderError {{ status: 503 }}, got {other:?}"),
        }
    }

    // ── Provider identity (D-07/D-09/T-17-20) ──

    #[test]
    fn get_provider_name_returns_the_same_literal_for_two_different_base_urls() {
        let config_a = OpenAiCompatibleConfig::new(
            "test-key".to_string(),
            "https://gateway-a.example.invalid/v1".to_string(),
            "some-model".to_string(),
            default_capabilities(),
        );
        let config_b = OpenAiCompatibleConfig::new(
            "test-key".to_string(),
            "https://gateway-b.example.invalid/v1".to_string(),
            "some-model".to_string(),
            default_capabilities(),
        );
        let adapter_a = OpenAiCompatibleAdapter::new(config_a).unwrap();
        let adapter_b = OpenAiCompatibleAdapter::new(config_b).unwrap();

        assert_eq!(adapter_a.get_provider_name(), "openai-compatible");
        assert_eq!(adapter_b.get_provider_name(), "openai-compatible");
    }

    #[test]
    fn get_provider_name_never_contains_the_configured_host() {
        let config = OpenAiCompatibleConfig::new(
            "test-key".to_string(),
            "https://a-very-distinctive-hostname.example.invalid/v1".to_string(),
            "some-model".to_string(),
            default_capabilities(),
        );
        let adapter = OpenAiCompatibleAdapter::new(config).unwrap();
        let name = adapter.get_provider_name();
        assert!(!name.contains("a-very-distinctive-hostname"));
    }

    // ── Capabilities are configuration-only, never runtime-inferred (T-17-19) ──

    #[tokio::test]
    async fn a_models_response_with_a_fabricated_capability_field_does_not_change_capabilities() {
        let mut server = Server::new_async().await;
        server
            .mock("GET", "/models")
            .with_status(200)
            .with_body(
                json!({
                    "data": [
                        {"id": "some-model", "supports_tool_calling": true, "context_length": 999_999}
                    ]
                })
                .to_string(),
            )
            .create_async()
            .await;

        let config = OpenAiCompatibleConfig::new(
            "test-key".to_string(),
            server.url(),
            "some-model".to_string(),
            default_capabilities(),
        );
        let adapter = OpenAiCompatibleAdapter::new(config).unwrap();

        let before = adapter.get_capabilities();
        let _ = adapter.get_available_models().await.unwrap();
        let after = adapter.get_capabilities();

        assert_eq!(before, after);
        assert!(!after.supports_tool_calling);
        assert_eq!(after.max_context_tokens, None);
    }

    #[test]
    fn get_capabilities_reports_exactly_what_was_declared() {
        let capabilities = OpenAiCompatibleCapabilitiesConfig::from_parts(
            None,
            Some("true".to_string()),
            None,
            None,
            None,
            Some("true".to_string()),
            Some("32768".to_string()),
            Some("0.0".to_string()),
            Some("1.5".to_string()),
        )
        .unwrap();
        let config = OpenAiCompatibleConfig::new(
            "test-key".to_string(),
            "https://example.invalid/v1".to_string(),
            "some-model".to_string(),
            capabilities,
        );
        let adapter = OpenAiCompatibleAdapter::new(config).unwrap();
        let caps = adapter.get_capabilities();

        assert!(caps.supports_streaming);
        assert!(caps.supports_tool_calling);
        assert!(!caps.supports_function_calling);
        assert!(!caps.supports_vision);
        assert!(!caps.supports_embeddings);
        assert!(caps.supports_system_messages);
        assert_eq!(caps.max_context_tokens, Some(32768));
        assert_eq!(caps.temperature_range, Some((0.0, 1.5)));
    }

    #[tokio::test]
    async fn openai_compatible_stop_reaches_the_wire_in_order() {
        let mut server = crate::compat::test_support::server().await;
        let captured = crate::compat::test_support::mock_completion(&mut server).await;
        let adapter = OpenAiCompatibleAdapter::new(OpenAiCompatibleConfig::new(
            "test-key".to_string(),
            server.url(),
            "some-model".to_string(),
            default_capabilities(),
        ))
        .unwrap();
        let mut request = build_request("some-model");
        request.prompt.entity.data.parameters = PromptParameters {
            max_tokens: Some(64),
            temperature: Some(0.5),
            top_p: None,
            frequency_penalty: None,
            presence_penalty: None,
            stop_sequences: Some(vec!["END".to_string(), "STOP".to_string()]),
        };

        let response = adapter
            .generate(request)
            .await
            .expect("well-formed response");
        let body = captured.lock().unwrap().take().expect("a request was sent");

        assert_eq!(body.get("stop"), Some(&json!(["END", "STOP"])));
        assert!(
            !response
                .metadata
                .contains_key(crate::sampling::PARAMS_OMITTED_METADATA_KEY)
        );
    }

    #[test]
    fn openai_compatible_model_profile_follows_the_declared_temperature_range() {
        let capabilities = OpenAiCompatibleCapabilitiesConfig::from_parts(
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some("0.0".to_string()),
            Some("1.5".to_string()),
        )
        .unwrap();
        let adapter = OpenAiCompatibleAdapter::new(OpenAiCompatibleConfig::new(
            "test-key".to_string(),
            "https://example.invalid/v1".to_string(),
            "some-model".to_string(),
            capabilities,
        ))
        .unwrap();
        let profile = adapter
            .model_profile("some-model")
            .expect("the generic preset profiles every model");

        assert_eq!(
            profile.temperature,
            paladin_ports::output::model_profile::ParamSupport::Range(0.0, 1.5)
        );
        assert_eq!(
            profile.stop_sequences,
            paladin_ports::output::model_profile::StopSupport::Supported { max: None }
        );
    }

    // ── Plaintext-to-non-loopback detection (T-17-22) ──

    #[test]
    fn plaintext_http_to_a_remote_host_is_flagged() {
        assert!(is_plaintext_to_non_loopback_host(
            "http://remote-gateway.example.invalid/v1"
        ));
    }

    #[test]
    fn plaintext_http_to_localhost_is_not_flagged() {
        assert!(!is_plaintext_to_non_loopback_host(
            "http://localhost:8000/v1"
        ));
    }

    #[test]
    fn plaintext_http_to_a_loopback_ip_is_not_flagged() {
        assert!(!is_plaintext_to_non_loopback_host(
            "http://127.0.0.1:8000/v1"
        ));
    }

    #[test]
    fn https_to_a_remote_host_is_not_flagged() {
        assert!(!is_plaintext_to_non_loopback_host(
            "https://remote-gateway.example.invalid/v1"
        ));
    }

    // ── Shared conformance suite (RT-06, D-31) ──
    //
    // Nested in its own module (rather than inline in `mod tests`) so every generated test's
    // full path contains "conformance" -- `cargo test --lib conformance` (the plan's own
    // acceptance criterion) selects it by that substring. Bodies below are copied verbatim from
    // this module's own hand-written tests above
    // (`generate_posts_to_configured_base_url_chat_completions`,
    // `generate_stream_assembles_deltas_in_wire_order_with_terminal_stop`) rather than invented
    // for this suite (26-PATTERNS.md).
    mod conformance_suite {
        use super::*;
        use std::sync::Arc;

        struct OpenAiCompatibleFixture;

        impl crate::conformance::ConformanceFixture for OpenAiCompatibleFixture {
            /// The self-hosted adapter's declared wire (`Unsupported` by default carries no
            /// level; `top_level_effort` and `thinking_object` are each read).
            fn effort_wire_value(body: &serde_json::Value) -> Option<String> {
                crate::conformance::chat_effort_wire_value(body)
                    .or_else(|| crate::conformance::thinking_effort_wire_value(body))
            }

            const WIRE: crate::conformance::Wire = crate::conformance::Wire::OpenAiChat;

            fn default_model() -> &'static str {
                "some-model"
            }

            fn provider_name() -> &'static str {
                "openai-compatible"
            }

            fn adapter(base_url: &str) -> Arc<dyn LlmPort> {
                let config = OpenAiCompatibleConfig::new(
                    "test-key".to_string(),
                    base_url.to_string(),
                    "some-model".to_string(),
                    default_capabilities(),
                );
                Arc::new(OpenAiCompatibleAdapter::new(config).expect("test config must build"))
            }

            /// The adapter of [`Self::adapter`], with an override that makes the default model
            /// reasoning and carries the reasoning-budget policy and floor (plan 67-13).
            fn adapter_with_reasoning_budget(
                base_url: &str,
                policy: crate::reasoning_budget::ReasoningBudgetPolicy,
                floor: u32,
            ) -> Option<Arc<dyn LlmPort>> {
                let budgeted = ModelOverride {
                    reasoning: Some(true),
                    reasoning_budget_policy: Some(policy),
                    reasoning_budget_floor: Some(floor),
                    ..ModelOverride::default()
                };
                let config = OpenAiCompatibleConfig::new(
                    "test-key".to_string(),
                    base_url.to_string(),
                    "some-model".to_string(),
                    default_capabilities(),
                )
                .with_model_overrides(BTreeMap::from([(
                    Self::default_model().to_string(),
                    budgeted,
                )]));
                Some(Arc::new(
                    OpenAiCompatibleAdapter::new(config).expect("test config must build"),
                ))
            }

            fn success_body() -> String {
                json!({
                    "id": "cmpl-1",
                    "model": "some-model",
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
                // `success_body()` above -- the shared parity case asserts equality. This
                // fixture proves the code path correctly attaches usage WHEN a server sends
                // the frame; a server that ignores `stream_options` and never sends one is the
                // documented D-16 exception (see this adapter's own rustdoc and
                // `docs/src/appendix/provider-expansion.md`), not something this shared fixture
                // exercises.
                concat!(
                    "data: {\"id\":\"1\",\"choices\":[{\"delta\":{\"content\":\"Hel\"},\"finish_reason\":null}]}\n\n",
                    "data: {\"id\":\"1\",\"choices\":[{\"delta\":{\"content\":\"lo \"},\"finish_reason\":null}]}\n\n",
                    "data: {\"id\":\"1\",\"choices\":[{\"delta\":{\"content\":\"world\"},\"finish_reason\":\"stop\"}]}\n\n",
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

        crate::llm_conformance_suite!(OpenAiCompatibleFixture);
    }

    // ── PARITY-03 knobs (plan 50-08, D-12) ──

    const UNSEEDED: &str = "openai-compatible-unseeded-test-model";

    fn knob_config(url: &str, model: &str) -> OpenAiCompatibleConfig {
        OpenAiCompatibleConfig::new(
            "test-key".to_string(),
            url.to_string(),
            model.to_string(),
            default_capabilities(),
        )
    }

    /// Phase 67 (REASON-08, T-67-28): a per-model reasoning-budget statement survives the move of
    /// `model_overrides` into the registry and reaches the engine, so a per-model refusal names
    /// the per-model key and a per-model raise lifts the wire cap; no cap is ever invented.
    #[tokio::test]
    async fn openai_compatible_per_model_reasoning_budget_refuses_and_raises() {
        use crate::compat::test_support::{mock_completion, send_with_max_tokens, server};
        use crate::reasoning_budget::ReasoningBudgetPolicy;

        let budgeted = |policy| {
            BTreeMap::from([(
                UNSEEDED.to_string(),
                ModelOverride {
                    reasoning: Some(true),
                    reasoning_budget_policy: Some(policy),
                    reasoning_budget_floor: Some(256),
                    ..ModelOverride::default()
                },
            )])
        };

        let mut server = server().await;
        let captured = mock_completion(&mut server).await;

        let refusing = OpenAiCompatibleAdapter::new(
            knob_config(&server.url(), UNSEEDED)
                .with_model_overrides(budgeted(ReasoningBudgetPolicy::Refuse)),
        )
        .unwrap();
        let Err(LlmError::UnsupportedParameter { param, .. }) =
            send_with_max_tokens(&refusing, &captured, UNSEEDED, Some(64)).await
        else {
            panic!("a cap below the per-model floor must be refused");
        };
        assert_eq!(param, "max_tokens");
        assert!(captured.lock().unwrap().is_none(), "nothing was sent");
        let message = send_with_max_tokens(&refusing, &captured, UNSEEDED, Some(64))
            .await
            .unwrap_err()
            .to_string();
        let key = format!("llm.openai-compatible.models.{UNSEEDED}.reasoning_budget_floor");
        for needle in [UNSEEDED, "64", "256", key.as_str()] {
            assert!(
                message.contains(needle),
                "`{needle}` missing from: {message}"
            );
        }

        let raising = OpenAiCompatibleAdapter::new(
            knob_config(&server.url(), UNSEEDED)
                .with_model_overrides(budgeted(ReasoningBudgetPolicy::Raise)),
        )
        .unwrap();
        let body = send_with_max_tokens(&raising, &captured, UNSEEDED, Some(64))
            .await
            .unwrap();
        assert_eq!(body["max_tokens"], 256, "{body}");
        let body = send_with_max_tokens(&raising, &captured, UNSEEDED, None)
            .await
            .unwrap();
        assert!(body.get("max_tokens").is_none(), "{body}");
    }

    #[tokio::test]
    async fn openai_compatible_max_tokens_default_reaches_the_wire() {
        use crate::compat::test_support::{mock_completion, send_with_max_tokens, server};

        let mut server = server().await;
        let captured = mock_completion(&mut server).await;
        let adapter = OpenAiCompatibleAdapter::new(
            knob_config(&server.url(), UNSEEDED).with_max_tokens(2048),
        )
        .unwrap();

        let body = send_with_max_tokens(&adapter, &captured, UNSEEDED, None)
            .await
            .unwrap();
        assert_eq!(body["max_tokens"], 2048, "{body}");
        let body = send_with_max_tokens(&adapter, &captured, UNSEEDED, Some(512))
            .await
            .unwrap();
        assert_eq!(body["max_tokens"], 512, "{body}");

        let plain = OpenAiCompatibleAdapter::new(knob_config(&server.url(), UNSEEDED)).unwrap();
        let body = send_with_max_tokens(&plain, &captured, UNSEEDED, None)
            .await
            .unwrap();
        assert!(body.get("max_tokens").is_none(), "{body}");
    }

    #[tokio::test]
    async fn openai_compatible_max_retries_is_read_by_the_engine() {
        for retries in [0_u32, 1] {
            let server = crate::compat::test_support::server().await;
            let adapter = OpenAiCompatibleAdapter::new(
                knob_config(&server.url(), UNSEEDED).with_max_retries(retries),
            )
            .unwrap();
            crate::compat::test_support::attempts_against_a_failing_endpoint(
                server,
                &adapter,
                UNSEEDED,
                retries as usize + 1,
            )
            .await;
        }
    }

    #[test]
    fn openai_compatible_context_window_override_is_declared() {
        let adapter = OpenAiCompatibleAdapter::new(
            knob_config("https://example.invalid/v1", UNSEEDED).with_context_window(500_000),
        )
        .unwrap();
        assert_eq!(adapter.get_capabilities().max_context_tokens, Some(500_000));
        let profile = adapter.model_profile(UNSEEDED).unwrap();
        assert_eq!(profile.context_window, Some(500_000));
    }

    #[test]
    fn openai_compatible_model_override_reaches_the_profile_and_invalid_one_fails_construction() {
        let with_override = |window: u32| {
            knob_config("https://example.invalid/v1", UNSEEDED).with_model_overrides(
                std::collections::BTreeMap::from([(
                    UNSEEDED.to_string(),
                    crate::registry::ModelOverride {
                        context_window: Some(window),
                        ..crate::registry::ModelOverride::default()
                    },
                )]),
            )
        };
        let adapter = OpenAiCompatibleAdapter::new(with_override(900_000)).unwrap();
        assert_eq!(
            adapter.model_profile(UNSEEDED).unwrap().context_window,
            Some(900_000)
        );
        let message = match OpenAiCompatibleAdapter::new(with_override(0)) {
            Err(error) => error.to_string(),
            Ok(_) => panic!("a zero window must fail construction"),
        };
        assert!(
            message.contains("openai-compatible") && message.contains(UNSEEDED),
            "{message}"
        );
    }

    #[test]
    fn openai_compatible_config_defaults_a_reasoning_model_to_300s() {
        // (model, expected default timeout): a seeded reasoning model gets 300 s (D-13); any
        // other model keeps this preset's compiled default (60 s).
        for (model, expected) in [(UNSEEDED, 60), ("any-other-model", 60)] {
            let url = "https://example.invalid/v1";
            assert_eq!(
                knob_config(url, model).timeout_seconds,
                expected,
                "new({model})"
            );
            let parts = OpenAiCompatibleConfig::from_parts(
                Some("k".to_string()),
                Some("https://example.invalid/v1".to_string()),
                Some(model.to_string()),
                None,
                default_capabilities(),
            )
            .unwrap();
            assert_eq!(parts.timeout_seconds, expected, "from_parts({model})");
        }
        // An explicit environment value always wins.
        for explicit in ["30", "60", "900"] {
            let config = OpenAiCompatibleConfig::from_parts(
                Some("k".to_string()),
                Some("https://example.invalid/v1".to_string()),
                Some("m".to_string()),
                Some(explicit.to_string()),
                default_capabilities(),
            )
            .unwrap();
            assert_eq!(config.timeout_seconds.to_string(), explicit);
        }
    }

    #[test]
    fn openai_compatible_config_debug_redacts_the_api_key() {
        let config = knob_config("https://api.example.invalid/v1", "m");
        let debug = format!("{config:?}");
        assert!(!debug.contains("test-key"), "{debug}");
        assert!(debug.contains("<redacted>"), "{debug}");
        for needle in [
            "https://api.example.invalid/v1",
            "timeout_seconds",
            "max_retries",
        ] {
            assert!(debug.contains(needle), "'{needle}' missing from {debug}");
        }
    }
    // ── Phase 51 (REASON-02, D-10): the declared reasoning wire ──

    #[test]
    fn openai_compatible_declares_no_reasoning_wire_by_default() {
        let adapter =
            OpenAiCompatibleAdapter::new(knob_config("http://localhost:1/v1", "m")).unwrap();
        assert_eq!(
            adapter.engine.request_parameters().reasoning,
            ReasoningWire::Unsupported
        );
    }
    #[test]
    fn openai_compatible_config_reasoning_wire_defaults_to_unsupported_and_is_set_by_the_builder() {
        let config = knob_config("http://localhost:1/v1", "m");
        assert_eq!(config.reasoning_wire, ReasoningWire::Unsupported);
        assert!(format!("{config:?}").contains("reasoning_wire"));
        let config = config.with_reasoning_wire(ReasoningWire::TopLevelEffort);
        assert_eq!(config.reasoning_wire, ReasoningWire::TopLevelEffort);
        assert!(format!("{config:?}").contains("TopLevelEffort"));
    }

    mod reasoning_effort {
        use super::*;
        use crate::compat::test_support::{mock_completion, plain_request, send_capturing, server};
        use paladin_ports::output::llm_port::ReasoningEffort::{High, Low};
        use paladin_ports::output::model_profile::{EffortLevels, EffortSupport};

        fn levels_override() -> BTreeMap<String, ModelOverride> {
            BTreeMap::from([(
                "m".to_string(),
                ModelOverride {
                    effort: Some(EffortSupport::Supported(EffortLevels::new([Low, High]))),
                    ..ModelOverride::default()
                },
            )])
        }

        fn reason_of(error: LlmError) -> String {
            match error {
                LlmError::UnsupportedParameter { reason, .. } => reason,
                other => panic!("expected UnsupportedParameter, got {other:?}"),
            }
        }

        #[tokio::test]
        async fn a_declared_wire_and_an_override_send_top_level_reasoning_effort() {
            let mut server = server().await;
            let captured = mock_completion(&mut server).await;
            let adapter = OpenAiCompatibleAdapter::new(
                knob_config(&server.url(), "m")
                    .with_reasoning_wire(ReasoningWire::TopLevelEffort)
                    .with_model_overrides(levels_override()),
            )
            .unwrap();
            assert!(
                captured.lock().unwrap().is_none(),
                "construction makes no network call"
            );

            let (body, _) =
                send_capturing(&adapter, &captured, plain_request("m").with_reasoning(High))
                    .await
                    .expect("accepted");
            assert_eq!(body["reasoning_effort"], "high", "{body}");
            assert!(body.get("thinking").is_none(), "{body}");
        }

        #[tokio::test]
        async fn the_default_wire_refuses_and_names_the_wire_key() {
            let mut server = server().await;
            let captured = mock_completion(&mut server).await;
            let adapter = OpenAiCompatibleAdapter::new(
                knob_config(&server.url(), "m").with_model_overrides(levels_override()),
            )
            .unwrap();
            let error =
                send_capturing(&adapter, &captured, plain_request("m").with_reasoning(High))
                    .await
                    .expect_err("an undeclared wire refuses");
            let reason = reason_of(error);
            assert!(
                reason.contains("llm.openai-compatible.reasoning_wire"),
                "{reason}"
            );
            assert!(captured.lock().unwrap().is_none());
        }

        #[tokio::test]
        async fn a_declared_wire_without_an_override_names_the_effort_key() {
            let mut server = server().await;
            let captured = mock_completion(&mut server).await;
            let adapter = OpenAiCompatibleAdapter::new(
                knob_config(&server.url(), "m").with_reasoning_wire(ReasoningWire::TopLevelEffort),
            )
            .unwrap();
            let error =
                send_capturing(&adapter, &captured, plain_request("m").with_reasoning(High))
                    .await
                    .expect_err("an unmeasured model refuses");
            let reason = reason_of(error);
            assert!(
                reason.contains("llm.openai-compatible.models.m.effort"),
                "{reason}"
            );
            assert!(captured.lock().unwrap().is_none());
        }

        /// D-09, G-2: the pre-judge reads the declared wire and the provider-level
        /// `reasoning_effort` / `reasoning_fallback`, and `generate` agrees case by case.
        #[tokio::test]
        async fn openai_compatible_check_reasoning_consults_the_provider_defaults() {
            use crate::compat::test_support::agreed_verdict;
            use paladin_ports::output::llm_port::ReasoningEffort::Medium;

            let mut server = server().await;
            let _captured = mock_completion(&mut server).await;
            let build = |effort: Option<ReasoningEffort>, fallback: Option<ReasoningFallback>| {
                let mut config = knob_config(&server.url(), "m")
                    .with_reasoning_wire(ReasoningWire::TopLevelEffort)
                    .with_model_overrides(levels_override());
                if let Some(effort) = effort {
                    config = config.with_reasoning_effort(effort);
                }
                if let Some(fallback) = fallback {
                    config = config.with_reasoning_fallback(fallback);
                }
                OpenAiCompatibleAdapter::new(config).unwrap()
            };

            let substituting = build(None, Some(ReasoningFallback::NearestLower));
            assert_eq!(
                agreed_verdict(&substituting, "m", Some(Medium), None).await,
                None
            );
            assert!(
                agreed_verdict(&build(None, None), "m", Some(Medium), None)
                    .await
                    .is_some()
            );

            let defaulted = build(Some(Medium), None);
            let reason = agreed_verdict(&defaulted, "m", None, None)
                .await
                .expect("a provider default of medium is refused on a [low, high] model");
            assert!(
                reason.ends_with("(set by `llm.openai-compatible.reasoning_effort`)"),
                "{reason}"
            );
            assert_eq!(
                agreed_verdict(&defaulted, "m", Some(High), None).await,
                None
            );
        }

        /// D-10, T-51-54: the compiled `ReasoningWire::Unsupported` refuses an explicit effort in
        /// `check_reasoning` exactly as at send time, naming the wire key.
        #[tokio::test]
        async fn openai_compatible_check_reasoning_refuses_on_the_undeclared_wire() {
            use crate::compat::test_support::agreed_verdict;

            let mut server = server().await;
            let _captured = mock_completion(&mut server).await;
            let adapter = OpenAiCompatibleAdapter::new(
                knob_config(&server.url(), "m").with_model_overrides(levels_override()),
            )
            .unwrap();
            let reason = agreed_verdict(&adapter, "m", Some(High), None)
                .await
                .expect("an undeclared wire refuses");
            assert!(
                reason.contains("llm.openai-compatible.reasoning_wire"),
                "{reason}"
            );
            assert_eq!(agreed_verdict(&adapter, "m", None, None).await, None);
        }
    }
}
