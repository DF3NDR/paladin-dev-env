//! Z.ai (Zhipu AI international platform, GLM models) LLM Adapter.
//!
//! A thin preset sitting entirely on [`crate::compat::CompatEngine`] -- the shared
//! OpenAI-compatible protocol engine. This adapter supplies only Z.ai's `base_url`, credential
//! env var, default model, curated fallback model list and capabilities block; every other
//! behaviour (request shaping, retry, streaming, error mapping, credential redaction, memoized
//! model-list resolution) is inherited from the engine unchanged. The adapter is configured
//! through the `llm.zai` settings block, with the `ZAI_*` environment variables as a per-field
//! fallback (ZAI-01).
//!
//! ## Provenance: documented values, and the live probe that superseded some of them
//!
//! The facts in the table below were read on the vendor's official documentation site,
//! `docs.z.ai`, on **2026-11-17**, and are vendor claims, not measurements; each one is labelled
//! "vendor-documented, not live-measured". On **2026-12-09** the operator ran a live probe
//! against `api.z.ai` (commit `c2b4ad11`), recorded in `65-SEED-PROBE.md` (`--probe`, `--usage`)
//! and `65-EFFORT-PROBE.md` (`--effort`) under `.planning/phases/65-z-ai-full-provider/`. What
//! that transcript measured is what [`crate::registry`] now seeds for `glm-5` to `glm-5.4`, and
//! the values it settled are said so where they appear below. What it did not measure stays
//! labelled "not live-measured": no quota-class (429) body was captured, so the 429 split is
//! inferred from the vendor's business-code page and unit-tested against scripted bodies only
//! (owner-accepted unverified), and the models listing carried no window or output limit.
//!
//! ### Verified facts (read on docs.z.ai)
//!
//! | # | Fact | Value | Source (accessed 2026-11-17) |
//! |---|---|---|---|
//! | F1 | General API base URL | `https://api.z.ai/api/paas/v4` | <https://docs.z.ai/api-reference/introduction> ("API Endpoint") |
//! | F2 | Chat path and body | `POST {base}/chat/completions`, OpenAI chat body (`model`, `messages`, `stream`, ...) | <https://docs.z.ai/api-reference/introduction> (cURL example), <https://docs.z.ai/api-reference/llm/chat-completion> (`POST /paas/v4/chat/completions`) |
//! | F3 | Authentication | `Authorization: Bearer <key>` | <https://docs.z.ai/api-reference/introduction> ("Authentication") |
//! | F4 | Default model | `glm-5.4`, chosen by the owner on the 2026-12-09 probe (the vendor's own examples and overview name `glm-5.3`) | `65-SEED-PROBE.md` (`## Owner rulings`, item 1; every probed model answered the default call), <https://docs.z.ai/api-reference/llm/chat-completion> (every request example and the text-model `default` name `glm-5.3`), <https://docs.z.ai/guides/overview/overview> ("Latest Models", flagship), <https://docs.z.ai/guides/llm/glm-5.3> ("text-only inputs") |
//! | F5 | Fallback models | `glm-5.4`, `glm-5.3`, `glm-5.2`, `glm-5.1`, `glm-5` | <https://docs.z.ai/guides/overview/overview> (model tables, page order), <https://docs.z.ai/api-reference/llm/chat-completion> (text-model `enum`, same order); `glm-5.4` first by owner ruling 1, and every id on the list answered the 2026-12-09 probe |
//! | F6 | Other official endpoint | Coding-plan endpoint `https://api.z.ai/api/coding/paas/v4` (see below) | <https://docs.z.ai/devpack/quick-start> ("Endpoint Guide"), <https://docs.z.ai/devpack/notice/api-key-management> |
//! | F7 | Temperature range | inclusive `[0.0, 1.0]` | <https://docs.z.ai/api-reference/llm/chat-completion> (`temperature`: "within the range: `[0.0, 1.0]`") |
//! | F8 | Request fields | `temperature`, `max_tokens`, `top_p` and `stop` are documented; `frequency_penalty` and `presence_penalty` are not | <https://docs.z.ai/api-reference/llm/chat-completion> (`ChatCompletionTextRequest`); the 2026-12-09 probe accepted both penalties at 0.5, but the request type carries neither field |
//! | F9 | Thinking control | `thinking: {"type": "enabled" or "disabled"}`, plus `reasoning_effort` (`GLM-5.3`: `low`/`high`/`max`) | <https://docs.z.ai/api-reference/llm/chat-completion> (`ChatThinking`, `reasoning_effort`) |
//! | F10 | Thinking default | enabled by default; `glm-5.3` supports `thinking.type: enabled` only | <https://docs.z.ai/guides/llm/glm-5.3> (parameter table), <https://docs.z.ai/api-reference/llm/chat-completion> (`ChatThinking`) |
//! | F11 | Streamed usage | `usage` "only appears in the last chunk", the one that also carries `finish_reason`; no `stream_options` is documented | <https://docs.z.ai/guides/capabilities/streaming> ("Response Format Description" and the response example) |
//! | F12 | Models listing endpoint | none documented: the API-reference index lists no `/models` page | <https://docs.z.ai/llms.txt> (documentation index) |
//!
//! ### How each fact is used
//!
//! - **F1-F3** are the engine's fixed shape: the default [`ZAI_DEFAULT_BASE_URL`], the
//!   `/chat/completions` path the engine appends, and its bearer header.
//! - **F4, F5** are [`ZAI_DEFAULT_MODEL`] and [`ZAI_FALLBACK_MODELS`]. The default is `glm-5.4`,
//!   which the owner chose on the 2026-12-09 probe (`65-SEED-PROBE.md`, owner ruling 1): the
//!   vendor's own request examples and overview still name `glm-5.3` as the flagship, so the
//!   shipped default deliberately differs from the vendor's documented one. Every probed model
//!   answered the default call, and `glm-5.4` is a seeded, profiled model. The fallback list is
//!   that model first, then the other current text-only general-purpose ids the probe saw
//!   answer, in the overview's page order. Excluded as not text-only:
//!   `glm-5.3-flash`, `glm-5.3-flashx` and `glm-5.3-flashx-legal` (the reference documents them
//!   under its *Vision Model* request, and the overview calls the Flash tier multimodal). Also
//!   not listed: `glm-4.7` and `glm-4.6`, which the page ranks after the five probed ids.
//! - **F7** is the declared `temperature_range`. The docs state an inclusive range, used as
//!   written. Vendor-documented, not live-measured.
//! - **F8**: `temperature`, `max_tokens` and `top_p` are carried; the penalties are not
//!   (`false`). `stop` is documented in prose as "currently, only one stop word is supported"
//!   while the same field's schema carries `maxItems: 4`. The 2026-12-09 probe settled it for
//!   `glm-5`, `glm-5.1` and `glm-5.2`: four sequences were accepted and honoured and five were
//!   rejected ("A maximum of 4 stop words is allowed"), so their seeded cap is 4. For `glm-5.3`
//!   and `glm-5.4` it read no cap above one (two and four sequences returned empty content), so
//!   they and every unseeded model keep the fail-closed [`StopSupport::Supported`] with
//!   `max: Some(1)`, a floor and not a measured cap (owner ruling 2). A request with more stop
//!   sequences than the model's cap has `stop` omitted and recorded as omitted, never sent.
//! - **F10** is the timeout default: the reasoning-model value
//!   (`registry::REASONING_DEFAULT_TIMEOUT_SECONDS`, 300 s) rather than the 60 s hosted-preset
//!   default, because the default model reasons before it answers.
//! - **F11**: the engine reads usage from either a trailing empty-`choices` frame or a chunk that
//!   also carries `finish_reason`, so the documented shape needs no special case (see the
//!   `generate_stream_reads_usage_from_the_finish_chunk` test).
//! - **F12**: no listing endpoint is documented, so [`ZAI_FALLBACK_MODELS`] is what
//!   `get_available_models` yields whenever the engine's `/models` request does not answer with a
//!   non-empty list. It is a curated list, never reported as authoritative.
//!
//! ### Reasoning (F9): the top-level `reasoning_effort` wire
//!
//! Per ADR-0061/ADR-0062 and Phase 51 D-04 a reasoning wire ships only on a live effort probe,
//! and the 2026-12-09 `--effort` run (`65-EFFORT-PROBE.md`) is it. It measured the levels
//! through the top-level `reasoning_effort` field, so the declared wire is
//! [`ReasoningWire::TopLevelEffort`] (owner ruling 3). It does not match any single existing
//! wire exactly: the probe's off and auto forms were a `thinking: {type}` object, and it never
//! sent `thinking.effort`, so none of that is claimed. What ships:
//!
//! | Models | Levels (accepted) | Refused |
//! |---|---|---|
//! | `glm-5.3`, `glm-5.4` | `low`, `high`, `max`, and `auto` | `minimal`, `medium`, `xhigh` (the vendor: "always engages in thinking and cannot be disabled; please use low, high, or max"), `off`, a budget |
//! | `glm-5`, `glm-5.1`, `glm-5.2` | `minimal`, `low`, `medium`, `high`, `xhigh`, `max`, and `auto` | `off`, a budget |
//!
//! `off` is refused for every model: this wire would send `reasoning_effort: "none"`, which the
//! probe never sent (the vendor's rejection text lists `none` among its allowed values, but that
//! is not an acceptance), and recovering `off` through the `thinking` object needs an additive
//! wire variant that is a follow-up, not this phase. `auto` sends nothing, which is the probe's
//! accepted default call. A request that sets no effort carries no reasoning field. Any other
//! model id is unseeded and refuses every explicit effort before any HTTP call. The vendor's
//! thinking default (F10) still applies on its side.
//!
//! ### Two key families (F6)
//!
//! Z.ai documents a second, separate endpoint for its GLM Coding Plan,
//! `https://api.z.ai/api/coding/paas/v4`, and states that, from 2026-10-16, Standard API keys
//! (pay-as-you-go or usage bundles) and Coding Plan keys are managed separately and that "the key
//! type determines how calls are billed" (<https://docs.z.ai/devpack/notice/api-key-management>).
//! This preset defaults to the general endpoint. An operator with a Coding Plan reaches the
//! other endpoint with `ZAI_BASE_URL`, and is billed against that plan only with a Coding Plan
//! key; a Standard key used there is billed pay-as-you-go. That is the vendor's own billing
//! rule, restated here so the override is not mistaken for a free switch.
//!
//! | Endpoint | Base URL | Source (accessed 2026-11-17) |
//! |---|---|---|
//! | General (shipped default) | `https://api.z.ai/api/paas/v4` | <https://docs.z.ai/api-reference/introduction> |
//! | GLM Coding Plan | `https://api.z.ai/api/coding/paas/v4` | <https://docs.z.ai/devpack/quick-start> |
//!
//! ### Unverified, deliberately not shipped
//!
//! - The mainland (Zhipu BigModel) platform's endpoint: `docs.z.ai` does not document it, so it
//!   is not named here as an endpoint and no key-scoping claim is made about it.
//! - Context windows and maximum outputs: `docs.z.ai` states a 1M-token window and a 128K
//!   maximum output for `glm-5.3`, but the probe's models listing carries neither field for any
//!   id, and this file's single-source rule (see `registry/seeded.rs`) seeds nothing from
//!   documentation alone, so the declared window is `None` until the operator sets one
//!   (`context_window`).
//! - Prices: the crate carries none (ADR-0052); an operator supplies a `PriceTable`.
//! - Usage semantics: the engine default (`ReasoningInsideCompletion`) is kept. The `--usage`
//!   run of 2026-12-09 agreed with it for all five seeded models (reasoning tokens inside
//!   `completion_tokens`, vendor total = prompt + completion); a later mismatch surfaces at
//!   runtime as `paladin.usage_unreconciled` (G-50-5a).
//! - A live-captured quota error body: none exists. The 2026-12-09 probe drew no 429 and
//!   captured no quota-class body (all 26 of its non-200 answers were 400s, business codes 1210
//!   and 1214, neither on the quota list). The 429 split (ZAI-04) is shipped from the vendor's
//!   business-code page (<https://docs.z.ai/api-reference/api-code>, accessed 2026-12-09) and
//!   unit-tested against scripted bodies, not live-captured: it is owner-accepted unverified
//!   (owner ruling 4). A 429 whose business code is on the closed balance/plan list
//!   is `UsageLimitExceeded` (not retried, not paced by Cadence, not hopped by a fallback chain);
//!   every other 429, including the rate code `1302`, the capacity code `1305`, an unknown code
//!   and an unreadable body, stays a paced `RateLimitExceeded`. No vendor prose enters the error
//!   (`regain_hint` is `None`).
//! - Tool calling, function calling, vision and embeddings: the vendor documents tool calls and
//!   vision models, but this is the text adapter and reports only what its own request path
//!   implements (the engine request has no tools field), so all four are `false`.

use async_trait::async_trait;
use futures::Stream;
use std::collections::BTreeMap;
use std::env;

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
    DEFAULT_MAX_RETRIES, ModelOverride, ModelRegistry, REASONING_DEFAULT_TIMEOUT_SECONDS,
    config_knob_builders, default_timeout_seconds, fallback_from_compat, is_http_url, seeded,
    seeded_window,
};

/// Default Z.ai general API base URL (the OpenAI-compatible chat endpoint lives at
/// `{this}/chat/completions`).
///
/// Source: <https://docs.z.ai/api-reference/introduction> ("API Endpoint"), accessed 2026-11-17.
/// Vendor-documented, not live-measured. The GLM Coding Plan has a different endpoint (see the
/// module docs); an operator reaches it, or any gateway, with `ZAI_BASE_URL` or
/// [`ZaiConfig::with_base_url`].
pub const ZAI_DEFAULT_BASE_URL: &str = "https://api.z.ai/api/paas/v4";

/// Default Z.ai model requested when `ZAI_MODEL` is unset.
///
/// `glm-5.4`: the owner's choice on the 2026-12-09 operator probe (`65-SEED-PROBE.md`,
/// `## Owner rulings`, item 1; the probe's default call returned HTTP 200 for `glm-5.4`), not the
/// vendor's documentation. The vendor's request examples and model overview still name
/// `glm-5.3` (<https://docs.z.ai/api-reference/llm/chat-completion>,
/// <https://docs.z.ai/guides/overview/overview>, accessed 2026-11-17), which stays a seeded model
/// an operator can select with `ZAI_MODEL`. The model reasons by default (the vendor's thinking
/// default is enabled), which is why the compiled timeout is the reasoning-model one. It is a
/// seeded row, so its responses carry no `paladin.unprofiled_model` entry.
pub const ZAI_DEFAULT_MODEL: &str = "glm-5.4";

/// Curated fallback model list, returned when the live `/models` request fails, is unreachable,
/// or returns an empty list (the vendor documents no listing endpoint at all, so this is the
/// usual answer). Never reported as authoritative -- see
/// [`crate::compat::engine::CompatEngine::available_models`].
///
/// Source: the model tables of <https://docs.z.ai/guides/overview/overview> and the text-model
/// `enum` of <https://docs.z.ai/api-reference/llm/chat-completion>, accessed 2026-11-17, in page
/// order, plus `65-SEED-PROBE.md` (2026-12-09), where all five ids answered HTTP 200 and none
/// failed, so none is removed. The first entry is [`ZAI_DEFAULT_MODEL`] (owner ruling 1); the
/// previous vendor-documented default `glm-5.3` follows it. Vision, Flash-tier and legal variants
/// are excluded as not text-only.
pub const ZAI_FALLBACK_MODELS: &[&str] =
    &[ZAI_DEFAULT_MODEL, "glm-5.3", "glm-5.2", "glm-5.1", "glm-5"];

/// The default request timeout in seconds: the reasoning-model value, because the vendor
/// documents thinking as enabled by default for [`ZAI_DEFAULT_MODEL`] (fact F10, source
/// <https://docs.z.ai/guides/llm/glm-5.3>, accessed 2026-11-17).
const ZAI_DEFAULT_TIMEOUT_SECONDS: u64 = REASONING_DEFAULT_TIMEOUT_SECONDS;

/// The z.ai business codes that mean a balance or plan limit rather than a transient throttle:
/// `1113`, `1308` to `1311` and `1313` to `1321`.
///
/// Source: the business-code page <https://docs.z.ai/api-reference/api-code>, accessed
/// 2026-12-09. The request-rate code `1302` and the capacity code `1305` are deliberately absent:
/// they clear on their own, so they stay a paced `RateLimitExceeded`. This list is an inference
/// from the vendor's documentation, unit-tested against scripted bodies; it is NOT live-captured.
/// The operator probe of 2026-12-09 (`65-SEED-PROBE.md`, "429 re-verification") drew no 429 and
/// captured no quota body, and its 26 non-200 answers carried codes 1210 and 1214, neither on
/// this list, so the list is neither confirmed nor contradicted: it is owner-accepted unverified.
/// The list is closed: a code that is not here is never a usage limit.
const ZAI_QUOTA_CODES: [u32; 14] = [
    1113, 1308, 1309, 1310, 1311, 1313, 1314, 1315, 1316, 1317, 1318, 1319, 1320, 1321,
];

/// The canonical business code in `text`: ASCII digits only, no sign, whitespace or leading zero,
/// and within `u32`. Anything else (`"1113 "`, `"01113"`, `"1113a"`, `"-1113"`, a value above
/// `u32::MAX`) is not a code, so it can never wrap onto a listed one.
fn parse_canonical_code(text: &str) -> Option<u32> {
    let canonical = !text.is_empty()
        && text.bytes().all(|b| b.is_ascii_digit())
        && (text == "0" || !text.starts_with('0'));
    if canonical { text.parse().ok() } else { None }
}

/// The code a parsed JSON value carries: a string under [`parse_canonical_code`], or an unsigned
/// integer that fits `u32` (`1113.0`, a negative or an oversized number is not a code).
fn code_from_value(value: &serde_json::Value) -> Option<u32> {
    match value {
        serde_json::Value::String(text) => parse_canonical_code(text),
        serde_json::Value::Number(number) => number.as_u64().and_then(|n| u32::try_from(n).ok()),
        _ => None,
    }
}

/// The code of the first `"code":` key in text that is not valid JSON (a body the engine's
/// 512-character bound cut). Reads only a quoted or bare token that follows the key, and applies
/// the same canonical-digit and range rules; the bare token runs to the next delimiter, so a cut
/// mid-number or `1113.0` is rejected rather than read as a prefix.
fn code_from_cut_text(excerpt: &str) -> Option<u32> {
    const KEY: &str = "\"code\":";
    let after = excerpt.get(excerpt.find(KEY)? + KEY.len()..)?;
    let after = after.trim_start_matches(' ');
    match after.strip_prefix('"') {
        Some(quoted) => parse_canonical_code(quoted.get(..quoted.find('"')?)?),
        None => {
            let end = after
                .find(|c: char| c.is_whitespace() || matches!(c, ',' | '}' | ']'))
                .unwrap_or(after.len());
            parse_canonical_code(after.get(..end)?)
        }
    }
}

/// The z.ai business code of a 429 body excerpt, if one is readable.
///
/// Both documented shapes are read, each as a string or a number: `{"error":{"code":..}}`, else
/// a top-level `{"code":..}`. An excerpt that is not valid JSON (the engine bounds it to 512
/// characters) falls back to [`code_from_cut_text`]. Nothing is derived from any other text, and
/// no body text is kept: only the integer leaves this function.
fn zai_business_code(excerpt: &str) -> Option<u32> {
    match serde_json::from_str::<serde_json::Value>(excerpt) {
        Ok(value) => value
            .get("error")
            .and_then(|error| error.get("code"))
            .or_else(|| value.get("code"))
            .and_then(code_from_value),
        Err(_) => code_from_cut_text(excerpt),
    }
}

/// The z.ai preset's `error_override`: a `429` whose business code is on [`ZAI_QUOTA_CODES`] is a
/// permanent [`LlmError::UsageLimitExceeded`] (not retried, not paced by Cadence, not hopped by a
/// fallback chain). Every other status and every other or unreadable code returns `None`, so the
/// shared mapping applies and a `429` stays a paced `RateLimitExceeded`.
///
/// `excerpt` is the engine's redacted, bounded body excerpt. `regain_hint` is `None` for every
/// code: no vendor prose enters the error.
fn zai_error_override(status: u16, excerpt: &str) -> Option<LlmError> {
    if status != 429 {
        return None;
    }
    let code = zai_business_code(excerpt)?;
    ZAI_QUOTA_CODES
        .contains(&code)
        .then(|| LlmError::UsageLimitExceeded {
            provider: ZAI_PROVIDER.to_string(),
            regain_hint: None,
        })
}

/// Configuration for the Z.ai adapter.
#[derive(Clone)]
#[non_exhaustive]
pub struct ZaiConfig {
    /// API key for Z.ai authentication.
    pub api_key: String,
    /// Base URL for the Z.ai chat API.
    pub base_url: String,
    /// The adapter's default model, which selects the timeout default; each request's own
    /// `LlmRequest.model` decides what is sent on the wire.
    pub model: String,
    /// Request timeout in seconds.
    pub timeout_seconds: u64,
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
    /// provider. `None` (the default) keeps the compiled windows, which for Z.ai are none: no
    /// seeded row carries a window (the probe's models listing had none). When set it replaces the adapter's declared window and the
    /// fallback profile's window; a `context_window` in [`model_overrides`](Self::model_overrides)
    /// still wins for that model. Construction fails when it is below a model's maximum output.
    pub context_window: Option<u32>,
    /// Per-model overrides, keyed by exact model id and laid over each model's profile field by
    /// field. Empty by default. Validated at construction; an invalid override fails it with an
    /// error naming the provider and the model.
    pub model_overrides: BTreeMap<String, ModelOverride>,
    /// The provider-level default reasoning effort: sent for a request that sets none of its
    /// own, resolved per request against that request's own model. A request's (or an agent's)
    /// own effort always wins. `None` (the default, and the only compiled-in value) sends
    /// nothing. A `Some` value is sent as the top-level `reasoning_effort` only when the
    /// request's model is seeded with that level (see the module docs); otherwise it is refused
    /// before any HTTP call. Set with [`with_reasoning_effort`](Self::with_reasoning_effort).
    pub reasoning_effort: Option<ReasoningEffort>,
    /// The provider-level default fallback applied when the effort in force is not one the
    /// request's model accepts; a request's own fallback wins. `None` (the default) means
    /// refuse. Set with [`with_reasoning_fallback`](Self::with_reasoning_fallback).
    pub reasoning_fallback: Option<ReasoningFallback>,
    /// The provider-level reasoning-budget policy and floor (Phase 67, REASON-08, D-02): YAML keys
    /// `llm.zai.reasoning_budget_policy` and `llm.zai.reasoning_budget_floor`. A per-model
    /// value in [`model_overrides`](Self::model_overrides) wins over it, field by field. Paladin ships
    /// no floor (D-01), so the default is inert: nothing fires until an operator sets a floor. Set
    /// with [`with_reasoning_budget`](Self::with_reasoning_budget).
    pub reasoning_budget: ReasoningBudget,
}

/// Prints every field except the API key, which is shown as `<redacted>`: the key is a public
/// `String`, so a derived `Debug` would put it into any log line or panic message that formats
/// the config.
impl std::fmt::Debug for ZaiConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ZaiConfig")
            .field("api_key", &RedactedKey(&self.api_key))
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("timeout_seconds", &self.timeout_seconds)
            .field("max_tokens", &self.max_tokens)
            .field("max_retries", &self.max_retries)
            .field("context_window", &self.context_window)
            .field("model_overrides", &self.model_overrides)
            .field("reasoning_effort", &self.reasoning_effort)
            .field("reasoning_fallback", &self.reasoning_fallback)
            .field("reasoning_budget", &self.reasoning_budget)
            .finish()
    }
}

impl ZaiConfig {
    /// Load configuration from environment variables.
    ///
    /// # Environment Variables
    /// - `ZAI_API_KEY` (required): Z.ai API key.
    /// - `ZAI_BASE_URL` (optional): API base URL, defaults to [`ZAI_DEFAULT_BASE_URL`].
    /// - `ZAI_MODEL` (optional): Default model, defaults to [`ZAI_DEFAULT_MODEL`].
    /// - `ZAI_TIMEOUT_SECONDS` (optional): Request timeout, defaults to `300` (the
    ///   reasoning-model default; see the module docs, fact F10).
    ///
    /// # Errors
    /// Returns an error if `ZAI_API_KEY` is absent, or another variable's value fails to parse
    /// or validate.
    pub fn from_env() -> Result<Self, String> {
        Self::from_parts(
            env::var("ZAI_API_KEY").ok(),
            env::var("ZAI_BASE_URL").ok(),
            env::var("ZAI_MODEL").ok(),
            env::var("ZAI_TIMEOUT_SECONDS").ok(),
        )
    }

    /// The pure defaulting/validation logic behind [`Self::from_env`], separated out so it is
    /// testable without mutating process environment variables -- `std::env::set_var` is
    /// `unsafe` under Rust 2024 and this crate denies `unsafe_code`.
    fn from_parts(
        api_key: Option<String>,
        base_url: Option<String>,
        model: Option<String>,
        timeout_seconds: Option<String>,
    ) -> Result<Self, String> {
        let api_key =
            api_key.ok_or_else(|| "ZAI_API_KEY environment variable not set".to_string())?;
        let base_url = base_url.unwrap_or_else(|| ZAI_DEFAULT_BASE_URL.to_string());
        let model = model.unwrap_or_else(|| ZAI_DEFAULT_MODEL.to_string());
        let timeout_seconds = match timeout_seconds {
            Some(value) => value
                .parse()
                .map_err(|_| "Invalid ZAI_TIMEOUT_SECONDS value".to_string())?,
            None => default_timeout_seconds(ZAI_PROVIDER, &model, ZAI_DEFAULT_TIMEOUT_SECONDS),
        };

        let config = Self {
            api_key,
            base_url,
            model,
            timeout_seconds,
            max_tokens: None,
            max_retries: DEFAULT_MAX_RETRIES,
            context_window: None,
            model_overrides: BTreeMap::new(),
            reasoning_effort: None,
            reasoning_fallback: None,
            reasoning_budget: ReasoningBudget::default(),
        };

        config.validate()?;
        Ok(config)
    }

    /// Create a configuration for `model`, authenticating with `api_key`.
    ///
    /// - `api_key`: the Z.ai API key, never a URL.
    /// - `model`: the adapter's default model. It selects the timeout default; each request's own
    ///   `LlmRequest.model` decides what is sent on the wire.
    ///
    /// The endpoint is [`ZAI_DEFAULT_BASE_URL`] (replace it with
    /// [`with_base_url`](Self::with_base_url)) and the timeout is 300 s (replace it with
    /// [`with_timeout_seconds`](Self::with_timeout_seconds)). Construction is infallible: an
    /// empty key or model, or a non-`http(s)` endpoint, is refused when the adapter is built.
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin_llm::zai::ZaiConfig;
    /// use paladin_llm::zai::adapter::{ZAI_DEFAULT_BASE_URL, ZAI_DEFAULT_MODEL};
    ///
    /// let key = "zai-example-key".to_string();
    /// let config = ZaiConfig::new(key, ZAI_DEFAULT_MODEL.to_string()).with_timeout_seconds(600);
    /// assert_eq!(config.base_url, ZAI_DEFAULT_BASE_URL);
    /// assert_eq!(config.timeout_seconds, 600);
    /// ```
    pub fn new(api_key: String, model: String) -> Self {
        let timeout_seconds =
            default_timeout_seconds(ZAI_PROVIDER, &model, ZAI_DEFAULT_TIMEOUT_SECONDS);
        Self {
            api_key,
            base_url: ZAI_DEFAULT_BASE_URL.to_string(),
            model,
            timeout_seconds,
            max_tokens: None,
            max_retries: DEFAULT_MAX_RETRIES,
            context_window: None,
            model_overrides: BTreeMap::new(),
            reasoning_effort: None,
            reasoning_fallback: None,
            reasoning_budget: ReasoningBudget::default(),
        }
    }

    /// Validate the configuration.
    ///
    /// # Errors
    /// Returns a message (never containing the key) when the key, base URL or model is empty, or
    /// the base URL is not an `http://` or `https://` URL.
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

config_knob_builders!(ZaiConfig);

/// The provider name this adapter reports through [`LlmPort::get_provider_name`] and that its
/// engine stamps on every `LlmError::ProviderError`.
const ZAI_PROVIDER: &str = "zai";

/// Z.ai LLM Adapter implementing [`LlmPort`].
///
/// Every method delegates to an owned [`CompatEngine`] -- this struct carries no protocol logic
/// of its own.
pub struct ZaiAdapter {
    engine: CompatEngine,
}

impl ZaiAdapter {
    /// Create a new Z.ai adapter.
    ///
    /// # Errors
    /// Returns an error if configuration is invalid or the underlying HTTP client cannot be
    /// created.
    pub fn new(config: ZaiConfig) -> Result<Self, LlmError> {
        config.validate().map_err(|e| {
            LlmError::AuthenticationError(format!("Invalid Z.ai configuration: {e}"))
        })?;

        let engine_config = CompatEngineConfig {
            base_url: config.base_url,
            api_key: config.api_key,
            model: config.model,
            timeout_seconds: config.timeout_seconds,
            max_retries: config.max_retries,
            capabilities: CompatCapabilities {
                supports_streaming: true,
                // The vendor documents tool calls, but the engine request has no tools field, so
                // this adapter reports what its own request path implements.
                supports_tool_calling: false,
                supports_function_calling: false,
                // The Flash tier is multimodal, but this is the text adapter: it reports what its
                // own request path implements, not what the vendor's product line advertises.
                supports_vision: false,
                supports_embeddings: false,
                // Not verified: the probe's models listing carries no window for any model, so no
                // seeded row has one and this is `None` unless the operator states a window. The
                // vendor documents a 1M window for `glm-5.3`
                // (https://docs.z.ai/guides/llm/glm-5.3, accessed 2026-11-17), but this crate seeds
                // nothing from documentation alone.
                max_context_tokens: config
                    .context_window
                    .or(seeded_window(seeded::ZAI, ZAI_DEFAULT_MODEL)),
                supports_system_messages: true,
                // F7: the inclusive range `[0.0, 1.0]` stated by
                // https://docs.z.ai/api-reference/llm/chat-completion, accessed 2026-11-17.
                // Vendor-documented, not live-measured.
                temperature_range: Some((0.0, 1.0)),
            },
            // F8 (https://docs.z.ai/api-reference/llm/chat-completion, accessed 2026-11-17):
            // `temperature`, `max_tokens` and `top_p` are documented request fields. Neither
            // `frequency_penalty` nor `presence_penalty` appears in the documented schema, so
            // both are `false` (not verified: the vendor may tolerate them, but a field it does
            // not document is not sent). Vendor-documented, not live-measured.
            //
            // Reasoning is the top-level `reasoning_effort` field (F9, owner ruling 3 of plan
            // 65-10): the effort probe of 2026-12-09 (`65-EFFORT-PROBE.md`) measured the levels
            // through exactly that field. The wire is declared only for what it can carry: the
            // seeded per-model levels plus `auto` (nothing sent). `off` stays refused because the
            // `reasoning_effort: "none"` this wire would send for it was never probed, and a
            // request that sets no effort carries no reasoning field at all.
            request_parameters: CompatRequestParameters {
                temperature: true,
                max_tokens: true,
                top_p: true,
                frequency_penalty: false,
                presence_penalty: false,
                reasoning: ReasoningWire::TopLevelEffort,
            },
            fallback_models: ZAI_FALLBACK_MODELS.iter().map(|s| s.to_string()).collect(),
            // ZAI-04: a `429` whose business code is on the documented balance/plan list is a
            // usage limit (not retried, not paced, not hopped); every other `429` keeps the
            // shared `RateLimitExceeded`. The list is inferred from the vendor's business-code
            // page (https://docs.z.ai/api-reference/api-code, accessed 2026-12-09) and
            // unit-tested against scripted bodies, not live-captured: the 2026-12-09 probe drew
            // no 429, so the mapping is owner-accepted unverified (`65-SEED-PROBE.md`).
            error_override: Some(zai_error_override),
            // WR-04: `ZAI_DEFAULT_BASE_URL` is only this preset's *default* -- `ZAI_BASE_URL` is
            // operator-settable (`ZaiConfig::from_env`), so a `3xx` from whatever host it
            // resolves to could otherwise replay the `Authorization` header carrying the
            // operator's credential to a different host. `Policy::none()` prevents that, matching
            // `openai_compatible`'s posture; a refused redirect surfaces via the engine's
            // `300..=399` `map_error` arm.
            redirect_policy: Some(reqwest::redirect::Policy::none()),
        };

        // The adapter-wide fallback profile is this preset's own declaration above, restated as
        // a profile; it applies to every model the seeded table does not name (the five probed
        // `glm-5` to `glm-5.4` rows carry their own profile).
        // Stop sequences (F8): the vendor's prose says "currently, only one stop word is
        // supported" while the schema says `maxItems: 4`; the fail-closed reading is one. The
        // probe confirmed the vendor's own text allows four ("A maximum of 4 stop words is
        // allowed", code 1214) but read no cap above one for `glm-5.3` and `glm-5.4`, so the
        // floor stays the adapter-wide value (owner ruling 2 of plan 65-10).
        let fallback = fallback_from_compat(
            &engine_config.capabilities.clone().into(),
            &engine_config.request_parameters,
            StopSupport::Supported { max: Some(1) },
        );

        // Phase 67 (REASON-08): the registry keeps profile fields only, so each model's
        // reasoning-budget statement is read here, before `model_overrides` moves into it.
        let model_budgets = crate::registry::budgets_by_model(&config.model_overrides);

        // The operator's adapter-wide window, then the per-model overrides, are laid over the
        // seeded table; either one failing construction names the provider and model.
        let registry = ModelRegistry::new(ZAI_PROVIDER, seeded::ZAI, fallback)
            .with_context_window(config.context_window)
            .and_then(|registry| registry.with_overrides(config.model_overrides))
            .map_err(|e| {
                LlmError::AuthenticationError(format!("Invalid Z.ai configuration: {e}"))
            })?;

        Ok(Self {
            // Name the engine so every `ProviderError` it emits carries "zai", not the engine's
            // generic default.
            engine: CompatEngine::new(engine_config)?
                .with_provider_name(ZAI_PROVIDER)
                .with_default_max_tokens(config.max_tokens)
                .with_default_reasoning(config.reasoning_effort, config.reasoning_fallback)
                .with_reasoning_budget(config.reasoning_budget, model_budgets)
                // No `with_usage_semantics`: Z.ai keeps the engine default
                // `CompatUsageSemantics::ReasoningInsideCompletion`, which the `--usage` run of
                // 2026-12-09 (`65-SEED-PROBE.md`) agreed with for all five seeded models: reasoning
                // tokens inside `completion_tokens`, vendor total = prompt + completion. A later
                // mismatch surfaces at runtime as `paladin.usage_unreconciled` (G-50-5a).
                .with_model_registry(registry),
        })
    }
}

#[async_trait]
impl LlmPort for ZaiAdapter {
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

    fn get_provider_name(&self) -> &'static str {
        ZAI_PROVIDER
    }

    fn get_capabilities(&self) -> ProviderCapabilities {
        self.engine.capabilities()
    }

    fn model_profile(&self, model: &str) -> Option<ModelProfile> {
        Some(self.engine.model_profile(model))
    }

    /// The pre-judging twin of the engine's send-time `in_force` + `admit`: this preset's masked
    /// profile and provider defaults, the same verdict.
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
    use crate::registry;
    use mockito::Server;
    use paladin_core::platform::container::prompt::{
        PromptItem, PromptParameters, PromptType, UserPrompt,
    };
    use paladin_core::platform::container::transience::Transience;
    use paladin_ports::output::cadence_port::{CadenceKey, CadencePolicy, GateReading};
    use paladin_ports::output::llm_port::FinishReason;
    use paladin_storage::cadence::InMemoryCadence;
    use serde_json::json;
    use std::sync::Arc;
    use std::time::Duration;

    use crate::cadence::{CadenceSettings, CadenceWiring, with_cadence};

    /// The `with_base_url` guarantee is an `http://` or `https://` URL. A value that merely starts
    /// with `http` (`httpx://x`, a scheme-less `http-gateway...`) must fail construction like any
    /// other non-HTTP value.
    #[test]
    fn a_builder_set_non_http_base_url_fails_zai_construction() {
        for bad in [
            "ftp://x",
            "",
            "api.example.com/v1",
            "httpx://x",
            "http-gateway.internal/v1",
            "httpfoo:",
        ] {
            let config =
                ZaiConfig::new("k".to_string(), ZAI_DEFAULT_MODEL.to_string()).with_base_url(bad);
            assert!(
                config.validate().is_err(),
                "base URL {bad:?} must fail validation"
            );
            assert!(
                ZaiAdapter::new(config).is_err(),
                "base URL {bad:?} must fail adapter construction"
            );
        }
        for good in ["http://localhost:1", "https://gateway.example/v1"] {
            let config =
                ZaiConfig::new("k".to_string(), ZAI_DEFAULT_MODEL.to_string()).with_base_url(good);
            assert!(
                config.validate().is_ok(),
                "base URL {good:?} must pass validation"
            );
        }
    }

    // ── ZaiConfig::new ──

    #[test]
    fn zai_config_new_takes_key_and_model_and_defaults_the_endpoint() {
        let config = ZaiConfig::new("k".to_string(), "glm-5.2".to_string());
        assert_eq!(config.base_url, ZAI_DEFAULT_BASE_URL);
        assert_eq!(config.model, "glm-5.2");
        assert_eq!(config.api_key, "k");
        assert_eq!(
            config.timeout_seconds,
            registry::REASONING_DEFAULT_TIMEOUT_SECONDS,
            "thinking is on by default (F10), so the reasoning-model timeout applies"
        );
    }

    #[test]
    fn zai_config_with_base_url_replaces_the_default_endpoint() {
        let config =
            ZaiConfig::new("k".to_string(), "m".to_string()).with_base_url("http://localhost:1234");
        assert_eq!(config.base_url, "http://localhost:1234");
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

    // ── ZaiConfig::from_env() defaulting logic ──

    #[test]
    fn zai_config_from_env_errors_when_api_key_absent() {
        let result = ZaiConfig::from_parts(None, None, None, None);
        assert!(result.is_err());
    }

    #[test]
    fn zai_config_defaults_base_url_model_and_timeout_when_only_key_is_set() {
        let config = ZaiConfig::from_parts(Some("test-key".to_string()), None, None, None)
            .expect("key alone must be sufficient to build a valid config");
        assert_eq!(config.base_url, ZAI_DEFAULT_BASE_URL);
        assert_eq!(config.model, ZAI_DEFAULT_MODEL);
        assert_eq!(
            config.timeout_seconds,
            registry::REASONING_DEFAULT_TIMEOUT_SECONDS
        );
    }

    /// Pins the shipped defaults to literals: the endpoint read on docs.z.ai (fact F1) and the
    /// default model the owner chose on the 2026-12-09 probe (`65-SEED-PROBE.md`, owner ruling 1).
    /// Asserted against literals rather than the constants, so a drive-by edit of a constant
    /// fails here instead of passing silently.
    #[test]
    fn zai_config_defaults_to_the_probed_endpoint_and_model_by_literal() {
        let config = ZaiConfig::from_parts(Some("test-key".to_string()), None, None, None)
            .expect("key alone must be sufficient to build a valid config");
        assert_eq!(config.base_url, "https://api.z.ai/api/paas/v4");
        assert_eq!(config.model, "glm-5.4");
        assert_eq!(
            ZAI_FALLBACK_MODELS,
            ["glm-5.4", "glm-5.3", "glm-5.2", "glm-5.1", "glm-5"]
        );
    }

    #[test]
    fn zai_fallback_list_leads_with_the_default_model() {
        assert_eq!(ZAI_FALLBACK_MODELS[0], ZAI_DEFAULT_MODEL);
        assert!((1..=5).contains(&ZAI_FALLBACK_MODELS.len()));
    }

    #[test]
    fn zai_config_honors_zai_base_url_model_and_timeout_override() {
        let config = ZaiConfig::from_parts(
            Some("test-key".to_string()),
            Some("https://override.example/v1".to_string()),
            Some("glm-5.1".to_string()),
            Some("30".to_string()),
        )
        .unwrap();
        assert_eq!(config.base_url, "https://override.example/v1");
        assert_eq!(config.model, "glm-5.1");
        assert_eq!(config.timeout_seconds, 30);
    }

    #[test]
    fn zai_config_rejects_a_non_numeric_timeout_without_echoing_the_value() {
        let error = ZaiConfig::from_parts(
            Some("test-key".to_string()),
            None,
            None,
            Some("sk-leaky".to_string()),
        )
        .unwrap_err();
        assert!(error.contains("ZAI_TIMEOUT_SECONDS"), "{error}");
        assert!(!error.contains("sk-leaky"), "{error}");
    }

    // ── Request shaping / response parsing ──

    #[tokio::test]
    async fn generate_posts_to_chat_completions_with_auth_header_and_matching_body() {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/chat/completions")
            .match_header("authorization", "Bearer test-key")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                json!({
                    "id": "cmpl-1",
                    "model": ZAI_DEFAULT_MODEL,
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

        let config = ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
            .with_base_url(server.url());
        let adapter = ZaiAdapter::new(config).unwrap();

        let response = adapter
            .generate(build_request(ZAI_DEFAULT_MODEL))
            .await
            .expect("mock server returned a well-formed response");

        assert_eq!(response.content, "Hi there");
        assert!(matches!(response.finish_reason, FinishReason::Stop));
        assert_eq!(response.usage.prompt_tokens, 5);
        assert_eq!(response.usage.completion_tokens, 3);
        assert_eq!(response.usage.total_tokens, 8);

        mock.assert_async().await;
    }

    /// Fact F8: `stop` is documented (prose: one stop word supported; the schema's own cap is
    /// looser), so one stop sequence reaches the wire and a second is omitted, never sent.
    #[tokio::test]
    async fn zai_one_stop_sequence_reaches_the_wire_and_a_second_is_omitted() {
        let mut server = crate::compat::test_support::server().await;
        let captured = crate::compat::test_support::mock_completion(&mut server).await;
        let adapter = ZaiAdapter::new(
            ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
                .with_base_url(server.url()),
        )
        .unwrap();

        let mut request = build_request(ZAI_DEFAULT_MODEL);
        request.prompt.entity.data.parameters = PromptParameters {
            max_tokens: Some(64),
            temperature: Some(0.5),
            top_p: Some(0.9),
            frequency_penalty: None,
            presence_penalty: None,
            stop_sequences: Some(vec!["END".to_string()]),
        };
        let response = adapter
            .generate(request)
            .await
            .expect("well-formed response");
        let body = captured.lock().unwrap().take().expect("a request was sent");
        assert_eq!(body.get("stop"), Some(&json!(["END"])), "{body}");
        assert_eq!(body.get("top_p"), Some(&json!(0.9)), "{body}");
        assert!(
            !response
                .metadata
                .contains_key(crate::sampling::PARAMS_OMITTED_METADATA_KEY)
        );

        let mut two = build_request(ZAI_DEFAULT_MODEL);
        two.prompt.entity.data.parameters = PromptParameters {
            max_tokens: None,
            temperature: None,
            top_p: None,
            frequency_penalty: None,
            presence_penalty: None,
            stop_sequences: Some(vec!["END".to_string(), "STOP".to_string()]),
        };
        let response = adapter.generate(two).await.expect("well-formed response");
        let body = captured.lock().unwrap().take().expect("a request was sent");
        assert!(body.get("stop").is_none(), "{body}");
        assert!(
            response
                .metadata
                .contains_key(crate::sampling::PARAMS_OMITTED_METADATA_KEY)
        );
    }

    /// Fact F7: the documented temperature range `[0.0, 1.0]` is the declared range on both the
    /// adapter and the (fallback) model profile.
    #[test]
    fn zai_declares_the_documented_temperature_range() {
        let adapter = ZaiAdapter::new(ZaiConfig::new(
            "test-key".to_string(),
            ZAI_DEFAULT_MODEL.to_string(),
        ))
        .unwrap();
        assert_eq!(
            adapter.get_capabilities().temperature_range,
            Some((0.0, 1.0))
        );
        let profile = adapter.model_profile(ZAI_DEFAULT_MODEL).unwrap();
        assert_eq!(
            profile.temperature,
            paladin_ports::output::model_profile::ParamSupport::Range(0.0, 1.0)
        );
        // Penalties are not in the documented request schema (F8): never sent.
        assert_eq!(
            profile.frequency_penalty,
            paladin_ports::output::model_profile::ParamSupport::NotSent
        );
        assert_eq!(
            profile.presence_penalty,
            paladin_ports::output::model_profile::ParamSupport::NotSent
        );
    }

    /// The 2026-12-09 operator seed probe seeded the default model: its profile carries the
    /// probe date and its responses do not carry `paladin.unprofiled_model`. A model the probe
    /// did not cover still runs on the adapter-wide fallback and says so on every response.
    #[tokio::test]
    async fn zai_seeded_default_model_is_profiled_and_an_unseeded_model_is_not() {
        let mut server = crate::compat::test_support::server().await;
        let _captured = crate::compat::test_support::mock_completion(&mut server).await;
        let adapter = ZaiAdapter::new(
            ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
                .with_base_url(server.url()),
        )
        .unwrap();

        assert!(
            seeded::ZAI.iter().any(|e| e.model == ZAI_DEFAULT_MODEL),
            "the default model has a seeded row"
        );
        let profile = adapter
            .model_profile(ZAI_DEFAULT_MODEL)
            .expect("zai profiles every model");
        assert_eq!(profile.verified_on.as_deref(), Some("2026-12-09"));

        let seeded_response = adapter
            .generate(build_request(ZAI_DEFAULT_MODEL))
            .await
            .expect("well-formed response");
        assert!(
            !seeded_response
                .metadata
                .contains_key(registry::UNPROFILED_MODEL_METADATA_KEY),
            "{:?}",
            seeded_response.metadata
        );

        assert!(seeded::ZAI.iter().all(|e| e.model != UNSEEDED));
        assert_eq!(
            adapter.model_profile(UNSEEDED).unwrap().verified_on,
            None,
            "an unseeded id is on the fallback profile"
        );
        let unseeded_response = adapter
            .generate(build_request(UNSEEDED))
            .await
            .expect("well-formed response");
        assert_eq!(
            unseeded_response
                .metadata
                .get(registry::UNPROFILED_MODEL_METADATA_KEY)
                .map(String::as_str),
            Some(UNSEEDED),
            "{:?}",
            unseeded_response.metadata
        );
    }

    // ── Finish reasons (ZAI-03) ──
    //
    // The bodies below are shapes taken from docs.z.ai (accessed 2026-12-09), not captured
    // evidence; the strings in them are illustrative.

    /// `sensitive` is z.ai's content-policy finish. It is a content-filter result: with empty
    /// text it is still `Ok`, exactly like the `content_filter` finish.
    #[tokio::test]
    async fn zai_sensitive_finish_with_empty_text_is_an_ok_content_filter_result() {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/chat/completions")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                r#"{"id":"cmpl-zai-sensitive","model":"glm-5.3","choices":[{"index":0,"message":{"role":"assistant","content":""},"finish_reason":"sensitive"}],"usage":{"prompt_tokens":5,"completion_tokens":0,"total_tokens":5}}"#,
            )
            .expect(1)
            .create_async()
            .await;
        let adapter = ZaiAdapter::new(
            ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
                .with_base_url(server.url()),
        )
        .unwrap();

        let response = adapter
            .generate(build_request(ZAI_DEFAULT_MODEL))
            .await
            .expect("a sensitive finish is an Ok content-filter result");

        assert!(
            matches!(response.finish_reason, FinishReason::ContentFilter),
            "{:?}",
            response.finish_reason
        );
        assert!(response.content.is_empty());
        assert_eq!(response.usage.prompt_tokens, 5);
        mock.assert_async().await;
    }

    /// `model_context_window_exceeded` with partial text is `Ok`: the text and usage stay on the
    /// response (so the ledger settles the spend) and the finish is a named error, never
    /// `Length`.
    #[tokio::test]
    async fn zai_context_window_exceeded_with_text_keeps_the_text_and_a_named_error_finish() {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/chat/completions")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                r#"{"id":"cmpl-zai-ctx","model":"glm-5.3","choices":[{"index":0,"message":{"role":"assistant","content":"partial answer"},"finish_reason":"model_context_window_exceeded"}],"usage":{"prompt_tokens":7,"completion_tokens":3,"total_tokens":10}}"#,
            )
            .expect(1)
            .create_async()
            .await;
        let adapter = ZaiAdapter::new(
            ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
                .with_base_url(server.url()),
        )
        .unwrap();

        let response = adapter
            .generate(build_request(ZAI_DEFAULT_MODEL))
            .await
            .expect("a context-window finish with text is Ok");

        assert_eq!(response.content, "partial answer");
        match &response.finish_reason {
            FinishReason::Error(text) => assert_eq!(text, "model_context_window_exceeded"),
            other => panic!("expected a named Error finish, got {other:?}"),
        }
        assert_eq!(response.usage.prompt_tokens, 7);
        assert_eq!(response.usage.completion_tokens, 3);
        mock.assert_async().await;
    }

    /// With no text a context-window finish is an `EmptyCompletion` that still carries the
    /// billed usage (T-65-06) and gives no `max_tokens` advice.
    #[tokio::test]
    async fn zai_context_window_exceeded_with_empty_text_is_a_billed_empty_completion_without_length_advice()
     {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/chat/completions")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                r#"{"id":"cmpl-zai-ctx-empty","model":"glm-5.3","choices":[{"index":0,"message":{"role":"assistant","content":""},"finish_reason":"model_context_window_exceeded"}],"usage":{"prompt_tokens":9,"completion_tokens":0,"total_tokens":9}}"#,
            )
            .expect(1)
            .create_async()
            .await;
        let adapter = ZaiAdapter::new(
            ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
                .with_base_url(server.url()),
        )
        .unwrap();

        let error = adapter
            .generate(build_request(ZAI_DEFAULT_MODEL))
            .await
            .expect_err("an empty context-window finish is an error");

        match &error {
            LlmError::EmptyCompletion { detail, .. } => {
                assert!(!detail.contains("max_tokens"), "{detail}");
            }
            other => panic!("expected EmptyCompletion, got {other:?}"),
        }
        let billed = error
            .billed_usage()
            .expect("the response's usage rides on the error");
        assert_eq!(billed.usage.prompt_tokens, 9);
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

        let config = ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
            .with_base_url(server.url());
        let adapter = ZaiAdapter::new(config).unwrap();

        let stream = adapter
            .generate_stream(build_request(ZAI_DEFAULT_MODEL))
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

    /// Fact F11: z.ai documents streamed usage as riding on the final chunk, the one that also
    /// carries `finish_reason`, not on a trailing empty-`choices` frame. Both shapes must reach
    /// the caller as usage.
    #[tokio::test]
    async fn generate_stream_reads_usage_from_the_finish_chunk() {
        use futures::StreamExt;

        let sse_body = concat!(
            "data: {\"id\":\"1\",\"created\":1,\"model\":\"glm-5.3\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"Hi\"},\"finish_reason\":null}]}\n\n",
            "data: {\"id\":\"1\",\"created\":1,\"model\":\"glm-5.3\",\"choices\":[{\"index\":0,\"finish_reason\":\"stop\",\"delta\":{\"role\":\"assistant\",\"content\":\"\"}}],\"usage\":{\"prompt_tokens\":8,\"completion_tokens\":262,\"total_tokens\":270,\"prompt_tokens_details\":{\"cached_tokens\":0}}}\n\n",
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
        let adapter = ZaiAdapter::new(
            ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
                .with_base_url(server.url()),
        )
        .unwrap();

        let stream = adapter
            .generate_stream(build_request(ZAI_DEFAULT_MODEL))
            .await
            .unwrap();
        let mut stream = Box::into_pin(stream);
        let mut usage = None;
        while let Some(item) = stream.next().await {
            let chunk = item.unwrap();
            if chunk.usage.is_some() {
                usage = chunk.usage;
            }
        }
        let usage = usage.expect("the finish chunk's usage object is surfaced");
        assert_eq!(usage.prompt_tokens, 8);
        assert_eq!(usage.completion_tokens, 262);
        assert_eq!(usage.total_tokens, 270);
    }

    /// A terminal `sensitive` chunk completes the stream `Ok` with a content-filter finish,
    /// whether or not any delta carried text.
    #[tokio::test]
    async fn generate_stream_maps_a_terminal_sensitive_finish_to_content_filter() {
        use futures::StreamExt;

        let with_text = concat!(
            "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"par\"},\"finish_reason\":null}]}\n\n",
            "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"\"},\"finish_reason\":\"sensitive\"}]}\n\n",
            "data: [DONE]\n\n",
        );
        let empty_only = concat!(
            "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"\"},\"finish_reason\":null}]}\n\n",
            "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"\"},\"finish_reason\":\"sensitive\"}]}\n\n",
            "data: [DONE]\n\n",
        );

        for (label, sse_body) in [("non-empty delta", with_text), ("empty deltas", empty_only)] {
            let mut server = Server::new_async().await;
            server
                .mock("POST", "/chat/completions")
                .with_status(200)
                .with_header("content-type", "text/event-stream")
                .with_body(sse_body)
                .create_async()
                .await;
            let adapter = ZaiAdapter::new(
                ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
                    .with_base_url(server.url()),
            )
            .unwrap();

            let stream = adapter
                .generate_stream(build_request(ZAI_DEFAULT_MODEL))
                .await
                .unwrap();
            let mut stream = Box::into_pin(stream);
            let mut last_finish_reason = None;
            while let Some(item) = stream.next().await {
                let chunk = item.unwrap_or_else(|e| panic!("{label}: stream item errored: {e:?}"));
                if chunk.finish_reason.is_some() {
                    last_finish_reason = chunk.finish_reason;
                }
            }
            assert!(
                matches!(last_finish_reason, Some(FinishReason::ContentFilter)),
                "{label}: {last_finish_reason:?}"
            );
        }
    }

    /// A terminal `model_context_window_exceeded` chunk (with text delivered) yields a named
    /// error finish, not `Length`.
    #[tokio::test]
    async fn generate_stream_maps_a_terminal_context_window_finish_to_a_named_error() {
        use futures::StreamExt;

        let sse_body = concat!(
            "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"partial\"},\"finish_reason\":null}]}\n\n",
            "data: {\"id\":\"1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"\"},\"finish_reason\":\"model_context_window_exceeded\"}]}\n\n",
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
        let adapter = ZaiAdapter::new(
            ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
                .with_base_url(server.url()),
        )
        .unwrap();

        let stream = adapter
            .generate_stream(build_request(ZAI_DEFAULT_MODEL))
            .await
            .unwrap();
        let mut stream = Box::into_pin(stream);
        let mut last_finish_reason = None;
        while let Some(item) = stream.next().await {
            let chunk = item.expect("a context-window finish with text keeps the stream Ok");
            if chunk.finish_reason.is_some() {
                last_finish_reason = chunk.finish_reason;
            }
        }
        match last_finish_reason {
            Some(FinishReason::Error(text)) => assert_eq!(text, "model_context_window_exceeded"),
            other => panic!("expected a named Error finish, got {other:?}"),
        }
    }

    // ── Error mapping ──

    #[tokio::test]
    async fn http_401_maps_to_authentication_error() {
        let mut server = Server::new_async().await;
        server
            .mock("POST", "/chat/completions")
            .with_status(401)
            .with_body(r#"{"error":{"code":"1001","message":"Authentication parameter not received in Header, unable to authenticate"}}"#)
            .create_async()
            .await;

        let config = ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
            .with_base_url(server.url());
        let adapter = ZaiAdapter::new(config).unwrap();

        let result = adapter.generate(build_request(ZAI_DEFAULT_MODEL)).await;
        assert!(matches!(result, Err(LlmError::AuthenticationError(_))));
    }

    /// A 429 is surfaced on the first response: the adapter never retries it (the Cadence
    /// decorator owns pacing).
    #[tokio::test]
    async fn http_429_maps_to_rate_limit_exceeded_without_a_retry() {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/chat/completions")
            .with_status(429)
            .with_body(r#"{"error":{"code":"1302","message":"Rate limit reached for requests"}}"#)
            .expect(1)
            .create_async()
            .await;

        let config = ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
            .with_base_url(server.url());
        let adapter = ZaiAdapter::new(config).unwrap();

        let result = adapter.generate(build_request(ZAI_DEFAULT_MODEL)).await;
        assert!(matches!(result, Err(LlmError::RateLimitExceeded { .. })));
        mock.assert_async().await;
    }

    /// A wiring over the in-process Cadence port, so a test can read the gate a call leaves.
    fn cadence_wiring() -> CadenceWiring {
        let policy = CadencePolicy::new(Duration::from_millis(500), Duration::from_secs(30))
            .expect("policy");
        CadenceWiring::new(
            Arc::new(InMemoryCadence::new(policy).with_jitter(|| 0.999)),
            CadenceSettings::default(),
        )
    }

    /// ZAI-04 tracer: a scripted balance 429 (business code `1113`) travels wire -> engine hook
    /// -> Cadence as a permanent usage limit. One HTTP call (the engine does not retry it) and
    /// the `(zai, model)` gate stays clear, so no fleet-wide pacing backs off against a wall.
    #[tokio::test]
    async fn zai_balance_429_is_a_usage_limit_and_opens_no_cadence_gate() {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/chat/completions")
            .with_status(429)
            .with_body(r#"{"error":{"code":"1113","message":"scripted balance body"}}"#)
            .expect(1)
            .create_async()
            .await;

        // Default retries on purpose: the single HTTP call proves the engine does not retry a
        // usage limit.
        let config = ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
            .with_base_url(server.url());
        let adapter = ZaiAdapter::new(config).unwrap();
        let wiring = cadence_wiring();
        let paced = with_cadence(Arc::new(adapter), Some(&wiring));

        let error = paced
            .generate(build_request(ZAI_DEFAULT_MODEL))
            .await
            .expect_err("a balance 429 is an error");

        assert!(
            matches!(&error, LlmError::UsageLimitExceeded { provider, .. } if provider == "zai"),
            "got {error:?}"
        );
        assert_eq!(error.transience(), Transience::Permanent);
        mock.assert_async().await;
        let reading = wiring
            .port()
            .gate(&CadenceKey::new("zai", ZAI_DEFAULT_MODEL))
            .await
            .expect("gate");
        assert!(
            reading.is_clear(),
            "a usage limit opens no gate: {reading:?}"
        );
    }

    /// One `generate` against a scripted 429 body, behind the Cadence decorator and with the
    /// default retries: exactly one HTTP call is expected, and the error and the gate reading it
    /// left for `(zai, ZAI_DEFAULT_MODEL)` come back.
    async fn paced_429(body: &str) -> (LlmError, GateReading) {
        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/chat/completions")
            .with_status(429)
            .with_body(body)
            .expect(1)
            .create_async()
            .await;
        let config = ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
            .with_base_url(server.url());
        let wiring = cadence_wiring();
        let paced = with_cadence(Arc::new(ZaiAdapter::new(config).unwrap()), Some(&wiring));

        let error = paced
            .generate(build_request(ZAI_DEFAULT_MODEL))
            .await
            .expect_err("a 429 is an error");
        mock.assert_async().await;
        let reading = wiring
            .port()
            .gate(&CadenceKey::new("zai", ZAI_DEFAULT_MODEL))
            .await
            .expect("gate");
        (error, reading)
    }

    /// The 1302 body the vendor documents for a request-rate limit stays a paced rate limit.
    #[tokio::test]
    async fn zai_rate_429_stays_a_rate_limit_and_opens_a_cadence_gate() {
        let (error, reading) =
            paced_429(r#"{"error":{"code":"1302","message":"scripted rate body"}}"#).await;
        assert!(
            matches!(error, LlmError::RateLimitExceeded { .. }),
            "{error:?}"
        );
        assert!(!reading.is_clear(), "a rate 429 opens a gate: {reading:?}");
        assert_eq!(reading.streak(), 1);
    }

    /// Code 1305 (service overloaded) is capacity, not a balance: it clears on its own.
    #[tokio::test]
    async fn zai_capacity_429_stays_a_rate_limit() {
        let (error, reading) =
            paced_429(r#"{"error":{"code":"1305","message":"scripted overload body"}}"#).await;
        assert!(
            matches!(error, LlmError::RateLimitExceeded { .. }),
            "{error:?}"
        );
        assert!(!reading.is_clear(), "{reading:?}");
        assert_eq!(reading.streak(), 1);
    }

    /// When unsure, pace: an unknown code, a missing code, prose and an empty body all stay a
    /// rate limit with a recorded gate.
    #[tokio::test]
    async fn zai_unknown_or_unreadable_429_code_stays_a_rate_limit() {
        for body in [
            r#"{"error":{"code":"1999","message":"scripted unknown code"}}"#,
            r#"{"error":{"message":"scripted body with no code"}}"#,
            r#"{"error":"scripted string error"}"#,
            "rate limited",
            "",
        ] {
            let (error, reading) = paced_429(body).await;
            assert!(
                matches!(error, LlmError::RateLimitExceeded { .. }),
                "body {body:?}: {error:?}"
            );
            assert!(!reading.is_clear(), "body {body:?}: {reading:?}");
            assert_eq!(reading.streak(), 1, "body {body:?}");
        }
    }

    /// Every documented balance or plan code is a usage limit at the adapter, through the real
    /// engine hook, and opens no gate.
    #[tokio::test]
    async fn zai_every_listed_code_is_a_usage_limit_through_the_adapter() {
        for code in ZAI_QUOTA_CODES {
            let (error, reading) =
                paced_429(&format!(r#"{{"error":{{"code":"{code}","message":"m"}}}}"#)).await;
            assert!(
                matches!(&error, LlmError::UsageLimitExceeded { provider, regain_hint: None }
                    if provider == "zai"),
                "code {code}: {error:?}"
            );
            assert!(reading.is_clear(), "code {code}: {reading:?}");
        }
    }

    /// A quota 429 opened through `generate_stream` is a usage limit, whether the error comes
    /// back from the open call or as the stream's first item.
    #[tokio::test]
    async fn zai_quota_429_on_the_stream_path_is_a_usage_limit() {
        use futures::StreamExt;

        let mut server = Server::new_async().await;
        server
            .mock("POST", "/chat/completions")
            .with_status(429)
            .with_body(r#"{"error":{"code":"1113","message":"scripted balance body"}}"#)
            .expect(1)
            .create_async()
            .await;
        let config = ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
            .with_base_url(server.url());
        let adapter = ZaiAdapter::new(config).unwrap();

        let error = match adapter
            .generate_stream(build_request(ZAI_DEFAULT_MODEL))
            .await
        {
            Err(error) => error,
            Ok(stream) => Box::into_pin(stream)
                .next()
                .await
                .expect("a first item")
                .expect_err("the first item is the error"),
        };
        assert!(
            matches!(&error, LlmError::UsageLimitExceeded { provider, .. } if provider == "zai"),
            "{error:?}"
        );
    }

    /// T-65-17: a quota 429 body that echoes the configured key yields an error whose Display
    /// and Debug do not contain it. The override reads the redacted excerpt and keeps no prose.
    #[tokio::test]
    async fn zai_quota_429_body_echoing_the_key_does_not_leak_it() {
        const KEY: &str = "zai-secret-key-0123456789";
        let mut server = Server::new_async().await;
        server
            .mock("POST", "/chat/completions")
            .with_status(429)
            .with_body(format!(
                r#"{{"error":{{"code":"1113","message":"balance of credential {KEY} is empty"}}}}"#
            ))
            .expect(1)
            .create_async()
            .await;
        let config = ZaiConfig::new(KEY.to_string(), ZAI_DEFAULT_MODEL.to_string())
            .with_base_url(server.url());
        let adapter = ZaiAdapter::new(config).unwrap();

        let error = adapter
            .generate(build_request(ZAI_DEFAULT_MODEL))
            .await
            .expect_err("a quota 429 is an error");
        assert!(
            matches!(error, LlmError::UsageLimitExceeded { .. }),
            "{error:?}"
        );
        assert!(!error.to_string().contains(KEY));
        assert!(!format!("{error:?}").contains(KEY));
    }

    /// The same, when the key is echoed ahead of the code and the body is cut by the excerpt
    /// bound: the key is redacted before the cut, and the error still carries no body text.
    #[tokio::test]
    async fn zai_quota_429_with_the_key_before_the_code_and_a_cut_body_does_not_leak_it() {
        const KEY: &str = "zai-secret-key-0123456789";
        let mut server = Server::new_async().await;
        server
            .mock("POST", "/chat/completions")
            .with_status(429)
            .with_body(format!(
                r#"{{"error":{{"message":"{KEY}","code":"1113","detail":"{}"}}}}"#,
                "x".repeat(700)
            ))
            .expect(1)
            .create_async()
            .await;
        let config = ZaiConfig::new(KEY.to_string(), ZAI_DEFAULT_MODEL.to_string())
            .with_base_url(server.url());
        let adapter = ZaiAdapter::new(config).unwrap();

        let error = adapter
            .generate(build_request(ZAI_DEFAULT_MODEL))
            .await
            .expect_err("a quota 429 is an error");
        assert!(
            matches!(error, LlmError::UsageLimitExceeded { .. }),
            "{error:?}"
        );
        assert!(!error.to_string().contains(KEY));
        assert!(!format!("{error:?}").contains(KEY));
    }

    /// Behind a fallback chain a z.ai quota 429 is permanent, so the secondary is never called;
    /// a z.ai 1302 is transient, so the chain hops and the secondary answers once.
    #[cfg(feature = "mock")]
    #[tokio::test]
    async fn zai_quota_429_does_not_hop_a_fallback_chain_and_a_rate_429_does() {
        use crate::fallback::FallbackLlmAdapter;
        use crate::mock::{MockLlmAdapter, MockScriptEntry};

        async fn chain_over(code: &str) -> (Result<LlmResponse, LlmError>, Arc<MockLlmAdapter>) {
            let mut server = Server::new_async().await;
            let mock = server
                .mock("POST", "/chat/completions")
                .with_status(429)
                .with_body(format!(r#"{{"error":{{"code":"{code}","message":"m"}}}}"#))
                .expect(1)
                .create_async()
                .await;
            let config = ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
                .with_base_url(server.url());
            let secondary = Arc::new(
                MockLlmAdapter::new()
                    .with_provider_name("mock-secondary")
                    .with_script(vec![MockScriptEntry::Text("ok".to_string())]),
            );
            let chain = FallbackLlmAdapter::new(vec![
                Arc::new(ZaiAdapter::new(config).unwrap()),
                Arc::clone(&secondary) as Arc<dyn LlmPort>,
            ])
            .expect("a two-element chain");
            let result = chain.generate(build_request(ZAI_DEFAULT_MODEL)).await;
            mock.assert_async().await;
            (result, secondary)
        }

        let (result, secondary) = chain_over("1113").await;
        assert!(
            matches!(result, Err(LlmError::UsageLimitExceeded { .. })),
            "a quota 429 is returned, not hopped: {result:?}"
        );
        assert_eq!(secondary.call_count(), 0, "the secondary is never called");

        let (result, secondary) = chain_over("1302").await;
        let response = result.expect("a rate 429 hops to the secondary");
        assert_eq!(response.content, "ok");
        assert_eq!(secondary.call_count(), 1, "the secondary is called once");
    }

    #[tokio::test]
    async fn http_404_maps_to_model_not_available() {
        let mut server = Server::new_async().await;
        server
            .mock("POST", "/chat/completions")
            .with_status(404)
            .with_body(r#"{"error":"no such model"}"#)
            .create_async()
            .await;

        let config = ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
            .with_base_url(server.url());
        let adapter = ZaiAdapter::new(config).unwrap();

        let result = adapter.generate(build_request(ZAI_DEFAULT_MODEL)).await;
        assert!(matches!(result, Err(LlmError::ModelNotAvailable(_))));
    }

    #[tokio::test]
    async fn http_400_maps_to_invalid_prompt() {
        let mut server = Server::new_async().await;
        server
            .mock("POST", "/chat/completions")
            .with_status(400)
            .with_body(r#"{"error":{"code":"1214","message":"Parameter is invalid."}}"#)
            .create_async()
            .await;

        let config = ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
            .with_base_url(server.url());
        let adapter = ZaiAdapter::new(config).unwrap();

        let result = adapter.generate(build_request(ZAI_DEFAULT_MODEL)).await;
        assert!(matches!(result, Err(LlmError::InvalidPrompt(_))));
    }

    /// The preset's non-2xx path is the shared `map_http_status`, proven by comparing the
    /// adapter's error against the helper's own output for the same status, body and key.
    #[tokio::test]
    async fn zai_non_2xx_routes_through_the_shared_mapper() {
        let body =
            r#"{"error":{"code":"1305","message":"The service may be temporarily overloaded"}}"#;
        let mut server = Server::new_async().await;
        server
            .mock("POST", "/chat/completions")
            .with_status(503)
            .with_body(body)
            .expect_at_least(1)
            .create_async()
            .await;

        let config = ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
            .with_base_url(server.url());
        let adapter = ZaiAdapter::new(config).unwrap();

        let result = adapter.generate(build_request(ZAI_DEFAULT_MODEL)).await;
        let expected = map_http_status("zai", 503, body, "test-key");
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

    /// T-zai-02: a non-2xx body that echoes the API key yields an error whose Display and Debug
    /// do not contain the key (the engine redacts before it bounds).
    #[tokio::test]
    async fn a_non_2xx_body_that_echoes_the_key_does_not_leak_it() {
        const KEY: &str = "zai-secret-key-0123456789";
        for status in [400_u16, 401, 403, 500] {
            let mut server = Server::new_async().await;
            server
                .mock("POST", "/chat/completions")
                .with_status(status as usize)
                .with_body(format!(
                    r#"{{"error":{{"code":"1000","message":"bad credential {KEY} for request"}}}}"#
                ))
                .expect_at_least(1)
                .create_async()
                .await;
            let config = ZaiConfig::new(KEY.to_string(), ZAI_DEFAULT_MODEL.to_string())
                .with_base_url(server.url())
                .with_max_retries(0);
            let adapter = ZaiAdapter::new(config).unwrap();

            let error = adapter
                .generate(build_request(ZAI_DEFAULT_MODEL))
                .await
                .expect_err("a non-2xx response is an error");
            let display = error.to_string();
            let debug = format!("{error:?}");
            assert!(!display.contains(KEY), "status {status}: {display}");
            assert!(!debug.contains(KEY), "status {status}: {debug}");
        }
    }

    /// T-zai-03 (WR-04): a 3xx is never followed, so the `Authorization` header cannot be
    /// replayed to the redirect target.
    #[tokio::test]
    async fn a_redirect_is_not_followed_and_the_second_host_is_never_contacted() {
        let mut elsewhere = Server::new_async().await;
        let second = elsewhere
            .mock("POST", "/chat/completions")
            .with_status(200)
            .with_body("{}")
            .expect(0)
            .create_async()
            .await;

        let mut server = Server::new_async().await;
        server
            .mock("POST", "/chat/completions")
            .with_status(307)
            .with_header("location", &format!("{}/chat/completions", elsewhere.url()))
            .expect_at_least(1)
            .create_async()
            .await;

        let config = ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
            .with_base_url(server.url())
            .with_max_retries(0);
        let adapter = ZaiAdapter::new(config).unwrap();

        let result = adapter.generate(build_request(ZAI_DEFAULT_MODEL)).await;
        assert!(result.is_err(), "a 307 must surface as an error");
        second.assert_async().await;
    }

    // ── Capabilities / identity ──

    #[test]
    fn get_provider_name_returns_zai() {
        let config = ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string());
        let adapter = ZaiAdapter::new(config).unwrap();
        assert_eq!(adapter.get_provider_name(), "zai");
    }

    #[test]
    fn get_capabilities_reports_no_vision_and_no_tool_or_function_calling() {
        let config = ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string());
        let adapter = ZaiAdapter::new(config).unwrap();
        let caps = adapter.get_capabilities();

        assert!(!caps.supports_tool_calling);
        assert!(!caps.supports_function_calling);
        assert!(!caps.supports_vision);
        assert!(!caps.supports_embeddings);
        assert!(caps.supports_streaming);
        assert!(caps.supports_system_messages);
    }

    // ── Shared conformance suite ──
    //
    // Z.ai delegates every method to `CompatEngine`, so it speaks the identical OpenAI-compatible
    // wire shape the other presets instantiate the suite against; bodies below mirror those
    // fixtures' shape (distinct model/provider names only).
    // ── The business-code reader and the 429 override (ZAI-04), against scripted bodies ──

    #[test]
    fn zai_business_code_reads_both_documented_shapes() {
        for body in [
            r#"{"error":{"code":"1113"}}"#,
            r#"{"error":{"code":1113}}"#,
            r#"{"code":"1113"}"#,
            r#"{"code":1113}"#,
            r#"{"error":{"code":"1113","message":"scripted"}}"#,
            r#"{"error":"not an object","code":"1113"}"#,
        ] {
            assert_eq!(zai_business_code(body), Some(1113), "body {body}");
        }
        // The nested code wins over a top-level one.
        assert_eq!(
            zai_business_code(r#"{"code":"1302","error":{"code":"1113"}}"#),
            Some(1113)
        );
    }

    /// The engine bounds the excerpt to 512 characters, so a long body is not valid JSON by the
    /// time the override sees it. A code that appears before the cut is still read; one after
    /// the cut is not.
    #[test]
    fn zai_business_code_reads_a_code_before_the_excerpt_cut() {
        use crate::redaction::{RESPONSE_EXCERPT_CHAR_BUDGET, bounded_excerpt};

        let padding = "x".repeat(600);
        let before = format!(r#"{{"error":{{"code":"1113","message":"{padding}"}}}}"#);
        let excerpt = bounded_excerpt(&before, RESPONSE_EXCERPT_CHAR_BUDGET);
        assert!(excerpt.contains("[truncated"), "the body is cut: {excerpt}");
        assert!(serde_json::from_str::<serde_json::Value>(&excerpt).is_err());
        assert_eq!(zai_business_code(&excerpt), Some(1113));
        assert!(zai_error_override(429, &excerpt).is_some());

        let numeric = format!(r#"{{"code":1113,"message":"{padding}"}}"#);
        let excerpt = bounded_excerpt(&numeric, RESPONSE_EXCERPT_CHAR_BUDGET);
        assert_eq!(zai_business_code(&excerpt), Some(1113));

        let after = format!(r#"{{"error":{{"message":"{padding}","code":"1113"}}}}"#);
        let excerpt = bounded_excerpt(&after, RESPONSE_EXCERPT_CHAR_BUDGET);
        assert_eq!(
            zai_business_code(&excerpt),
            None,
            "a code after the cut is lost"
        );
        assert!(zai_error_override(429, &excerpt).is_none());

        // A cut mid-number is not read as a prefix: `11` is not a code.
        assert_eq!(
            zai_business_code(r#"{"code":11... [truncated, 9 total bytes]"#),
            None
        );
    }

    #[test]
    fn zai_business_code_rejects_non_canonical_and_out_of_range_codes() {
        // Valid JSON with a non-canonical code, then the same token inside text that is not
        // valid JSON (the cut-body path applies the same rules).
        for token in [
            "1113.0",
            r#""1113 ""#,
            r#"" 1113""#,
            r#""01113""#,
            r#""1113a""#,
            r#""+1113""#,
            "-1113",
            r#""-1113""#,
            "4294968409",
            r#""4294968409""#,
            "1e3",
            "true",
            "null",
            r#"["1113"]"#,
            r#""""#,
        ] {
            let json = format!(r#"{{"error":{{"code":{token}}}}}"#);
            assert_eq!(zai_business_code(&json), None, "json {json}");
            assert!(zai_error_override(429, &json).is_none(), "json {json}");
            let cut = format!(r#"{{"error":{{"code":{token},"message":"... [truncated"#);
            assert_eq!(zai_business_code(&cut), None, "cut {cut}");
        }
        // Absent, or only mentioned outside a `"code":` key.
        assert_eq!(
            zai_business_code(r#"{"error":{"message":"scripted"}}"#),
            None
        );
        assert_eq!(zai_business_code("account 1113 rate limited"), None);
        assert_eq!(zai_business_code(r#"{"message":"error 1113"}"#), None);
        assert_eq!(zai_business_code(""), None);
        // A listed code written canonically still reads, so the rejections above are the rule's
        // doing and not a reader that finds nothing.
        assert_eq!(
            zai_business_code(r#"{"error":{"code":"1113"}}"#),
            Some(1113)
        );
    }

    #[test]
    fn zai_error_override_maps_every_listed_code_at_429() {
        assert_eq!(ZAI_QUOTA_CODES.len(), 14);
        for code in ZAI_QUOTA_CODES {
            for body in [
                format!(r#"{{"error":{{"code":"{code}"}}}}"#),
                format!(r#"{{"error":{{"code":{code}}}}}"#),
                format!(r#"{{"code":"{code}"}}"#),
                format!(r#"{{"code":{code}}}"#),
            ] {
                match zai_error_override(429, &body) {
                    Some(LlmError::UsageLimitExceeded {
                        provider,
                        regain_hint: None,
                    }) => assert_eq!(provider, "zai"),
                    other => panic!("code {code}, body {body}: {other:?}"),
                }
            }
        }
    }

    #[test]
    fn zai_error_override_leaves_unlisted_codes_and_other_statuses_to_the_shared_mapper() {
        let body = |code: u32| format!(r#"{{"error":{{"code":"{code}"}}}}"#);
        // The rate and capacity codes, the codes one step either side of the list's edges
        // (1112, 1114, 1322) and of its gap (1307, 1312), and an unknown code.
        for code in [1112, 1114, 1302, 1305, 1307, 1312, 1322, 1999, 0] {
            assert!(
                zai_error_override(429, &body(code)).is_none(),
                "code {code} stays rate-limited"
            );
        }
        // The override acts only at 429.
        for status in [400_u16, 401, 402, 403, 428, 430, 500, 503] {
            assert!(
                zai_error_override(status, &body(1113)).is_none(),
                "status {status} maps as the shared mapper maps it"
            );
        }
    }

    mod conformance_suite {
        use super::*;
        use std::sync::Arc;

        struct ZaiFixture;

        impl crate::conformance::ConformanceFixture for ZaiFixture {
            /// The top-level `reasoning_effort` (`ReasoningWire::TopLevelEffort`).
            fn effort_wire_value(body: &serde_json::Value) -> Option<String> {
                body.get("reasoning_effort")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_string)
            }

            const WIRE: crate::conformance::Wire = crate::conformance::Wire::OpenAiChat;

            fn default_model() -> &'static str {
                ZAI_DEFAULT_MODEL
            }

            fn provider_name() -> &'static str {
                "zai"
            }

            fn adapter(base_url: &str) -> Arc<dyn LlmPort> {
                let config = ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
                    .with_base_url(base_url);
                Arc::new(ZaiAdapter::new(config).expect("test config must build"))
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
                let config = ZaiConfig::new("test-key".to_string(), ZAI_DEFAULT_MODEL.to_string())
                    .with_base_url(base_url)
                    .with_model_overrides(BTreeMap::from([(
                        Self::default_model().to_string(),
                        budgeted,
                    )]));
                Some(Arc::new(
                    ZaiAdapter::new(config).expect("test config must build"),
                ))
            }

            fn success_body() -> String {
                json!({
                    "id": "cmpl-1",
                    "model": ZAI_DEFAULT_MODEL,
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
                // The trailing empty-`choices` usage frame carries the SAME figures as
                // `success_body()` above -- the shared parity case asserts equality.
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
                json!({"error": format!("mock error for status {status}")}).to_string()
            }
        }

        crate::llm_conformance_suite!(ZaiFixture);
    }

    // ── PARITY-03 knobs ──

    const UNSEEDED: &str = "zai-unseeded-test-model";

    fn knob_config(url: &str, model: &str) -> ZaiConfig {
        ZaiConfig::new("test-key".to_string(), model.to_string()).with_base_url(url)
    }

    /// Phase 67 (REASON-08, T-67-28): a per-model reasoning-budget statement survives the move of
    /// `model_overrides` into the registry and reaches the engine, so a per-model refusal names
    /// the per-model key and a per-model raise lifts the wire cap; no cap is ever invented.
    #[tokio::test]
    async fn zai_per_model_reasoning_budget_refuses_and_raises() {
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

        let refusing = ZaiAdapter::new(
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
        let key = format!("llm.zai.models.{UNSEEDED}.reasoning_budget_floor");
        for needle in [UNSEEDED, "64", "256", key.as_str()] {
            assert!(
                message.contains(needle),
                "`{needle}` missing from: {message}"
            );
        }

        let raising = ZaiAdapter::new(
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
    async fn zai_max_tokens_default_reaches_the_wire() {
        use crate::compat::test_support::{mock_completion, send_with_max_tokens, server};

        let mut server = server().await;
        let captured = mock_completion(&mut server).await;
        let adapter =
            ZaiAdapter::new(knob_config(&server.url(), UNSEEDED).with_max_tokens(2048)).unwrap();

        let body = send_with_max_tokens(&adapter, &captured, UNSEEDED, None)
            .await
            .unwrap();
        assert_eq!(body["max_tokens"], 2048, "{body}");
        let body = send_with_max_tokens(&adapter, &captured, UNSEEDED, Some(512))
            .await
            .unwrap();
        assert_eq!(body["max_tokens"], 512, "{body}");

        let plain = ZaiAdapter::new(knob_config(&server.url(), UNSEEDED)).unwrap();
        let body = send_with_max_tokens(&plain, &captured, UNSEEDED, None)
            .await
            .unwrap();
        assert!(body.get("max_tokens").is_none(), "{body}");
    }

    #[tokio::test]
    async fn zai_max_retries_is_read_by_the_engine() {
        for retries in [0_u32, 1] {
            let server = crate::compat::test_support::server().await;
            let adapter =
                ZaiAdapter::new(knob_config(&server.url(), UNSEEDED).with_max_retries(retries))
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
    fn zai_context_window_override_is_declared() {
        let adapter = ZaiAdapter::new(
            knob_config("https://example.invalid/v1", UNSEEDED).with_context_window(500_000),
        )
        .unwrap();
        assert_eq!(adapter.get_capabilities().max_context_tokens, Some(500_000));
        let profile = adapter.model_profile(UNSEEDED).unwrap();
        assert_eq!(profile.context_window, Some(500_000));
        // Nothing is declared until the operator states a window: the table is empty.
        let plain = ZaiAdapter::new(knob_config("https://example.invalid/v1", UNSEEDED)).unwrap();
        assert_eq!(plain.get_capabilities().max_context_tokens, None);
    }

    #[test]
    fn zai_model_override_reaches_the_profile_and_invalid_one_fails_construction() {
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
        let adapter = ZaiAdapter::new(with_override(900_000)).unwrap();
        assert_eq!(
            adapter.model_profile(UNSEEDED).unwrap().context_window,
            Some(900_000)
        );
        let message = match ZaiAdapter::new(with_override(0)) {
            Err(error) => error.to_string(),
            Ok(_) => panic!("a zero window must fail construction"),
        };
        assert!(
            message.contains("zai") && message.contains(UNSEEDED),
            "{message}"
        );
    }

    #[test]
    fn zai_context_window_below_a_max_output_override_fails_construction() {
        // The table is empty, so the contradiction is built from an operator override: a
        // 100,000-token window against a 131,072-token maximum output is refused, never clamped.
        let config = knob_config("https://example.invalid/v1", UNSEEDED)
            .with_context_window(100_000)
            .with_model_overrides(std::collections::BTreeMap::from([(
                UNSEEDED.to_string(),
                crate::registry::ModelOverride {
                    max_output_tokens: Some(131_072),
                    ..crate::registry::ModelOverride::default()
                },
            )]));
        let message = match ZaiAdapter::new(config) {
            Err(error) => error.to_string(),
            Ok(_) => panic!("a window below a maximum output must fail construction"),
        };
        for needle in ["zai", UNSEEDED, "100000", "131072"] {
            assert!(
                message.contains(needle),
                "'{needle}' missing from: {message}"
            );
        }
    }

    /// T-zai-01: the config carries the key, so its Debug output shows `<redacted>` and never
    /// the key.
    #[test]
    fn zai_config_debug_redacts_the_api_key() {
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

    // ── Reasoning: the wire the 2026-12-09 effort probe evidenced ──

    /// A request that sets no effort is byte-for-byte what it was before the wire was declared
    /// (owner ruling 3, plan 65-11): no `reasoning_effort`, no `thinking`, nothing else added. The
    /// expected body is a literal, captured from the adapter while its wire was still
    /// `Unsupported`, so a declared wire that leaks a field into an unset request fails here.
    #[tokio::test]
    async fn zai_a_request_with_no_effort_carries_no_reasoning_field() {
        let mut server = crate::compat::test_support::server().await;
        let captured = crate::compat::test_support::mock_completion(&mut server).await;
        let adapter = ZaiAdapter::new(knob_config(&server.url(), ZAI_DEFAULT_MODEL)).unwrap();

        for model in [
            "glm-5", "glm-5.1", "glm-5.2", "glm-5.3", "glm-5.4", UNSEEDED,
        ] {
            let (body, _) = crate::test_support::send_capturing(
                &adapter,
                &captured,
                crate::test_support::plain_request(model),
            )
            .await
            .unwrap_or_else(|e| panic!("{model}: {e}"));
            assert_eq!(
                body,
                json!({
                    "model": model,
                    "messages": [{"role": "user", "content": "Hello"}],
                    "max_tokens": 1000,
                    "stream": false,
                    "temperature": 0.7,
                    "top_p": 1.0,
                }),
                "{model}"
            );
        }
    }

    /// Owner ruling 3 (plan 65-11): the 2026-12-09 effort probe (`65-EFFORT-PROBE.md`) measured
    /// the levels through the top-level `reasoning_effort` field, so that is the declared wire.
    #[test]
    fn zai_declares_the_top_level_effort_wire() {
        let adapter = ZaiAdapter::new(ZaiConfig::new(
            "k".to_string(),
            ZAI_DEFAULT_MODEL.to_string(),
        ))
        .unwrap();
        assert_eq!(
            adapter.engine.request_parameters().reasoning,
            ReasoningWire::TopLevelEffort
        );
    }

    /// A seeded level on a seeded model reaches the wire exactly, in `reasoning_effort` only
    /// (the probe never exercised `thinking.effort`), and `Auto` is the default call: nothing is
    /// added to the body. Per model, the levels are the ones the transcript accepted.
    #[tokio::test]
    async fn zai_seeded_levels_reach_the_wire_exactly_per_model() {
        use crate::reasoning::{
            REASONING_EFFECTIVE_METADATA_KEY, REASONING_REQUESTED_METADATA_KEY,
        };
        use crate::test_support::{plain_request, send_capturing};
        use paladin_ports::output::llm_port::ReasoningEffort::{
            Auto, High, Low, Max, Medium, Minimal, XHigh,
        };

        let mut server = crate::compat::test_support::server().await;
        let captured = crate::compat::test_support::mock_completion(&mut server).await;
        let adapter = ZaiAdapter::new(knob_config(&server.url(), ZAI_DEFAULT_MODEL)).unwrap();

        let cases: [(&str, &[ReasoningEffort]); 5] = [
            ("glm-5.4", &[Low, High, Max]),
            ("glm-5.3", &[Low, High, Max]),
            ("glm-5.2", &[Minimal, Low, Medium, High, XHigh, Max]),
            ("glm-5.1", &[Minimal, Low, Medium, High, XHigh, Max]),
            ("glm-5", &[Minimal, Low, Medium, High, XHigh, Max]),
        ];
        for (model, levels) in cases {
            for level in levels {
                let (body, response) = send_capturing(
                    &adapter,
                    &captured,
                    plain_request(model).with_reasoning(*level),
                )
                .await
                .unwrap_or_else(|e| panic!("{model}/{level}: {e}"));
                assert_eq!(
                    body["reasoning_effort"],
                    level.to_string(),
                    "{model}: {body}"
                );
                for other in ["thinking", "enable_thinking", "thinking_budget"] {
                    assert!(body.get(other).is_none(), "{model}: {other} in {body}");
                }
                assert_eq!(
                    response.metadata[REASONING_REQUESTED_METADATA_KEY],
                    level.to_string()
                );
                assert_eq!(
                    response.metadata[REASONING_EFFECTIVE_METADATA_KEY],
                    level.to_string()
                );
            }
            // Auto: the probe's default call (and `thinking: enabled`) was accepted; the top-level
            // wire sends nothing for it, so the body is the unset body.
            let (body, response) = send_capturing(
                &adapter,
                &captured,
                plain_request(model).with_reasoning(Auto),
            )
            .await
            .unwrap_or_else(|e| panic!("{model}/auto: {e}"));
            assert!(body.get("reasoning_effort").is_none(), "{model}: {body}");
            assert!(body.get("thinking").is_none(), "{model}: {body}");
            assert_eq!(response.metadata[REASONING_EFFECTIVE_METADATA_KEY], "auto");
        }
    }

    /// Every effort the transcript did not accept is refused before any HTTP call: the levels a
    /// model rejected (`minimal`, `medium` and `xhigh` on `glm-5.3` and `glm-5.4`, whose vendor
    /// text says the model always thinks), `off` on every model (`reasoning_effort: "none"` was
    /// never probed, owner ruling 3), a budget (no budget field), and any level on a model the
    /// probe did not seed. `check_reasoning` pre-judges the same verdict.
    #[tokio::test]
    async fn zai_refuses_what_the_probe_did_not_evidence_before_any_http_call() {
        use crate::compat::test_support::agreed_verdict;
        use crate::test_support::{plain_request, send_capturing};
        use paladin_ports::output::llm_port::ReasoningEffort::{
            Budget, High, Medium, Minimal, Off, XHigh,
        };

        let mut server = Server::new_async().await;
        let mock = server
            .mock("POST", "/chat/completions")
            .with_status(200)
            .with_body("{}")
            .expect(0)
            .create_async()
            .await;
        let adapter = ZaiAdapter::new(knob_config(&server.url(), ZAI_DEFAULT_MODEL)).unwrap();
        let captured = std::sync::Arc::new(std::sync::Mutex::new(None));

        let refused: [(&str, &[ReasoningEffort]); 7] = [
            ("glm-5.4", &[Minimal, Medium, XHigh, Off, Budget(512)]),
            ("glm-5.3", &[Minimal, Medium, XHigh, Off, Budget(512)]),
            ("glm-5.2", &[Off, Budget(512)]),
            ("glm-5.1", &[Off, Budget(512)]),
            ("glm-5", &[Off, Budget(512)]),
            (UNSEEDED, &[High, Off, Budget(512)]),
            ("glm-4.7", &[High]),
        ];
        for (model, efforts) in refused {
            for effort in efforts {
                let error = send_capturing(
                    &adapter,
                    &captured,
                    plain_request(model).with_reasoning(*effort),
                )
                .await
                .expect_err("an effort the probe did not accept is refused");
                assert!(
                    matches!(error, LlmError::UnsupportedParameter { .. }),
                    "{model}/{effort}: {error:?}"
                );
                let reason = agreed_verdict(&adapter, model, Some(*effort), None)
                    .await
                    .unwrap_or_else(|| panic!("{model}/{effort}: check_reasoning must refuse"));
                assert!(!reason.is_empty(), "{model}/{effort}");
            }
        }
        mock.assert_async().await;

        // An accepted level is not refused by the pre-judging path (the verdict path does send a
        // request here, so the mock must now answer one).
        let mut server = crate::compat::test_support::server().await;
        let _captured = crate::compat::test_support::mock_completion(&mut server).await;
        let adapter = ZaiAdapter::new(knob_config(&server.url(), ZAI_DEFAULT_MODEL)).unwrap();
        assert_eq!(
            agreed_verdict(&adapter, "glm-5.4", Some(High), None).await,
            None
        );
        assert_eq!(
            agreed_verdict(&adapter, ZAI_DEFAULT_MODEL, None, None).await,
            None
        );
    }
}
