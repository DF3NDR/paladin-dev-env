//! Live vendor smoke harness -- all ten providers, credential-gated (Phase 17 UAT test 4,
//! widened by Phase 50 PARITY-07).
//!
//! One table-driven harness ([`PROVIDERS`]) covers OpenAI, Anthropic, DeepSeek, Kimi
//! (Moonshot), Qwen (DashScope), Grok (xAI), Gemini, Z.ai (GLM), Ollama and the generic
//! OpenAI-compatible adapter. Every provider is behind the same credential gate:
//!
//! | Provider          | Runs only when                                          |
//! |-------------------|---------------------------------------------------------|
//! | OpenAI            | `OPENAI_API_KEY`                                        |
//! | Anthropic         | `ANTHROPIC_API_KEY`                                     |
//! | DeepSeek          | `DEEPSEEK_API_KEY`                                      |
//! | Kimi              | `MOONSHOT_API_KEY`                                      |
//! | Qwen              | `DASHSCOPE_API_KEY`                                     |
//! | Grok              | `XAI_API_KEY`                                           |
//! | Gemini            | `GEMINI_API_KEY`                                        |
//! | Z.ai              | `ZAI_API_KEY`                                           |
//! | Ollama            | `OLLAMA_BASE_URL` (a local daemon has no key)           |
//! | OpenAI-compatible | `OPENAI_COMPATIBLE_API_KEY` and `OPENAI_COMPATIBLE_BASE_URL` |
//!
//! A provider whose credential is absent is printed as `SKIPPED (<VAR> not set)` and is never
//! counted as a pass. A run in which no provider was configured exits non-zero with
//! `no provider was configured -- nothing was tested`: a harness that exits 0 having tested
//! nothing is the vacuous pass this file exists to refuse (the Snyk lesson recorded in
//! `.github/instructions/security.instructions.md`).
//!
//! # Smoke mode (no flag)
//!
//! Two probes per configured provider, kept from the original harness:
//!   1. `get_available_models()` returns from the LIVE-FETCH path, not the curated fallback,
//!      and the adapter's default model ID exists in that live list. `available_models()`
//!      swallows every failure and silently returns the curated `*_FALLBACK_MODELS` constant,
//!      so a non-empty result is NOT evidence the network path worked; this harness
//!      discriminates by comparing the result against that exact constant. Anthropic and
//!      DeepSeek have no live fetch (their adapters return a static list), so that half is
//!      reported `NOT APPLICABLE` and is not counted as a pass.
//!   2. `generate()` completes a real call using the framework's DEFAULT prompt parameters
//!      (`PromptParameters::default()`). A `generate()` that returns `Err`, or `Ok` with empty
//!      content or zero total tokens, is a FAIL -- a 200 carrying nothing is the vacuous pass
//!      this harness refuses.
//!
//! Exits non-zero if any configured provider fails a probe.
//!
//! # Probe mode (`--probe`)
//!
//! Per configured provider and candidate model, one raw-wire call per planned probe (sampling
//! parameters, output caps, JSON modes, stop sequences), recorded as a markdown transcript of
//! statuses, finish reasons and numbers. Stop sequences are probed at four counts -- 1, 2, 4 and
//! 5 -- so a vendor's prose limit and its schema limit can be told apart one step either side of
//! each documented threshold. The two- and four-stop probes end their stop array with `END`, the
//! word their prompt elicits, and record `stop honoured`, `stop ignored` or `stop inconclusive`
//! from the reply text without ever printing it. `--probe --dry-run` lists the plan with no
//! network access and no credential read.
//!
//! # Usage mode (`--usage`)
//!
//! One reasoning-eliciting call per candidate model per configured provider, over the raw vendor
//! wire (not the adapters), recording how the vendor's `usage` object relates reasoning tokens
//! to `completion_tokens` and to its own total (Phase 50 gap G-50-5a). Each row carries numbers
//! only -- prompt, completion, reasoning, vendor total and a few extras (cached, cache-write,
//! tool-use prompt, Grok's `cost_in_usd_ticks` and `num_sources_used`) -- plus one verdict derived
//! from that arithmetic:
//!
//! | Verdict                                              | Meaning                                    |
//! |------------------------------------------------------|--------------------------------------------|
//! | `reasoning inside completion`                        | total = prompt + completion, reasoning > 0 |
//! | `reasoning beside completion`                        | total = prompt + completion + reasoning    |
//! | `indeterminate (no reasoning reported)`              | reasoning absent or 0, total agrees        |
//! | `no vendor total`                                    | Anthropic (or a body with no total)        |
//! | `other (total - (prompt + completion) = <n>)`        | anything else, signed                      |
//! | `not measured (<reason>)`                            | no usable response                         |
//!
//! Response content is never printed. `--usage --dry-run` lists the planned calls without network
//! access or credentials.
//!
//! # Effort mode (`--effort`)
//!
//! The Phase 51 reasoning-effort probe (D-01): for each `--models` candidate of each configured
//! provider, calls over the raw vendor wire (not the adapters) that send every
//! `ReasoningEffort` level through each candidate wire form of that vendor, the off and auto
//! forms, one out-of-vocabulary value per form, and one `high` + `temperature: 0.5` call. Every
//! call carries an output cap of [`EFFORT_MAX_TOKENS`] tokens and the [`PROBE_TIMEOUT_SECS`] s
//! client timeout. Each printed row is numbers and a verdict only -- form, value, HTTP status,
//! finish reason, reasoning tokens, completion tokens, elapsed milliseconds -- and a rejected
//! call's body passes the redact-then-bound excerpt first. Response content is never printed.
//! Only the ids passed with `--models` are probed (no curated defaults), so the spend is exactly
//! the confirmed candidate set. `--effort --dry-run` prints the plan with no network access and no
//! credential read.
//!
//! # Effort smoke (`--effort-smoke`)
//!
//! The adapter-path companion of `--effort` (REASON-03): per `--models` candidate, two requests
//! through the shipped adapter (`*Config::from_env()`, `generate`) with
//! `LlmRequest::with_reasoning` at the lowest and the highest level the adapter's own
//! `model_profile(model).effort` admits, honouring optional `--max-tokens N` and
//! `--timeout-seconds S` on the config. A model whose profile admits no level sends nothing and
//! the row says why. Each row prints the outcome (`Ok`, or the `UnsupportedParameter` reason),
//! finish reason, reasoning tokens and the `paladin.reasoning_requested` /
//! `paladin.reasoning_effective` metadata values -- never response content.
//!
//! # Responses mode (`--responses`)
//!
//! The Phase 66 probe of the OpenAI Responses wire (ADR-0061, RESP-09), over the raw wire and not
//! the adapter. Per `--models openai=<id>[,<id>...]` candidate it plans probe items P-01 to P-19:
//! output caps and their floor, the effort sweep, `reasoning.summary` levels, sampling fields,
//! JSON modes, an image part, usage on an `incomplete` response, one long streamed call, the same
//! id on the chat endpoint and, when asked for, a client-side abort, an idempotency key and
//! `background`. The harness proposes no model id of its own; `--control-model <id>` adds a cheap
//! already-seeded model for the endpoint-level items.
//!
//! Every `/responses` body carries `store: false` and never `previous_response_id`,
//! `conversation`, `tools` or `tool_choice` (`background` appears only on the optional P-19
//! call). Each printed row is numbers and verdicts only -- HTTP status, `status`, the served
//! model, output item types, usage fields, lengths and elapsed milliseconds -- never output text,
//! reasoning summary text or an `encrypted_content` value, and a non-2xx body passes the
//! redact-then-bound excerpt first.
//!
//! `--responses --dry-run` prints every planned call (item, model, delivery, endpoint, output
//! cap), the count per item and the total, with no network access and no credential read. A live
//! run needs `--max-calls <n>` and refuses to send anything when the plan has more calls than
//! that, naming both numbers; a plan of exactly `<n>` runs. `--long-call-cap <n>` adds the one
//! long streamed call (P-13), `--optional P-14,P-17,P-19` the optional items, `--timeout-seconds`
//! sets the per-call client timeout (default [`RESPONSES_PROBE_TIMEOUT_SECS`], independent of
//! [`PROBE_TIMEOUT_SECS`]).
//!
//! ```text
//! cargo run -p paladin-llm --example live_vendor_smoke \
//!   --features openai,anthropic,deepseek,kimi,qwen,grok,ollama,gemini,zai,openai-compatible \
//!   -- --responses --dry-run --models openai=<id>[,<id>...]
//! ```
//!
//! # Run commands
//!
//! ```text
//! cargo run -p paladin-llm --example live_vendor_smoke \
//!   --features openai,anthropic,deepseek,kimi,qwen,grok,ollama,gemini,zai,openai-compatible
//! ```
//!
//! Nothing here runs in CI: it needs real vendor credentials and reaches real vendor hosts.
//! Never prints a credential -- every error printed here is an `LlmError`, which the engine
//! has already routed through its redact-then-bound diagnostic excerpt.

use paladin_core::platform::container::prompt::{PromptItem, PromptType, UserPrompt};
use paladin_core::platform::container::reasoning::{
    REASONING_EFFECTIVE_METADATA_KEY, REASONING_REQUESTED_METADATA_KEY,
};
use paladin_llm::anthropic::adapter::ANTHROPIC_DEFAULT_MODEL;
use paladin_llm::anthropic::{AnthropicAdapter, AnthropicConfig};
use paladin_llm::deepseek::adapter::DEEPSEEK_DEFAULT_MODEL;
use paladin_llm::deepseek::{DeepSeekAdapter, DeepSeekConfig};
use paladin_llm::gemini::adapter::{
    GEMINI_DEFAULT_BASE_URL, GEMINI_DEFAULT_MODEL, GEMINI_FALLBACK_MODELS,
};
use paladin_llm::gemini::{GeminiAdapter, GeminiConfig};
use paladin_llm::grok::adapter::{GROK_DEFAULT_BASE_URL, GROK_DEFAULT_MODEL, GROK_FALLBACK_MODELS};
use paladin_llm::grok::{GrokAdapter, GrokConfig};
use paladin_llm::kimi::adapter::{KIMI_DEFAULT_BASE_URL, KIMI_DEFAULT_MODEL, KIMI_FALLBACK_MODELS};
use paladin_llm::kimi::{KimiAdapter, KimiConfig};
use paladin_llm::ollama::adapter::OLLAMA_PLACEHOLDER_API_KEY;
use paladin_llm::ollama::adapter::{
    OLLAMA_DEFAULT_BASE_URL, OLLAMA_DEFAULT_MODEL, OLLAMA_FALLBACK_MODELS,
};
use paladin_llm::ollama::{OllamaAdapter, OllamaConfig};
use paladin_llm::openai::adapter::{OPENAI_DEFAULT_BASE_URL, OPENAI_DEFAULT_MODEL};
use paladin_llm::openai::{OpenAIAdapter, OpenAIConfig};
use paladin_llm::openai_compatible::{OpenAiCompatibleAdapter, OpenAiCompatibleConfig};
use paladin_llm::qwen::adapter::{QWEN_DEFAULT_BASE_URL, QWEN_DEFAULT_MODEL, QWEN_FALLBACK_MODELS};
use paladin_llm::qwen::{QwenAdapter, QwenConfig};
use paladin_llm::redaction::diagnostic_excerpt;
use paladin_llm::zai::adapter::{ZAI_DEFAULT_BASE_URL, ZAI_DEFAULT_MODEL, ZAI_FALLBACK_MODELS};
use paladin_llm::zai::{ZaiAdapter, ZaiConfig};
use paladin_ports::output::llm_port::{
    FinishReason, LlmError, LlmPort, LlmRequest, ReasoningEffort,
};
use paladin_ports::output::model_profile::{EffortSupport, ModelProfile};
use serde_json::{Value, json};
use std::fmt::Write as _;
use std::time::{Duration, Instant};

/// Minimal `log::Log` implementation, no dependency (17-22, G-17-4d).
///
/// With no logger installed, the `log` facade silently discards every record. Fixed at
/// `LevelFilter::Warn` rather than parsing `RUST_LOG`: hand-rolling a level-string parser with
/// no dependency would add complexity this harness does not need.
struct StderrLogger;

impl log::Log for StderrLogger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::Level::Warn
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            eprintln!("[{}] {}", record.level(), record.args());
        }
    }

    fn flush(&self) {}
}

/// The request/response shape a provider speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wire {
    /// OpenAI `POST {base}/chat/completions`.
    OpenAiChat,
    /// Anthropic `POST {base}/messages`.
    AnthropicMessages,
    /// Gemini `POST {base}/models/{model}:generateContent`.
    GeminiGenerate,
}

impl Wire {
    /// Chat endpoint path template, shown in the run output.
    fn chat_path(self) -> &'static str {
        match self {
            Wire::OpenAiChat => "/chat/completions",
            Wire::AnthropicMessages => "/messages",
            Wire::GeminiGenerate => "/models/{model}:generateContent",
        }
    }
}

/// How a provider's credential travels. Always a header, never a URL query string.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Auth {
    /// `Authorization: Bearer <key>`.
    Bearer,
    /// `x-api-key: <key>` plus `anthropic-version`.
    XApiKey,
    /// `x-goog-api-key: <key>`.
    GoogApiKey,
}

impl Auth {
    /// The header NAME only; a header value is never printed.
    fn header_name(self) -> &'static str {
        match self {
            Auth::Bearer => "Authorization",
            Auth::XApiKey => "x-api-key",
            Auth::GoogApiKey => "x-goog-api-key",
        }
    }
}

/// An adapter built from the environment, plus what the run needs to report about it.
struct Built {
    port: Box<dyn LlmPort>,
    /// The credential, held only to authenticate probe requests and to redact it from any body
    /// printed. Never printed, never `Debug`-formatted (this type does not derive `Debug`).
    api_key: String,
    /// The base URL the run ACTUALLY used, read back off the resolved config -- NOT the
    /// `*_DEFAULT_BASE_URL` constant. A `*_BASE_URL` override changes what goes on the wire.
    base_url: String,
    model: String,
}

/// One row of the provider table.
struct ProviderSpec {
    name: &'static str,
    /// Every variable that must be set for the provider to run. The first unset one is named in
    /// the `SKIPPED` line.
    cred_vars: &'static [&'static str],
    /// The shipped base URL, `None` when the operator must supply one (no defensible default).
    default_base_url: Option<&'static str>,
    default_model: &'static str,
    /// The curated list: the adapter's `*_FALLBACK_MODELS`, or its static model list.
    curated_models: &'static [&'static str],
    /// True when `get_available_models()` performs a live fetch that can be told apart from the
    /// curated list; false when the adapter returns a static list.
    live_model_list: bool,
    wire: Wire,
    auth: Auth,
    /// The adapter's declared `temperature_range`, `None` when the operator declares it.
    temperature_range: Option<(f32, f32)>,
    /// The output-cap field name on the OpenAI-chat wire (`max_completion_tokens` for OpenAI,
    /// whose newer models reject `max_tokens`). Unused on the other two wires, which have one.
    cap_field: &'static str,
    /// A request-body extra applied to every acceptance probe of this provider (A3-50-04:
    /// Moonshot `thinking` disabled, because the model's default reasoning ran 492 s on a
    /// one-line question). Printed beside every call it was used on.
    acceptance_extras: Option<&'static str>,
    build: fn() -> Result<Built, String>,
}

/// Anthropic's static model list (mirrors `AnthropicAdapter::get_available_models`, which returns
/// its seeded table, in table order). The adapter's default model comes first, built from its own
/// constant rather than restated; the other ids are the seeded rows added by Phase 50.1. The unit
/// test `the_static_model_lists_match_the_adapters` fails if the table and this list drift apart.
const ANTHROPIC_MODELS: &[&str] = &[
    ANTHROPIC_DEFAULT_MODEL,
    "claude-opus-4-8",
    "claude-fable-5-1",
    "claude-fable-5",
    "claude-opus-5-5",
    "claude-opus-5",
    "claude-sonnet-5-5",
    "claude-sonnet-5",
    "claude-opus-4-7",
    "claude-opus-4-6",
    "claude-sonnet-4-6",
];

/// DeepSeek's static model list (mirrors `DeepSeekAdapter::get_available_models`, which returns
/// its seeded table, in table order). Default model first, for the same reason as
/// [`ANTHROPIC_MODELS`], and guarded by the same unit test.
const DEEPSEEK_MODELS: &[&str] = &[DEEPSEEK_DEFAULT_MODEL, "deepseek-v4-pro"];

// The harness's OpenAI candidate is `OPENAI_DEFAULT_MODEL`, the adapter's own default (the
// first seeded OpenAI model, and the one whose rejection of the old `max_tokens` key went
// unnoticed while the plain smoke drove `gpt-4o-mini`, G-50-5b). Pass others with
// `--models openai=<id>`; `gpt-4o-mini` stays reachable that way.

/// Build an adapter whose config exposes `base_url` and `model` and whose `new` returns
/// `Result<_, LlmError>`.
macro_rules! build_fn {
    ($name:ident, $config:ty, $adapter:ty) => {
        fn $name() -> Result<Built, String> {
            let cfg = <$config>::from_env()?;
            let (api_key, base_url, model) =
                (cfg.api_key.clone(), cfg.base_url.clone(), cfg.model.clone());
            let adapter = <$adapter>::new(cfg).map_err(|e| e.to_string())?;
            Ok(Built {
                port: Box::new(adapter),
                api_key,
                base_url,
                model,
            })
        }
    };
}

build_fn!(build_anthropic, AnthropicConfig, AnthropicAdapter);
build_fn!(build_deepseek, DeepSeekConfig, DeepSeekAdapter);
build_fn!(build_kimi, KimiConfig, KimiAdapter);
build_fn!(build_qwen, QwenConfig, QwenAdapter);
build_fn!(build_grok, GrokConfig, GrokAdapter);
build_fn!(build_gemini, GeminiConfig, GeminiAdapter);
build_fn!(build_zai, ZaiConfig, ZaiAdapter);
build_fn!(
    build_openai_compatible,
    OpenAiCompatibleConfig,
    OpenAiCompatibleAdapter
);

fn build_openai() -> Result<Built, String> {
    let cfg = OpenAIConfig::from_env()?;
    let (api_key, base_url) = (cfg.api_key.clone(), cfg.base_url.clone());
    let adapter = OpenAIAdapter::new(cfg)?;
    Ok(Built {
        port: Box::new(adapter),
        api_key,
        base_url,
        model: OPENAI_DEFAULT_MODEL.to_string(),
    })
}

fn build_ollama() -> Result<Built, String> {
    let cfg = OllamaConfig::from_env()?;
    let (base_url, model) = (cfg.base_url.clone(), cfg.model.clone());
    let adapter = OllamaAdapter::new(cfg).map_err(|e| e.to_string())?;
    // A local daemon has no key; the adapter itself sends this fixed placeholder.
    Ok(Built {
        port: Box::new(adapter),
        api_key: OLLAMA_PLACEHOLDER_API_KEY.to_string(),
        base_url,
        model,
    })
}

/// The ten providers. Order is the order of the run output.
const PROVIDERS: [ProviderSpec; 10] = [
    ProviderSpec {
        name: "OpenAI",
        cred_vars: &["OPENAI_API_KEY"],
        default_base_url: Some(OPENAI_DEFAULT_BASE_URL),
        default_model: OPENAI_DEFAULT_MODEL,
        curated_models: &[],
        live_model_list: true,
        wire: Wire::OpenAiChat,
        auth: Auth::Bearer,
        temperature_range: Some((0.0, 1.0)),
        cap_field: "max_completion_tokens",
        acceptance_extras: None,
        build: build_openai,
    },
    ProviderSpec {
        name: "Anthropic",
        cred_vars: &["ANTHROPIC_API_KEY"],
        default_base_url: Some("https://api.anthropic.com/v1"),
        default_model: ANTHROPIC_DEFAULT_MODEL,
        curated_models: ANTHROPIC_MODELS,
        live_model_list: false,
        wire: Wire::AnthropicMessages,
        auth: Auth::XApiKey,
        temperature_range: Some((0.0, 1.0)),
        cap_field: "max_tokens",
        acceptance_extras: None,
        build: build_anthropic,
    },
    ProviderSpec {
        name: "DeepSeek",
        cred_vars: &["DEEPSEEK_API_KEY"],
        default_base_url: Some("https://api.deepseek.com/v1"),
        default_model: DEEPSEEK_DEFAULT_MODEL,
        curated_models: DEEPSEEK_MODELS,
        live_model_list: false,
        wire: Wire::OpenAiChat,
        auth: Auth::Bearer,
        temperature_range: Some((0.0, 2.0)),
        cap_field: "max_tokens",
        acceptance_extras: None,
        build: build_deepseek,
    },
    ProviderSpec {
        name: "Kimi",
        cred_vars: &["MOONSHOT_API_KEY"],
        default_base_url: Some(KIMI_DEFAULT_BASE_URL),
        default_model: KIMI_DEFAULT_MODEL,
        curated_models: KIMI_FALLBACK_MODELS,
        live_model_list: true,
        wire: Wire::OpenAiChat,
        auth: Auth::Bearer,
        // Mirrors the adapter: ADR-0004's framework default span, no vendor claim. The next
        // probe measures the span's ends and middle (thinking on and off).
        temperature_range: Some((0.0, 1.0)),
        cap_field: "max_tokens",
        acceptance_extras: Some(r#"{"thinking":{"type":"disabled"}}"#),
        build: build_kimi,
    },
    ProviderSpec {
        name: "Qwen",
        cred_vars: &["DASHSCOPE_API_KEY"],
        default_base_url: Some(QWEN_DEFAULT_BASE_URL),
        default_model: QWEN_DEFAULT_MODEL,
        curated_models: QWEN_FALLBACK_MODELS,
        live_model_list: true,
        wire: Wire::OpenAiChat,
        auth: Auth::Bearer,
        temperature_range: Some((0.0, 1.99)),
        cap_field: "max_tokens",
        acceptance_extras: None,
        build: build_qwen,
    },
    ProviderSpec {
        name: "Grok",
        cred_vars: &["XAI_API_KEY"],
        default_base_url: Some(GROK_DEFAULT_BASE_URL),
        default_model: GROK_DEFAULT_MODEL,
        curated_models: GROK_FALLBACK_MODELS,
        live_model_list: true,
        wire: Wire::OpenAiChat,
        auth: Auth::Bearer,
        temperature_range: Some((0.0, 2.0)),
        cap_field: "max_tokens",
        acceptance_extras: None,
        build: build_grok,
    },
    ProviderSpec {
        name: "Gemini",
        cred_vars: &["GEMINI_API_KEY"],
        default_base_url: Some(GEMINI_DEFAULT_BASE_URL),
        default_model: GEMINI_DEFAULT_MODEL,
        curated_models: GEMINI_FALLBACK_MODELS,
        live_model_list: true,
        wire: Wire::GeminiGenerate,
        auth: Auth::GoogApiKey,
        temperature_range: Some((0.0, 2.0)),
        cap_field: "max_tokens",
        acceptance_extras: None,
        build: build_gemini,
    },
    ProviderSpec {
        name: "Z.ai",
        cred_vars: &["ZAI_API_KEY"],
        default_base_url: Some(ZAI_DEFAULT_BASE_URL),
        default_model: ZAI_DEFAULT_MODEL,
        curated_models: ZAI_FALLBACK_MODELS,
        // docs.z.ai documents no models-listing endpoint (the API-reference index has no
        // `/models` page), so the adapter's answer is the curated list and a live fetch cannot be
        // told apart from it. The half is reported NOT APPLICABLE rather than risk a vacuous
        // pass; the first operator run may show a listing exists, and this flips to `true` then.
        live_model_list: false,
        wire: Wire::OpenAiChat,
        auth: Auth::Bearer,
        // Vendor-documented inclusive [0.0, 1.0] (docs.z.ai chat-completion `temperature`), not
        // live-measured -- the next probe measures the span's ends and middle.
        temperature_range: Some((0.0, 1.0)),
        cap_field: "max_tokens",
        acceptance_extras: None,
        build: build_zai,
    },
    ProviderSpec {
        name: "Ollama",
        cred_vars: &["OLLAMA_BASE_URL"],
        default_base_url: Some(OLLAMA_DEFAULT_BASE_URL),
        default_model: OLLAMA_DEFAULT_MODEL,
        curated_models: OLLAMA_FALLBACK_MODELS,
        live_model_list: true,
        wire: Wire::OpenAiChat,
        auth: Auth::Bearer,
        temperature_range: Some((0.0, 2.0)),
        cap_field: "max_tokens",
        acceptance_extras: None,
        build: build_ollama,
    },
    ProviderSpec {
        name: "OpenAI-compatible",
        cred_vars: &["OPENAI_COMPATIBLE_API_KEY", "OPENAI_COMPATIBLE_BASE_URL"],
        default_base_url: None,
        default_model: "<OPENAI_COMPATIBLE_MODEL>",
        curated_models: &[],
        live_model_list: true,
        wire: Wire::OpenAiChat,
        auth: Auth::Bearer,
        temperature_range: None,
        cap_field: "max_tokens",
        acceptance_extras: None,
        build: build_openai_compatible,
    },
];

/// The first of `spec`'s credential variables that `lookup` reports unset or empty, or `None`
/// when the provider is configured.
fn missing_credential(
    spec: &ProviderSpec,
    lookup: &dyn Fn(&str) -> Option<String>,
) -> Option<&'static str> {
    spec.cred_vars
        .iter()
        .copied()
        .find(|var| lookup(var).is_none_or(|v| v.trim().is_empty()))
}

/// Process exit code for a smoke run: non-zero when nothing was configured (the vacuous-pass
/// refusal) or when any configured provider failed.
fn smoke_exit_code(configured: usize, failures: usize) -> i32 {
    if configured == 0 || failures > 0 {
        1
    } else {
        0
    }
}

/// Outcome of the model-list half of a vendor probe.
struct Live {
    models: Vec<String>,
    /// True when the returned list is byte-identical to the curated fallback, i.e. the live
    /// fetch silently failed.
    is_fallback: bool,
    default_present: bool,
}

fn classify(models: Vec<String>, fallback: &[&str], default_model: &str) -> Live {
    let is_fallback = !fallback.is_empty()
        && models.len() == fallback.len()
        && models.iter().zip(fallback.iter()).all(|(m, f)| m == f);
    let default_present = models.iter().any(|m| m == default_model);
    Live {
        models,
        is_fallback,
        default_present,
    }
}

/// Outcome of the `generate()` half of a vendor probe.
struct GenerateOutcome {
    content_len: usize,
    prompt_tokens: u32,
    completion_tokens: u32,
    total_tokens: u32,
}

/// Call `generate()` on `port` with the framework's DEFAULT prompt parameters -- deliberately
/// built via `PromptItem::new(...)` rather than any explicit parameter override, so this probe
/// carries exactly the configuration `17-UAT.md` proved fails for Grok.
async fn probe_generate(port: &dyn LlmPort, model: &str) -> Result<GenerateOutcome, String> {
    let prompt = PromptItem::new(PromptType::User(UserPrompt {
        query: "ping".to_string(),
        context: None,
    }))
    .map_err(|e| format!("failed to construct prompt: {e}"))?;

    let request = LlmRequest::new(model.to_string(), prompt);

    match port.generate(request).await {
        Ok(response) => {
            if response.content.trim().is_empty() {
                return Err(
                    "generate() returned Ok with empty content -- vacuous pass refused".to_string(),
                );
            }
            if response.usage.total_tokens == 0 {
                return Err(format!(
                    "generate() returned Ok with zero total tokens (content {} chars) -- \
                     vacuous pass refused",
                    response.content.len()
                ));
            }
            Ok(GenerateOutcome {
                content_len: response.content.len(),
                prompt_tokens: response.usage.prompt_tokens,
                completion_tokens: response.usage.completion_tokens,
                total_tokens: response.usage.total_tokens,
            })
        }
        Err(e) => Err(e.to_string()),
    }
}

/// Result of the model-list probe for one provider.
enum ListResult {
    Pass(Live),
    Fail(String),
    /// The adapter has no live fetch to test. Reported, never counted as a pass.
    NotApplicable(&'static str),
}

/// Everything one configured provider's smoke run produced.
struct SmokeRun {
    base_url: String,
    model: String,
    list: ListResult,
    generate: Result<GenerateOutcome, String>,
}

async fn smoke_provider(spec: &ProviderSpec) -> Result<SmokeRun, String> {
    let built = (spec.build)()?;
    let list = if spec.live_model_list {
        match built.port.get_available_models().await {
            Err(e) => ListResult::Fail(format!("get_available_models failed: {e}")),
            Ok(models) => {
                let live = classify(models, spec.curated_models, &built.model);
                if live.models.is_empty() {
                    ListResult::Fail("get_available_models returned an empty list".to_string())
                } else if live.is_fallback {
                    ListResult::Fail(
                        "result is byte-identical to the curated fallback -- the live-fetch \
                         path was not exercised"
                            .to_string(),
                    )
                } else if !live.default_present {
                    ListResult::Fail(format!(
                        "default model `{}` is absent from the live list",
                        built.model
                    ))
                } else {
                    ListResult::Pass(live)
                }
            }
        }
    } else {
        ListResult::NotApplicable("the adapter returns a static list; there is no live fetch")
    };
    let generate = probe_generate(built.port.as_ref(), &built.model).await;
    Ok(SmokeRun {
        base_url: built.base_url,
        model: built.model,
        list,
        generate,
    })
}

/// Parsed options.
#[derive(Debug, Default, PartialEq, Eq)]
struct Options {
    /// `--probe`: measure what each vendor's models accept and report.
    probe: bool,
    /// `--usage`: send one reasoning-eliciting call per candidate model and record the usage
    /// arithmetic (numbers only).
    usage: bool,
    /// `--effort`: the Phase 51 raw-wire reasoning-effort probe (numbers and verdicts only).
    effort: bool,
    /// `--effort-smoke`: the adapter-path effort smoke (mutually exclusive with the other modes).
    effort_smoke: bool,
    /// `--max-tokens <n>` (`--effort-smoke` only): the adapter config's output budget.
    max_tokens: Option<u32>,
    /// `--timeout-seconds <s>` (`--effort-smoke` and `--responses` only): the adapter config's
    /// request timeout, or the per-call client timeout of a `--responses` run.
    timeout_seconds: Option<u64>,
    /// `--responses`: the Phase 66 raw-wire probe of the OpenAI Responses endpoint (numbers and
    /// verdicts only, `store: false` always).
    responses: bool,
    /// `--control-model <id>` (`--responses` only): a cheap, already-seeded model for the
    /// endpoint-level items.
    control_model: Option<String>,
    /// `--max-calls <n>` (`--responses` only): the call ceiling. Required for a live run.
    max_calls: Option<usize>,
    /// `--long-call-cap <n>` (`--responses` only): the output cap of the one long streamed call
    /// (P-13). Without it P-13 is left out of the plan.
    long_call_cap: Option<u32>,
    /// `--optional <list>` (`--responses` only): the optional items to add, drawn from
    /// [`RESPONSES_OPTIONAL_ITEMS`].
    optional: Vec<String>,
    /// `--abort-after-seconds <s>` (`--responses` only): the client-side abort of item P-14.
    abort_after_seconds: Option<u64>,
    /// `--dry-run`: print the probe plan, touching no network and reading no credential.
    dry_run: bool,
    /// `--models <provider>=<id>[,<id>...]` (repeatable): extra candidate models, keyed by the
    /// table's canonical provider name.
    models: Vec<(String, Vec<String>)>,
}

/// Parsed command line.
#[derive(Debug, PartialEq, Eq)]
enum Command {
    Help,
    Run(Options),
}

const USAGE: &str = "usage: live_vendor_smoke [--probe | --usage | --effort | --effort-smoke | --responses] [--dry-run] [--models <provider>=<id>[,<id>...]]... [--max-tokens <n>] [--timeout-seconds <s>] [--control-model <id>] [--max-calls <n>] [--long-call-cap <n>] [--optional <P-14,P-17,P-19>] [--abort-after-seconds <s>] [-h|--help]\n\
\n\
  (no flag)   credential-gated smoke probes over all ten providers\n\
  --probe     record, per configured provider, the live models listing and what each candidate\n\
              model accepts (sampling, stop sequences, output cap, JSON-object and JSON-schema\n\
              modes, usage fields, quota-shaped errors); stop sequences are probed at counts\n\
              1, 2, 4 and 5; prints a markdown transcript\n\
  --usage     send one reasoning-eliciting call per candidate model and record the usage\n\
              arithmetic, numbers only, with a containment verdict per model; excludes --probe\n\
  --effort    send, per --models candidate, the default call, every reasoning-effort level\n\
              through each candidate wire form of its vendor, the off and auto forms, one\n\
              invalid value per form and one high + temperature call, over the raw wire;\n\
              numbers and verdicts only (never response content), every call capped at 2048\n\
              output tokens; probes only the --models ids; excludes --probe and --usage\n\
  --effort-smoke\n\
              send, per --models candidate, two requests through the shipped adapter\n\
              (*Config::from_env(), generate) with LlmRequest::with_reasoning at the lowest and\n\
              the highest level the adapter's own model_profile admits; prints the outcome, finish\n\
              reason, reasoning tokens and the paladin.reasoning_* metadata values, never content;\n\
              excludes --probe, --usage and --effort\n\
  --responses send, per --models openai=<id> candidate, the Phase 66 probe items P-01 to P-19 over\n\
              the raw OpenAI Responses wire (store: false always); numbers and verdicts only, never\n\
              response content; needs --models openai=..., and --max-calls <n> unless --dry-run;\n\
              --dry-run prints every planned call and the call counts with no network access;\n\
              excludes --probe, --usage, --effort and --effort-smoke\n\
  --control-model <id>\n\
              with --responses: a cheap, already-seeded model for the endpoint-level items\n\
  --max-calls <n>\n\
              with --responses: the call ceiling; a plan above it sends nothing (required live)\n\
  --long-call-cap <n>\n\
              with --responses: output cap of the one long streamed call (P-13); absent leaves it out\n\
  --optional <list>\n\
              with --responses: comma list of optional items to add, from P-14, P-17, P-19\n\
  --abort-after-seconds <s>\n\
              with --responses: client-side abort of item P-14 (default 20)\n\
  --max-tokens <n>\n\
              with --effort-smoke: the adapter config's output budget (optional)\n\
  --timeout-seconds <s>\n\
              with --effort-smoke: the adapter config's request timeout (optional); with --responses:\n\
              the per-call client timeout (default 1800)\n\
  --dry-run   print the probe (or, with --usage, --effort or --effort-smoke, that mode's) plan for\n\
              all ten providers; no network access, no credential read\n\
  --models    extra candidate model ids for one provider (repeatable); needs --probe, --usage,\n\
              --effort, --effort-smoke, --responses or --dry-run\n\
\n\
providers: OpenAI, Anthropic, DeepSeek, Kimi, Qwen, Grok, Gemini, Z.ai, Ollama, OpenAI-compatible";

fn add_models(options: &mut Options, value: &str) -> Result<(), String> {
    let (provider, ids) = value
        .split_once('=')
        .ok_or_else(|| format!("`--models {value}` is not <provider>=<id>[,<id>...]"))?;
    let spec = PROVIDERS
        .iter()
        .find(|p| p.name.eq_ignore_ascii_case(provider))
        .ok_or_else(|| format!("`--models` names an unknown provider `{provider}`"))?;
    let mut parsed = Vec::new();
    for id in ids.split(',') {
        if !valid_model_id(id) {
            return Err(format!(
                "`--models` for {}: `{id}` is not a plausible model id",
                spec.name
            ));
        }
        parsed.push(id.to_string());
    }
    options.models.push((spec.name.to_string(), parsed));
    Ok(())
}

/// A positive integer flag value; anything else is an error naming the flag.
fn positive<T: std::str::FromStr + PartialEq + Default>(
    flag: &str,
    value: &str,
) -> Result<T, String> {
    value
        .parse::<T>()
        .ok()
        .filter(|n| *n != T::default())
        .ok_or_else(|| format!("`{flag}` needs a positive integer, got `{value}`"))
}

/// Parse the argument list (without the program name). Any argument the harness does not know is
/// an error naming it -- never a silent smoke run.
fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<Command, String> {
    let mut options = Options::default();
    let mut help = false;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        // The `--responses` value flags take `--flag value` or `--flag=value`.
        let (flag, inline) = match arg.split_once('=') {
            Some((name, value)) => (name, Some(value.to_string())),
            None => (arg.as_str(), None),
        };
        if RESPONSES_VALUE_FLAGS.contains(&flag) {
            let value = match inline {
                Some(value) => value,
                None => args
                    .next()
                    .ok_or_else(|| format!("`{flag}` needs a value"))?,
            };
            set_responses_flag(&mut options, flag, &value)?;
            continue;
        }
        if let Some(value) = arg.strip_prefix("--models=") {
            add_models(&mut options, value)?;
            continue;
        }
        if let Some(value) = arg.strip_prefix("--max-tokens=") {
            options.max_tokens = Some(positive("--max-tokens", value)?);
            continue;
        }
        if let Some(value) = arg.strip_prefix("--timeout-seconds=") {
            options.timeout_seconds = Some(positive("--timeout-seconds", value)?);
            continue;
        }
        match arg.as_str() {
            "-h" | "--help" => help = true,
            "--probe" => options.probe = true,
            "--usage" => options.usage = true,
            "--effort" => options.effort = true,
            "--effort-smoke" => options.effort_smoke = true,
            "--responses" => options.responses = true,
            "--dry-run" => options.dry_run = true,
            "--models" => {
                let value = args.next().ok_or_else(|| {
                    "`--models` needs a value of the form <provider>=<id>[,<id>...]".to_string()
                })?;
                add_models(&mut options, &value)?;
            }
            "--max-tokens" => {
                let value = args
                    .next()
                    .ok_or_else(|| "`--max-tokens` needs a positive integer".to_string())?;
                options.max_tokens = Some(positive("--max-tokens", &value)?);
            }
            "--timeout-seconds" => {
                let value = args
                    .next()
                    .ok_or_else(|| "`--timeout-seconds` needs a positive integer".to_string())?;
                options.timeout_seconds = Some(positive("--timeout-seconds", &value)?);
            }
            other => return Err(format!("unknown argument `{other}`")),
        }
    }
    if help {
        return Ok(Command::Help);
    }
    let modes: Vec<&str> = [
        (options.probe, "--probe"),
        (options.usage, "--usage"),
        (options.effort, "--effort"),
        (options.effort_smoke, "--effort-smoke"),
        (options.responses, "--responses"),
    ]
    .into_iter()
    .filter_map(|(set, flag)| set.then_some(flag))
    .collect();
    if let [first, second, ..] = modes.as_slice() {
        return Err(format!("`{first}` and `{second}` are mutually exclusive"));
    }
    if options.max_tokens.is_some() && !options.effort_smoke {
        return Err("`--max-tokens` has no effect without --effort-smoke".to_string());
    }
    if options.timeout_seconds.is_some() && !(options.effort_smoke || options.responses) {
        return Err(
            "`--timeout-seconds` has no effect without --effort-smoke or --responses".to_string(),
        );
    }
    if !options.models.is_empty() && modes.is_empty() && !options.dry_run {
        return Err(
            "`--models` has no effect without --probe, --usage, --effort, --effort-smoke, \
             --responses or --dry-run"
                .to_string(),
        );
    }
    validate_responses_options(&options)?;
    Ok(Command::Run(options))
}

fn print_header(spec: &ProviderSpec) {
    println!("\n=== {} ===", spec.name);
}

/// Print one configured provider's smoke result. Returns the number of failed probes and the
/// number of passed probes.
fn report_smoke(spec: &ProviderSpec, run: &SmokeRun) -> (usize, usize) {
    let (mut passed, mut failed) = (0usize, 0usize);
    println!(
        "  base_url      : {}{}",
        run.base_url,
        match spec.default_base_url {
            Some(d) if d != run.base_url => {
                format!("\n                  [OVERRIDE -- shipped default is {d}]")
            }
            _ => String::new(),
        }
    );
    println!(
        "  default model : {}{}",
        run.model,
        if run.model != spec.default_model && !spec.default_model.starts_with('<') {
            format!(
                "\n                  [OVERRIDE -- shipped default is {}]",
                spec.default_model
            )
        } else {
            String::new()
        }
    );
    println!(
        "  wire          : {} ({}), auth header {}",
        match spec.wire {
            Wire::OpenAiChat => "OpenAI chat",
            Wire::AnthropicMessages => "Anthropic messages",
            Wire::GeminiGenerate => "Gemini generateContent",
        },
        spec.wire.chat_path(),
        spec.auth.header_name()
    );
    match spec.temperature_range {
        Some((lo, hi)) => println!("  temperature   : declared range {lo}..{hi}"),
        None => println!("  temperature   : no declared range (operator-declared)"),
    }

    println!("  -- model list probe --");
    match &run.list {
        ListResult::Fail(e) => {
            println!("  RESULT        : FAIL -- {e}");
            failed += 1;
        }
        ListResult::NotApplicable(why) => {
            println!("  RESULT        : NOT APPLICABLE -- {why} (not counted as a pass)");
        }
        ListResult::Pass(live) => {
            println!("  models returned: {}", live.models.len());
            println!("  live fetch    : YES -- differs from the curated fallback");
            let mut sample: Vec<&str> = live.models.iter().map(String::as_str).collect();
            sample.sort_unstable();
            let shown: Vec<&str> = sample.iter().take(8).copied().collect();
            println!(
                "  sample        : {}{}",
                shown.join(", "),
                if sample.len() > 8 {
                    format!(", ... (+{} more)", sample.len() - 8)
                } else {
                    String::new()
                }
            );
            println!("  default model in live list: YES");
            println!("  RESULT        : PASS");
            passed += 1;
        }
    }

    println!("  -- generate() probe (default prompt parameters) --");
    match &run.generate {
        Err(e) => {
            println!("  RESULT        : FAIL -- {e}");
            failed += 1;
        }
        Ok(g) => {
            println!(
                "  content       : {} chars; tokens prompt={} completion={} total={}",
                g.content_len, g.prompt_tokens, g.completion_tokens, g.total_tokens
            );
            println!("  RESULT        : PASS");
            passed += 1;
        }
    }
    (passed, failed)
}

async fn run_smoke() -> i32 {
    let lookup = |name: &str| std::env::var(name).ok();
    let (mut configured, mut skipped) = (0usize, 0usize);
    let (mut passed, mut failed) = (0usize, 0usize);

    for spec in PROVIDERS.iter() {
        print_header(spec);
        if let Some(var) = missing_credential(spec, &lookup) {
            println!("  SKIPPED ({var} not set)");
            skipped += 1;
            continue;
        }
        configured += 1;
        match smoke_provider(spec).await {
            Err(e) => {
                println!("  RESULT        : FAIL -- adapter could not be constructed: {e}");
                failed += 1;
            }
            Ok(run) => {
                let (p, f) = report_smoke(spec, &run);
                passed += p;
                failed += f;
            }
        }
    }

    println!("\n------------------------------------------");
    println!(
        "{configured} of {} providers configured ({skipped} not configured); \
         {passed} probes passed, {failed} failed",
        PROVIDERS.len()
    );
    if configured == 0 {
        eprintln!("no provider was configured -- nothing was tested");
    }
    smoke_exit_code(configured, failed)
}

// ---------------------------------------------------------------------------------------------
// Probe mode (`--probe`) and its offline plan (`--dry-run`)
// ---------------------------------------------------------------------------------------------

/// Per-call client timeout (A3-50-04).
const PROBE_TIMEOUT_SECS: u64 = 120;
/// Output cap carried by every acceptance probe (A3-50-04): bounds cost and reasoning time.
const PROBE_MAX_TOKENS: u64 = 256;
const PROBE_PROMPT: &str = "Reply with the single word: ping";
/// The prompt of the two- and four-stop probes. It elicits the word `END`, which is the LAST
/// element of each stop array, so a vendor that accepts extra stop words but honours only the
/// first leaves `END` in the reply (recorded as `ignored`) instead of looking like it accepted
/// them (65-RESEARCH Pitfall 7).
const STOP_PROBE_PROMPT: &str = "Reply with exactly these three words: ping END pong";
/// Output cap of a `--usage` call (A1-50-22): room for a reasoning model to think and answer,
/// bounded so a long default reasoning (Moonshot) cannot run away on the operator's bill.
const USAGE_MAX_TOKENS: u64 = 1024;
/// The `--usage` prompt: a small multi-step calculation a reasoning model reasons about.
const USAGE_PROMPT: &str =
    "What is 17 multiplied by 23? Work it out, then answer with the number only.";
/// Output cap of an `--effort` call (research Pitfall 15): bounds the spend of a `max` effort on
/// the operator's bill. A `length` finish is recorded as data, never an error.
const EFFORT_MAX_TOKENS: u64 = 2048;
/// The out-of-vocabulary effort value every form is probed with: a vendor that parses the field
/// rejects it, one that does not answers 2xx (research A4).
const EFFORT_INVALID_VALUE: &str = "bogus-effort-51";
/// The JSON-mode probes name JSON in the prompt: OpenAI-chat `json_object` mode refuses a prompt
/// that does not, and that refusal would be a prompt artefact rather than a capability finding.
const PROBE_JSON_PROMPT: &str = "Reply with a JSON object of the form {\"answer\": \"ping\"}.";

/// One call the probe makes per candidate model.
#[derive(Clone, Copy, Debug, PartialEq)]
enum ProbeKind {
    /// Default sampling parameters (plus the provider's acceptance extras).
    Default,
    /// Moonshot only: the model's default thinking, without the `thinking: disabled` extra.
    DefaultThinking,
    Temperature(f64),
    TopP,
    FrequencyPenalty,
    PresencePenalty,
    StopOne,
    /// Two stop words, `["ZQX1", "END"]`. The LAST word is the one [`STOP_PROBE_PROMPT`] elicits,
    /// so accept-but-ignore is detectable from the reply.
    StopTwo,
    /// Four stop words, `["ZQX1", "ZQX2", "ZQX3", "END"]`; the last is the elicited one, as for
    /// [`ProbeKind::StopTwo`]. Sits one step below z.ai's documented `maxItems: 4` boundary.
    StopFour,
    StopFive,
    MaxTokens,
    /// OpenAI only: the field newer models require in place of `max_tokens`.
    MaxCompletionTokens,
    JsonObject,
    JsonSchema,
    /// `--usage` only: the reasoning-eliciting arithmetic prompt under [`USAGE_MAX_TOKENS`], with
    /// no body extras and no sampling parameters.
    Usage,
    /// `--effort` only: the same prompt as [`ProbeKind::Usage`] under [`EFFORT_MAX_TOKENS`], with
    /// no acceptance extras; the effort fields are merged in by the caller.
    Effort,
}

/// A probe in the ordered per-model list.
struct PlannedProbe {
    kind: ProbeKind,
    label: String,
    /// Why the probe cannot be made on this provider's wire; such a probe is recorded, never run.
    not_applicable: Option<&'static str>,
}

fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

/// The four temperatures probed: the low end, the high end, `0.5`, and the next value just outside
/// the high end, so a seeded `Range` endpoint is measured rather than copied (ADR-0004 A4: Qwen's
/// half-open `[0, 2)`). Points that coincide (Kimi's fixed `1.0`) are merged, keeping every role.
fn temperature_points(range: Option<(f32, f32)>) -> Vec<(f64, String)> {
    let (lo, hi, adjective) = match range {
        Some((lo, hi)) => (lo, hi, "declared"),
        None => (0.0, 2.0, "assumed"),
    };
    let (lo, hi) = (round2(f64::from(lo)), round2(f64::from(hi)));
    let raw = [
        (lo, format!("{adjective} low end")),
        (hi, format!("{adjective} high end")),
        (0.5, "mid-range".to_string()),
        (round2(hi + 0.01), "just outside the high end".to_string()),
    ];
    let mut points: Vec<(f64, String)> = Vec::new();
    for (value, role) in raw {
        match points.iter_mut().find(|(p, _)| (*p - value).abs() < 1e-9) {
            Some((_, roles)) => {
                roles.push_str(" = ");
                roles.push_str(&role);
            }
            None => points.push((value, role)),
        }
    }
    points
}

/// The ordered probe list for `spec`, identical for every candidate model.
fn probe_plan(spec: &ProviderSpec) -> Vec<PlannedProbe> {
    let wire = spec.wire;
    let mut plan = vec![PlannedProbe {
        kind: ProbeKind::Default,
        label: "default parameters".to_string(),
        not_applicable: None,
    }];
    if spec.acceptance_extras.is_some() {
        plan.push(PlannedProbe {
            kind: ProbeKind::DefaultThinking,
            label: "default thinking (the thinking body extra is NOT applied)".to_string(),
            not_applicable: None,
        });
    }
    for (value, roles) in temperature_points(spec.temperature_range) {
        plan.push(PlannedProbe {
            kind: ProbeKind::Temperature(value),
            label: format!("temperature={value:.2} ({roles})"),
            not_applicable: None,
        });
    }
    let penalty_na = (wire != Wire::OpenAiChat).then_some("this wire has no such request field");
    plan.push(PlannedProbe {
        kind: ProbeKind::TopP,
        label: "top_p=0.5".to_string(),
        not_applicable: None,
    });
    plan.push(PlannedProbe {
        kind: ProbeKind::FrequencyPenalty,
        label: "frequency_penalty=0.5".to_string(),
        not_applicable: penalty_na,
    });
    plan.push(PlannedProbe {
        kind: ProbeKind::PresencePenalty,
        label: "presence_penalty=0.5".to_string(),
        not_applicable: penalty_na,
    });
    plan.push(PlannedProbe {
        kind: ProbeKind::StopOne,
        label: "stop sequences: 1".to_string(),
        not_applicable: None,
    });
    plan.push(PlannedProbe {
        kind: ProbeKind::StopTwo,
        label: "stop sequences: 2".to_string(),
        not_applicable: None,
    });
    plan.push(PlannedProbe {
        kind: ProbeKind::StopFour,
        label: "stop sequences: 4".to_string(),
        not_applicable: None,
    });
    plan.push(PlannedProbe {
        kind: ProbeKind::StopFive,
        label: "stop sequences: 5".to_string(),
        not_applicable: None,
    });
    plan.push(PlannedProbe {
        kind: ProbeKind::MaxTokens,
        label: "max_tokens=64".to_string(),
        not_applicable: None,
    });
    if wire == Wire::OpenAiChat && spec.cap_field == "max_completion_tokens" {
        plan.push(PlannedProbe {
            kind: ProbeKind::MaxCompletionTokens,
            label: "max_completion_tokens=64".to_string(),
            not_applicable: None,
        });
    }
    let json_na = (wire == Wire::AnthropicMessages).then_some("Anthropic has no JSON mode");
    let (object_field, schema_field) = match wire {
        Wire::GeminiGenerate => (
            "generationConfig.responseMimeType",
            "generationConfig.responseMimeType + responseSchema",
        ),
        _ => ("response_format json_object", "response_format json_schema"),
    };
    plan.push(PlannedProbe {
        kind: ProbeKind::JsonObject,
        label: format!("json_object mode ({object_field}; prompt names JSON)"),
        not_applicable: json_na,
    });
    plan.push(PlannedProbe {
        kind: ProbeKind::JsonSchema,
        label: format!("json_schema mode ({schema_field}; prompt names JSON)"),
        not_applicable: json_na,
    });
    plan
}

/// Set `value` at `path`, creating intermediate objects. A malformed body is left untouched
/// rather than panicking.
fn set_path(body: &mut Value, path: &[&str], value: Value) {
    let Some((last, parents)) = path.split_last() else {
        return;
    };
    let mut cursor = body;
    for key in parents {
        let Some(map) = cursor.as_object_mut() else {
            return;
        };
        cursor = map
            .entry((*key).to_string())
            .or_insert_with(|| Value::Object(Default::default()));
    }
    if let Some(map) = cursor.as_object_mut() {
        map.insert((*last).to_string(), value);
    }
}

fn remove_field(body: &mut Value, key: &str) {
    if let Some(map) = body.as_object_mut() {
        map.remove(key);
    }
}

/// The body extras applied to a probe of `kind`, if any. `DefaultThinking` is the one call made
/// without them.
fn extras_for(spec: &ProviderSpec, kind: ProbeKind) -> Option<&'static str> {
    // `--usage` sends no extras: Kimi's `thinking: disabled` would suppress the very tokens
    // being measured (A2-50-22).
    if matches!(
        kind,
        ProbeKind::DefaultThinking | ProbeKind::Usage | ProbeKind::Effort
    ) {
        None
    } else {
        spec.acceptance_extras
    }
}

/// The JSON body for one probe call. Every probe is bounded by [`PROBE_MAX_TOKENS`] unless it is
/// the probe of the cap itself, and varies exactly one thing from the baseline.
fn request_body(spec: &ProviderSpec, model: &str, kind: ProbeKind) -> Value {
    let prompt = match kind {
        ProbeKind::JsonObject | ProbeKind::JsonSchema => PROBE_JSON_PROMPT,
        ProbeKind::Usage | ProbeKind::Effort => USAGE_PROMPT,
        ProbeKind::StopTwo | ProbeKind::StopFour => STOP_PROBE_PROMPT,
        _ => PROBE_PROMPT,
    };
    let cap = match kind {
        ProbeKind::Usage => USAGE_MAX_TOKENS,
        ProbeKind::Effort => EFFORT_MAX_TOKENS,
        _ => PROBE_MAX_TOKENS,
    };
    let wire = spec.wire;
    let mut body = match wire {
        Wire::OpenAiChat => {
            let mut b = json!({
                "model": model,
                "messages": [{"role": "user", "content": prompt}],
            });
            set_path(&mut b, &[spec.cap_field], json!(cap));
            b
        }
        Wire::AnthropicMessages => json!({
            "model": model,
            "max_tokens": cap,
            "messages": [{"role": "user", "content": prompt}],
        }),
        Wire::GeminiGenerate => json!({
            "contents": [{"role": "user", "parts": [{"text": prompt}]}],
            "generationConfig": {"maxOutputTokens": cap},
        }),
    };
    let (temperature, top_p, stop, max_tokens): (&[&str], &[&str], &[&str], &[&str]) = match wire {
        Wire::OpenAiChat => (&["temperature"], &["top_p"], &["stop"], &["max_tokens"]),
        Wire::AnthropicMessages => (
            &["temperature"],
            &["top_p"],
            &["stop_sequences"],
            &["max_tokens"],
        ),
        Wire::GeminiGenerate => (
            &["generationConfig", "temperature"],
            &["generationConfig", "topP"],
            &["generationConfig", "stopSequences"],
            &["generationConfig", "maxOutputTokens"],
        ),
    };
    match kind {
        ProbeKind::Default | ProbeKind::DefaultThinking | ProbeKind::Usage | ProbeKind::Effort => {}
        ProbeKind::Temperature(value) => set_path(&mut body, temperature, json!(value)),
        ProbeKind::TopP => set_path(&mut body, top_p, json!(0.5)),
        ProbeKind::FrequencyPenalty => set_path(&mut body, &["frequency_penalty"], json!(0.5)),
        ProbeKind::PresencePenalty => set_path(&mut body, &["presence_penalty"], json!(0.5)),
        ProbeKind::StopOne => set_path(&mut body, stop, json!(["END"])),
        ProbeKind::StopTwo => set_path(&mut body, stop, json!(["ZQX1", "END"])),
        ProbeKind::StopFour => set_path(&mut body, stop, json!(["ZQX1", "ZQX2", "ZQX3", "END"])),
        ProbeKind::StopFive => set_path(
            &mut body,
            stop,
            json!(["END1", "END2", "END3", "END4", "END5"]),
        ),
        ProbeKind::MaxTokens => {
            if wire == Wire::OpenAiChat {
                remove_field(&mut body, spec.cap_field);
            }
            set_path(&mut body, max_tokens, json!(64));
        }
        ProbeKind::MaxCompletionTokens => {
            set_path(&mut body, &["max_completion_tokens"], json!(64));
        }
        ProbeKind::JsonObject => match wire {
            Wire::OpenAiChat => {
                set_path(
                    &mut body,
                    &["response_format"],
                    json!({"type": "json_object"}),
                );
            }
            Wire::GeminiGenerate => set_path(
                &mut body,
                &["generationConfig", "responseMimeType"],
                json!("application/json"),
            ),
            Wire::AnthropicMessages => {}
        },
        ProbeKind::JsonSchema => match wire {
            Wire::OpenAiChat => set_path(
                &mut body,
                &["response_format"],
                json!({
                    "type": "json_schema",
                    "json_schema": {
                        "name": "probe_answer",
                        "strict": true,
                        "schema": {
                            "type": "object",
                            "properties": {"answer": {"type": "string"}},
                            "required": ["answer"],
                            "additionalProperties": false,
                        },
                    },
                }),
            ),
            Wire::GeminiGenerate => {
                set_path(
                    &mut body,
                    &["generationConfig", "responseMimeType"],
                    json!("application/json"),
                );
                set_path(
                    &mut body,
                    &["generationConfig", "responseSchema"],
                    json!({
                        "type": "OBJECT",
                        "properties": {"answer": {"type": "STRING"}},
                        "required": ["answer"],
                    }),
                );
            }
            Wire::AnthropicMessages => {}
        },
    }
    if let Some(extras) = extras_for(spec, kind)
        && let Ok(Value::Object(map)) = serde_json::from_str::<Value>(extras)
        && let Some(object) = body.as_object_mut()
    {
        object.extend(map);
    }
    body
}

/// A URL safe to print: userinfo and any credential-looking query value are replaced by
/// `<redacted>`, and a fragment is dropped (T-50-04-03).
fn redact_url(url: &str) -> String {
    let (scheme, rest) = match url.split_once("://") {
        Some((scheme, rest)) => (Some(scheme), rest),
        None => (None, url),
    };
    let rest = rest.split('#').next().unwrap_or(rest);
    let (location, query) = match rest.split_once('?') {
        Some((location, query)) => (location, Some(query)),
        None => (rest, None),
    };
    let (authority, path) = match location.find('/') {
        Some(i) => location.split_at(i),
        None => (location, ""),
    };
    let authority = match authority.rsplit_once('@') {
        Some((_, host)) => format!("<redacted>@{host}"),
        None => authority.to_string(),
    };
    let mut out = String::new();
    if let Some(scheme) = scheme {
        out.push_str(scheme);
        out.push_str("://");
    }
    out.push_str(&authority);
    out.push_str(path);
    if let Some(query) = query {
        let params: Vec<String> = query
            .split('&')
            .map(|param| match param.split_once('=') {
                Some((name, _))
                    if ["key", "token", "secret", "auth", "sig", "password"]
                        .iter()
                        .any(|marker| name.to_ascii_lowercase().contains(marker)) =>
                {
                    format!("{name}=<redacted>")
                }
                _ => param.to_string(),
            })
            .collect();
        out.push('?');
        out.push_str(&params.join("&"));
    }
    out
}

fn trim_base(base_url: &str) -> &str {
    base_url.trim_end_matches('/')
}

fn models_url(wire: Wire, base_url: &str) -> String {
    match wire {
        // Gemini pages its catalogue; the page size is the only query parameter, and the
        // credential travels in a header, never the URL.
        Wire::GeminiGenerate => format!("{}/models?pageSize=1000", trim_base(base_url)),
        _ => format!("{}/models", trim_base(base_url)),
    }
}

fn chat_url(wire: Wire, base_url: &str, model: &str) -> String {
    let base = trim_base(base_url);
    match wire {
        Wire::OpenAiChat => format!("{base}/chat/completions"),
        Wire::AnthropicMessages => format!("{base}/messages"),
        Wire::GeminiGenerate => format!("{base}/models/{model}:generateContent"),
    }
}

/// Make a markdown-table-safe cell from already-redacted text.
fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace(['\n', '\r'], " ")
}

/// A vendor body (or any vendor-supplied text) as a printable cell: redacted first, then bounded
/// (`diagnostic_excerpt`), then made table-safe. The order is load-bearing -- bounding first can
/// slice a secret across the truncation boundary and leak the tail.
fn excerpt(body: &str, api_key: &str) -> String {
    cell(&diagnostic_excerpt(body, api_key))
}

/// Characters a model id may contain; keeps an operator-supplied id from reshaping a URL path.
fn valid_model_id(id: &str) -> bool {
    !id.is_empty()
        && !id.contains("..")
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ':' | '/'))
}

/// Candidate models for a provider: its default model, its curated list, then any ids passed with
/// `--models`, without duplicates.
fn candidates(spec: &ProviderSpec, default_model: &str, extra: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let all = std::iter::once(default_model.to_string())
        .chain(spec.curated_models.iter().map(|m| m.to_string()))
        .chain(extra.iter().cloned());
    for model in all {
        if !out.contains(&model) {
            out.push(model);
        }
    }
    out
}

/// What the probe recorded from one call.
#[derive(Default)]
struct Parsed {
    finish: Option<String>,
    has_content: bool,
    usage_fields: Vec<String>,
    has_reasoning: bool,
    note: Option<String>,
    /// The numeric usage values (`--usage`); every field is an integer or absent.
    /// Boxed so the `Outcome::Accepted` variant stays small (`clippy::large_enum_variant`).
    usage: Box<UsageRow>,
    /// Whether a vendor that accepted a two- or four-word stop array honoured it. Only the
    /// classification is carried; the response text it was computed from is dropped (T-65-09).
    stop_check: Option<StopCheck>,
}

/// Whether an accepted stop probe's response shows the stop words took effect.
///
/// The stop probes ask for "ping END pong" and put `END` LAST in the stop array, so a vendor that
/// accepts the array but honours only its first word still lets `END` through: that is `Ignored`,
/// not an accepted limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StopCheck {
    /// The text stopped before `END`: the last stop word cut the reply.
    Honoured,
    /// `END` reached the response: the stop array was accepted but not applied in full.
    Ignored,
    /// Neither: an empty reply, or one that did not follow the prompt.
    Inconclusive,
}

/// Classify a stop probe's response text (see [`StopCheck`]). `Ignored` when it contains `END`;
/// `Honoured` when it contains `ping` and neither `END` nor `pong`; `Inconclusive` otherwise.
fn stop_check(text: &str) -> StopCheck {
    if text.contains("END") {
        StopCheck::Ignored
    } else if text.contains("ping") && !text.contains("pong") {
        StopCheck::Honoured
    } else {
        StopCheck::Inconclusive
    }
}

/// The probe-table words for a [`StopCheck`]; fixed strings, never derived from response text.
fn stop_check_cell(check: StopCheck) -> &'static str {
    match check {
        StopCheck::Honoured => "stop honoured",
        StopCheck::Ignored => "stop ignored",
        StopCheck::Inconclusive => "stop inconclusive",
    }
}

/// The visible reply text of a successful response (reasoning parts excluded), used only to feed
/// [`stop_check`] before it is dropped. A body that is not JSON yields an empty string.
fn response_text(wire: Wire, body: &str) -> String {
    let Ok(v) = serde_json::from_str::<Value>(body) else {
        return String::new();
    };
    let join_texts = |parts: &[Value], keep: &dyn Fn(&Value) -> bool| -> String {
        parts
            .iter()
            .filter(|p| keep(p))
            .filter_map(|p| p.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .concat()
    };
    match wire {
        Wire::OpenAiChat => match v.pointer("/choices/0/message/content") {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Array(parts)) => join_texts(parts, &|_| true),
            _ => String::new(),
        },
        Wire::AnthropicMessages => {
            v.get("content")
                .and_then(Value::as_array)
                .map_or_else(String::new, |blocks| {
                    join_texts(blocks, &|b| {
                        b.get("type").and_then(Value::as_str) == Some("text")
                    })
                })
        }
        Wire::GeminiGenerate => v
            .pointer("/candidates/0/content/parts")
            .and_then(Value::as_array)
            .map_or_else(String::new, |parts| {
                join_texts(parts, &|p| {
                    p.get("thought").and_then(Value::as_bool) != Some(true)
                })
            }),
    }
}

enum Outcome {
    Accepted {
        status: u16,
        parsed: Parsed,
    },
    Rejected {
        status: u16,
        detail: String,
    },
    /// No HTTP status was received (connect, TLS or timeout failure).
    Unreachable(String),
    NotApplicable(&'static str),
}

fn non_blank_text(value: &Value) -> bool {
    match value {
        Value::String(s) => !s.trim().is_empty(),
        Value::Array(items) => items
            .iter()
            .any(|i| i.get("text").is_some_and(non_blank_text)),
        _ => false,
    }
}

fn non_empty_value(value: &Value) -> bool {
    match value {
        Value::String(s) => !s.trim().is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
        _ => false,
    }
}

/// The dotted names of every leaf field of a usage object (names only -- never values), so the
/// operator can see which of cached, cache-write and reasoning token counts a vendor reports.
fn flatten_field_names(value: &Value, prefix: &str, out: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map {
                let path = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{prefix}.{key}")
                };
                if inner.is_object() {
                    flatten_field_names(inner, &path, out);
                } else {
                    out.push(path);
                }
            }
        }
        _ => {
            if !prefix.is_empty() {
                out.push(prefix.to_string());
            }
        }
    }
}

fn parse_success(wire: Wire, body: &str, api_key: &str) -> Parsed {
    let Ok(v) = serde_json::from_str::<Value>(body) else {
        return Parsed {
            note: Some(format!("body is not JSON: {}", excerpt(body, api_key))),
            ..Parsed::default()
        };
    };
    let mut usage_fields = Vec::new();
    let usage_key = if wire == Wire::GeminiGenerate {
        "usageMetadata"
    } else {
        "usage"
    };
    if let Some(usage) = v.get(usage_key) {
        flatten_field_names(usage, "", &mut usage_fields);
    }
    let usage = usage_row(wire, body);
    let text_of = |s: Option<&Value>| s.and_then(Value::as_str).map(str::to_string);
    match wire {
        Wire::OpenAiChat => {
            let choice = v.pointer("/choices/0");
            let message = choice.and_then(|c| c.get("message"));
            Parsed {
                finish: text_of(choice.and_then(|c| c.get("finish_reason"))),
                has_content: message
                    .and_then(|m| m.get("content"))
                    .is_some_and(non_blank_text),
                usage_fields,
                has_reasoning: message.is_some_and(|m| {
                    ["reasoning_content", "reasoning", "reasoning_details"]
                        .iter()
                        .any(|k| m.get(k).is_some_and(non_empty_value))
                }),
                note: None,
                usage: Box::new(usage),
                stop_check: None,
            }
        }
        Wire::AnthropicMessages => {
            let blocks: &[Value] = v
                .get("content")
                .and_then(Value::as_array)
                .map_or(&[], Vec::as_slice);
            let block_type = |b: &Value| b.get("type").and_then(Value::as_str).map(str::to_string);
            Parsed {
                finish: text_of(v.get("stop_reason")),
                has_content: blocks.iter().any(|b| {
                    block_type(b).as_deref() == Some("text")
                        && b.get("text").is_some_and(non_blank_text)
                }),
                usage_fields,
                has_reasoning: blocks.iter().any(|b| {
                    matches!(
                        block_type(b).as_deref(),
                        Some("thinking") | Some("redacted_thinking")
                    )
                }),
                note: None,
                usage: Box::new(usage),
                stop_check: None,
            }
        }
        Wire::GeminiGenerate => {
            let parts: &[Value] = v
                .pointer("/candidates/0/content/parts")
                .and_then(Value::as_array)
                .map_or(&[], Vec::as_slice);
            let is_thought = |p: &Value| p.get("thought").and_then(Value::as_bool) == Some(true);
            Parsed {
                finish: text_of(v.pointer("/candidates/0/finishReason")),
                has_content: parts
                    .iter()
                    .any(|p| !is_thought(p) && p.get("text").is_some_and(non_blank_text)),
                usage_fields,
                has_reasoning: parts
                    .iter()
                    .any(|p| is_thought(p) && p.get("text").is_some_and(non_blank_text)),
                note: None,
                usage: Box::new(usage),
                stop_check: None,
            }
        }
    }
}

/// The numeric usage values of one call. Every field is an integer or absent: a field holding a
/// string (or anything else non-integer) is read as absent, so no vendor text can reach a row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct UsageRow {
    /// True when the response carried a usage object at all.
    has_usage: bool,
    /// Prompt tokens. Gemini: `promptTokenCount + toolUsePromptTokenCount`.
    prompt: Option<i64>,
    /// Completion tokens. Gemini: `candidatesTokenCount`.
    completion: Option<i64>,
    /// Reasoning tokens (Gemini: thoughts), as the vendor reports them.
    reasoning: Option<i64>,
    cached: Option<i64>,
    cache_write: Option<i64>,
    /// Gemini only: the tool-use prompt tokens already folded into [`UsageRow::prompt`].
    tool_use_prompt: Option<i64>,
    /// The vendor's own total, when it sends one (Anthropic does not).
    total: Option<i64>,
    /// Grok only: the billed cost in USD ticks.
    cost_in_usd_ticks: Option<i64>,
    /// Grok only: the number of sources a search-grounded call used.
    num_sources_used: Option<i64>,
}

/// Read the usage values out of a response body, integers only. A body that is not JSON, or has
/// no usage object, yields an empty row.
fn usage_row(wire: Wire, body: &str) -> UsageRow {
    let Ok(v) = serde_json::from_str::<Value>(body) else {
        return UsageRow::default();
    };
    let key = if wire == Wire::GeminiGenerate {
        "usageMetadata"
    } else {
        "usage"
    };
    let Some(usage) = v.get(key).filter(|u| u.is_object()) else {
        return UsageRow::default();
    };
    let int = |pointer: &str| usage.pointer(pointer).and_then(Value::as_i64);
    let mut row = UsageRow {
        has_usage: true,
        ..UsageRow::default()
    };
    match wire {
        Wire::OpenAiChat => {
            row.prompt = int("/prompt_tokens");
            row.completion = int("/completion_tokens");
            row.reasoning = int("/completion_tokens_details/reasoning_tokens");
            row.cached = int("/prompt_tokens_details/cached_tokens");
            row.cache_write = int("/prompt_tokens_details/cache_write_tokens");
            row.total = int("/total_tokens");
            row.cost_in_usd_ticks = int("/cost_in_usd_ticks");
            row.num_sources_used = int("/num_sources_used");
        }
        Wire::AnthropicMessages => {
            row.prompt = int("/input_tokens");
            row.completion = int("/output_tokens");
            row.reasoning = int("/output_tokens_details/thinking_tokens");
            row.cached = int("/cache_read_input_tokens");
            row.cache_write = int("/cache_creation_input_tokens");
        }
        Wire::GeminiGenerate => {
            row.tool_use_prompt = int("/toolUsePromptTokenCount");
            row.prompt = int("/promptTokenCount")
                .map(|p| p.saturating_add(row.tool_use_prompt.unwrap_or(0)));
            row.completion = int("/candidatesTokenCount");
            row.reasoning = int("/thoughtsTokenCount");
            row.cached = int("/cachedContentTokenCount");
            row.total = int("/totalTokenCount");
        }
    }
    row
}

/// The containment verdict for one call, derived only from the arithmetic. The difference is
/// computed in `i128` so no input can overflow or underflow it.
fn containment_verdict(wire: Wire, row: &UsageRow) -> String {
    if !row.has_usage {
        return "not measured (no usage object in the response)".to_string();
    }
    let (Some(prompt), Some(completion)) = (row.prompt, row.completion) else {
        return "not measured (usage lacks prompt or completion tokens)".to_string();
    };
    let total = match (wire, row.total) {
        (Wire::AnthropicMessages, _) | (_, None) => return "no vendor total".to_string(),
        (_, Some(total)) => total,
    };
    let difference = i128::from(total) - (i128::from(prompt) + i128::from(completion));
    let reasoning = row.reasoning.filter(|r| *r > 0);
    match reasoning {
        Some(_) if difference == 0 => "reasoning inside completion".to_string(),
        Some(r) if difference == i128::from(r) => "reasoning beside completion".to_string(),
        None if difference == 0 => "indeterminate (no reasoning reported)".to_string(),
        _ => format!("other (total - (prompt + completion) = {difference})"),
    }
}

/// The six usage cells of a table row: prompt, completion, reasoning, vendor total, verdict and
/// extras. Integers, the absent marker `-`, the fixed verdict grammar and fixed extras labels
/// only.
fn usage_cells(wire: Wire, row: &UsageRow) -> [String; 6] {
    let number = |n: Option<i64>| n.map_or_else(|| "-".to_string(), |n| n.to_string());
    let extras: Vec<String> = [
        ("cached", row.cached),
        ("cache_write", row.cache_write),
        ("tool_use_prompt", row.tool_use_prompt),
        ("cost_in_usd_ticks", row.cost_in_usd_ticks),
        ("num_sources_used", row.num_sources_used),
    ]
    .into_iter()
    .filter_map(|(label, value)| value.map(|v| format!("{label}={v}")))
    .collect();
    [
        number(row.prompt),
        number(row.completion),
        number(row.reasoning),
        number(row.total),
        containment_verdict(wire, row),
        if extras.is_empty() {
            "-".to_string()
        } else {
            extras.join("; ")
        },
    ]
}

/// What a non-2xx body says about the error, for the quota-shaped-error ledger.
#[derive(Debug, PartialEq, Eq)]
struct ErrorShape {
    kind: Option<String>,
    code: Option<String>,
    quota_shaped: bool,
}

fn error_shape(status: u16, body: &str) -> ErrorShape {
    let parsed = serde_json::from_str::<Value>(body).ok();
    let error = parsed.as_ref().and_then(|v| v.get("error"));
    let scalar = |v: &Value| match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    };
    let field = |name: &str| error.and_then(|e| e.get(name)).and_then(scalar);
    // `error.type` (OpenAI-chat, Anthropic), else `error.status` (Gemini's `RESOURCE_EXHAUSTED`).
    let kind = field("type").or_else(|| field("status"));
    // z.ai documents two error shapes: nested (`{"error":{"code":"1113",..}}`) and flat
    // (`{"code":1113,..}`). The nested code wins; a top-level one is read only when the body has no
    // `error` object at all.
    let code = field("code").or_else(|| {
        if error.is_some() {
            return None;
        }
        parsed.as_ref().and_then(|v| v.get("code")).and_then(scalar)
    });
    let quota_shaped = status == 429
        || [kind.as_deref(), code.as_deref()]
            .into_iter()
            .flatten()
            .any(|text| {
                let text = text.to_ascii_lowercase();
                [
                    "quota",
                    "insufficient",
                    "exceed",
                    "billing",
                    "balance",
                    "credit",
                    "resource_exhausted",
                    "rate_limit",
                ]
                .iter()
                .any(|marker| text.contains(marker))
            });
    ErrorShape {
        kind,
        code,
        quota_shaped,
    }
}

fn with_auth(
    request: reqwest::RequestBuilder,
    auth: Auth,
    api_key: &str,
) -> reqwest::RequestBuilder {
    match auth {
        Auth::Bearer => request.bearer_auth(api_key),
        Auth::XApiKey => request
            .header("x-api-key", api_key)
            .header("anthropic-version", "2023-06-01"),
        Auth::GoogApiKey => request.header("x-goog-api-key", api_key),
    }
}

struct Reply {
    status: u16,
    body: String,
}

/// Send one request. A transport failure is returned as already-redacted text (the URL is
/// stripped from the `reqwest` error, which would otherwise print it).
async fn exchange(request: reqwest::RequestBuilder, api_key: &str) -> Result<Reply, String> {
    let response = request
        .send()
        .await
        .map_err(|e| diagnostic_excerpt(&e.without_url().to_string(), api_key))?;
    let status = response.status().as_u16();
    let body = response
        .text()
        .await
        .map_err(|e| diagnostic_excerpt(&e.without_url().to_string(), api_key))?;
    Ok(Reply { status, body })
}

/// Run one probe call and classify it. Returns the outcome and, for a rejection that looks like a
/// quota error, the verbatim (redacted, bounded) observation.
async fn run_probe_call(
    client: &reqwest::Client,
    spec: &ProviderSpec,
    built: &Built,
    model: &str,
    kind: ProbeKind,
) -> (Outcome, Option<String>) {
    let url = chat_url(spec.wire, &built.base_url, model);
    let body = request_body(spec, model, kind);
    let request = with_auth(client.post(&url).json(&body), spec.auth, &built.api_key);
    match exchange(request, &built.api_key).await {
        Err(e) => (Outcome::Unreachable(e), None),
        Ok(reply) if (200..300).contains(&reply.status) => {
            let mut parsed = parse_success(spec.wire, &reply.body, &built.api_key);
            if matches!(kind, ProbeKind::StopTwo | ProbeKind::StopFour) {
                // Computed here, from the text, then the text is dropped: only the enum survives.
                parsed.stop_check = Some(stop_check(&response_text(spec.wire, &reply.body)));
            }
            (
                Outcome::Accepted {
                    status: reply.status,
                    parsed,
                },
                None,
            )
        }
        Ok(reply) => {
            let shape = error_shape(reply.status, &reply.body);
            let mut detail = excerpt(&reply.body, &built.api_key);
            if (300..400).contains(&reply.status) {
                // The client never follows a redirect, so the credential header cannot be
                // forwarded to the `Location` host.
                detail = format!("redirect not followed {detail}")
                    .trim_end()
                    .to_string();
            }
            let quota = shape.quota_shaped.then(|| {
                format!(
                    "status {}, error.type/status `{}`, error.code (or top-level code) `{}`: {}",
                    reply.status,
                    excerpt(shape.kind.as_deref().unwrap_or("-"), &built.api_key),
                    excerpt(shape.code.as_deref().unwrap_or("-"), &built.api_key),
                    detail
                )
            });
            (
                Outcome::Rejected {
                    status: reply.status,
                    detail,
                },
                quota,
            )
        }
    }
}

fn render_outcome_cells(outcome: &Outcome) -> [String; 5] {
    match outcome {
        Outcome::Accepted { status, parsed } => [
            {
                let mut accepted = format!("ACCEPTED ({status})");
                if let Some(note) = &parsed.note {
                    accepted = format!("{accepted}; {note}");
                }
                if let Some(check) = parsed.stop_check {
                    accepted = format!("{accepted}; {}", stop_check_cell(check));
                }
                accepted
            },
            parsed
                .finish
                .clone()
                .map_or_else(|| "-".to_string(), |f| cell(&f)),
            if parsed.has_content {
                "non-empty"
            } else {
                "EMPTY"
            }
            .to_string(),
            if parsed.usage_fields.is_empty() {
                "none".to_string()
            } else {
                cell(&parsed.usage_fields.join(", "))
            },
            if parsed.has_reasoning {
                "present"
            } else {
                "absent"
            }
            .to_string(),
        ],
        Outcome::Rejected { status, detail } => [
            format!("REJECTED ({status}): {detail}"),
            "-".into(),
            "-".into(),
            "-".into(),
            "-".into(),
        ],
        Outcome::Unreachable(detail) => [
            format!("UNREACHABLE: {detail}"),
            "-".into(),
            "-".into(),
            "-".into(),
            "-".into(),
        ],
        Outcome::NotApplicable(why) => [
            format!("NOT APPLICABLE ({why})"),
            "-".into(),
            "-".into(),
            "-".into(),
            "-".into(),
        ],
    }
}

/// One `limit/capability` cell per model-listing entry: every field the vendor returned, each
/// through the redact-then-bound excerpt.
fn listing_rows(body: &Value, api_key: &str) -> Option<Vec<(String, String)>> {
    let entries = body
        .get("data")
        .or_else(|| body.get("models"))
        .or(Some(body))
        .and_then(Value::as_array)?;
    let mut rows = Vec::new();
    for entry in entries {
        match entry {
            Value::String(id) => rows.push((excerpt(id, api_key), String::new())),
            Value::Object(map) => {
                let id_key = ["id", "name", "model"]
                    .into_iter()
                    .find(|k| map.get(*k).is_some_and(Value::is_string));
                let id = id_key
                    .and_then(|k| map.get(k))
                    .and_then(Value::as_str)
                    .map(|s| s.strip_prefix("models/").unwrap_or(s))
                    .unwrap_or("<no id field>");
                let fields: Vec<String> = map
                    .iter()
                    .filter(|(k, _)| Some(k.as_str()) != id_key)
                    .map(|(k, v)| {
                        let shown = match v {
                            Value::String(s) => s.clone(),
                            other => other.to_string(),
                        };
                        excerpt(&format!("{k}={shown}"), api_key)
                    })
                    .collect();
                rows.push((excerpt(id, api_key), fields.join(" ; ")));
            }
            _ => {}
        }
    }
    Some(rows)
}

/// Header facts shared by the live probe and the dry run.
fn write_section_facts(out: &mut String, spec: &ProviderSpec, base_url: &str, model: &str) {
    let _ = writeln!(out, "\n- base URL: `{}`", redact_url(base_url));
    let _ = writeln!(
        out,
        "- chat endpoint: `POST {}`; credential header `{}` (name only, value never printed)",
        redact_url(&chat_url(spec.wire, base_url, model)),
        spec.auth.header_name()
    );
    let _ = writeln!(
        out,
        "- models endpoint: `GET {}`",
        redact_url(&models_url(spec.wire, base_url))
    );
    match spec.temperature_range {
        Some((lo, hi)) => {
            let _ = writeln!(out, "- declared temperature range: {lo}..{hi}");
        }
        None => {
            let _ = writeln!(
                out,
                "- declared temperature range: none (operator-declared); probing 0.0..2.0"
            );
        }
    }
    let cap = match spec.wire {
        Wire::OpenAiChat => spec.cap_field,
        Wire::AnthropicMessages => "max_tokens",
        Wire::GeminiGenerate => "generationConfig.maxOutputTokens",
    };
    let _ = writeln!(
        out,
        "- every call carries `{cap}` = {PROBE_MAX_TOKENS} and a {PROBE_TIMEOUT_SECS} s timeout; \
         redirects are never followed"
    );
    if let Some(extras) = spec.acceptance_extras {
        let _ = writeln!(
            out,
            "- body extra on every acceptance probe except `default thinking`: `{extras}`"
        );
    }
}

fn write_probe_table_header(out: &mut String, with_outcome_columns: bool) {
    if with_outcome_columns {
        let _ = writeln!(
            out,
            "| # | probe | body extras | outcome | finish | content | usage fields | reasoning text |\n\
             |---|-------|-------------|---------|--------|---------|--------------|----------------|"
        );
    } else {
        let _ = writeln!(
            out,
            "| # | probe | body extras | applicability |\n|---|-------|-------------|---------------|"
        );
    }
}

/// The offline plan: the same section skeleton as a live probe, for all ten providers, with no
/// network access and no credential read.
fn render_dry_run(models: &[(String, Vec<String>)]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# Live vendor probe plan (--dry-run)\n");
    let _ = writeln!(
        out,
        "- no network access was made and no credential was read"
    );
    for spec in PROVIDERS.iter() {
        let _ = writeln!(out, "\n## {}", spec.name);
        let base_url = spec.default_base_url.map_or_else(
            || "<OPENAI_COMPATIBLE_BASE_URL>".to_string(),
            str::to_string,
        );
        write_section_facts(&mut out, spec, &base_url, spec.default_model);
        let _ = writeln!(
            out,
            "- credential variables required: {}",
            spec.cred_vars
                .iter()
                .map(|v| format!("`{v}`"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let extra = extra_models_for(models, spec);
        let _ = writeln!(out, "\n### Candidate models\n");
        for model in candidates(spec, spec.default_model, &extra) {
            let _ = writeln!(out, "- `{model}`");
        }
        let _ = writeln!(
            out,
            "\n### Ordered probe list (run once per candidate model)\n"
        );
        write_probe_table_header(&mut out, false);
        for (i, probe) in probe_plan(spec).iter().enumerate() {
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} |",
                i + 1,
                cell(&probe.label),
                extras_for(spec, probe.kind).map_or_else(|| "-".to_string(), |e| format!("`{e}`")),
                probe.not_applicable.map_or_else(
                    || "planned".to_string(),
                    |why| format!("NOT APPLICABLE ({why})")
                ),
            );
        }
    }
    out
}

fn extra_models_for(models: &[(String, Vec<String>)], spec: &ProviderSpec) -> Vec<String> {
    models
        .iter()
        .filter(|(provider, _)| provider == spec.name)
        .flat_map(|(_, ids)| ids.iter().cloned())
        .collect()
}

/// How a provider's probe ended, for the exit code.
enum ProbeEnd {
    /// At least one HTTP exchange completed.
    Reached,
    /// Not one HTTP exchange completed -- never reported as a pass.
    Unreachable,
    /// The adapter could not be built from the environment.
    NotBuilt,
}

async fn probe_provider(
    client: &reqwest::Client,
    spec: &ProviderSpec,
    options: &Options,
) -> ProbeEnd {
    let built = match (spec.build)() {
        Ok(b) => b,
        Err(e) => {
            println!(
                "\nNOT PROBED: the adapter could not be built from the environment: {}",
                excerpt(&e, "")
            );
            return ProbeEnd::NotBuilt;
        }
    };
    let key = built.api_key.as_str();
    let mut reached = false;
    let mut quota_observations: Vec<String> = Vec::new();

    let mut facts = String::new();
    write_section_facts(&mut facts, spec, &built.base_url, &built.model);
    print!("{facts}");

    // (1) the live models listing, every limit or capability field as received.
    println!("\n### Models listing\n");
    let listing_request = with_auth(
        client.get(models_url(spec.wire, &built.base_url)),
        spec.auth,
        key,
    );
    match exchange(listing_request, key).await {
        Err(e) => println!("UNREACHABLE: {e}"),
        Ok(reply) if (200..300).contains(&reply.status) => {
            reached = true;
            match serde_json::from_str::<Value>(&reply.body)
                .ok()
                .and_then(|v| listing_rows(&v, key))
            {
                Some(rows) => {
                    println!("| model id | limit / capability fields (as received) |\n|---|---|");
                    for (id, fields) in rows {
                        println!("| {id} | {fields} |");
                    }
                }
                None => println!(
                    "ACCEPTED ({}) but the body is not a recognisable model listing: {}",
                    reply.status,
                    excerpt(&reply.body, key)
                ),
            }
        }
        Ok(reply) => {
            reached = true;
            println!("REJECTED ({}): {}", reply.status, excerpt(&reply.body, key));
            let shape = error_shape(reply.status, &reply.body);
            if shape.quota_shaped {
                quota_observations.push(format!(
                    "models listing: status {}: {}",
                    reply.status,
                    excerpt(&reply.body, key)
                ));
            }
        }
    }

    // (2)-(3) candidates and their ordered probes.
    let extra = extra_models_for(&options.models, spec);
    let plan = probe_plan(spec);
    for model in candidates(spec, &built.model, &extra) {
        println!("\n### Probes: `{model}`\n");
        let mut table = String::new();
        write_probe_table_header(&mut table, true);
        print!("{table}");
        for (i, probe) in plan.iter().enumerate() {
            let (outcome, quota) = match probe.not_applicable {
                Some(why) => (Outcome::NotApplicable(why), None),
                None => run_probe_call(client, spec, &built, &model, probe.kind).await,
            };
            if !matches!(outcome, Outcome::Unreachable(_) | Outcome::NotApplicable(_)) {
                reached = true;
            }
            if let Some(observation) = quota {
                quota_observations.push(format!("`{model}` / {}: {observation}", probe.label));
            }
            let [outcome_cell, finish, content, usage, reasoning] = render_outcome_cells(&outcome);
            println!(
                "| {} | {} | {} | {} | {} | {} | {} | {} |",
                i + 1,
                cell(&probe.label),
                extras_for(spec, probe.kind).map_or_else(|| "-".to_string(), |e| format!("`{e}`")),
                outcome_cell,
                finish,
                content,
                usage,
                reasoning
            );
        }
    }

    // (4) quota-shaped errors observed, verbatim through the excerpt.
    println!("\n### Quota-shaped errors observed\n");
    if quota_observations.is_empty() {
        println!("none observed (a quota error cannot be provoked on demand)");
    } else {
        for observation in &quota_observations {
            println!("- {observation}");
        }
    }

    if reached {
        ProbeEnd::Reached
    } else {
        ProbeEnd::Unreachable
    }
}

/// `git rev-parse --short HEAD` when available.
fn git_short_head() -> Option<String> {
    let output = std::process::Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
}

/// The credentialed HTTP client shared by `--probe` and `--usage`: a per-call timeout, and no
/// redirect is ever followed, so the credential header cannot be forwarded to a host the vendor
/// does not control (T-50-04-02).
fn build_probe_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(PROBE_TIMEOUT_SECS))
        .build()
        .map_err(|e| format!("could not build the HTTP client: {}", e.without_url()))
}

/// The transcript header shared by `--probe` and `--usage`: title, UTC date, commit and the
/// credential variable NAMES found (never values).
fn print_run_header(title: &str, lookup: &dyn Fn(&str) -> Option<String>) {
    let found: Vec<&str> = PROVIDERS
        .iter()
        .flat_map(|p| p.cred_vars.iter().copied())
        .filter(|var| lookup(var).is_some_and(|v| !v.trim().is_empty()))
        .collect();

    println!("# {title}\n");
    println!(
        "- date (UTC): {}",
        chrono::Utc::now().format("%Y-%m-%d %H:%M:%SZ")
    );
    if let Some(head) = git_short_head() {
        println!("- commit: {head}");
    }
    println!(
        "- credential variables found (names only, never values): {}",
        if found.is_empty() {
            "none".to_string()
        } else {
            found.join(", ")
        }
    );
}

async fn run_probe(options: &Options) -> i32 {
    let client = match build_probe_client() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    let lookup = |name: &str| std::env::var(name).ok();
    print_run_header("Live vendor probe", &lookup);

    let (mut configured, mut skipped, mut failed) = (0usize, 0usize, 0usize);
    for spec in PROVIDERS.iter() {
        println!("\n## {}", spec.name);
        if let Some(var) = missing_credential(spec, &lookup) {
            println!("\nSKIPPED ({var} not set)");
            skipped += 1;
            continue;
        }
        configured += 1;
        match probe_provider(&client, spec, options).await {
            ProbeEnd::Reached => {}
            ProbeEnd::Unreachable => {
                println!("\nUNREACHABLE: no HTTP exchange with this provider completed");
                failed += 1;
            }
            ProbeEnd::NotBuilt => failed += 1,
        }
    }

    println!("\n---\n");
    println!(
        "{configured} of {} providers probed ({skipped} not configured); {failed} unreachable or \
         not buildable",
        PROVIDERS.len()
    );
    if configured == 0 {
        eprintln!("no provider was configured -- nothing was tested");
    }
    smoke_exit_code(configured, failed)
}

// ---------------------------------------------------------------------------------------------
// Usage mode (`--usage`): the recorded containment measurement (G-50-5a)
// ---------------------------------------------------------------------------------------------

/// Candidates of a `--usage` run: the provider's default model plus the `--models` ids, without
/// duplicates. The curated lists are not added -- every call costs the operator money.
fn usage_candidates(_spec: &ProviderSpec, default_model: &str, extra: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for model in std::iter::once(default_model.to_string()).chain(extra.iter().cloned()) {
        if !out.contains(&model) {
            out.push(model);
        }
    }
    out
}

/// Header facts of a provider's `--usage` section.
fn write_usage_section_facts(out: &mut String, spec: &ProviderSpec, base_url: &str, model: &str) {
    let cap = match spec.wire {
        Wire::OpenAiChat => spec.cap_field,
        Wire::AnthropicMessages => "max_tokens",
        Wire::GeminiGenerate => "generationConfig.maxOutputTokens",
    };
    let _ = writeln!(out, "\n- base URL: `{}`", redact_url(base_url));
    let _ = writeln!(
        out,
        "- chat endpoint: `POST {}`; credential header `{}` (name only, value never printed)",
        redact_url(&chat_url(spec.wire, base_url, model)),
        spec.auth.header_name()
    );
    let _ = writeln!(
        out,
        "- every call carries `{cap}` = {USAGE_MAX_TOKENS}, a {PROBE_TIMEOUT_SECS} s timeout, no \
         body extras and no sampling parameters; redirects are never followed"
    );
}

/// The offline `--usage` plan: every planned call for all ten providers, with no network access
/// and no credential read.
fn render_usage_dry_run(models: &[(String, Vec<String>)]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# Live vendor usage probe plan (--usage --dry-run)\n");
    let _ = writeln!(
        out,
        "- no network access was made and no credential was read"
    );
    let _ = writeln!(out, "- prompt: \"{USAGE_PROMPT}\"");
    for spec in PROVIDERS.iter() {
        let _ = writeln!(out, "\n## {}", spec.name);
        let base_url = spec.default_base_url.map_or_else(
            || "<OPENAI_COMPATIBLE_BASE_URL>".to_string(),
            str::to_string,
        );
        write_usage_section_facts(&mut out, spec, &base_url, spec.default_model);
        let _ = writeln!(
            out,
            "- credential variables required: {}",
            spec.cred_vars
                .iter()
                .map(|v| format!("`{v}`"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let extra = extra_models_for(models, spec);
        let _ = writeln!(out, "\n### Planned usage calls\n");
        for model in usage_candidates(spec, spec.default_model, &extra) {
            let _ = writeln!(out, "- `{model}`: 1 call");
        }
    }
    out
}

/// The seven cells of a `--usage` table row after the model: the outcome, then [`usage_cells`].
/// A call without a usable response is `not measured (<reason>)`, never a guess.
fn usage_table_cells(wire: Wire, outcome: &Outcome) -> [String; 7] {
    let blank = |outcome_cell: String, verdict: String| -> [String; 7] {
        [
            outcome_cell,
            "-".into(),
            "-".into(),
            "-".into(),
            "-".into(),
            verdict,
            "-".into(),
        ]
    };
    match outcome {
        Outcome::Accepted { status, parsed } => {
            let [prompt, completion, reasoning, total, verdict, extras] =
                usage_cells(wire, &parsed.usage);
            [
                format!("ACCEPTED ({status})"),
                prompt,
                completion,
                reasoning,
                total,
                verdict,
                extras,
            ]
        }
        Outcome::Rejected { status, detail } => blank(
            format!("REJECTED ({status}): {detail}"),
            format!("not measured (HTTP {status})"),
        ),
        Outcome::Unreachable(detail) => blank(
            format!("UNREACHABLE: {detail}"),
            "not measured (unreachable)".to_string(),
        ),
        Outcome::NotApplicable(why) => blank(
            format!("NOT APPLICABLE ({why})"),
            format!("not measured ({why})"),
        ),
    }
}

async fn usage_provider(
    client: &reqwest::Client,
    spec: &ProviderSpec,
    options: &Options,
) -> ProbeEnd {
    let built = match (spec.build)() {
        Ok(b) => b,
        Err(e) => {
            println!(
                "\nNOT MEASURED: the adapter could not be built from the environment: {}",
                excerpt(&e, "")
            );
            return ProbeEnd::NotBuilt;
        }
    };
    let mut facts = String::new();
    write_usage_section_facts(&mut facts, spec, &built.base_url, &built.model);
    print!("{facts}");
    println!(
        "\n| model | outcome | prompt | completion | reasoning | vendor total | verdict | extras |\n\
         |---|---|---|---|---|---|---|---|"
    );
    let extra = extra_models_for(&options.models, spec);
    let mut reached = false;
    for model in usage_candidates(spec, &built.model, &extra) {
        let (outcome, _) = run_probe_call(client, spec, &built, &model, ProbeKind::Usage).await;
        if !matches!(outcome, Outcome::Unreachable(_) | Outcome::NotApplicable(_)) {
            reached = true;
        }
        let [
            outcome_cell,
            prompt,
            completion,
            reasoning,
            total,
            verdict,
            extras,
        ] = usage_table_cells(spec.wire, &outcome);
        println!(
            "| {} | {outcome_cell} | {prompt} | {completion} | {reasoning} | {total} | {verdict} \
             | {extras} |",
            cell(&model)
        );
    }
    if reached {
        ProbeEnd::Reached
    } else {
        ProbeEnd::Unreachable
    }
}

async fn run_usage(options: &Options) -> i32 {
    let client = match build_probe_client() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    let lookup = |name: &str| std::env::var(name).ok();
    print_run_header("Live vendor usage probe", &lookup);
    println!(
        "- prompt: \"{USAGE_PROMPT}\" (numbers are recorded; response content is never printed)"
    );

    let (mut configured, mut skipped, mut failed) = (0usize, 0usize, 0usize);
    for spec in PROVIDERS.iter() {
        println!("\n## {}", spec.name);
        if let Some(var) = missing_credential(spec, &lookup) {
            println!("\nSKIPPED ({var} not set)");
            skipped += 1;
            continue;
        }
        configured += 1;
        match usage_provider(&client, spec, options).await {
            ProbeEnd::Reached => {}
            ProbeEnd::Unreachable => {
                println!("\nUNREACHABLE: no HTTP exchange with this provider completed");
                failed += 1;
            }
            ProbeEnd::NotBuilt => failed += 1,
        }
    }

    println!("\n---\n");
    println!(
        "{configured} of {} providers measured ({skipped} not configured); {failed} unreachable \
         or not buildable",
        PROVIDERS.len()
    );
    if configured == 0 {
        eprintln!("no provider was configured -- nothing was tested");
    }
    smoke_exit_code(configured, failed)
}

// ---------------------------------------------------------------------------------------------
// Effort mode (`--effort`): the Phase 51 raw-wire reasoning-effort probe (D-01)
// ---------------------------------------------------------------------------------------------

/// The effort levels probed through every level-taking form, lowest first.
const EFFORT_LEVELS: [&str; 6] = ["minimal", "low", "medium", "high", "xhigh", "max"];

/// What an effort call is for; the summary lines are computed from the roles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EffortRole {
    /// The baseline: no effort field at all.
    Default,
    /// A valid level through a form.
    Level,
    /// The off form.
    Off,
    /// The auto form (thinking on, vendor's default depth).
    Auto,
    /// An out-of-vocabulary value through a form: a parsed field rejects it.
    Invalid,
    /// `high` plus `temperature: 0.5`, detecting a sampling-with-effort rejection (Pitfall 13).
    Sampling,
    /// An explicit reasoning-token budget (at a bound, or one step outside it).
    Budget,
    /// A top-level `reasoning_effort: bogus-effort-51` on a vendor whose candidate form is not
    /// that field: a 2xx answer means the field is silently ignored (research A4).
    Detector,
}

/// One planned effort call: the form name and value label shown in the transcript, and the JSON
/// object deep-merged into the base chat body.
#[derive(Clone, Debug, PartialEq)]
struct EffortCall {
    /// The wire form: `default`, `top_level_effort`, `thinking_object`, ...
    form: &'static str,
    /// The value label: a level, `off`, `auto`, the invalid value, or `-`.
    value: String,
    role: EffortRole,
    /// Merged into the base body; `Value::Null` for the default call.
    extra: Value,
}

impl EffortCall {
    fn new(form: &'static str, value: &str, role: EffortRole, extra: Value) -> Self {
        Self {
            form,
            value: value.to_string(),
            role,
            extra,
        }
    }

    /// Relabel the call (an invalid numeric budget is shown as its number, not as the string).
    fn with_value(mut self, value: &str) -> Self {
        self.value = value.to_string();
        self
    }
}

/// Merge `extra` into `target`: objects merge key by key, anything else replaces.
fn deep_merge(target: &mut Value, extra: &Value) {
    match (target, extra) {
        (Value::Object(into), Value::Object(from)) => {
            for (key, value) in from {
                if value.is_object()
                    && let Some(existing) = into.get_mut(key)
                    && existing.is_object()
                {
                    deep_merge(existing, value);
                } else {
                    into.insert(key.clone(), value.clone());
                }
            }
        }
        (_, Value::Null) => {}
        (target, extra) => *target = extra.clone(),
    }
}

/// OpenAI-style top-level `reasoning_effort`.
fn top_level_effort(value: &str) -> Value {
    json!({"reasoning_effort": value})
}

/// Kimi-style `thinking: {type: enabled, effort}`.
fn thinking_object_effort(value: &str) -> Value {
    json!({"thinking": {"type": "enabled", "effort": value}})
}

/// The call that carries no effort field: the vendor's own default.
fn default_call() -> EffortCall {
    EffortCall::new("default", "-", EffortRole::Default, Value::Null)
}

/// One valid-level call per entry of `levels`, through `form`, each body built by `extra`.
fn level_calls(
    form: &'static str,
    levels: &[&str],
    extra: impl Fn(&str) -> Value,
) -> Vec<EffortCall> {
    levels
        .iter()
        .map(|level| EffortCall::new(form, level, EffortRole::Level, extra(level)))
        .collect()
}

/// The `high` + `temperature: 0.5` row: `extra` plus a top-level `temperature`.
fn sampling_call(form: &'static str, value: &str, mut extra: Value) -> EffortCall {
    deep_merge(&mut extra, &json!({"temperature": 0.5}));
    EffortCall::new(form, value, EffortRole::Sampling, extra)
}

/// A call whose label is the invalid value itself.
fn invalid_call(form: &'static str, extra: Value) -> EffortCall {
    EffortCall::new(form, EFFORT_INVALID_VALUE, EffortRole::Invalid, extra)
}

/// The top-level `reasoning_effort: bogus-effort-51` detector for a vendor whose candidate form
/// is not that field (research A4): a 2xx answer means the field is silently ignored.
fn detector_call() -> EffortCall {
    EffortCall::new(
        "detector",
        EFFORT_INVALID_VALUE,
        EffortRole::Detector,
        top_level_effort(EFFORT_INVALID_VALUE),
    )
}

/// The Kimi plan (research Open Question 1 and Pitfall 2): both candidate forms for every level,
/// so the transcript shows which form changes `reasoning_tokens`, then off, auto, one invalid
/// value per form and the sampling row. The sampling row uses the `thinking` object, the form the
/// vendor documents.
fn kimi_effort_plan() -> Vec<EffortCall> {
    let mut plan = vec![default_call()];
    for level in EFFORT_LEVELS {
        plan.push(EffortCall::new(
            "top_level_effort",
            level,
            EffortRole::Level,
            top_level_effort(level),
        ));
        plan.push(EffortCall::new(
            "thinking_object",
            level,
            EffortRole::Level,
            thinking_object_effort(level),
        ));
    }
    plan.push(EffortCall::new(
        "thinking_object",
        "off",
        EffortRole::Off,
        json!({"thinking": {"type": "disabled"}}),
    ));
    plan.push(EffortCall::new(
        "thinking_object",
        "auto",
        EffortRole::Auto,
        json!({"thinking": {"type": "enabled"}}),
    ));
    plan.push(invalid_call(
        "top_level_effort",
        top_level_effort(EFFORT_INVALID_VALUE),
    ));
    plan.push(invalid_call(
        "thinking_object",
        thinking_object_effort(EFFORT_INVALID_VALUE),
    ));
    plan.push(sampling_call(
        "thinking_object",
        "high+temperature=0.5",
        thinking_object_effort("high"),
    ));
    plan
}

/// The OpenAI plan: `none` is the off form, then every level, one invalid value (which is also
/// the silent-field detector) and the sampling row. `Auto` is "send nothing", so it has no call.
fn openai_effort_plan() -> Vec<EffortCall> {
    let mut plan = vec![default_call()];
    plan.push(EffortCall::new(
        "top_level_effort",
        "none",
        EffortRole::Off,
        top_level_effort("none"),
    ));
    plan.extend(level_calls(
        "top_level_effort",
        &EFFORT_LEVELS,
        top_level_effort,
    ));
    plan.push(invalid_call(
        "top_level_effort",
        top_level_effort(EFFORT_INVALID_VALUE),
    ));
    plan.push(sampling_call(
        "top_level_effort",
        "high+temperature=0.5",
        top_level_effort("high"),
    ));
    plan
}

/// The DeepSeek plan: every level through `reasoning_effort`, the `thinking` toggle for off and
/// auto, an invalid value through `reasoning_effort` (also the detector) and through
/// `thinking.type`, and the sampling row. The valid low and high pair is the effect check the
/// invalid call alone cannot give (DeepSeek documents coercion of some unknown names, A1-51-02).
fn deepseek_effort_plan() -> Vec<EffortCall> {
    let mut plan = vec![default_call()];
    plan.extend(level_calls(
        "top_level_effort",
        &EFFORT_LEVELS,
        top_level_effort,
    ));
    plan.push(EffortCall::new(
        "thinking_object",
        "off",
        EffortRole::Off,
        json!({"thinking": {"type": "disabled"}}),
    ));
    plan.push(EffortCall::new(
        "thinking_object",
        "auto",
        EffortRole::Auto,
        json!({"thinking": {"type": "enabled"}}),
    ));
    plan.push(invalid_call(
        "top_level_effort",
        top_level_effort(EFFORT_INVALID_VALUE),
    ));
    plan.push(invalid_call(
        "thinking_object",
        json!({"thinking": {"type": EFFORT_INVALID_VALUE}}),
    ));
    plan.push(sampling_call(
        "top_level_effort",
        "high+temperature=0.5",
        top_level_effort("high"),
    ));
    plan
}

/// The Z.ai plan. docs.z.ai documents two reasoning controls (accessed 2026-11-17): a
/// `thinking: {type: enabled|disabled}` object and a top-level `reasoning_effort` (`glm-5.3`:
/// `low`/`high`/`max`). Neither is live-measured, which is why the shipped wire is `Unsupported`
/// and this plan exists: every Paladin level goes through `reasoning_effort` (including those the
/// docs do not list, so the transcript shows which are accepted), the `thinking` toggle covers
/// off and auto (the docs say `glm-5.3` supports `enabled` only, so `off` is expected to be
/// refused on it), one invalid value goes through each form (the top-level one is also the
/// silent-field detector), and the sampling row follows. Its output is what would let a wire be
/// shipped (ADR-0061/ADR-0062, Phase 51 D-04).
fn zai_effort_plan() -> Vec<EffortCall> {
    let mut plan = vec![default_call()];
    plan.extend(level_calls(
        "top_level_effort",
        &EFFORT_LEVELS,
        top_level_effort,
    ));
    plan.push(EffortCall::new(
        "thinking_object",
        "off",
        EffortRole::Off,
        json!({"thinking": {"type": "disabled"}}),
    ));
    plan.push(EffortCall::new(
        "thinking_object",
        "auto",
        EffortRole::Auto,
        json!({"thinking": {"type": "enabled"}}),
    ));
    plan.push(invalid_call(
        "top_level_effort",
        top_level_effort(EFFORT_INVALID_VALUE),
    ));
    plan.push(invalid_call(
        "thinking_object",
        json!({"thinking": {"type": EFFORT_INVALID_VALUE}}),
    ));
    plan.push(sampling_call(
        "top_level_effort",
        "high+temperature=0.5",
        top_level_effort("high"),
    ));
    plan
}

/// The Grok plan: every level through `reasoning_effort`, one invalid value (also the detector)
/// and the sampling row. The chat-completions field is undocumented, so the plan only asks
/// whether the OpenAI-style field is parsed and has an effect.
fn grok_effort_plan() -> Vec<EffortCall> {
    let mut plan = vec![default_call()];
    plan.extend(level_calls(
        "top_level_effort",
        &EFFORT_LEVELS,
        top_level_effort,
    ));
    plan.push(invalid_call(
        "top_level_effort",
        top_level_effort(EFFORT_INVALID_VALUE),
    ));
    plan.push(sampling_call(
        "top_level_effort",
        "high+temperature=0.5",
        top_level_effort("high"),
    ));
    plan
}

/// `enable_thinking: true` with an explicit `thinking_budget`.
fn qwen_budget(budget: i64) -> Value {
    json!({"enable_thinking": true, "thinking_budget": budget})
}

/// The Qwen plan: the thinking toggle, the budget at its lower bound (1) and one step outside it
/// (0), an invalid budget (-1), the silent-field detector (Qwen has no levels) and a sampling row
/// with thinking on.
fn qwen_effort_plan() -> Vec<EffortCall> {
    vec![
        default_call(),
        EffortCall::new(
            "enable_thinking",
            "off",
            EffortRole::Off,
            json!({"enable_thinking": false}),
        ),
        EffortCall::new(
            "enable_thinking",
            "auto",
            EffortRole::Auto,
            json!({"enable_thinking": true}),
        ),
        EffortCall::new("thinking_budget", "1", EffortRole::Budget, qwen_budget(1)),
        EffortCall::new("thinking_budget", "0", EffortRole::Budget, qwen_budget(0)),
        invalid_call("thinking_budget", qwen_budget(-1)).with_value("-1"),
        detector_call(),
        sampling_call(
            "enable_thinking",
            "auto+temperature=0.5",
            json!({"enable_thinking": true}),
        ),
    ]
}

/// `output_config: {effort}`.
fn output_config_effort(value: &str) -> Value {
    json!({"output_config": {"effort": value}})
}

/// `output_config: {effort}` paired with `thinking: {type: adaptive}`.
fn output_config_adaptive(value: &str) -> Value {
    let mut body = output_config_effort(value);
    deep_merge(&mut body, &json!({"thinking": {"type": "adaptive"}}));
    body
}

/// `thinking: {type: enabled, budget_tokens}`.
fn anthropic_budget(tokens: u32) -> Value {
    json!({"thinking": {"type": "enabled", "budget_tokens": tokens}})
}

/// The Anthropic plan (research Open Question 3 and Pitfalls 3-4): every level twice, alone and
/// paired with adaptive thinking, so the transcript shows whether a default-off model needs the
/// pairing; the thinking toggles; an invalid effort; `budget_tokens` at its documented floor
/// (1024) and one step below it (1023); and the sampling row.
fn anthropic_effort_plan() -> Vec<EffortCall> {
    let levels = ["low", "medium", "high", "xhigh", "max"];
    let mut plan = vec![default_call()];
    plan.extend(level_calls("output_config", &levels, output_config_effort));
    plan.extend(level_calls(
        "output_config+adaptive",
        &levels,
        output_config_adaptive,
    ));
    plan.push(EffortCall::new(
        "thinking_object",
        "off",
        EffortRole::Off,
        json!({"thinking": {"type": "disabled"}}),
    ));
    plan.push(EffortCall::new(
        "thinking_object",
        "auto",
        EffortRole::Auto,
        json!({"thinking": {"type": "adaptive"}}),
    ));
    plan.push(invalid_call(
        "output_config",
        output_config_effort(EFFORT_INVALID_VALUE),
    ));
    plan.push(EffortCall::new(
        "thinking_budget",
        "1024",
        EffortRole::Budget,
        anthropic_budget(1024),
    ));
    plan.push(EffortCall::new(
        "thinking_budget",
        "1023",
        EffortRole::Budget,
        anthropic_budget(1023),
    ));
    plan.push(sampling_call(
        "output_config",
        "high+temperature=0.5",
        output_config_effort("high"),
    ));
    plan
}

/// `generationConfig.thinkingConfig.thinkingLevel`.
fn gemini_level(value: &str) -> Value {
    json!({"generationConfig": {"thinkingConfig": {"thinkingLevel": value}}})
}

/// `generationConfig.thinkingConfig.thinkingBudget`.
fn gemini_budget(value: i64) -> Value {
    json!({"generationConfig": {"thinkingConfig": {"thinkingBudget": value}}})
}

/// The Gemini plan (research A2): the documented lowercase `thinkingLevel` values plus one
/// uppercase variant, `thinkingBudget: 0` as the off form, an invalid level and an invalid
/// budget, the budget at 128 and 1, and the sampling row. The temperature lives inside
/// `generationConfig`, which the deep merge keeps beside the output cap.
fn gemini_effort_plan() -> Vec<EffortCall> {
    let mut plan = vec![default_call()];
    plan.extend(level_calls(
        "thinking_level",
        &["minimal", "low", "medium", "high"],
        gemini_level,
    ));
    plan.push(EffortCall::new(
        "thinking_level",
        "HIGH",
        EffortRole::Level,
        gemini_level("HIGH"),
    ));
    plan.push(EffortCall::new(
        "thinking_budget",
        "off",
        EffortRole::Off,
        gemini_budget(0),
    ));
    plan.push(invalid_call(
        "thinking_level",
        gemini_level(EFFORT_INVALID_VALUE),
    ));
    plan.push(invalid_call("thinking_budget", gemini_budget(-5)).with_value("-5"));
    plan.push(EffortCall::new(
        "thinking_budget",
        "128",
        EffortRole::Budget,
        gemini_budget(128),
    ));
    plan.push(EffortCall::new(
        "thinking_budget",
        "1",
        EffortRole::Budget,
        gemini_budget(1),
    ));
    let mut sampling = gemini_level("high");
    deep_merge(
        &mut sampling,
        &json!({"generationConfig": {"temperature": 0.5}}),
    );
    plan.push(EffortCall::new(
        "thinking_level",
        "high+temperature=0.5",
        EffortRole::Sampling,
        sampling,
    ));
    plan
}

/// The plan for an `ollama` or `openai_compatible` target (D-10): all four `ReasoningWire`
/// candidate forms -- the top-level field, the `thinking` object and the `enable_thinking` pair --
/// each with an invalid value, so an operator can prove which field their endpoint parses. The
/// top-level invalid value doubles as the silent-field detector.
fn self_hosted_effort_plan() -> Vec<EffortCall> {
    let mut plan = kimi_effort_plan();
    // Replace Kimi's sampling row (it rides on the `thinking` object) with the three
    // `enable_thinking` forms and a sampling row on the most widely served field.
    plan.pop();
    plan.push(EffortCall::new(
        "enable_thinking",
        "off",
        EffortRole::Off,
        json!({"enable_thinking": false}),
    ));
    plan.push(EffortCall::new(
        "enable_thinking",
        "auto",
        EffortRole::Auto,
        json!({"enable_thinking": true}),
    ));
    plan.push(EffortCall::new(
        "thinking_budget",
        "1024",
        EffortRole::Budget,
        qwen_budget(1024),
    ));
    plan.push(invalid_call("thinking_budget", qwen_budget(-1)).with_value("-1"));
    plan.push(sampling_call(
        "top_level_effort",
        "high+temperature=0.5",
        top_level_effort("high"),
    ));
    plan
}

/// The ordered effort plan for `spec`, identical for every candidate model of the provider.
fn effort_plan(spec: &ProviderSpec) -> Vec<EffortCall> {
    match spec.name {
        "OpenAI" => openai_effort_plan(),
        "Anthropic" => anthropic_effort_plan(),
        "DeepSeek" => deepseek_effort_plan(),
        "Kimi" => kimi_effort_plan(),
        "Qwen" => qwen_effort_plan(),
        "Grok" => grok_effort_plan(),
        "Gemini" => gemini_effort_plan(),
        "Z.ai" => zai_effort_plan(),
        "Ollama" | "OpenAI-compatible" => self_hosted_effort_plan(),
        _ => Vec::new(),
    }
}

/// Candidates of an `--effort` run: the `--models` ids only, without duplicates. No curated or
/// default model is added -- every call costs the operator money, so the spend is exactly the
/// confirmed candidate set.
fn effort_candidates(extra: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for model in extra {
        if !out.contains(model) {
            out.push(model.clone());
        }
    }
    out
}

/// The JSON body for one effort call: the baseline chat body under [`EFFORT_MAX_TOKENS`] with no
/// acceptance extra and no sampling parameter, plus the call's effort fields.
fn effort_body(spec: &ProviderSpec, model: &str, call: &EffortCall) -> Value {
    let mut body = request_body(spec, model, ProbeKind::Effort);
    deep_merge(&mut body, &call.extra);
    body
}

/// How an effort call ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EffortVerdict {
    /// A 2xx answer.
    Accepted,
    /// The vendor refused the request body (HTTP 400 or 422): a parsed field with a bad value.
    Rejected,
    /// Anything else: a transport failure, a rate limit, an auth failure, a 5xx, a redirect.
    Error,
}

impl EffortVerdict {
    fn label(self) -> &'static str {
        match self {
            EffortVerdict::Accepted => "accepted",
            EffortVerdict::Rejected => "rejected",
            EffortVerdict::Error => "error",
        }
    }
}

/// One measured effort call: numbers, a verdict and a bounded excerpt of a refusal body. Never the
/// response content.
#[derive(Clone, Debug, PartialEq)]
struct EffortRow {
    form: &'static str,
    value: String,
    role: EffortRole,
    /// `None` when no HTTP status was received.
    status: Option<u16>,
    finish: Option<String>,
    reasoning_tokens: Option<i64>,
    completion_tokens: Option<i64>,
    elapsed_ms: u128,
    verdict: EffortVerdict,
    /// A redacted, bounded, table-safe excerpt of a non-2xx body or transport error; `-` otherwise.
    detail: String,
}

/// Turn one exchange into a row. A transport error and every vendor-supplied string go through the
/// redact-then-bound excerpt first; a 2xx answer contributes its finish reason and usage numbers
/// only.
fn effort_row_from_reply(
    call: &EffortCall,
    wire: Wire,
    reply: Result<Reply, String>,
    api_key: &str,
    elapsed_ms: u128,
) -> EffortRow {
    let row = |status: Option<u16>, verdict: EffortVerdict, detail: String| EffortRow {
        form: call.form,
        value: call.value.clone(),
        role: call.role,
        status,
        finish: None,
        reasoning_tokens: None,
        completion_tokens: None,
        elapsed_ms,
        verdict,
        detail,
    };
    match reply {
        Err(e) => row(None, EffortVerdict::Error, excerpt(&e, api_key)),
        Ok(reply) if (200..300).contains(&reply.status) => {
            let parsed = parse_success(wire, &reply.body, api_key);
            EffortRow {
                finish: parsed.finish.as_deref().map(|f| excerpt(f, api_key)),
                reasoning_tokens: parsed.usage.reasoning,
                completion_tokens: parsed.usage.completion,
                ..row(
                    Some(reply.status),
                    EffortVerdict::Accepted,
                    parsed.note.unwrap_or_else(|| "-".to_string()),
                )
            }
        }
        Ok(reply) => {
            let verdict = if matches!(reply.status, 400 | 422) {
                EffortVerdict::Rejected
            } else {
                EffortVerdict::Error
            };
            let mut detail = excerpt(&reply.body, api_key);
            if (300..400).contains(&reply.status) {
                detail = format!("redirect not followed {detail}")
                    .trim_end()
                    .to_string();
            }
            row(Some(reply.status), verdict, detail)
        }
    }
}

/// Send one effort call and time it.
async fn run_effort_call(
    client: &reqwest::Client,
    spec: &ProviderSpec,
    built: &Built,
    model: &str,
    call: &EffortCall,
) -> EffortRow {
    let url = chat_url(spec.wire, &built.base_url, model);
    let body = effort_body(spec, model, call);
    let request = with_auth(client.post(&url).json(&body), spec.auth, &built.api_key);
    let started = Instant::now();
    let reply = exchange(request, &built.api_key).await;
    effort_row_from_reply(
        call,
        spec.wire,
        reply,
        &built.api_key,
        started.elapsed().as_millis(),
    )
}

/// A count cell: the integer or the absent marker.
fn count_cell(n: Option<i64>) -> String {
    n.map_or_else(|| "-".to_string(), |n| n.to_string())
}

/// The markdown row of one measured call.
fn effort_row_line(index: usize, row: &EffortRow) -> String {
    format!(
        "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
        index,
        row.form,
        cell(&row.value),
        row.status
            .map_or_else(|| "-".to_string(), |s| s.to_string()),
        row.finish.as_deref().map_or_else(|| "-".to_string(), cell),
        count_cell(row.reasoning_tokens),
        count_cell(row.completion_tokens),
        row.elapsed_ms,
        row.verdict.label(),
        row.detail
    )
}

const EFFORT_TABLE_HEADER: &str = "| # | form | value | status | finish | reasoning tokens | completion tokens | ms | verdict | detail |\n\
     |---|------|-------|--------|--------|------------------|-------------------|----|---------|--------|";

/// The per-form summary lines of one model's rows: whether the vendor parses the form's field
/// (its invalid value was refused), the effect check (reasoning tokens at `low` against the
/// highest level probed, or at each budget), and the detector verdict. Computed from the rows
/// only. A 2xx answer to the detector's out-of-vocabulary value is `field not parsed (silent)`.
fn form_summary_lines(rows: &[EffortRow]) -> Vec<String> {
    let mut forms: Vec<&'static str> = Vec::new();
    for row in rows {
        if row.form != "default" && row.form != "detector" && !forms.contains(&row.form) {
            forms.push(row.form);
        }
    }
    let mut lines: Vec<String> = forms
        .into_iter()
        .map(|form| {
            let in_form = || rows.iter().filter(|r| r.form == form);
            let parsed = match in_form().find(|r| r.role == EffortRole::Invalid) {
                Some(r) => match r.verdict {
                    EffortVerdict::Rejected => "yes",
                    EffortVerdict::Accepted => "no",
                    EffortVerdict::Error => "unknown",
                },
                None => "unknown",
            };
            let tokens_at = |value: &str| {
                in_form()
                    .find(|r| r.role == EffortRole::Level && r.value == value)
                    .and_then(|r| r.reasoning_tokens)
            };
            let has_levels = in_form().any(|r| r.role == EffortRole::Level);
            let budgets: Vec<String> = in_form()
                .filter(|r| r.role == EffortRole::Budget)
                .map(|r| format!("{}={}", r.value, count_cell(r.reasoning_tokens)))
                .collect();
            let effect = if has_levels {
                let top = ["max", "xhigh", "high"]
                    .into_iter()
                    .find(|v| in_form().any(|r| r.role == EffortRole::Level && r.value == *v))
                    .unwrap_or("max");
                format!(
                    "; effect: low={} {top}={}",
                    count_cell(tokens_at("low")),
                    count_cell(tokens_at(top))
                )
            } else if budgets.is_empty() {
                String::new()
            } else {
                format!("; budget: {}", budgets.join(" "))
            };
            format!("- `{form}`: field parsed: {parsed}{effect}")
        })
        .collect();
    // The detector: its own call where the vendor's candidate form is not the top-level field,
    // otherwise the top-level form's invalid value.
    let detector = rows
        .iter()
        .find(|r| r.role == EffortRole::Detector)
        .or_else(|| {
            rows.iter()
                .find(|r| r.form == "top_level_effort" && r.role == EffortRole::Invalid)
        });
    if let Some(row) = detector {
        let verdict = match row.verdict {
            EffortVerdict::Accepted => "field not parsed (silent)",
            EffortVerdict::Rejected => "field parsed (rejected)",
            EffortVerdict::Error => "unknown (the call errored)",
        };
        lines.push(format!("- detector: {verdict}"));
    }
    lines
}

/// Header facts of a provider's `--effort` section.
fn write_effort_section_facts(out: &mut String, spec: &ProviderSpec, base_url: &str, model: &str) {
    let cap = match spec.wire {
        Wire::OpenAiChat => spec.cap_field,
        Wire::AnthropicMessages => "max_tokens",
        Wire::GeminiGenerate => "generationConfig.maxOutputTokens",
    };
    let _ = writeln!(out, "\n- base URL: `{}`", redact_url(base_url));
    let _ = writeln!(
        out,
        "- chat endpoint: `POST {}`; credential header `{}` (name only, value never printed)",
        redact_url(&chat_url(spec.wire, base_url, model)),
        spec.auth.header_name()
    );
    let _ = writeln!(
        out,
        "- every call carries `{cap}` = {EFFORT_MAX_TOKENS}, a {PROBE_TIMEOUT_SECS} s timeout, \
         no acceptance extra; redirects are never followed"
    );
}

/// The offline `--effort` plan: every planned call for all ten providers, with no network access
/// and no credential read. Only the `--models` ids are candidates.
fn render_effort_dry_run(models: &[(String, Vec<String>)]) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "# Live vendor effort probe plan (--effort --dry-run)\n"
    );
    let _ = writeln!(
        out,
        "- no network access was made and no credential was read"
    );
    let _ = writeln!(out, "- prompt: \"{USAGE_PROMPT}\"");
    let _ = writeln!(
        out,
        "- invalid value: `{EFFORT_INVALID_VALUE}`; output cap {EFFORT_MAX_TOKENS} tokens per call"
    );
    let mut total_calls = 0usize;
    for spec in PROVIDERS.iter() {
        let _ = writeln!(out, "\n## {}", spec.name);
        let base_url = spec.default_base_url.map_or_else(
            || "<OPENAI_COMPATIBLE_BASE_URL>".to_string(),
            str::to_string,
        );
        write_effort_section_facts(&mut out, spec, &base_url, spec.default_model);
        let _ = writeln!(
            out,
            "- credential variables required: {}",
            spec.cred_vars
                .iter()
                .map(|v| format!("`{v}`"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let plan = effort_plan(spec);
        let candidates = effort_candidates(&extra_models_for(models, spec));
        let _ = writeln!(out, "\n### Candidate models\n");
        if candidates.is_empty() {
            let _ = writeln!(
                out,
                "- none (pass `--models {}=<id>[,<id>...]`; the effort modes probe no default)",
                spec.name.to_ascii_lowercase()
            );
        }
        for model in &candidates {
            let _ = writeln!(out, "- `{model}`: {} calls", plan.len());
            total_calls += plan.len();
        }
        let _ = writeln!(out, "\n### Planned calls (run once per candidate model)\n");
        if plan.is_empty() {
            let _ = writeln!(out, "- no effort plan is defined for this provider");
            continue;
        }
        let _ = writeln!(
            out,
            "| # | form | value | role | body extras |\n|---|------|-------|------|-------------|"
        );
        for (i, call) in plan.iter().enumerate() {
            let _ = writeln!(
                out,
                "| {} | {} | {} | {:?} | {} |",
                i + 1,
                call.form,
                cell(&call.value),
                call.role,
                if call.extra.is_null() {
                    "-".to_string()
                } else {
                    format!("`{}`", cell(&call.extra.to_string()))
                }
            );
        }
    }
    let _ = writeln!(out, "\n- total planned calls: {total_calls}");
    out
}

async fn effort_provider(
    client: &reqwest::Client,
    spec: &ProviderSpec,
    options: &Options,
) -> ProbeEnd {
    let candidates = effort_candidates(&extra_models_for(&options.models, spec));
    let plan = effort_plan(spec);
    if plan.is_empty() {
        println!("\nNOT MEASURED: no effort plan is defined for this provider");
        return ProbeEnd::NotBuilt;
    }
    let built = match (spec.build)() {
        Ok(b) => b,
        Err(e) => {
            println!(
                "\nNOT MEASURED: the adapter could not be built from the environment: {}",
                excerpt(&e, "")
            );
            return ProbeEnd::NotBuilt;
        }
    };
    let mut facts = String::new();
    write_effort_section_facts(&mut facts, spec, &built.base_url, "{model}");
    print!("{facts}");
    let mut reached = false;
    for model in candidates {
        println!("\n### {model}\n");
        println!("{EFFORT_TABLE_HEADER}");
        let mut rows: Vec<EffortRow> = Vec::new();
        for (i, call) in plan.iter().enumerate() {
            let row = run_effort_call(client, spec, &built, &model, call).await;
            if row.status.is_some() {
                reached = true;
            }
            println!("{}", effort_row_line(i + 1, &row));
            rows.push(row);
        }
        println!();
        for line in form_summary_lines(&rows) {
            println!("{line}");
        }
    }
    if reached {
        ProbeEnd::Reached
    } else {
        ProbeEnd::Unreachable
    }
}

async fn run_effort(options: &Options) -> i32 {
    let client = match build_probe_client() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    let lookup = |name: &str| std::env::var(name).ok();
    print_run_header("Live vendor effort probe", &lookup);
    println!(
        "- prompt: \"{USAGE_PROMPT}\"; every call capped at {EFFORT_MAX_TOKENS} output tokens \
         (numbers and verdicts are recorded; response content is never printed)"
    );

    let (mut configured, mut skipped, mut failed) = (0usize, 0usize, 0usize);
    for spec in PROVIDERS.iter() {
        println!("\n## {}", spec.name);
        if let Some(var) = missing_credential(spec, &lookup) {
            println!("\nSKIPPED ({var} not set)");
            skipped += 1;
            continue;
        }
        if effort_candidates(&extra_models_for(&options.models, spec)).is_empty() {
            println!("\nNOT PROBED: no `--models` candidate for this provider");
            skipped += 1;
            continue;
        }
        configured += 1;
        match effort_provider(&client, spec, options).await {
            ProbeEnd::Reached => {}
            ProbeEnd::Unreachable => {
                println!("\nUNREACHABLE: no HTTP exchange with this provider completed");
                failed += 1;
            }
            ProbeEnd::NotBuilt => failed += 1,
        }
    }

    println!("\n---\n");
    println!(
        "{configured} of {} providers probed ({skipped} not configured or without candidates); \
         {failed} unreachable or not buildable",
        PROVIDERS.len()
    );
    if configured == 0 {
        eprintln!("no provider was configured with a candidate -- nothing was tested");
    }
    smoke_exit_code(configured, failed)
}

// ---------------------------------------------------------------------------------------------
// Effort smoke (`--effort-smoke`): the shipped adapters' effort path (REASON-03)
// ---------------------------------------------------------------------------------------------

/// The optional caps an `--effort-smoke` run applies to each adapter's config.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SmokeKnobs {
    /// `--max-tokens N`: the config's output budget.
    max_tokens: Option<u32>,
    /// `--timeout-seconds S`: the config's request timeout.
    timeout_seconds: Option<u64>,
}

/// Build one provider's adapter exactly as a consumer would -- `*Config::from_env()` -- with the
/// optional caps applied through the shipped `with_max_tokens` / `with_timeout_seconds` builders.
fn build_smoke_port(name: &str, knobs: SmokeKnobs) -> Result<Box<dyn LlmPort>, String> {
    macro_rules! smoke_port {
        ($config:ty, $adapter:ty) => {{
            let mut config = <$config>::from_env()?;
            if let Some(max_tokens) = knobs.max_tokens {
                config = config.with_max_tokens(max_tokens);
            }
            if let Some(timeout_seconds) = knobs.timeout_seconds {
                config = config.with_timeout_seconds(timeout_seconds);
            }
            let adapter = <$adapter>::new(config).map_err(|e| e.to_string())?;
            Ok(Box::new(adapter) as Box<dyn LlmPort>)
        }};
    }
    match name {
        "OpenAI" => smoke_port!(OpenAIConfig, OpenAIAdapter),
        "Anthropic" => smoke_port!(AnthropicConfig, AnthropicAdapter),
        "DeepSeek" => smoke_port!(DeepSeekConfig, DeepSeekAdapter),
        "Kimi" => smoke_port!(KimiConfig, KimiAdapter),
        "Qwen" => smoke_port!(QwenConfig, QwenAdapter),
        "Grok" => smoke_port!(GrokConfig, GrokAdapter),
        "Gemini" => smoke_port!(GeminiConfig, GeminiAdapter),
        "Z.ai" => smoke_port!(ZaiConfig, ZaiAdapter),
        "Ollama" => smoke_port!(OllamaConfig, OllamaAdapter),
        "OpenAI-compatible" => smoke_port!(OpenAiCompatibleConfig, OpenAiCompatibleAdapter),
        other => Err(format!("no adapter builder for provider `{other}`")),
    }
}

/// Which levels an adapter's own profile lets the smoke send.
#[derive(Debug, PartialEq, Eq)]
enum SmokeSelection {
    /// The lowest and highest admitted level (one entry when only one level is listed).
    Send(Vec<ReasoningEffort>),
    /// Nothing is sent; the text says which state the profile is in.
    Nothing(String),
}

/// Pick the levels to send from `profile.effort`: the lowest and the highest level the model
/// lists. Any other state sends nothing and says so.
fn smoke_selection(profile: Option<&ModelProfile>) -> SmokeSelection {
    let Some(profile) = profile else {
        return SmokeSelection::Nothing("no model profile".to_string());
    };
    match &profile.effort {
        EffortSupport::Supported(levels) => match (levels.levels.first(), levels.levels.last()) {
            (Some(lowest), Some(highest)) if lowest == highest => {
                SmokeSelection::Send(vec![*lowest])
            }
            (Some(lowest), Some(highest)) => SmokeSelection::Send(vec![*lowest, *highest]),
            _ => SmokeSelection::Nothing("the profile lists no levels".to_string()),
        },
        EffortSupport::Unmeasured => SmokeSelection::Nothing("effort unmeasured".to_string()),
        EffortSupport::WireUnsupported => {
            SmokeSelection::Nothing("effort wire unsupported".to_string())
        }
        EffortSupport::NoReasoning => SmokeSelection::Nothing("model has no reasoning".to_string()),
        _ => SmokeSelection::Nothing("effort support state not recognised".to_string()),
    }
}

/// One adapter-path request, or the statement that nothing was sent. Numbers, labels and the two
/// metadata values only -- never the response content.
#[derive(Clone, Debug, PartialEq)]
struct SmokeRow {
    model: String,
    /// The level sent, or `-` when nothing was sent.
    requested: String,
    /// `Ok`, `UnsupportedParameter: <reason>`, `error: <excerpt>` or `not sent: <why>`.
    outcome: String,
    finish: Option<String>,
    reasoning_tokens: Option<u32>,
    completion_tokens: Option<u32>,
    /// The `paladin.reasoning_requested` metadata value, `-` when absent.
    meta_requested: String,
    /// The `paladin.reasoning_effective` metadata value, `-` when absent.
    meta_effective: String,
    elapsed_ms: u128,
}

/// A finish reason as a fixed label; `Error(text)` never exposes its text.
fn finish_label(finish: &FinishReason) -> &'static str {
    match finish {
        FinishReason::Stop => "stop",
        FinishReason::Length => "length",
        FinishReason::ContentFilter => "content_filter",
        FinishReason::FunctionCall => "function_call",
        FinishReason::Error(_) => "error",
    }
}

/// Send the lowest and highest admitted level through `port` for one model.
async fn smoke_model(port: &dyn LlmPort, model: &str, api_key: &str) -> Vec<SmokeRow> {
    let blank = |requested: &str, outcome: String| SmokeRow {
        model: model.to_string(),
        requested: requested.to_string(),
        outcome,
        finish: None,
        reasoning_tokens: None,
        completion_tokens: None,
        meta_requested: "-".to_string(),
        meta_effective: "-".to_string(),
        elapsed_ms: 0,
    };
    let profile = port.model_profile(model);
    let levels = match smoke_selection(profile.as_ref()) {
        SmokeSelection::Send(levels) => levels,
        SmokeSelection::Nothing(why) => return vec![blank("-", format!("not sent: {why}"))],
    };
    let mut rows = Vec::new();
    for level in levels {
        let prompt = match PromptItem::new(PromptType::User(UserPrompt {
            query: USAGE_PROMPT.to_string(),
            context: None,
        })) {
            Ok(prompt) => prompt,
            Err(e) => {
                rows.push(blank(
                    &level.to_string(),
                    format!(
                        "error: could not construct the prompt: {}",
                        excerpt(&e.to_string(), api_key)
                    ),
                ));
                continue;
            }
        };
        let request = LlmRequest::new(model.to_string(), prompt).with_reasoning(level);
        let started = Instant::now();
        let result = port.generate(request).await;
        let elapsed_ms = started.elapsed().as_millis();
        let mut row = blank(&level.to_string(), String::new());
        row.elapsed_ms = elapsed_ms;
        match result {
            Ok(response) => {
                row.outcome = "Ok".to_string();
                row.finish = Some(finish_label(&response.finish_reason).to_string());
                row.reasoning_tokens = response.usage.reasoning_tokens;
                row.completion_tokens = Some(response.usage.completion_tokens);
                let meta = |key: &str| {
                    response
                        .metadata
                        .get(key)
                        .map_or_else(|| "-".to_string(), |v| excerpt(v, api_key))
                };
                row.meta_requested = meta(REASONING_REQUESTED_METADATA_KEY);
                row.meta_effective = meta(REASONING_EFFECTIVE_METADATA_KEY);
            }
            Err(LlmError::UnsupportedParameter { reason, .. }) => {
                row.outcome = format!("UnsupportedParameter: {}", excerpt(&reason, api_key));
            }
            Err(other) => {
                row.outcome = format!("error: {}", excerpt(&other.to_string(), api_key));
            }
        }
        rows.push(row);
    }
    rows
}

const SMOKE_TABLE_HEADER: &str = "| model | requested | outcome | finish | reasoning tokens | completion tokens | paladin.reasoning_requested | paladin.reasoning_effective | ms |\n\
     |-------|-----------|---------|--------|------------------|-------------------|-----------------------------|-----------------------------|----|";

/// The markdown row of one smoke request.
fn smoke_row_line(model: &str, row: &SmokeRow) -> String {
    format!(
        "| {} | {} | {} | {} | {} | {} | {} | {} | {} |",
        cell(model),
        cell(&row.requested),
        cell(&row.outcome),
        row.finish.as_deref().map_or_else(|| "-".to_string(), cell),
        count_cell(row.reasoning_tokens.map(i64::from)),
        count_cell(row.completion_tokens.map(i64::from)),
        cell(&row.meta_requested),
        cell(&row.meta_effective),
        row.elapsed_ms
    )
}

/// The offline `--effort-smoke` plan: for every `--models` candidate, the two adapter calls a run
/// would make. No adapter is built, so no credential is read; the levels themselves come from the
/// adapter's own profile at run time.
fn render_effort_smoke_dry_run(
    models: &[(String, Vec<String>)],
    max_tokens: Option<u32>,
    timeout_seconds: Option<u64>,
) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "# Live vendor effort smoke plan (--effort-smoke --dry-run)\n"
    );
    let _ = writeln!(
        out,
        "- no network access was made and no credential was read"
    );
    let _ = writeln!(out, "- prompt: \"{USAGE_PROMPT}\"");
    let _ = writeln!(
        out,
        "- output budget: {}; timeout: {}",
        max_tokens.map_or_else(
            || "the adapter's own default".to_string(),
            |n| format!("{n} tokens")
        ),
        timeout_seconds.map_or_else(
            || "the adapter's own default".to_string(),
            |s| format!("{s} s")
        )
    );
    let mut total_calls = 0usize;
    for spec in PROVIDERS.iter() {
        let _ = writeln!(out, "\n## {}", spec.name);
        let _ = writeln!(
            out,
            "- credential variables required: {}",
            spec.cred_vars
                .iter()
                .map(|v| format!("`{v}`"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let candidates = effort_candidates(&extra_models_for(models, spec));
        let _ = writeln!(out, "\n### Planned adapter calls\n");
        if candidates.is_empty() {
            let _ = writeln!(
                out,
                "- none (pass `--models {}=<id>[,<id>...]`; the effort modes probe no default)",
                spec.name.to_ascii_lowercase()
            );
        }
        for model in &candidates {
            let _ = writeln!(
                out,
                "- `{model}`: 2 adapter calls (`generate` through the shipped adapter with \
                 `LlmRequest::with_reasoning` at the lowest and the highest level \
                 `model_profile(model).effort` admits, read at run time; a model whose profile \
                 admits no level sends nothing)"
            );
            total_calls += 2;
        }
    }
    let _ = writeln!(out, "\n- total planned adapter calls: {total_calls}");
    out
}

async fn effort_smoke_provider(spec: &ProviderSpec, options: &Options) -> ProbeEnd {
    let knobs = SmokeKnobs {
        max_tokens: options.max_tokens,
        timeout_seconds: options.timeout_seconds,
    };
    let port = match build_smoke_port(spec.name, knobs) {
        Ok(port) => port,
        Err(e) => {
            println!(
                "\nNOT MEASURED: the adapter could not be built from the environment: {}",
                excerpt(&e, "")
            );
            return ProbeEnd::NotBuilt;
        }
    };
    // The credential, held only to redact it from any printed text.
    let api_key = std::env::var(spec.cred_vars[0]).unwrap_or_default();
    println!("\n{SMOKE_TABLE_HEADER}");
    let mut reached = false;
    for model in effort_candidates(&extra_models_for(&options.models, spec)) {
        for row in smoke_model(port.as_ref(), &model, &api_key).await {
            if row.outcome == "Ok" || row.outcome.starts_with("UnsupportedParameter") {
                reached = true;
            }
            println!("{}", smoke_row_line(&model, &row));
        }
    }
    if reached {
        ProbeEnd::Reached
    } else {
        ProbeEnd::Unreachable
    }
}

async fn run_effort_smoke(options: &Options) -> i32 {
    let lookup = |name: &str| std::env::var(name).ok();
    print_run_header("Live vendor effort smoke (adapter path)", &lookup);
    println!(
        "- prompt: \"{USAGE_PROMPT}\"; two requests per candidate through the shipped adapter \
         (numbers and metadata values are recorded; response content is never printed)"
    );

    let (mut configured, mut skipped, mut failed) = (0usize, 0usize, 0usize);
    for spec in PROVIDERS.iter() {
        println!("\n## {}", spec.name);
        if let Some(var) = missing_credential(spec, &lookup) {
            println!("\nSKIPPED ({var} not set)");
            skipped += 1;
            continue;
        }
        if effort_candidates(&extra_models_for(&options.models, spec)).is_empty() {
            println!("\nNOT PROBED: no `--models` candidate for this provider");
            skipped += 1;
            continue;
        }
        configured += 1;
        match effort_smoke_provider(spec, options).await {
            ProbeEnd::Reached => {}
            ProbeEnd::Unreachable => {
                println!("\nNOTHING SENT OR ANSWERED: no request produced an `Ok` or a refusal");
                failed += 1;
            }
            ProbeEnd::NotBuilt => failed += 1,
        }
    }

    println!("\n---\n");
    println!(
        "{configured} of {} providers smoked ({skipped} not configured or without candidates); \
         {failed} without an answer or not buildable",
        PROVIDERS.len()
    );
    if configured == 0 {
        eprintln!("no provider was configured with a candidate -- nothing was tested");
    }
    smoke_exit_code(configured, failed)
}

// ---------------------------------------------------------------------------------------------
// Responses mode (`--responses`): the Phase 66 raw-wire probe of the OpenAI Responses endpoint
// ---------------------------------------------------------------------------------------------

/// Per-call client timeout of a `--responses` run (D-02 placeholder, 30 minutes). Independent of
/// [`PROBE_TIMEOUT_SECS`]: a pro model's reasoning call routinely outlives 120 s, so the shared
/// probe timeout would cut every one. `--timeout-seconds` overrides it.
const RESPONSES_PROBE_TIMEOUT_SECS: u64 = 1800;
/// The one fixed prompt every `/responses` and chat probe call sends (a short multi-step sum a
/// reasoning model reasons about).
const RESPONSES_PROMPT: &str =
    "What is 17 multiplied by 23? Work it out, then answer with the number only.";
/// The prompt of the JSON-mode items: JSON modes refuse a prompt that never mentions JSON.
const RESPONSES_JSON_PROMPT: &str = PROBE_JSON_PROMPT;
/// Output cap of the baseline and of every sweep item.
const RESPONSES_BASELINE_CAP: u32 = 512;
/// Output cap of the streamed items that need room for a reasoning summary (P-03, P-09).
const RESPONSES_STREAM_CAP: u32 = 1024;
/// Output cap of the client-side abort call (P-14): bounds what a dropped request could bill.
const RESPONSES_ABORT_CAP: u32 = 2048;
/// Output cap of every control-model call.
const RESPONSES_CONTROL_CAP: u32 = 256;
/// The `max_output_tokens` floor the spec documents (R-03); P-07 probes one token either side.
const RESPONSES_CAP_FLOOR: u32 = 16;
/// Default client-side abort of P-14.
const RESPONSES_DEFAULT_ABORT_SECS: u64 = 20;
/// Effort values of the P-05 sweep.
const RESPONSES_EFFORT_LEVELS: [&str; 7] =
    ["none", "minimal", "low", "medium", "high", "xhigh", "max"];
/// The out-of-vocabulary values the sweeps send: a vendor that parses the field rejects them.
const RESPONSES_INVALID_EFFORT: &str = "bogus-effort-66";
const RESPONSES_INVALID_SUMMARY: &str = "bogus-summary-66";
/// Summary levels of P-09.
const RESPONSES_SUMMARY_LEVELS: [&str; 3] = ["auto", "concise", "detailed"];
/// The items an operator may add with `--optional`.
const RESPONSES_OPTIONAL_ITEMS: [&str; 3] = ["P-14", "P-17", "P-19"];
/// The value flags of `--responses`.
const RESPONSES_VALUE_FLAGS: [&str; 5] = [
    "--control-model",
    "--max-calls",
    "--long-call-cap",
    "--optional",
    "--abort-after-seconds",
];
/// The `Idempotency-Key` of P-17: fixed, so the two calls carry the same key.
const RESPONSES_IDEMPOTENCY_KEY: &str = "paladin-probe-66-p17";
/// Request keys that must never appear on a probe request to `/responses`: each would let the
/// vendor chain the call to an earlier response or enlist server-side state (D-12, T-66-04).
const RESPONSES_FORBIDDEN_KEYS: [&str; 4] = [
    "previous_response_id",
    "conversation",
    "tools",
    "tool_choice",
];
/// A 1x1 PNG, base64: the constant image of P-11.
const RESPONSES_TINY_PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";

/// What each probe item measures, for the dry-run's count table. Exactly P-01 to P-19.
const RESPONSES_ITEMS: [(&str, &str); 19] = [
    ("P-01", "buffered baseline"),
    ("P-02", "tiny output caps (16, 64)"),
    ("P-03", "streamed, effort medium"),
    (
        "P-04",
        "forced incomplete, buffered and streamed (usage on incomplete)",
    ),
    ("P-05", "effort sweep and one invalid value"),
    ("P-06", "stream recorder fields of every streamed row"),
    ("P-07", "output-cap floor (15, 16)"),
    ("P-08", "temperature and top_p acceptance"),
    ("P-09", "reasoning.summary levels, buffered and streamed"),
    ("P-10", "text.format json_object and json_schema"),
    ("P-11", "input_image data URL (auto, low)"),
    ("P-12", "message `phase` values seen"),
    ("P-13", "one long streamed high-effort call"),
    (
        "P-14",
        "streamed call aborted client-side (owner attests billing)",
    ),
    ("P-15", "the same id on the chat endpoint"),
    ("P-16", "control model on /responses"),
    ("P-17", "same Idempotency-Key twice (control model)"),
    (
        "P-18",
        "output_tokens against the cap (from the incomplete and long-call rows)",
    ),
    ("P-19", "background: true with store: false (control model)"),
];

/// How a planned call is delivered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Delivery {
    /// `POST /responses`, `stream: false`.
    Buffered,
    /// `POST /responses`, `stream: true`.
    Streamed,
    /// `POST /chat/completions` (item P-15: the id is expected to be refused there).
    ChatEndpoint,
}

impl Delivery {
    fn label(self) -> &'static str {
        match self {
            Delivery::Buffered => "buffered",
            Delivery::Streamed => "streamed",
            Delivery::ChatEndpoint => "chat endpoint",
        }
    }

    fn endpoint(self) -> &'static str {
        match self {
            Delivery::Buffered | Delivery::Streamed => "/responses",
            Delivery::ChatEndpoint => "/chat/completions",
        }
    }
}

/// One planned wire call.
#[derive(Clone, Debug, PartialEq)]
struct ResponsesCall {
    /// The probe item, `P-01` to `P-19`.
    item: &'static str,
    model: String,
    delivery: Delivery,
    /// The path under the base URL.
    endpoint: &'static str,
    /// The output cap sent (`max_output_tokens`, or `max_completion_tokens` on the chat endpoint).
    max_output_tokens: Option<u32>,
    /// A short description of what this call changes in the body, printed by `--dry-run`.
    label: String,
    /// The item's own body mutation, deep-merged over the fixed base body.
    patch: Value,
    /// An `Idempotency-Key` header (P-17 only).
    idempotency_key: Option<&'static str>,
    /// The call is aborted client-side after `--abort-after-seconds` (P-14 only).
    abort: bool,
}

impl ResponsesCall {
    fn new(
        item: &'static str,
        model: &str,
        delivery: Delivery,
        max_output_tokens: Option<u32>,
        label: impl Into<String>,
        patch: Value,
    ) -> Self {
        Self {
            item,
            model: model.to_string(),
            delivery,
            endpoint: delivery.endpoint(),
            max_output_tokens,
            label: label.into(),
            patch,
            idempotency_key: None,
            abort: false,
        }
    }
}

/// `{"reasoning": {"effort": <level>}}`.
fn effort_patch(level: &str) -> Value {
    json!({"reasoning": {"effort": level}})
}

/// `{"reasoning": {"effort": "medium", "summary": <level>}}`.
fn summary_patch(level: &str) -> Value {
    json!({"reasoning": {"effort": "medium", "summary": level}})
}

/// Effort `medium` plus one sampling field: the same one-field-at-a-time sweep the Phase 50.1
/// probe used, so a seeded row can say `Range`, `Fixed` or `NotSent` from measurements.
fn sampling_patch(field: &str, value: f64) -> Value {
    let mut patch = effort_patch("medium");
    patch[field] = json!(value);
    patch
}

/// The P-11 body mutation: the prompt plus one tiny image part with an explicit `detail` (the
/// spec requires it).
fn image_patch(detail: &str) -> Value {
    json!({"input": [{"role": "user", "content": [
        {"type": "input_text", "text": RESPONSES_PROMPT},
        {"type": "input_image", "image_url": format!("data:image/png;base64,{RESPONSES_TINY_PNG}"), "detail": detail},
    ]}]})
}

/// The calls one candidate model gets: P-01 to P-05, P-07 to P-11, P-13 and P-14 when asked for,
/// and P-15. P-06, P-12 and P-18 are derived from these rows and send nothing of their own.
fn candidate_calls(
    model: &str,
    long_call_cap: Option<u32>,
    optional: &[&str],
) -> Vec<ResponsesCall> {
    use Delivery::{Buffered, ChatEndpoint, Streamed};
    let mut calls = Vec::new();
    let mut add = |item, delivery, cap, label: &str, patch| {
        calls.push(ResponsesCall::new(item, model, delivery, cap, label, patch));
    };
    add(
        "P-01",
        Buffered,
        Some(RESPONSES_BASELINE_CAP),
        "baseline, no effort",
        Value::Null,
    );
    for cap in [16, 64] {
        add(
            "P-02",
            Buffered,
            Some(cap),
            &format!("output cap {cap}"),
            Value::Null,
        );
    }
    add(
        "P-03",
        Streamed,
        Some(RESPONSES_STREAM_CAP),
        "reasoning.effort=medium",
        effort_patch("medium"),
    );
    for delivery in [Buffered, Streamed] {
        add(
            "P-04",
            delivery,
            Some(RESPONSES_CAP_FLOOR),
            "reasoning.effort=medium, forcing incomplete",
            effort_patch("medium"),
        );
    }
    for level in RESPONSES_EFFORT_LEVELS
        .iter()
        .copied()
        .chain([RESPONSES_INVALID_EFFORT])
    {
        add(
            "P-05",
            Buffered,
            Some(RESPONSES_BASELINE_CAP),
            &format!("reasoning.effort={level}"),
            effort_patch(level),
        );
    }
    for cap in [RESPONSES_CAP_FLOOR - 1, RESPONSES_CAP_FLOOR] {
        add(
            "P-07",
            Buffered,
            Some(cap),
            &format!("output cap {cap}"),
            Value::Null,
        );
    }
    for (field, value) in [
        ("temperature", 0.0),
        ("temperature", 0.5),
        ("temperature", 1.0),
        ("temperature", 1.01),
        ("top_p", 0.5),
    ] {
        add(
            "P-08",
            Buffered,
            Some(RESPONSES_BASELINE_CAP),
            &format!("reasoning.effort=medium, {field}={value:.2}"),
            sampling_patch(field, value),
        );
    }
    for level in RESPONSES_SUMMARY_LEVELS
        .iter()
        .copied()
        .chain([RESPONSES_INVALID_SUMMARY])
    {
        for delivery in [Buffered, Streamed] {
            add(
                "P-09",
                delivery,
                Some(RESPONSES_STREAM_CAP),
                &format!("reasoning.effort=medium, reasoning.summary={level}"),
                summary_patch(level),
            );
        }
    }
    let mut json_object = json!({"input": [{"role": "user", "content": RESPONSES_JSON_PROMPT}]});
    json_object["text"] = json!({"format": {"type": "json_object"}});
    add(
        "P-10",
        Buffered,
        Some(RESPONSES_BASELINE_CAP),
        "text.format=json_object",
        json_object,
    );
    let mut json_schema = json!({"input": [{"role": "user", "content": RESPONSES_JSON_PROMPT}]});
    json_schema["text"] = json!({"format": {
        "type": "json_schema", "name": "probe_answer", "strict": true,
        "schema": {"type": "object", "properties": {"answer": {"type": "string"}},
                   "required": ["answer"], "additionalProperties": false},
    }});
    add(
        "P-10",
        Buffered,
        Some(RESPONSES_BASELINE_CAP),
        "text.format=json_schema (flat, strict)",
        json_schema,
    );
    for detail in ["auto", "low"] {
        add(
            "P-11",
            Buffered,
            Some(RESPONSES_BASELINE_CAP),
            &format!("input_image detail={detail}"),
            image_patch(detail),
        );
    }
    if let Some(cap) = long_call_cap {
        add(
            "P-13",
            Streamed,
            Some(cap),
            "reasoning.effort=high, long call",
            effort_patch("high"),
        );
    }
    if optional.contains(&"P-14") {
        let mut call = ResponsesCall::new(
            "P-14",
            model,
            Streamed,
            Some(RESPONSES_ABORT_CAP),
            "reasoning.effort=high, aborted client-side",
            effort_patch("high"),
        );
        call.abort = true;
        calls.push(call);
    }
    calls.push(ResponsesCall::new(
        "P-15",
        model,
        ChatEndpoint,
        Some(RESPONSES_CAP_FLOOR),
        "the same id on /chat/completions",
        Value::Null,
    ));
    calls
}

/// The calls the control model gets: P-16, and P-17 and P-19 when opted in.
fn control_calls(model: &str, optional: &[&str]) -> Vec<ResponsesCall> {
    let cap = Some(RESPONSES_CONTROL_CAP);
    let mut calls = vec![ResponsesCall::new(
        "P-16",
        model,
        Delivery::Buffered,
        cap,
        "control model on /responses",
        Value::Null,
    )];
    if optional.contains(&"P-17") {
        for _ in 0..2 {
            let mut call = ResponsesCall::new(
                "P-17",
                model,
                Delivery::Buffered,
                cap,
                "same Idempotency-Key header",
                Value::Null,
            );
            call.idempotency_key = Some(RESPONSES_IDEMPOTENCY_KEY);
            calls.push(call);
        }
    }
    if optional.contains(&"P-19") {
        calls.push(ResponsesCall::new(
            "P-19",
            model,
            Delivery::Buffered,
            cap,
            "background=true with store=false",
            json!({"background": true}),
        ));
    }
    calls
}

/// The full ordered call plan: per candidate its items in order, then the control model's. The
/// builder proposes no model id of its own (D-10): `candidates` is whatever `--models openai=`
/// named, and the control model only what `--control-model` named.
fn responses_plan(
    candidates: &[String],
    control: Option<&str>,
    long_call_cap: Option<u32>,
    optional: &[&str],
) -> Vec<ResponsesCall> {
    let mut plan: Vec<ResponsesCall> = candidates
        .iter()
        .flat_map(|model| candidate_calls(model, long_call_cap, optional))
        .collect();
    if let Some(control) = control {
        plan.extend(control_calls(control, optional));
    }
    plan
}

/// The request body of one planned call. For `/responses`: the model, one user message, `store:
/// false` and `stream`, the output cap, then only the item's own mutation. Retention is never
/// switched back on and none of [`RESPONSES_FORBIDDEN_KEYS`] is ever sent, whatever a patch says.
fn responses_body(call: &ResponsesCall) -> Value {
    if call.delivery == Delivery::ChatEndpoint {
        let mut body = json!({
            "model": call.model,
            "messages": [{"role": "user", "content": RESPONSES_PROMPT}],
        });
        if let Some(cap) = call.max_output_tokens {
            body["max_completion_tokens"] = json!(cap);
        }
        return body;
    }
    let mut body = json!({
        "model": call.model,
        "input": [{"role": "user", "content": RESPONSES_PROMPT}],
        "store": false,
        "stream": call.delivery == Delivery::Streamed,
    });
    if let Some(cap) = call.max_output_tokens {
        body["max_output_tokens"] = json!(cap);
    }
    deep_merge(&mut body, &call.patch);
    body["store"] = json!(false);
    if let Some(object) = body.as_object_mut() {
        for key in RESPONSES_FORBIDDEN_KEYS {
            object.remove(key);
        }
    }
    body
}

/// The RESP-09 spend ceiling: a plan above `max_calls` sends nothing; a plan equal to it runs.
fn check_ceiling(planned: usize, max_calls: usize) -> Result<(), String> {
    if planned > max_calls {
        Err(format!(
            "the plan has {planned} calls but --max-calls is {max_calls}; nothing was sent"
        ))
    } else {
        Ok(())
    }
}

/// Apply one `--responses` value flag to `options`.
fn set_responses_flag(options: &mut Options, flag: &str, value: &str) -> Result<(), String> {
    match flag {
        "--control-model" => {
            if !valid_model_id(value) {
                return Err(format!(
                    "`--control-model`: `{value}` is not a plausible model id"
                ));
            }
            options.control_model = Some(value.to_string());
        }
        "--max-calls" => options.max_calls = Some(positive("--max-calls", value)?),
        "--long-call-cap" => options.long_call_cap = Some(positive("--long-call-cap", value)?),
        "--abort-after-seconds" => {
            options.abort_after_seconds = Some(positive("--abort-after-seconds", value)?);
        }
        "--optional" => {
            for id in value.split(',') {
                let id = id.trim().to_ascii_uppercase();
                if !RESPONSES_OPTIONAL_ITEMS.contains(&id.as_str()) {
                    return Err(format!(
                        "`--optional` takes only {}, got `{id}`",
                        RESPONSES_OPTIONAL_ITEMS.join(", ")
                    ));
                }
                if !options.optional.contains(&id) {
                    options.optional.push(id);
                }
            }
        }
        other => return Err(format!("unknown argument `{other}`")),
    }
    Ok(())
}

/// The candidate ids named with `--models openai=...`, without duplicates.
fn responses_candidates(options: &Options) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for id in options.models.iter().flat_map(|(_, ids)| ids) {
        if !out.contains(id) {
            out.push(id.clone());
        }
    }
    out
}

/// The cross-flag rules of `--responses`, run once after the arguments are parsed.
fn validate_responses_options(options: &Options) -> Result<(), String> {
    if !options.responses {
        for (set, flag) in [
            (options.control_model.is_some(), "--control-model"),
            (options.max_calls.is_some(), "--max-calls"),
            (options.long_call_cap.is_some(), "--long-call-cap"),
            (!options.optional.is_empty(), "--optional"),
            (
                options.abort_after_seconds.is_some(),
                "--abort-after-seconds",
            ),
        ] {
            if set {
                return Err(format!("`{flag}` has no effect without --responses"));
            }
        }
        return Ok(());
    }
    if let Some((provider, _)) = options.models.iter().find(|(p, _)| p != "OpenAI") {
        return Err(format!(
            "`--responses` probes the OpenAI Responses wire only; `--models` names `{provider}`"
        ));
    }
    if responses_candidates(options).is_empty() {
        return Err(
            "`--responses` needs `--models openai=<id>[,<id>...]` (the harness proposes no model \
             id of its own)"
                .to_string(),
        );
    }
    if !options.dry_run && options.max_calls.is_none() {
        return Err(
            "a live `--responses` run needs `--max-calls <n>`, the call ceiling (or add --dry-run \
             to print the plan)"
                .to_string(),
        );
    }
    Ok(())
}

/// Everything a `--responses` run needs, resolved from the options.
struct ResponsesSettings {
    candidates: Vec<String>,
    control: Option<String>,
    long_call_cap: Option<u32>,
    optional: Vec<String>,
    max_calls: Option<usize>,
    timeout_secs: u64,
    abort_after_secs: u64,
}

impl ResponsesSettings {
    fn from_options(options: &Options) -> Self {
        Self {
            candidates: responses_candidates(options),
            control: options.control_model.clone(),
            long_call_cap: options.long_call_cap,
            optional: options.optional.clone(),
            max_calls: options.max_calls,
            timeout_secs: options
                .timeout_seconds
                .unwrap_or(RESPONSES_PROBE_TIMEOUT_SECS),
            abort_after_secs: options
                .abort_after_seconds
                .unwrap_or(RESPONSES_DEFAULT_ABORT_SECS),
        }
    }

    fn plan(&self) -> Vec<ResponsesCall> {
        let optional: Vec<&str> = self.optional.iter().map(String::as_str).collect();
        responses_plan(
            &self.candidates,
            self.control.as_deref(),
            self.long_call_cap,
            &optional,
        )
    }

    /// Why `item` sends no call in this plan, or `None` when it does (or should).
    fn left_out(&self, item: &str) -> Option<&'static str> {
        let opted = self.optional.iter().any(|o| o == item);
        match item {
            "P-06" | "P-12" | "P-18" => Some("derived from other rows, no call of its own"),
            "P-13" if self.long_call_cap.is_none() => {
                Some("left out: no `--long-call-cap <n>` was given")
            }
            "P-14" if !opted => Some("left out: optional, not in `--optional`"),
            "P-16" if self.control.is_none() => Some("left out: no `--control-model` was given"),
            "P-17" | "P-19" if !opted => Some("left out: optional, not in `--optional`"),
            "P-17" | "P-19" if self.control.is_none() => Some("left out: needs `--control-model`"),
            _ => None,
        }
    }
}

/// `--responses --dry-run`: every planned call, the count per item and the total, with no network
/// access and no credential read.
fn render_responses_dry_run(settings: &ResponsesSettings) -> String {
    let plan = settings.plan();
    let mut out = String::new();
    let _ = writeln!(
        out,
        "# Live vendor Responses-wire probe plan (--responses --dry-run)\n"
    );
    let _ = writeln!(
        out,
        "- no network access was made and no credential was read"
    );
    let _ = writeln!(
        out,
        "- candidates (the ids named with `--models openai=`): {}",
        settings
            .candidates
            .iter()
            .map(|m| format!("`{m}`"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let _ = writeln!(
        out,
        "- control model: {}",
        settings
            .control
            .as_deref()
            .map_or_else(|| "none".to_string(), |m| format!("`{m}`"))
    );
    let _ = writeln!(
        out,
        "- per-call client timeout: {} s",
        settings.timeout_secs
    );
    let _ = writeln!(
        out,
        "- every `/responses` body carries `store: false` and never `previous_response_id`, \
         `conversation`, `tools` or `tool_choice`"
    );
    let _ = writeln!(out, "\n## Planned calls\n");
    let _ = writeln!(
        out,
        "| # | item | model | delivery | endpoint | output cap | body mutation |\n\
         |---|---|---|---|---|---|---|"
    );
    for (i, call) in plan.iter().enumerate() {
        let _ = writeln!(
            out,
            "| {} | {} | `{}` | {} | `{}` | {} | {} |",
            i + 1,
            call.item,
            cell(&call.model),
            call.delivery.label(),
            call.endpoint,
            call.max_output_tokens
                .map_or_else(|| "-".to_string(), |c| c.to_string()),
            cell(&call.label),
        );
    }
    let _ = writeln!(out, "\n## Calls per item\n");
    let _ = writeln!(out, "| item | calls | measures |\n|---|---|---|");
    for (item, measures) in RESPONSES_ITEMS {
        let count = plan.iter().filter(|c| c.item == item).count();
        if count > 0 {
            let _ = writeln!(out, "| {item} | {count} | {measures} |");
        }
    }
    let left_out: Vec<String> = RESPONSES_ITEMS
        .iter()
        .filter_map(|(item, measures)| {
            settings
                .left_out(item)
                .map(|why| format!("- {item} ({measures}): {why}"))
        })
        .collect();
    if !left_out.is_empty() {
        let _ = writeln!(out, "\n## Items with no call in this plan\n");
        for line in left_out {
            let _ = writeln!(out, "{line}");
        }
    }
    let _ = writeln!(out, "\n- total planned calls: {}", plan.len());
    match settings.max_calls {
        Some(max) => match check_ceiling(plan.len(), max) {
            Ok(()) => {
                let _ = writeln!(
                    out,
                    "- call ceiling `--max-calls {max}`: the plan is within it and would run"
                );
            }
            Err(why) => {
                let _ = writeln!(
                    out,
                    "- call ceiling `--max-calls {max}`: WOULD REFUSE ({why})"
                );
            }
        },
        None => {
            let _ = writeln!(
                out,
                "- call ceiling: not set (a live run requires `--max-calls <n>`)"
            );
        }
    }
    out
}

/// A vendor-supplied short identifier (a status, an event or item type, a model id) as a printable
/// token: at most 64 characters, anything outside `[A-Za-z0-9_.:-]` replaced. Never a free text
/// field.
fn token(text: &str) -> String {
    text.chars()
        .take(64)
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | ':') {
                c
            } else {
                '?'
            }
        })
        .collect()
}

/// The `usage` object of a `Response`, integers only.
#[derive(Debug, Default, PartialEq, Eq)]
struct UsageFacts {
    input: Option<i64>,
    output: Option<i64>,
    total: Option<i64>,
    cached: Option<i64>,
    cache_write: Option<i64>,
    reasoning: Option<i64>,
}

/// Whether and how a `Response` carried `usage`.
#[derive(Debug, Default, PartialEq, Eq)]
enum UsageState {
    #[default]
    Absent,
    Null,
    Populated(UsageFacts),
}

/// What a `Response` object says, as numbers, verdicts and short vendor tokens. By construction
/// no text field (output text, reasoning summary, `encrypted_content`) is ever stored here: only
/// presence and length.
#[derive(Debug, Default)]
struct ResponseFacts {
    /// The response id, kept only to compare two P-17 responses; never printed.
    id: Option<String>,
    status: Option<String>,
    model: Option<String>,
    item_types: Vec<String>,
    incomplete_reason: Option<String>,
    error_code: Option<String>,
    usage: UsageState,
    reasoning_items: usize,
    encrypted_len: usize,
    summary_len: usize,
    visible_text: bool,
    refusal: bool,
    phases: Vec<String>,
    /// Whether the visible text parses as JSON; `None` when there is no text.
    output_is_json: Option<bool>,
}

fn int_at(value: &Value, path: &[&str]) -> Option<i64> {
    path.iter().try_fold(value, |v, key| v.get(*key))?.as_i64()
}

fn str_at(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(token)
}

/// Read the facts off one `Response` object (a buffered body, or a terminal event's `response`).
fn response_facts(value: &Value) -> ResponseFacts {
    let usage = match value.get("usage") {
        None => UsageState::Absent,
        Some(Value::Null) => UsageState::Null,
        Some(u) => UsageState::Populated(UsageFacts {
            input: int_at(u, &["input_tokens"]),
            output: int_at(u, &["output_tokens"]),
            total: int_at(u, &["total_tokens"]),
            cached: int_at(u, &["input_tokens_details", "cached_tokens"]),
            cache_write: int_at(u, &["input_tokens_details", "cache_write_tokens"]),
            reasoning: int_at(u, &["output_tokens_details", "reasoning_tokens"]),
        }),
    };
    let (mut item_types, mut phases) = (Vec::new(), Vec::new());
    let (mut reasoning_items, mut encrypted_len, mut summary_len) = (0usize, 0usize, 0usize);
    let (mut text, mut refusal) = (String::new(), false);
    for item in value
        .get("output")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let kind = item
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("untyped");
        item_types.push(token(kind));
        match kind {
            "reasoning" => {
                reasoning_items += 1;
                encrypted_len += item
                    .get("encrypted_content")
                    .and_then(Value::as_str)
                    .map_or(0, str::len);
                summary_len += item
                    .get("summary")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(|part| part.get("text").and_then(Value::as_str))
                    .map(|t| t.chars().count())
                    .sum::<usize>();
            }
            "message" => {
                if let Some(phase) = str_at(item, "phase") {
                    phases.push(phase);
                }
                for part in item
                    .get("content")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    match part.get("type").and_then(Value::as_str) {
                        Some("output_text") => {
                            text.push_str(part.get("text").and_then(Value::as_str).unwrap_or(""));
                        }
                        Some("refusal") => refusal = true,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    let trimmed = text.trim();
    ResponseFacts {
        id: value.get("id").and_then(Value::as_str).map(str::to_string),
        status: str_at(value, "status"),
        model: str_at(value, "model"),
        item_types,
        incomplete_reason: value
            .get("incomplete_details")
            .and_then(|d| str_at(d, "reason")),
        error_code: value.get("error").and_then(|e| str_at(e, "code")),
        usage,
        reasoning_items,
        encrypted_len,
        summary_len,
        visible_text: !trimmed.is_empty(),
        refusal,
        phases,
        output_is_json: (!trimmed.is_empty())
            .then(|| serde_json::from_str::<Value>(trimmed).is_ok()),
    }
}

fn opt_cell(value: Option<i64>) -> String {
    value.map_or_else(|| "absent".to_string(), |n| n.to_string())
}

fn yes_no(flag: bool) -> &'static str {
    if flag { "yes" } else { "no" }
}

/// The printed facts of one `Response`: numbers and verdicts only. `cap` is the output cap the
/// call sent, so the row can show `output_tokens` against it (P-04, P-18).
fn facts_cells(facts: &ResponseFacts, cap: Option<u32>) -> Vec<String> {
    let mut cells = vec![
        format!("status={}", facts.status.as_deref().unwrap_or("absent")),
        format!(
            "served_model={}",
            facts.model.as_deref().unwrap_or("absent")
        ),
        format!(
            "output_items={}",
            if facts.item_types.is_empty() {
                "none".to_string()
            } else {
                facts.item_types.join(",")
            }
        ),
    ];
    if let Some(reason) = &facts.incomplete_reason {
        cells.push(format!("incomplete_reason={reason}"));
    }
    if let Some(code) = &facts.error_code {
        cells.push(format!("error_code={code}"));
    }
    match &facts.usage {
        UsageState::Absent => cells.push("usage=absent".to_string()),
        UsageState::Null => cells.push("usage=null".to_string()),
        UsageState::Populated(u) => {
            cells.push(format!(
                "usage{{input={}, output={}, total={}, cached={}, cache_write={}, reasoning={}}}",
                opt_cell(u.input),
                opt_cell(u.output),
                opt_cell(u.total),
                opt_cell(u.cached),
                opt_cell(u.cache_write),
                opt_cell(u.reasoning),
            ));
            if let (Some(i), Some(o), Some(t)) = (u.input, u.output, u.total) {
                cells.push(format!("total_minus_input_output={}", t - (i + o)));
                if let Some(w) = u.cache_write {
                    cells.push(format!(
                        "total_minus_input_cache_write_output={}",
                        t - (i + w + o)
                    ));
                }
            }
            if let (Some(o), Some(c)) = (u.output, cap) {
                cells.push(format!(
                    "output_tokens_vs_cap={o}/{c} ({})",
                    if o > i64::from(c) { "over" } else { "within" }
                ));
            }
            if let (Some(r), Some(o)) = (u.reasoning, u.output)
                && o > 0
            {
                cells.push(format!("reasoning_share_pct={}", r * 100 / o));
            }
        }
    }
    cells.push(format!(
        "reasoning_item={}",
        yes_no(facts.reasoning_items > 0)
    ));
    cells.push(format!("encrypted_content_len={}", facts.encrypted_len));
    cells.push(format!("summary_len={}", facts.summary_len));
    cells.push(format!("visible_text={}", yes_no(facts.visible_text)));
    cells.push(format!("refusal={}", yes_no(facts.refusal)));
    if !facts.phases.is_empty() {
        cells.push(format!("phase={}", facts.phases.join(",")));
    }
    if let Some(json) = facts.output_is_json {
        cells.push(format!("output_parses_as_json={}", yes_no(json)));
    }
    cells
}

/// One finished call, ready to print as a table row.
struct ResponsesRow {
    /// The HTTP status, or `-` when no response arrived.
    http: String,
    /// `; `-joined numbers and verdicts.
    detail: String,
    /// Message `phase` values seen (P-12).
    phases: Vec<String>,
    /// The response id (P-17 comparison only; never printed).
    response_id: Option<String>,
    /// Whether an HTTP exchange completed.
    reached: bool,
}

impl ResponsesRow {
    fn unreachable(error: &str, elapsed_ms: u128) -> Self {
        Self {
            http: "-".to_string(),
            detail: format!("unreachable: {}; ms={elapsed_ms}", cell(error)),
            phases: Vec::new(),
            response_id: None,
            reached: false,
        }
    }

    /// A non-2xx reply: the body only ever through [`excerpt`] (redact, then bound).
    fn rejected(reply: &Reply, api_key: &str, elapsed_ms: u128) -> Self {
        let mut detail = excerpt(&reply.body, api_key);
        if (300..400).contains(&reply.status) {
            // The client never follows a redirect, so the credential header cannot be forwarded
            // to the `Location` host.
            detail = format!("redirect not followed {detail}")
                .trim_end()
                .to_string();
        }
        Self {
            http: reply.status.to_string(),
            detail: format!("error: {detail}; ms={elapsed_ms}"),
            phases: Vec::new(),
            response_id: None,
            reached: true,
        }
    }
}

/// The table row of one call. The whole line is redacted against the credential as a last guard.
fn render_responses_row(call: &ResponsesCall, row: &ResponsesRow, api_key: &str) -> String {
    paladin_llm::redaction::redact_credentials(
        &format!(
            "| {} | {} | {} | {} | {} |",
            call.item,
            cell(&call.label),
            call.delivery.label(),
            row.http,
            row.detail
        ),
        api_key,
    )
}

/// Run one buffered call (`/responses` or the chat endpoint) and reduce its reply to a row.
async fn buffered_row(
    request: reqwest::RequestBuilder,
    call: &ResponsesCall,
    api_key: &str,
    started: Instant,
) -> ResponsesRow {
    let reply = exchange(request, api_key).await;
    let elapsed = started.elapsed().as_millis();
    let reply = match reply {
        Ok(reply) => reply,
        Err(e) => return ResponsesRow::unreachable(&e, elapsed),
    };
    if !(200..300).contains(&reply.status) {
        return ResponsesRow::rejected(&reply, api_key, elapsed);
    }
    let parsed = serde_json::from_str::<Value>(&reply.body);
    let (mut cells, phases, response_id) = match parsed {
        Ok(_) if call.delivery == Delivery::ChatEndpoint => (
            vec!["accepted on the chat endpoint".to_string()],
            Vec::new(),
            None,
        ),
        Ok(value) => {
            let facts = response_facts(&value);
            (
                facts_cells(&facts, call.max_output_tokens),
                facts.phases.clone(),
                facts.id.clone(),
            )
        }
        Err(_) => (vec!["body is not JSON".to_string()], Vec::new(), None),
    };
    cells.push(format!("body_bytes={}", reply.body.len()));
    cells.push(format!("ms={elapsed}"));
    ResponsesRow {
        http: reply.status.to_string(),
        detail: cells.join("; "),
        phases,
        response_id,
        reached: true,
    }
}

/// The most bytes the stream recorder holds for one line. Deliberately generous: the adapters'
/// own reader bounds a line, but this recorder exists to MEASURE the largest `data:` line (the
/// terminal event carries the whole `Response`), so a line past the limit is counted by its size
/// and not parsed, never dropped silently.
const RECORDER_LINE_LIMIT: usize = 64 * 1024 * 1024;
/// The event `type` values that end a Responses stream.
const RECORDER_TERMINAL_TYPES: [&str; 4] = [
    "response.completed",
    "response.incomplete",
    "response.failed",
    "error",
];

/// What a raw Responses SSE body looked like. By construction no text value (delta, output text,
/// summary, `encrypted_content`) is stored here: only event types, counts, sizes, timings, and
/// the terminal `Response`'s [`ResponseFacts`].
#[derive(Debug, Default)]
struct StreamRecord {
    /// Distinct event `type` values in first-seen order, with counts.
    types: Vec<(String, usize)>,
    /// The first terminal event's type, or `None` when the stream never produced one.
    terminal: Option<String>,
    /// Whether the terminal event's `response.usage` was null or absent; `None` without a
    /// terminal `response` object.
    terminal_usage_null: Option<bool>,
    /// The `code` of a terminal `error` event.
    terminal_error_code: Option<String>,
    /// The terminal `response`, reduced to facts.
    terminal_facts: Option<ResponseFacts>,
    first_frame_ms: Option<u128>,
    first_delta_ms: Option<u128>,
    max_gap_ms: u128,
    /// The largest `data:` line, in bytes, terminator excluded.
    max_data_line_bytes: usize,
    /// The terminal event's own `data:` line, in bytes.
    terminal_line_bytes: Option<usize>,
    done_line: bool,
    event_lines: bool,
    obfuscation: bool,
    summary_delta: bool,
    frames: usize,
    frames_after_terminal: usize,
    /// Frames whose payload was not JSON.
    non_json_frames: usize,
    /// Lines longer than the recorder's own limit, counted by size and not parsed.
    oversize_lines: usize,
}

/// Reassembles SSE lines from raw reads (split reads, `\r\n`, a final unterminated line, as
/// `sse.rs` does) and folds each `data:` frame into a [`StreamRecord`]. Time is supplied by the
/// caller as milliseconds since the request started, which keeps the recorder deterministic.
#[derive(Debug)]
struct StreamRecorder {
    pending: Vec<u8>,
    /// Bytes of the line in progress, including any already past the limit.
    pending_len: usize,
    skipping: bool,
    limit: usize,
    last_frame_ms: Option<u128>,
    record: StreamRecord,
}

impl StreamRecorder {
    fn new() -> Self {
        Self::with_limit(RECORDER_LINE_LIMIT)
    }

    fn with_limit(limit: usize) -> Self {
        Self {
            pending: Vec::new(),
            pending_len: 0,
            skipping: false,
            limit,
            last_frame_ms: None,
            record: StreamRecord::default(),
        }
    }

    /// Feed one network read that arrived `at_ms` milliseconds after the request was sent.
    fn push(&mut self, chunk: &[u8], at_ms: u128) {
        let mut rest = chunk;
        while let Some(newline) = rest.iter().position(|byte| *byte == b'\n') {
            self.extend_pending(&rest[..newline]);
            self.finish_line(at_ms);
            rest = &rest[newline + 1..];
        }
        self.extend_pending(rest);
    }

    /// The stream ended: handle a final line that had no trailing newline, then return the record.
    fn finish(mut self, at_ms: u128) -> StreamRecord {
        if self.pending_len > 0 {
            self.finish_line(at_ms);
        }
        self.record
    }

    fn extend_pending(&mut self, bytes: &[u8]) {
        self.pending_len += bytes.len();
        if self.skipping {
            return;
        }
        if self.pending.len() + bytes.len() > self.limit {
            self.skipping = true;
            self.pending.clear();
            return;
        }
        self.pending.extend_from_slice(bytes);
    }

    fn finish_line(&mut self, at_ms: u128) {
        let skipped = std::mem::take(&mut self.skipping);
        let total = std::mem::take(&mut self.pending_len);
        let mut line = std::mem::take(&mut self.pending);
        if skipped {
            self.record.oversize_lines += 1;
            self.record.max_data_line_bytes = self.record.max_data_line_bytes.max(total);
            return;
        }
        while line.last() == Some(&b'\r') {
            line.pop();
        }
        self.handle_line(&line, at_ms);
    }

    fn bump_type(&mut self, kind: &str) {
        match self.record.types.iter_mut().find(|(seen, _)| seen == kind) {
            Some((_, count)) => *count += 1,
            None => self.record.types.push((kind.to_string(), 1)),
        }
    }

    fn handle_line(&mut self, line: &[u8], at_ms: u128) {
        let text = String::from_utf8_lossy(line);
        if text.starts_with("event:") {
            self.record.event_lines = true;
            return;
        }
        let Some(payload) = text.strip_prefix("data:") else {
            return;
        };
        let payload = payload.strip_prefix(' ').unwrap_or(payload);
        let record = &mut self.record;
        record.frames += 1;
        record.max_data_line_bytes = record.max_data_line_bytes.max(line.len());
        record.first_frame_ms.get_or_insert(at_ms);
        if let Some(last) = self.last_frame_ms {
            record.max_gap_ms = record.max_gap_ms.max(at_ms.saturating_sub(last));
        }
        self.last_frame_ms = Some(at_ms);
        if payload.trim() == "[DONE]" {
            record.done_line = true;
            return;
        }
        let Ok(value) = serde_json::from_str::<Value>(payload) else {
            record.non_json_frames += 1;
            self.bump_type("non-json");
            return;
        };
        let kind = value
            .get("type")
            .and_then(Value::as_str)
            .map_or_else(|| "untyped".to_string(), token);
        if kind.ends_with(".delta") {
            record.first_delta_ms.get_or_insert(at_ms);
            record.obfuscation |= value.get("obfuscation").is_some();
        }
        record.summary_delta |= kind == "response.reasoning_summary_text.delta";
        if record.terminal.is_some() {
            record.frames_after_terminal += 1;
        } else if RECORDER_TERMINAL_TYPES.contains(&kind.as_str()) {
            record.terminal = Some(kind.clone());
            record.terminal_line_bytes = Some(line.len());
            record.terminal_error_code =
                (kind == "error").then(|| str_at(&value, "code")).flatten();
            if let Some(response) = value.get("response").filter(|r| r.is_object()) {
                record.terminal_usage_null = Some(response.get("usage").is_none_or(Value::is_null));
                record.terminal_facts = Some(response_facts(response));
            }
        }
        self.bump_type(&kind);
    }
}

/// Record a whole scripted stream: `(milliseconds since the request, raw bytes)` per read. Only
/// the tests script a stream; a live run feeds [`StreamRecorder`] read by read.
#[cfg(test)]
fn record_stream<B: AsRef<[u8]>>(chunks: impl IntoIterator<Item = (u128, B)>) -> StreamRecord {
    let mut recorder = StreamRecorder::new();
    let mut last = 0;
    for (at_ms, chunk) in chunks {
        recorder.push(chunk.as_ref(), at_ms);
        last = at_ms;
    }
    recorder.finish(last)
}

/// The printed form of a [`StreamRecord`]: event types and counts, the terminal, sizes, timings
/// and flags. Numbers and verdicts only.
fn stream_cells(record: &StreamRecord) -> Vec<String> {
    let ms = |value: Option<u128>| value.map_or_else(|| "none".to_string(), |v| v.to_string());
    let mut cells = vec![
        format!(
            "event_types={}",
            if record.types.is_empty() {
                "none".to_string()
            } else {
                record
                    .types
                    .iter()
                    .map(|(kind, count)| format!("{kind} x{count}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        ),
        format!(
            "terminal={}",
            record.terminal.as_deref().unwrap_or("no terminal event")
        ),
        format!(
            "terminal_usage={}",
            match record.terminal_usage_null {
                Some(true) => "null",
                Some(false) => "populated",
                None => "n/a",
            }
        ),
        format!("first_frame_ms={}", ms(record.first_frame_ms)),
        format!("first_delta_ms={}", ms(record.first_delta_ms)),
        format!("max_gap_ms={}", record.max_gap_ms),
        format!("max_data_line_bytes={}", record.max_data_line_bytes),
        format!(
            "terminal_line_bytes={}",
            record
                .terminal_line_bytes
                .map_or_else(|| "none".to_string(), |b| b.to_string())
        ),
        format!("done_line={}", yes_no(record.done_line)),
        format!("event_lines={}", yes_no(record.event_lines)),
        format!("obfuscation={}", yes_no(record.obfuscation)),
        format!("summary_text_delta={}", yes_no(record.summary_delta)),
    ];
    if let Some(code) = &record.terminal_error_code {
        cells.push(format!("terminal_error_code={code}"));
    }
    for (count, name) in [
        (record.frames_after_terminal, "frames_after_terminal"),
        (record.non_json_frames, "non_json_frames"),
        (record.oversize_lines, "oversize_lines"),
    ] {
        if count > 0 {
            cells.push(format!("{name}={count}"));
        }
    }
    cells
}

/// Run one streamed call and reduce the raw SSE bytes to a row. `abort_after` is the client
/// timeout of the aborting item (P-14); other streamed items run under the client's own timeout.
async fn streamed_row(
    request: reqwest::RequestBuilder,
    call: &ResponsesCall,
    api_key: &str,
    started: Instant,
    abort_after: Duration,
) -> ResponsesRow {
    use futures::StreamExt;
    let request = if call.abort {
        request.timeout(abort_after)
    } else {
        request
    };
    let response = match request.send().await {
        Ok(response) => response,
        Err(e) => {
            let is_timeout = e.is_timeout();
            let mut row = ResponsesRow::unreachable(
                &diagnostic_excerpt(&e.without_url().to_string(), api_key),
                started.elapsed().as_millis(),
            );
            row.detail
                .push_str(&format!("; is_timeout={}", yes_no(is_timeout)));
            return row;
        }
    };
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        let body = response.text().await.unwrap_or_default();
        return ResponsesRow::rejected(
            &Reply { status, body },
            api_key,
            started.elapsed().as_millis(),
        );
    }
    let mut recorder = StreamRecorder::new();
    let mut stream_error: Option<(bool, String)> = None;
    let mut bytes = response.bytes_stream();
    while let Some(item) = bytes.next().await {
        match item {
            Ok(chunk) => recorder.push(&chunk, started.elapsed().as_millis()),
            Err(e) => {
                stream_error = Some((
                    e.is_timeout(),
                    diagnostic_excerpt(&e.without_url().to_string(), api_key),
                ));
                break;
            }
        }
    }
    let elapsed = started.elapsed().as_millis();
    let record = recorder.finish(elapsed);
    let mut cells = stream_cells(&record);
    if let Some(facts) = &record.terminal_facts {
        cells.extend(facts_cells(facts, call.max_output_tokens));
    }
    cells.push(format!("ms={elapsed}"));
    if let Some((is_timeout, text)) = &stream_error {
        cells.push(format!(
            "stream_error={}; is_timeout={}",
            cell(text),
            yes_no(*is_timeout)
        ));
    }
    if call.item == "P-13" {
        cells.push(format!("exceeded_300s={}", yes_no(elapsed > 300_000)));
    }
    if call.abort {
        cells.push(format!(
            "abort_after_s={}; billing is owner-attested from the usage dashboard",
            abort_after.as_secs()
        ));
    }
    ResponsesRow {
        http: status.to_string(),
        detail: cells.join("; "),
        phases: record
            .terminal_facts
            .as_ref()
            .map(|f| f.phases.clone())
            .unwrap_or_default(),
        response_id: record.terminal_facts.as_ref().and_then(|f| f.id.clone()),
        reached: true,
    }
}

/// The P-17 verdict cell: whether the two same-key calls answered with the same response id.
fn same_response_id_cell(first: Option<&str>, second: Option<&str>) -> String {
    match (first, second) {
        (Some(a), Some(b)) => format!("same_response_id={}", yes_no(a == b)),
        _ => "same_response_id=unknown".to_string(),
    }
}

/// The credentialed client of a `--responses` run: no redirect is ever followed (so the
/// credential header cannot be forwarded to another host) and the per-call timeout is the
/// run's own, not [`PROBE_TIMEOUT_SECS`].
fn build_responses_client(timeout_secs: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .map_err(|e| format!("could not build the HTTP client: {}", e.without_url()))
}

/// Send one planned call against `base_url` and reduce the reply to a row of numbers and
/// verdicts. Taking the base URL (rather than reading the environment) lets a test point it at a
/// scripted server.
async fn run_responses_call(
    client: &reqwest::Client,
    base_url: &str,
    api_key: &str,
    call: &ResponsesCall,
    abort_after: Duration,
) -> ResponsesRow {
    let url = format!("{}{}", trim_base(base_url), call.endpoint);
    let mut request = client
        .post(&url)
        .bearer_auth(api_key)
        .json(&responses_body(call));
    if let Some(key) = call.idempotency_key {
        request = request.header("Idempotency-Key", key);
    }
    let started = Instant::now();
    match call.delivery {
        Delivery::Streamed => streamed_row(request, call, api_key, started, abort_after).await,
        Delivery::Buffered | Delivery::ChatEndpoint => {
            buffered_row(request, call, api_key, started).await
        }
    }
}

/// P-12, derived: the distinct message `phase` values seen across one model's rows.
fn print_phase_line(model: &str, phases: &mut Vec<String>) {
    phases.sort_unstable();
    phases.dedup();
    println!(
        "\nP-12 (derived from `{}`'s rows): message phase values seen: {}",
        cell(model),
        if phases.is_empty() {
            "none".to_string()
        } else {
            phases.join(", ")
        }
    );
    phases.clear();
}

/// `--responses` live: check the ceiling, resolve the credential, then send the plan.
async fn run_responses(options: &Options) -> i32 {
    let settings = ResponsesSettings::from_options(options);
    let plan = settings.plan();
    // `parse_args` guarantees `--max-calls` for a live run. The ceiling is checked before the
    // credential is read and before any client exists, so a refused plan sends nothing.
    if let Some(max) = settings.max_calls
        && let Err(why) = check_ceiling(plan.len(), max)
    {
        eprintln!("error: {why}");
        return 1;
    }
    let lookup = |name: &str| std::env::var(name).ok();
    let Some(spec) = PROVIDERS.iter().find(|p| p.name == "OpenAI") else {
        eprintln!("error: the provider table has no OpenAI row");
        return 1;
    };
    print_run_header("Live vendor Responses-wire probe", &lookup);
    if let Some(var) = missing_credential(spec, &lookup) {
        println!("\nSKIPPED ({var} not set)");
        eprintln!("no provider was configured -- nothing was tested");
        return 1;
    }
    let config = match OpenAIConfig::from_env() {
        Ok(c) => c,
        Err(e) => {
            println!("\nNOT MEASURED: {}", excerpt(&e, ""));
            return 1;
        }
    };
    let client = match build_responses_client(settings.timeout_secs) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };
    println!(
        "- planned calls: {} (ceiling `--max-calls {}`); per-call timeout {} s; every `/responses` \
         body carries `store: false`",
        plan.len(),
        settings
            .max_calls
            .map_or_else(|| "-".to_string(), |m| m.to_string()),
        settings.timeout_secs
    );
    println!("- response content is never printed: numbers and verdicts only");
    let abort_after = Duration::from_secs(settings.abort_after_secs);
    let mut reached = 0usize;
    let mut current: Option<&str> = None;
    let mut phases_seen: Vec<String> = Vec::new();
    let mut p17_first: Option<Option<String>> = None;
    for call in &plan {
        if current != Some(call.model.as_str()) {
            if let Some(model) = current {
                print_phase_line(model, &mut phases_seen);
            }
            current = Some(call.model.as_str());
            p17_first = None;
            println!("\n## {}\n", cell(&call.model));
            println!(
                "| item | variant | delivery | HTTP | numbers and verdicts |\n|---|---|---|---|---|"
            );
        }
        let mut row = run_responses_call(
            &client,
            &config.base_url,
            &config.api_key,
            call,
            abort_after,
        )
        .await;
        if call.item == "P-17" {
            match p17_first.take() {
                None => p17_first = Some(row.response_id.clone()),
                Some(first) => {
                    let verdict =
                        same_response_id_cell(first.as_deref(), row.response_id.as_deref());
                    row.detail.push_str(&format!("; {verdict}"));
                }
            }
        }
        phases_seen.extend(row.phases.iter().cloned());
        println!("{}", render_responses_row(call, &row, &config.api_key));
        reached += usize::from(row.reached);
    }
    if let Some(model) = current {
        print_phase_line(model, &mut phases_seen);
    }
    println!("\n---\n");
    println!(
        "{reached} of {} planned calls completed an HTTP exchange",
        plan.len()
    );
    smoke_exit_code(1, usize::from(reached == 0))
}

#[tokio::main]
async fn main() {
    // `set_logger` (not `set_boxed_logger`) is used deliberately: the latter requires `log`'s
    // `std` feature, which this workspace does not enable for `log = { workspace = true }`.
    static LOGGER: StderrLogger = StderrLogger;
    if log::set_logger(&LOGGER).is_ok() {
        log::set_max_level(log::LevelFilter::Warn);
    }

    let command = match parse_args(std::env::args().skip(1)) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}\n{USAGE}");
            std::process::exit(2);
        }
    };
    match command {
        Command::Help => println!("{USAGE}"),
        Command::Run(options) if options.dry_run && options.responses => {
            print!(
                "{}",
                render_responses_dry_run(&ResponsesSettings::from_options(&options))
            );
        }
        Command::Run(options) if options.dry_run && options.effort_smoke => {
            print!(
                "{}",
                render_effort_smoke_dry_run(
                    &options.models,
                    options.max_tokens,
                    options.timeout_seconds
                )
            );
        }
        Command::Run(options) if options.dry_run && options.effort => {
            print!("{}", render_effort_dry_run(&options.models));
        }
        Command::Run(options) if options.dry_run && options.usage => {
            print!("{}", render_usage_dry_run(&options.models));
        }
        Command::Run(options) if options.dry_run => {
            print!("{}", render_dry_run(&options.models));
        }
        Command::Run(options) if options.responses => {
            std::process::exit(run_responses(&options).await)
        }
        Command::Run(options) if options.effort => std::process::exit(run_effort(&options).await),
        Command::Run(options) if options.effort_smoke => {
            std::process::exit(run_effort_smoke(&options).await)
        }
        Command::Run(options) if options.usage => std::process::exit(run_usage(&options).await),
        Command::Run(options) if options.probe => std::process::exit(run_probe(&options).await),
        Command::Run(_) => std::process::exit(run_smoke().await),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn the_openai_default_candidate_is_the_first_seeded_model() {
        // The plain smoke must drive the model whose rejection of the old output-cap key it
        // once missed (G-50-5b); `build_openai` and the table both read this one constant.
        assert_eq!(OPENAI_DEFAULT_MODEL, "gpt-5.4-nano");
        let spec = PROVIDERS.iter().find(|p| p.name == "OpenAI").unwrap();
        assert_eq!(spec.default_model, OPENAI_DEFAULT_MODEL);
    }

    #[test]
    fn the_table_has_ten_distinctly_named_providers() {
        let mut names: Vec<&str> = PROVIDERS.iter().map(|p| p.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 10);
        assert!(PROVIDERS.iter().all(|p| !p.cred_vars.is_empty()));
    }

    /// The Z.ai row reads every Z.ai fact from the adapter's own constants (themselves cited to
    /// docs.z.ai in `zai/adapter.rs`), never a restated copy, and it declares no live model list
    /// because docs.z.ai documents no listing endpoint.
    #[test]
    fn the_zai_row_is_built_from_the_adapters_own_constants() {
        let zai = spec("Z.ai");
        assert_eq!(zai.cred_vars, &["ZAI_API_KEY"]);
        assert_eq!(zai.default_base_url, Some(ZAI_DEFAULT_BASE_URL));
        assert_eq!(zai.default_model, ZAI_DEFAULT_MODEL);
        assert_eq!(zai.curated_models, ZAI_FALLBACK_MODELS);
        assert_eq!(zai.curated_models[0], zai.default_model);
        assert!(!zai.live_model_list);
        assert_eq!(zai.wire, Wire::OpenAiChat);
        assert_eq!(zai.temperature_range, Some((0.0, 1.0)));
    }

    #[test]
    fn the_zai_plan_probes_the_documented_controls_and_the_silent_field_detector() {
        let plan = effort_plan(spec("Z.ai"));
        assert_eq!(plan[0].role, EffortRole::Default);
        for level in EFFORT_LEVELS {
            assert_eq!(
                planned(&plan, "top_level_effort", level).extra,
                json!({"reasoning_effort": level})
            );
        }
        assert_eq!(
            planned(&plan, "thinking_object", "off").extra,
            json!({"thinking": {"type": "disabled"}})
        );
        assert_eq!(
            planned(&plan, "thinking_object", "auto").extra,
            json!({"thinking": {"type": "enabled"}})
        );
        assert_eq!(
            planned(&plan, "top_level_effort", EFFORT_INVALID_VALUE).role,
            EffortRole::Invalid
        );
        assert!(plan.iter().any(|c| c.role == EffortRole::Sampling));
    }

    #[test]
    fn an_absent_credential_is_named_and_never_a_pass() {
        let none = |_: &str| None;
        for spec in PROVIDERS.iter() {
            assert_eq!(missing_credential(spec, &none), Some(spec.cred_vars[0]));
        }
    }

    #[test]
    fn an_empty_credential_counts_as_absent() {
        let blank = |_: &str| Some("  ".to_string());
        assert_eq!(
            missing_credential(&PROVIDERS[0], &blank),
            Some("OPENAI_API_KEY")
        );
    }

    #[test]
    fn openai_compatible_needs_both_its_key_and_base_url() {
        let spec = PROVIDERS
            .iter()
            .find(|p| p.name == "OpenAI-compatible")
            .expect("table row present");
        let only_key = |n: &str| (n == "OPENAI_COMPATIBLE_API_KEY").then(|| "k".to_string());
        assert_eq!(
            missing_credential(spec, &only_key),
            Some("OPENAI_COMPATIBLE_BASE_URL")
        );
        let both = |_: &str| Some("v".to_string());
        assert_eq!(missing_credential(spec, &both), None);
    }

    #[test]
    fn zero_configured_providers_is_a_failure_not_a_vacuous_pass() {
        assert_eq!(smoke_exit_code(0, 0), 1);
        assert_eq!(smoke_exit_code(3, 1), 1);
        assert_eq!(smoke_exit_code(3, 0), 0);
    }

    #[test]
    fn an_unknown_flag_is_an_error_naming_it() {
        let err = parse_args(args(&["--bogus"])).unwrap_err();
        assert!(err.contains("--bogus"), "{err}");
    }

    #[test]
    fn no_flag_is_a_smoke_run_and_help_is_recognised() {
        assert_eq!(parse_args(args(&[])), Ok(Command::Run(Options::default())));
        assert_eq!(parse_args(args(&["--help"])), Ok(Command::Help));
    }

    #[test]
    fn classify_flags_a_list_identical_to_the_curated_fallback() {
        let live = classify(vec!["a".to_string(), "b".to_string()], &["a", "b"], "a");
        assert!(live.is_fallback);
        let live = classify(vec!["a".to_string(), "c".to_string()], &["a", "b"], "a");
        assert!(!live.is_fallback);
        assert!(live.default_present);
    }

    #[test]
    fn the_static_model_lists_match_the_adapters() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .expect("runtime");
        let anthropic = AnthropicAdapter::new(
            AnthropicConfig::new("k".to_string(), ANTHROPIC_DEFAULT_MODEL.to_string())
                .with_base_url("https://example.invalid/v1".to_string())
                .with_max_tokens(16),
        )
        .expect("anthropic adapter");
        let deepseek = DeepSeekAdapter::new(
            DeepSeekConfig::new("k".to_string(), DEEPSEEK_DEFAULT_MODEL.to_string())
                .with_base_url("https://example.invalid/v1"),
        )
        .expect("deepseek adapter");
        let a = rt
            .block_on(anthropic.get_available_models())
            .expect("anthropic list");
        let d = rt
            .block_on(deepseek.get_available_models())
            .expect("deepseek list");
        assert_eq!(a, ANTHROPIC_MODELS);
        assert_eq!(d, DEEPSEEK_MODELS);
    }

    fn spec(name: &str) -> &'static ProviderSpec {
        PROVIDERS
            .iter()
            .find(|p| p.name == name)
            .expect("table row present")
    }

    #[test]
    fn probe_flags_parse_and_models_is_repeatable() {
        let parsed = parse_args(args(&[
            "--probe",
            "--models",
            "kimi=a,b",
            "--models=Kimi=c",
            "--dry-run",
        ]));
        assert_eq!(
            parsed,
            Ok(Command::Run(Options {
                probe: true,
                dry_run: true,
                models: vec![
                    ("Kimi".to_string(), vec!["a".to_string(), "b".to_string()]),
                    ("Kimi".to_string(), vec!["c".to_string()]),
                ],
                ..Options::default()
            }))
        );
    }

    #[test]
    fn models_flag_rejects_an_unknown_provider_a_bad_id_and_a_missing_probe() {
        let err = parse_args(args(&["--probe", "--models", "nope=a"])).unwrap_err();
        assert!(err.contains("nope"), "{err}");
        let err = parse_args(args(&["--probe", "--models", "kimi=../x"])).unwrap_err();
        assert!(err.contains("../x"), "{err}");
        let err = parse_args(args(&["--models", "kimi=a"])).unwrap_err();
        assert!(err.contains("--probe"), "{err}");
        let err = parse_args(args(&["--probe", "--models"])).unwrap_err();
        assert!(err.contains("--models"), "{err}");
    }

    #[test]
    fn temperature_points_measure_the_range_endpoints_and_the_next_value_outside() {
        let values = |range| -> Vec<f64> {
            temperature_points(range)
                .into_iter()
                .map(|(v, _)| v)
                .collect()
        };
        // ADR-0004 A4: Qwen's half-open [0, 2) is probed at 0, 1.99, 0.5 and the excluded 2.0.
        assert_eq!(values(Some((0.0, 1.99))), vec![0.0, 1.99, 0.5, 2.0]);
        assert_eq!(values(Some((0.0, 2.0))), vec![0.0, 2.0, 0.5, 2.01]);
        // Kimi's fixed 1.0 merges the coinciding ends and keeps both roles.
        let kimi = temperature_points(Some((1.0, 1.0)));
        assert_eq!(kimi.len(), 3);
        assert!(kimi[0].1.contains("low end") && kimi[0].1.contains("high end"));
        assert_eq!(values(None), vec![0.0, 2.0, 0.5, 2.01]);
    }

    #[test]
    fn every_provider_plan_lists_the_json_schema_probe_and_anthropic_marks_it_na() {
        for p in PROVIDERS.iter() {
            let plan = probe_plan(p);
            let schema = plan
                .iter()
                .find(|x| x.kind == ProbeKind::JsonSchema)
                .expect("json_schema probe planned");
            assert!(schema.label.contains("json_schema"));
            assert_eq!(
                schema.not_applicable.is_some(),
                p.wire == Wire::AnthropicMessages,
                "{}",
                p.name
            );
        }
    }

    #[test]
    fn penalty_probes_are_openai_chat_only_and_kimi_gets_a_default_thinking_probe() {
        let plan = probe_plan(spec("Gemini"));
        let fp = plan
            .iter()
            .find(|x| x.kind == ProbeKind::FrequencyPenalty)
            .expect("planned");
        assert!(fp.not_applicable.is_some());
        let kimi = probe_plan(spec("Kimi"));
        assert!(kimi.iter().any(|x| x.kind == ProbeKind::DefaultThinking));
        assert!(
            !probe_plan(spec("Qwen"))
                .iter()
                .any(|x| x.kind == ProbeKind::DefaultThinking)
        );
    }

    #[test]
    fn request_bodies_put_each_parameter_on_its_own_wire_field() {
        let openai = request_body(spec("Qwen"), "m", ProbeKind::StopFive);
        assert_eq!(openai["stop"].as_array().map(Vec::len), Some(5));
        assert_eq!(openai["max_tokens"], json!(PROBE_MAX_TOKENS));
        let anthropic = request_body(spec("Anthropic"), "m", ProbeKind::StopOne);
        assert_eq!(anthropic["stop_sequences"], json!(["END"]));
        let gemini = request_body(spec("Gemini"), "m", ProbeKind::Temperature(1.5));
        assert_eq!(gemini["generationConfig"]["temperature"], json!(1.5));
        assert_eq!(
            gemini["generationConfig"]["maxOutputTokens"],
            json!(PROBE_MAX_TOKENS)
        );
        let schema = request_body(spec("Gemini"), "m", ProbeKind::JsonSchema);
        assert_eq!(
            schema["generationConfig"]["responseMimeType"],
            json!("application/json")
        );
        assert!(schema["generationConfig"]["responseSchema"].is_object());
        let chat_schema = request_body(spec("Grok"), "m", ProbeKind::JsonSchema);
        assert_eq!(chat_schema["response_format"]["type"], json!("json_schema"));
        let object = request_body(spec("Grok"), "m", ProbeKind::JsonObject);
        assert_eq!(object["response_format"]["type"], json!("json_object"));
        assert!(
            object["messages"][0]["content"]
                .as_str()
                .is_some_and(|c| c.contains("JSON"))
        );
    }

    #[test]
    fn probe_plan_lists_stop_counts_one_two_four_five_in_order() {
        for name in ["Z.ai", "Qwen"] {
            let labels: Vec<String> = probe_plan(spec(name))
                .iter()
                .filter(|x| x.label.starts_with("stop sequences:"))
                .map(|x| x.label.clone())
                .collect();
            assert_eq!(
                labels,
                [
                    "stop sequences: 1",
                    "stop sequences: 2",
                    "stop sequences: 4",
                    "stop sequences: 5"
                ],
                "{name}"
            );
        }
    }

    #[test]
    fn request_bodies_carry_two_and_four_stop_sequences_on_each_wire() {
        let two = json!(["ZQX1", "END"]);
        let four = json!(["ZQX1", "ZQX2", "ZQX3", "END"]);
        for (name, path) in [
            ("Qwen", vec!["stop"]),
            ("Anthropic", vec!["stop_sequences"]),
            ("Gemini", vec!["generationConfig", "stopSequences"]),
        ] {
            for (kind, expected) in [(ProbeKind::StopTwo, &two), (ProbeKind::StopFour, &four)] {
                let body = request_body(spec(name), "m", kind);
                let mut cursor = &body;
                for key in &path {
                    cursor = &cursor[*key];
                }
                assert_eq!(cursor, expected, "{name} {kind:?}");
                assert!(
                    body.to_string().contains(STOP_PROBE_PROMPT),
                    "{name} {kind:?}"
                );
            }
        }
    }

    #[test]
    fn the_max_tokens_probe_replaces_the_baseline_cap_instead_of_doubling_it() {
        let body = request_body(spec("OpenAI"), "m", ProbeKind::MaxTokens);
        assert_eq!(body["max_tokens"], json!(64));
        assert!(body.get("max_completion_tokens").is_none());
        let body = request_body(spec("OpenAI"), "m", ProbeKind::MaxCompletionTokens);
        assert_eq!(body["max_completion_tokens"], json!(64));
        assert!(body.get("max_tokens").is_none());
    }

    #[test]
    fn moonshot_thinking_is_disabled_everywhere_except_the_default_thinking_probe() {
        let kimi = spec("Kimi");
        let disabled = request_body(kimi, "m", ProbeKind::Default);
        assert_eq!(disabled["thinking"]["type"], json!("disabled"));
        let top_p = request_body(kimi, "m", ProbeKind::TopP);
        assert_eq!(top_p["thinking"]["type"], json!("disabled"));
        let thinking = request_body(kimi, "m", ProbeKind::DefaultThinking);
        assert!(thinking.get("thinking").is_none());
        assert!(
            request_body(spec("Qwen"), "m", ProbeKind::Default)
                .get("thinking")
                .is_none()
        );
    }

    #[test]
    fn usage_field_names_are_flattened_without_values() {
        let usage = json!({
            "prompt_tokens": 3,
            "prompt_tokens_details": {"cached_tokens": 0},
            "completion_tokens_details": {"reasoning_tokens": 7},
        });
        let mut names = Vec::new();
        flatten_field_names(&usage, "", &mut names);
        names.sort();
        assert_eq!(
            names,
            vec![
                "completion_tokens_details.reasoning_tokens",
                "prompt_tokens",
                "prompt_tokens_details.cached_tokens",
            ]
        );
    }

    #[test]
    fn responses_are_parsed_per_wire() {
        let chat = r#"{"choices":[{"finish_reason":"length","message":{"content":"","reasoning_content":"thinking"}}],"usage":{"total_tokens":1}}"#;
        let p = parse_success(Wire::OpenAiChat, chat, "k");
        assert_eq!(p.finish.as_deref(), Some("length"));
        assert!(!p.has_content && p.has_reasoning);
        let anthropic = r#"{"stop_reason":"end_turn","content":[{"type":"thinking","thinking":"x"},{"type":"text","text":"ping"}],"usage":{"cache_creation_input_tokens":0}}"#;
        let p = parse_success(Wire::AnthropicMessages, anthropic, "k");
        assert!(p.has_content && p.has_reasoning);
        assert_eq!(p.usage_fields, vec!["cache_creation_input_tokens"]);
        let gemini = r#"{"candidates":[{"finishReason":"STOP","content":{"parts":[{"text":"hm","thought":true},{"text":"ping"}]}}],"usageMetadata":{"thoughtsTokenCount":4}}"#;
        let p = parse_success(Wire::GeminiGenerate, gemini, "k");
        assert!(p.has_content && p.has_reasoning);
        assert_eq!(p.usage_fields, vec!["thoughtsTokenCount"]);
    }

    #[test]
    fn quota_shaped_errors_are_recognised_by_status_type_or_code() {
        let quota = error_shape(
            429,
            r#"{"error":{"type":"exceeded_current_quota_error","code":"x"}}"#,
        );
        assert!(quota.quota_shaped);
        assert_eq!(quota.kind.as_deref(), Some("exceeded_current_quota_error"));
        assert!(error_shape(400, r#"{"error":{"status":"RESOURCE_EXHAUSTED"}}"#).quota_shaped);
        assert!(error_shape(403, r#"{"error":{"code":"insufficient_balance"}}"#).quota_shaped);
        assert!(!error_shape(400, r#"{"error":{"type":"invalid_request_error"}}"#).quota_shaped);
        assert!(!error_shape(500, "not json").quota_shaped);
    }

    #[test]
    fn stop_check_classifies_honoured_ignored_and_inconclusive() {
        assert_eq!(stop_check("ping "), StopCheck::Honoured);
        assert_eq!(stop_check("ping END pong"), StopCheck::Ignored);
        assert_eq!(stop_check("ping END"), StopCheck::Ignored);
        // No `END`, but the text after it is present: the stop word cut nothing and nothing says
        // the model followed the prompt, so the call proves neither way.
        assert_eq!(stop_check("pong ping"), StopCheck::Inconclusive);
        assert_eq!(stop_check(""), StopCheck::Inconclusive);
        assert_eq!(stop_check("hello"), StopCheck::Inconclusive);
    }

    #[test]
    fn stop_check_cell_never_echoes_response_text() {
        let check = stop_check("ping END pong-secret-marker");
        let cell = stop_check_cell(check);
        for forbidden in ["ping", "pong", "secret"] {
            assert!(
                !cell.contains(forbidden),
                "cell `{cell}` echoes `{forbidden}`"
            );
        }
        // The same holds for the whole rendered outcome cell of an accepted stop probe.
        let outcome = Outcome::Accepted {
            status: 200,
            parsed: Parsed {
                stop_check: Some(check),
                ..Parsed::default()
            },
        };
        let first = &render_outcome_cells(&outcome)[0];
        assert!(first.contains("stop ignored"), "{first}");
        for forbidden in ["ping", "pong", "secret"] {
            assert!(
                !first.contains(forbidden),
                "cell `{first}` echoes `{forbidden}`"
            );
        }
        assert_eq!(stop_check_cell(StopCheck::Honoured), "stop honoured");
        assert_eq!(
            stop_check_cell(StopCheck::Inconclusive),
            "stop inconclusive"
        );
    }

    #[test]
    fn response_text_is_read_from_each_wire_without_reasoning_parts() {
        let chat = r#"{"choices":[{"message":{"content":"ping ","reasoning_content":"END"}}]}"#;
        assert_eq!(response_text(Wire::OpenAiChat, chat), "ping ");
        let anthropic =
            r#"{"content":[{"type":"thinking","thinking":"END"},{"type":"text","text":"ping"}]}"#;
        assert_eq!(response_text(Wire::AnthropicMessages, anthropic), "ping");
        let gemini = r#"{"candidates":[{"content":{"parts":[{"text":"END","thought":true},{"text":"ping"}]}}]}"#;
        assert_eq!(response_text(Wire::GeminiGenerate, gemini), "ping");
        assert_eq!(response_text(Wire::OpenAiChat, "not json"), "");
    }

    #[test]
    fn error_shape_reads_a_top_level_code_as_string_or_number() {
        let nested = error_shape(429, r#"{"error":{"code":"1113","message":"m"}}"#);
        assert_eq!(nested.code.as_deref(), Some("1113"));
        let flat_number = error_shape(429, r#"{"code":1113,"message":"m"}"#);
        assert_eq!(flat_number.code.as_deref(), Some("1113"));
        let flat_string = error_shape(429, r#"{"code":"1302"}"#);
        assert_eq!(flat_string.code.as_deref(), Some("1302"));
        // A flat body has no `error.type`, so no kind is invented for it.
        assert_eq!(flat_number.kind, None);
        // A non-object, non-string, non-number code is no code.
        assert_eq!(error_shape(400, r#"{"code":{"a":1}}"#).code, None);
    }

    #[test]
    fn error_shape_prefers_the_nested_error_code() {
        let both = error_shape(429, r#"{"code":"1302","error":{"code":"1113"}}"#);
        assert_eq!(both.code.as_deref(), Some("1113"));
        // An `error` object without a code does not fall back to a top-level one: the nested
        // shape is the documented one whenever an `error` object exists.
        let nested_no_code = error_shape(400, r#"{"code":"1302","error":{"message":"m"}}"#);
        assert_eq!(nested_no_code.code, None);
    }

    #[test]
    fn printed_urls_carry_no_userinfo_and_no_credential_query_value() {
        assert_eq!(
            redact_url("https://user:pw@host.example/v1/models?key=abc&pageSize=3#frag"),
            "https://<redacted>@host.example/v1/models?key=<redacted>&pageSize=3"
        );
        assert_eq!(
            redact_url("http://localhost:11434/v1"),
            "http://localhost:11434/v1"
        );
        assert_eq!(
            redact_url("https://h/x?api_key=s&access_token=t&q=1"),
            "https://h/x?api_key=<redacted>&access_token=<redacted>&q=1"
        );
    }

    #[test]
    fn a_printed_body_is_redacted_before_it_is_bounded() {
        // The key straddles the 512-char truncation boundary: bounding first would leave its
        // prefix in the output.
        let key = "zzSECRETKEYVALUE123456";
        let body = format!("{}{key} tail", "x".repeat(500));
        let shown = excerpt(&body, key);
        assert!(!shown.contains("zzSECRET"), "{shown}");
        assert!(shown.contains("[REDACTED]"));
        assert_eq!(cell("a|b\nc"), "a\\|b c");
    }

    #[test]
    fn the_dry_run_lists_all_ten_providers_and_names_no_credential() {
        let plan = render_dry_run(&[("Kimi".to_string(), vec!["extra-model".to_string()])]);
        assert_eq!(plan.lines().filter(|l| l.starts_with("## ")).count(), 10);
        assert!(plan.contains("json_schema"));
        assert!(plan.contains("`extra-model`"));
        assert!(plan.contains("{\"thinking\":{\"type\":\"disabled\"}}"));
    }

    #[test]
    fn candidates_deduplicate_default_curated_and_extra_models() {
        let kimi = spec("Kimi");
        let list = candidates(
            kimi,
            KIMI_DEFAULT_MODEL,
            &["kimi-k2.6".into(), "new".into()],
        );
        assert_eq!(list.iter().filter(|m| *m == "kimi-k2.6").count(), 1);
        assert_eq!(list.last().map(String::as_str), Some("new"));
        assert_eq!(list[0], KIMI_DEFAULT_MODEL);
    }

    /// The verdict for a body on a wire, through the same two functions the run uses.
    fn verdict_of(wire: Wire, body: &str) -> String {
        containment_verdict(wire, &usage_row(wire, body))
    }

    #[test]
    fn containment_verdicts_follow_the_arithmetic() {
        // OpenAI-shaped: total = prompt + completion, reasoning inside completion.
        let inside = r#"{"usage":{"prompt_tokens":100,"completion_tokens":40,"total_tokens":140,
            "completion_tokens_details":{"reasoning_tokens":15}}}"#;
        assert_eq!(
            verdict_of(Wire::OpenAiChat, inside),
            "reasoning inside completion"
        );
        // The Vertex AI Grok example (debug Evidence 00:35): 663 + 50 + 124 = 837.
        let beside = r#"{"usage":{"prompt_tokens":663,"completion_tokens":50,"total_tokens":837,
            "completion_tokens_details":{"reasoning_tokens":124}}}"#;
        assert_eq!(
            verdict_of(Wire::OpenAiChat, beside),
            "reasoning beside completion"
        );
        let none = r#"{"usage":{"prompt_tokens":100,"completion_tokens":40,"total_tokens":140}}"#;
        assert_eq!(
            verdict_of(Wire::OpenAiChat, none),
            "indeterminate (no reasoning reported)"
        );
        let zero = r#"{"usage":{"prompt_tokens":100,"completion_tokens":40,"total_tokens":140,
            "completion_tokens_details":{"reasoning_tokens":0}}}"#;
        assert_eq!(
            verdict_of(Wire::OpenAiChat, zero),
            "indeterminate (no reasoning reported)"
        );
        let over = r#"{"usage":{"prompt_tokens":100,"completion_tokens":40,"total_tokens":9999,
            "completion_tokens_details":{"reasoning_tokens":15}}}"#;
        assert_eq!(
            verdict_of(Wire::OpenAiChat, over),
            "other (total - (prompt + completion) = 9859)"
        );
        // A total below prompt + completion is a signed difference, not an underflow.
        let under = r#"{"usage":{"prompt_tokens":100,"completion_tokens":40,"total_tokens":120,
            "completion_tokens_details":{"reasoning_tokens":15}}}"#;
        assert_eq!(
            verdict_of(Wire::OpenAiChat, under),
            "other (total - (prompt + completion) = -20)"
        );
        // Gemini: prompt counts promptTokenCount + toolUsePromptTokenCount, completion counts
        // candidatesTokenCount; 100 + 300 + 20 + 10 thoughts = 430.
        let gemini = r#"{"usageMetadata":{"promptTokenCount":100,"candidatesTokenCount":20,
            "thoughtsTokenCount":10,"toolUsePromptTokenCount":300,"totalTokenCount":430}}"#;
        assert_eq!(
            verdict_of(Wire::GeminiGenerate, gemini),
            "reasoning beside completion"
        );
        let gemini_row = usage_row(Wire::GeminiGenerate, gemini);
        assert_eq!(gemini_row.prompt, Some(400));
        assert_eq!(gemini_row.tool_use_prompt, Some(300));
        // Anthropic sends no vendor total, whatever else it reports.
        let anthropic = r#"{"usage":{"input_tokens":12,"output_tokens":30,
            "cache_read_input_tokens":2,"cache_creation_input_tokens":0,
            "output_tokens_details":{"thinking_tokens":9}}}"#;
        assert_eq!(
            verdict_of(Wire::AnthropicMessages, anthropic),
            "no vendor total"
        );
        let row = usage_row(Wire::AnthropicMessages, anthropic);
        assert_eq!(
            (row.prompt, row.completion, row.reasoning, row.cached),
            (Some(12), Some(30), Some(9), Some(2))
        );
        // No usage object at all, and a usage object missing its counts, are not measured.
        assert_eq!(
            verdict_of(Wire::OpenAiChat, r#"{"choices":[]}"#),
            "not measured (no usage object in the response)"
        );
        assert_eq!(
            verdict_of(Wire::OpenAiChat, "not json"),
            "not measured (no usage object in the response)"
        );
        assert_eq!(
            verdict_of(Wire::OpenAiChat, r#"{"usage":{"total_tokens":5}}"#),
            "not measured (usage lacks prompt or completion tokens)"
        );
        // An OpenAI-shaped body with counts but no total has no vendor total to compare.
        assert_eq!(
            verdict_of(
                Wire::OpenAiChat,
                r#"{"usage":{"prompt_tokens":1,"completion_tokens":2}}"#
            ),
            "no vendor total"
        );
        // Extremes never panic.
        let huge = r#"{"usage":{"prompt_tokens":9223372036854775807,"completion_tokens":9223372036854775807,"total_tokens":1}}"#;
        assert!(verdict_of(Wire::OpenAiChat, huge).starts_with("other ("));
    }

    #[test]
    fn grok_cost_and_sources_are_read_as_numbers() {
        let body = r#"{"usage":{"prompt_tokens":663,"completion_tokens":50,"total_tokens":837,
            "prompt_tokens_details":{"cached_tokens":8,"cache_write_tokens":0},
            "completion_tokens_details":{"reasoning_tokens":124},
            "cost_in_usd_ticks":123456,"num_sources_used":3}}"#;
        let row = usage_row(Wire::OpenAiChat, body);
        assert_eq!(row.cached, Some(8));
        assert_eq!(row.cache_write, Some(0));
        assert_eq!(row.cost_in_usd_ticks, Some(123_456));
        assert_eq!(row.num_sources_used, Some(3));
    }

    #[test]
    fn usage_values_are_numbers_only() {
        // Content, a text-valued "count" and an echoed credential-shaped string are all present
        // in the body; none may reach the rendered row.
        let body = r#"{"choices":[{"message":{"content":"SECRET-ANSWER-TEXT 391"}}],
            "echo":"sk-should-never-print",
            "usage":{"prompt_tokens":"sk-leaked-as-a-count","completion_tokens":40,
                     "total_tokens":140,"cost_in_usd_ticks":"also-text",
                     "completion_tokens_details":{"reasoning_tokens":15}}}"#;
        let row = usage_row(Wire::OpenAiChat, body);
        // A string where a number belongs is absent, never copied.
        assert_eq!(row.prompt, None);
        assert_eq!(row.cost_in_usd_ticks, None);
        assert_eq!(row.completion, Some(40));
        let cells = usage_cells(Wire::OpenAiChat, &row);
        let rendered = cells.join(" | ");
        for forbidden in ["SECRET", "sk-", "also-text", "391"] {
            assert!(!rendered.contains(forbidden), "{rendered}");
        }
        // Every cell but the verdict is an integer or the absent marker.
        for cell in &cells[..cells.len() - 2] {
            assert!(
                cell == "-" || cell.parse::<i64>().is_ok(),
                "non-numeric cell `{cell}`"
            );
        }
    }

    #[test]
    fn usage_flag_is_exclusive_with_probe_and_accepts_models_and_dry_run() {
        let parsed = parse_args(args(&["--usage", "--models", "grok=grok-4.3"]));
        assert_eq!(
            parsed,
            Ok(Command::Run(Options {
                usage: true,
                models: vec![("Grok".to_string(), vec!["grok-4.3".to_string()])],
                ..Options::default()
            }))
        );
        let Ok(Command::Run(options)) = parse_args(args(&["--usage", "--dry-run"])) else {
            panic!("--usage --dry-run must parse");
        };
        assert!(options.usage && options.dry_run && !options.probe);
        let err = parse_args(args(&["--usage", "--probe"])).unwrap_err();
        assert!(err.contains("--usage") && err.contains("--probe"), "{err}");
        let err = parse_args(args(&["--probe", "--usage"])).unwrap_err();
        assert!(err.contains("--usage") && err.contains("--probe"), "{err}");
    }

    #[test]
    fn the_usage_body_sends_no_extras_and_no_sampling_under_a_larger_cap() {
        let kimi = request_body(spec("Kimi"), "kimi-k2.6", ProbeKind::Usage);
        assert!(kimi.get("thinking").is_none(), "{kimi}");
        assert!(kimi.get("temperature").is_none() && kimi.get("top_p").is_none());
        assert_eq!(kimi["max_tokens"], json!(USAGE_MAX_TOKENS));
        assert!(kimi.to_string().contains("17 multiplied by 23"));
        let openai = request_body(spec("OpenAI"), "m", ProbeKind::Usage);
        assert_eq!(openai["max_completion_tokens"], json!(USAGE_MAX_TOKENS));
        assert!(openai.get("max_tokens").is_none());
        let gemini = request_body(spec("Gemini"), "m", ProbeKind::Usage);
        assert_eq!(
            gemini["generationConfig"],
            json!({"maxOutputTokens": USAGE_MAX_TOKENS})
        );
        let anthropic = request_body(spec("Anthropic"), "m", ProbeKind::Usage);
        assert_eq!(anthropic["max_tokens"], json!(USAGE_MAX_TOKENS));
        assert_eq!(USAGE_MAX_TOKENS, 1024);
    }

    #[test]
    fn the_usage_dry_run_lists_all_ten_providers_without_credentials() {
        let plan = render_usage_dry_run(&[("Grok".to_string(), vec!["grok-4.5".to_string()])]);
        assert_eq!(plan.lines().filter(|l| l.starts_with("## ")).count(), 10);
        assert!(plan.contains("`grok-4.5`"));
        assert!(plan.contains("no network access"));
        // The extras that would suppress reasoning are not planned.
        assert!(!plan.contains("thinking"), "{plan}");
    }

    #[test]
    fn usage_candidates_are_the_default_plus_extras_without_duplicates() {
        let grok = spec("Grok");
        let list = usage_candidates(
            grok,
            "grok-4.3",
            &["grok-4.3".into(), "grok-4.5".into(), "grok-4.5".into()],
        );
        assert_eq!(list, vec!["grok-4.3".to_string(), "grok-4.5".to_string()]);
    }

    #[test]
    fn a_call_without_a_usable_response_is_not_measured() {
        let rejected = Outcome::Rejected {
            status: 429,
            detail: "[REDACTED] quota".to_string(),
        };
        let cells = usage_table_cells(Wire::OpenAiChat, &rejected);
        assert!(cells[0].starts_with("REJECTED (429)"), "{cells:?}");
        assert_eq!(cells[5], "not measured (HTTP 429)");
        let down = Outcome::Unreachable("timed out".to_string());
        assert_eq!(
            usage_table_cells(Wire::OpenAiChat, &down)[5],
            "not measured (unreachable)"
        );
        let body = r#"{"usage":{"prompt_tokens":663,"completion_tokens":50,"total_tokens":837,
            "completion_tokens_details":{"reasoning_tokens":124}}}"#;
        let accepted = Outcome::Accepted {
            status: 200,
            parsed: parse_success(Wire::OpenAiChat, body, "k"),
        };
        let cells = usage_table_cells(Wire::OpenAiChat, &accepted);
        assert_eq!(
            cells[1..].to_vec(),
            [
                "663",
                "50",
                "124",
                "837",
                "reasoning beside completion",
                "-"
            ]
        );
    }

    // ----- `--effort` (Phase 51, D-01) -----

    fn effort_options(list: &[&str]) -> Options {
        match parse_args(args(list)) {
            Ok(Command::Run(options)) => options,
            other => panic!("expected a run, got {other:?}"),
        }
    }

    #[test]
    fn effort_flag_parses_with_models_and_dry_run() {
        let options = effort_options(&["--effort"]);
        assert!(options.effort && !options.probe && !options.usage && !options.effort_smoke);
        let options = effort_options(&["--effort", "--dry-run", "--models", "kimi=kimi-k3"]);
        assert!(options.effort && options.dry_run);
        assert_eq!(
            options.models,
            vec![("Kimi".to_string(), vec!["kimi-k3".to_string()])]
        );
    }

    #[test]
    fn effort_is_mutually_exclusive_with_every_other_mode_and_names_both_flags() {
        for (list, other) in [
            (["--effort", "--probe"], "--probe"),
            (["--probe", "--effort"], "--probe"),
            (["--effort", "--usage"], "--usage"),
            (["--usage", "--effort"], "--usage"),
            (["--effort", "--effort-smoke"], "--effort-smoke"),
            (["--effort-smoke", "--effort"], "--effort-smoke"),
        ] {
            let err = parse_args(args(&list)).unwrap_err();
            assert!(err.contains("--effort"), "{err}");
            assert!(err.contains(other), "{err}");
            assert!(err.contains("mutually exclusive"), "{err}");
        }
    }

    #[test]
    fn models_still_needs_a_mode_or_a_dry_run() {
        let err = parse_args(args(&["--models", "kimi=a"])).unwrap_err();
        assert!(err.contains("--effort"), "{err}");
        assert!(parse_args(args(&["--effort", "--models", "kimi=a"])).is_ok());
    }

    /// The `(form, value)` pairs of a plan, in order.
    fn plan_pairs(plan: &[EffortCall]) -> Vec<(&'static str, String)> {
        plan.iter().map(|c| (c.form, c.value.clone())).collect()
    }

    #[test]
    fn the_kimi_effort_plan_probes_both_forms_in_the_documented_order() {
        let plan = effort_plan(spec("Kimi"));
        let mut expected: Vec<(&'static str, String)> = vec![("default", "-".to_string())];
        for level in ["minimal", "low", "medium", "high", "xhigh", "max"] {
            expected.push(("top_level_effort", level.to_string()));
            expected.push(("thinking_object", level.to_string()));
        }
        expected.push(("thinking_object", "off".to_string()));
        expected.push(("thinking_object", "auto".to_string()));
        expected.push(("top_level_effort", EFFORT_INVALID_VALUE.to_string()));
        expected.push(("thinking_object", EFFORT_INVALID_VALUE.to_string()));
        expected.push(("thinking_object", "high+temperature=0.5".to_string()));
        assert_eq!(plan_pairs(&plan), expected);
    }

    #[test]
    fn the_kimi_plan_bodies_have_the_documented_shapes() {
        let kimi = spec("Kimi");
        let plan = effort_plan(kimi);
        let body_of = |form: &str, value: &str| {
            let call = plan
                .iter()
                .find(|c| c.form == form && c.value == value)
                .unwrap_or_else(|| panic!("no {form} {value} call"));
            effort_body(kimi, "kimi-k3", call)
        };
        for level in ["minimal", "low", "medium", "high", "xhigh", "max"] {
            assert_eq!(
                body_of("top_level_effort", level)["reasoning_effort"],
                json!(level)
            );
            assert_eq!(
                body_of("thinking_object", level)["thinking"],
                json!({"type": "enabled", "effort": level})
            );
        }
        assert_eq!(
            body_of("thinking_object", "off")["thinking"],
            json!({"type": "disabled"})
        );
        assert_eq!(
            body_of("thinking_object", "auto")["thinking"],
            json!({"type": "enabled"})
        );
        assert_eq!(
            body_of("top_level_effort", EFFORT_INVALID_VALUE)["reasoning_effort"],
            json!("bogus-effort-51")
        );
        assert_eq!(
            body_of("thinking_object", EFFORT_INVALID_VALUE)["thinking"]["effort"],
            json!("bogus-effort-51")
        );
        let sampling = body_of("thinking_object", "high+temperature=0.5");
        assert_eq!(sampling["thinking"]["effort"], json!("high"));
        assert_eq!(sampling["temperature"], json!(0.5));
    }

    #[test]
    fn an_effort_body_carries_the_cap_and_the_prompt_and_never_the_acceptance_extra() {
        let kimi = spec("Kimi");
        assert!(kimi.acceptance_extras.is_some(), "the premise of this test");
        for call in effort_plan(kimi) {
            let body = effort_body(kimi, "kimi-k3", &call);
            assert_eq!(
                body["max_tokens"],
                json!(EFFORT_MAX_TOKENS),
                "{}",
                call.value
            );
            assert!(
                body.to_string().contains("17 multiplied by 23"),
                "{}",
                call.value
            );
            // The `--probe` acceptance extra disables thinking; only the planned `off` call may
            // carry a `disabled` thinking object.
            let disabled = body["thinking"]["type"] == json!("disabled");
            assert_eq!(disabled, call.role == EffortRole::Off, "{}", call.value);
        }
        assert_eq!(EFFORT_MAX_TOKENS, 2048);
        let default = effort_body(kimi, "kimi-k3", &effort_plan(kimi)[0]);
        assert!(default.get("thinking").is_none() && default.get("reasoning_effort").is_none());
    }

    #[test]
    fn deep_merge_merges_objects_and_replaces_scalars() {
        let mut body = json!({"a": {"x": 1, "y": 2}, "b": 1});
        deep_merge(&mut body, &json!({"a": {"y": 3, "z": 4}, "b": {"c": 1}}));
        assert_eq!(body, json!({"a": {"x": 1, "y": 3, "z": 4}, "b": {"c": 1}}));
        deep_merge(&mut body, &Value::Null);
        assert_eq!(body["a"]["x"], json!(1));
    }

    fn kimi_call(form: &str, value: &str) -> EffortCall {
        effort_plan(spec("Kimi"))
            .into_iter()
            .find(|c| c.form == form && c.value == value)
            .expect("planned call")
    }

    #[test]
    fn a_canned_kimi_200_yields_reasoning_tokens_and_the_finish_reason() {
        let body = r#"{"choices":[{"finish_reason":"length","message":{"content":"","reasoning_content":"hidden chain of thought"}}],
            "usage":{"prompt_tokens":20,"completion_tokens":2048,"total_tokens":2068,
                     "completion_tokens_details":{"reasoning_tokens":2040}}}"#;
        let row = effort_row_from_reply(
            &kimi_call("thinking_object", "max"),
            Wire::OpenAiChat,
            Ok(Reply {
                status: 200,
                body: body.to_string(),
            }),
            "k",
            1234,
        );
        assert_eq!(row.status, Some(200));
        assert_eq!(row.verdict, EffortVerdict::Accepted);
        assert_eq!(row.finish.as_deref(), Some("length"));
        assert_eq!(row.reasoning_tokens, Some(2040));
        assert_eq!(row.completion_tokens, Some(2048));
        assert_eq!(row.elapsed_ms, 1234);
        let line = effort_row_line(3, &row);
        assert!(!line.contains("hidden chain of thought"), "{line}");
        assert!(line.contains("accepted") && line.contains("2040"), "{line}");
    }

    #[test]
    fn a_canned_kimi_400_is_rejected_with_an_excerpt_that_has_passed_the_redactor() {
        let key = "zzSECRETKEYVALUE123456";
        let body = format!(
            "{{\"message\":\"Invalid request: invalid value for thinking effort level: \
             bogus-effort-51 (key {key})\",\"type\":\"invalid_request_error\"}}"
        );
        let row = effort_row_from_reply(
            &kimi_call("thinking_object", EFFORT_INVALID_VALUE),
            Wire::OpenAiChat,
            Ok(Reply { status: 400, body }),
            key,
            7,
        );
        assert_eq!(row.verdict, EffortVerdict::Rejected);
        assert_eq!(row.status, Some(400));
        assert!(row.detail.contains("invalid value for thinking effort"));
        assert!(!row.detail.contains(key), "{}", row.detail);
        assert!(row.detail.contains("[REDACTED]"), "{}", row.detail);
        assert_eq!(row.reasoning_tokens, None);
    }

    #[test]
    fn only_a_400_or_422_is_a_rejection_other_failures_are_errors() {
        let call = kimi_call("thinking_object", "low");
        for (status, verdict) in [
            (400, EffortVerdict::Rejected),
            (422, EffortVerdict::Rejected),
            (401, EffortVerdict::Error),
            (429, EffortVerdict::Error),
            (500, EffortVerdict::Error),
            (302, EffortVerdict::Error),
        ] {
            let row = effort_row_from_reply(
                &call,
                Wire::OpenAiChat,
                Ok(Reply {
                    status,
                    body: "x".to_string(),
                }),
                "k",
                0,
            );
            assert_eq!(row.verdict, verdict, "{status}");
        }
        let down = effort_row_from_reply(
            &call,
            Wire::OpenAiChat,
            Err("timed out".to_string()),
            "k",
            0,
        );
        assert_eq!((down.verdict, down.status), (EffortVerdict::Error, None));
    }

    #[test]
    fn the_form_summary_reports_parsed_and_effect_from_the_rows() {
        let row = |form: &'static str, value: &str, role, verdict, reasoning| EffortRow {
            form,
            value: value.to_string(),
            role,
            status: Some(200),
            finish: None,
            reasoning_tokens: reasoning,
            completion_tokens: None,
            elapsed_ms: 1,
            verdict,
            detail: "-".to_string(),
        };
        let rows = vec![
            row(
                "default",
                "-",
                EffortRole::Default,
                EffortVerdict::Accepted,
                Some(9),
            ),
            row(
                "top_level_effort",
                "low",
                EffortRole::Level,
                EffortVerdict::Accepted,
                Some(40),
            ),
            row(
                "top_level_effort",
                "max",
                EffortRole::Level,
                EffortVerdict::Accepted,
                Some(41),
            ),
            row(
                "top_level_effort",
                EFFORT_INVALID_VALUE,
                EffortRole::Invalid,
                EffortVerdict::Accepted,
                Some(40),
            ),
            row(
                "thinking_object",
                "low",
                EffortRole::Level,
                EffortVerdict::Accepted,
                Some(60),
            ),
            row(
                "thinking_object",
                "max",
                EffortRole::Level,
                EffortVerdict::Accepted,
                Some(1900),
            ),
            row(
                "thinking_object",
                EFFORT_INVALID_VALUE,
                EffortRole::Invalid,
                EffortVerdict::Rejected,
                None,
            ),
        ];
        let lines = form_summary_lines(&rows);
        assert_eq!(
            lines,
            vec![
                "- `top_level_effort`: field parsed: no; effect: low=40 max=41".to_string(),
                "- `thinking_object`: field parsed: yes; effect: low=60 max=1900".to_string(),
                "- detector: field not parsed (silent)".to_string(),
            ]
        );
    }

    #[test]
    fn the_effort_dry_run_lists_every_planned_kimi_call_with_no_credential() {
        let plan = render_effort_dry_run(&[("Kimi".to_string(), vec!["kimi-k3".to_string()])]);
        assert_eq!(plan.lines().filter(|l| l.starts_with("## ")).count(), 10);
        assert!(plan.contains("no network access"));
        assert!(plan.contains("`kimi-k3`: 18 calls"), "{plan}");
        for planned in effort_plan(spec("Kimi")) {
            assert!(
                plan.contains(&format!("| {} | {} |", planned.form, planned.value)),
                "{} {}",
                planned.form,
                planned.value
            );
        }
        for level in ["low", "max"] {
            assert!(plan.contains(&thinking_object_effort(level).to_string()));
            assert!(plan.contains(&top_level_effort(level).to_string()));
        }
        assert!(plan.contains("bogus-effort-51"));
        // No candidate means no probe: nothing is added from the curated lists.
        let none = render_effort_dry_run(&[]);
        assert!(none.contains("probe no default"), "{none}");
        assert!(!none.contains("kimi-k2.6"), "{none}");
    }

    #[test]
    fn effort_candidates_are_the_models_ids_only_without_duplicates() {
        assert_eq!(
            effort_candidates(&["a".into(), "b".into(), "a".into()]),
            vec!["a".to_string(), "b".to_string()]
        );
        assert!(effort_candidates(&[]).is_empty());
    }

    // ----- every vendor's effort plan (Phase 51 Task 2) -----

    /// Plan entries keyed by `(form, value)`, panicking with a readable message when absent.
    fn planned<'a>(plan: &'a [EffortCall], form: &str, value: &str) -> &'a EffortCall {
        plan.iter()
            .find(|c| c.form == form && c.value == value)
            .unwrap_or_else(|| panic!("no planned call {form} / {value}"))
    }

    fn forms_of(plan: &[EffortCall]) -> Vec<&'static str> {
        let mut forms: Vec<&'static str> = Vec::new();
        for call in plan {
            if !forms.contains(&call.form) {
                forms.push(call.form);
            }
        }
        forms
    }

    #[test]
    fn the_openai_plan_sends_none_through_max_an_invalid_value_and_the_sampling_row() {
        let openai = spec("OpenAI");
        let plan = effort_plan(openai);
        assert_eq!(plan[0].form, "default");
        for level in ["none", "minimal", "low", "medium", "high", "xhigh", "max"] {
            assert_eq!(
                planned(&plan, "top_level_effort", level).extra,
                json!({"reasoning_effort": level})
            );
        }
        assert_eq!(
            planned(&plan, "top_level_effort", "none").role,
            EffortRole::Off
        );
        let invalid = planned(&plan, "top_level_effort", EFFORT_INVALID_VALUE);
        assert_eq!(invalid.role, EffortRole::Invalid);
        let sampling = planned(&plan, "top_level_effort", "high+temperature=0.5");
        assert_eq!(
            sampling.extra,
            json!({"reasoning_effort": "high", "temperature": 0.5})
        );
        assert_eq!(plan.len(), 10);
        // The cap field is the one OpenAI requires, never `max_tokens`.
        let body = effort_body(openai, "gpt-5.4-nano", &plan[0]);
        assert_eq!(body["max_completion_tokens"], json!(EFFORT_MAX_TOKENS));
        assert!(body.get("max_tokens").is_none());
    }

    #[test]
    fn the_deepseek_plan_probes_levels_off_auto_and_both_invalid_forms() {
        let plan = effort_plan(spec("DeepSeek"));
        for level in ["minimal", "low", "medium", "high", "xhigh", "max"] {
            assert_eq!(
                planned(&plan, "top_level_effort", level).extra,
                json!({"reasoning_effort": level})
            );
        }
        assert_eq!(
            planned(&plan, "thinking_object", "off").extra,
            json!({"thinking": {"type": "disabled"}})
        );
        assert_eq!(
            planned(&plan, "thinking_object", "auto").extra,
            json!({"thinking": {"type": "enabled"}})
        );
        assert_eq!(
            planned(&plan, "top_level_effort", EFFORT_INVALID_VALUE).extra,
            json!({"reasoning_effort": "bogus-effort-51"})
        );
        assert_eq!(
            planned(&plan, "thinking_object", EFFORT_INVALID_VALUE).extra,
            json!({"thinking": {"type": "bogus-effort-51"}})
        );
        assert!(plan.iter().any(|c| c.role == EffortRole::Sampling));
        assert_eq!(plan.len(), 12);
    }

    #[test]
    fn the_grok_plan_probes_each_level_an_invalid_value_and_the_sampling_row() {
        let plan = effort_plan(spec("Grok"));
        assert_eq!(forms_of(&plan), vec!["default", "top_level_effort"]);
        for level in ["minimal", "low", "medium", "high", "xhigh", "max"] {
            assert_eq!(
                planned(&plan, "top_level_effort", level).extra,
                json!({"reasoning_effort": level})
            );
        }
        assert!(plan.iter().any(|c| c.role == EffortRole::Invalid));
        assert!(plan.iter().any(|c| c.role == EffortRole::Sampling));
        assert_eq!(plan.len(), 9);
    }

    #[test]
    fn the_qwen_plan_probes_the_toggle_the_budget_bounds_and_a_detector() {
        let plan = effort_plan(spec("Qwen"));
        assert_eq!(
            planned(&plan, "enable_thinking", "off").extra,
            json!({"enable_thinking": false})
        );
        assert_eq!(
            planned(&plan, "enable_thinking", "auto").extra,
            json!({"enable_thinking": true})
        );
        assert_eq!(
            planned(&plan, "thinking_budget", "1").extra,
            json!({"enable_thinking": true, "thinking_budget": 1})
        );
        assert_eq!(
            planned(&plan, "thinking_budget", "0").extra,
            json!({"enable_thinking": true, "thinking_budget": 0})
        );
        let invalid = planned(&plan, "thinking_budget", "-1");
        assert_eq!(invalid.role, EffortRole::Invalid);
        assert_eq!(
            invalid.extra,
            json!({"enable_thinking": true, "thinking_budget": -1})
        );
        // Qwen has no levels, so the silent-field detector is its own call.
        let detector = planned(&plan, "detector", EFFORT_INVALID_VALUE);
        assert_eq!(detector.role, EffortRole::Detector);
        assert_eq!(
            detector.extra,
            json!({"reasoning_effort": "bogus-effort-51"})
        );
        assert!(plan.iter().any(|c| c.role == EffortRole::Sampling));
    }

    #[test]
    fn the_anthropic_plan_probes_each_level_alone_and_paired_with_adaptive_thinking() {
        let anthropic = spec("Anthropic");
        let plan = effort_plan(anthropic);
        for level in ["low", "medium", "high", "xhigh", "max"] {
            assert_eq!(
                planned(&plan, "output_config", level).extra,
                json!({"output_config": {"effort": level}})
            );
            assert_eq!(
                planned(&plan, "output_config+adaptive", level).extra,
                json!({"output_config": {"effort": level}, "thinking": {"type": "adaptive"}})
            );
        }
        assert_eq!(
            planned(&plan, "thinking_object", "off").extra,
            json!({"thinking": {"type": "disabled"}})
        );
        assert_eq!(
            planned(&plan, "thinking_object", "auto").extra,
            json!({"thinking": {"type": "adaptive"}})
        );
        assert_eq!(
            planned(&plan, "output_config", EFFORT_INVALID_VALUE).extra,
            json!({"output_config": {"effort": "bogus-effort-51"}})
        );
        assert_eq!(
            planned(&plan, "thinking_budget", "1024").extra,
            json!({"thinking": {"type": "enabled", "budget_tokens": 1024}})
        );
        assert_eq!(
            planned(&plan, "thinking_budget", "1023").extra,
            json!({"thinking": {"type": "enabled", "budget_tokens": 1023}})
        );
        assert!(plan.iter().any(|c| c.role == EffortRole::Sampling));
        // No detector: the Anthropic wire is not the OpenAI chat wire.
        assert!(!plan.iter().any(|c| c.role == EffortRole::Detector));
        let body = effort_body(anthropic, "claude-opus-4-8", &plan[0]);
        assert_eq!(body["max_tokens"], json!(EFFORT_MAX_TOKENS));
    }

    #[test]
    fn the_gemini_plan_probes_lowercase_levels_one_uppercase_variant_and_budgets() {
        let gemini = spec("Gemini");
        let plan = effort_plan(gemini);
        let level =
            |value: &str| json!({"generationConfig": {"thinkingConfig": {"thinkingLevel": value}}});
        for value in ["minimal", "low", "medium", "high", "HIGH"] {
            assert_eq!(planned(&plan, "thinking_level", value).extra, level(value));
        }
        assert_eq!(
            planned(&plan, "thinking_level", EFFORT_INVALID_VALUE).extra,
            level("bogus-effort-51")
        );
        let budget =
            |value: i64| json!({"generationConfig": {"thinkingConfig": {"thinkingBudget": value}}});
        assert_eq!(planned(&plan, "thinking_budget", "off").extra, budget(0));
        assert_eq!(planned(&plan, "thinking_budget", "128").extra, budget(128));
        assert_eq!(planned(&plan, "thinking_budget", "1").extra, budget(1));
        assert_eq!(planned(&plan, "thinking_budget", "-5").extra, budget(-5));
        assert_eq!(
            planned(&plan, "thinking_budget", "-5").role,
            EffortRole::Invalid
        );
        // The merged body keeps the output cap beside the thinking config.
        let body = effort_body(
            gemini,
            "gemini-3.6-flash",
            planned(&plan, "thinking_level", "low"),
        );
        assert_eq!(
            body["generationConfig"]["maxOutputTokens"],
            json!(EFFORT_MAX_TOKENS)
        );
        assert_eq!(
            body["generationConfig"]["thinkingConfig"]["thinkingLevel"],
            json!("low")
        );
        let sampling = plan
            .iter()
            .find(|c| c.role == EffortRole::Sampling)
            .expect("sampling row");
        let body = effort_body(gemini, "gemini-3.6-flash", sampling);
        assert_eq!(body["generationConfig"]["temperature"], json!(0.5));
        assert_eq!(
            body["generationConfig"]["maxOutputTokens"],
            json!(EFFORT_MAX_TOKENS)
        );
    }

    #[test]
    fn a_self_hosted_target_is_probed_through_all_four_forms() {
        for name in ["Ollama", "OpenAI-compatible"] {
            let plan = effort_plan(spec(name));
            let forms = forms_of(&plan);
            for form in ["top_level_effort", "thinking_object", "enable_thinking"] {
                assert!(forms.contains(&form), "{name}: {forms:?}");
            }
            assert!(
                plan.iter()
                    .any(|c| c.extra.get("reasoning_effort") == Some(&json!(EFFORT_INVALID_VALUE))),
                "{name}: no detector"
            );
            assert!(
                plan.iter().any(|c| c.role == EffortRole::Sampling),
                "{name}"
            );
        }
    }

    #[test]
    fn every_openai_chat_vendor_gets_the_silent_field_detector() {
        for p in PROVIDERS.iter().filter(|p| p.wire == Wire::OpenAiChat) {
            let plan = effort_plan(p);
            assert!(
                plan.iter()
                    .any(|c| c.extra.get("reasoning_effort") == Some(&json!(EFFORT_INVALID_VALUE))),
                "{} has no top-level reasoning_effort detector",
                p.name
            );
        }
    }

    #[test]
    fn every_provider_has_a_plan_and_every_body_is_capped_and_free_of_the_acceptance_extra() {
        for p in PROVIDERS.iter() {
            let plan = effort_plan(p);
            assert!(!plan.is_empty(), "{} has no plan", p.name);
            assert_eq!(plan[0].role, EffortRole::Default, "{}", p.name);
            for call in &plan {
                let body = effort_body(p, "m", call);
                let cap = match p.wire {
                    Wire::OpenAiChat => body[p.cap_field].clone(),
                    Wire::AnthropicMessages => body["max_tokens"].clone(),
                    Wire::GeminiGenerate => body["generationConfig"]["maxOutputTokens"].clone(),
                };
                assert_eq!(cap, json!(EFFORT_MAX_TOKENS), "{} {}", p.name, call.value);
                if p.name == "Kimi" && call.role != EffortRole::Off {
                    assert_ne!(
                        body["thinking"]["type"],
                        json!("disabled"),
                        "{}",
                        call.value
                    );
                }
            }
        }
    }

    #[test]
    fn the_summary_adds_a_detector_line_and_prints_the_silent_phrase_on_a_2xx() {
        let row = |form: &'static str, role, verdict| EffortRow {
            form,
            value: EFFORT_INVALID_VALUE.to_string(),
            role,
            status: Some(200),
            finish: None,
            reasoning_tokens: None,
            completion_tokens: None,
            elapsed_ms: 1,
            verdict,
            detail: "-".to_string(),
        };
        let silent = form_summary_lines(&[row(
            "detector",
            EffortRole::Detector,
            EffortVerdict::Accepted,
        )]);
        assert_eq!(
            silent,
            vec!["- detector: field not parsed (silent)".to_string()]
        );
        let parsed = form_summary_lines(&[row(
            "detector",
            EffortRole::Detector,
            EffortVerdict::Rejected,
        )]);
        assert_eq!(
            parsed,
            vec!["- detector: field parsed (rejected)".to_string()]
        );
        // A top-level invalid value doubles as the detector.
        let lines = form_summary_lines(&[row(
            "top_level_effort",
            EffortRole::Invalid,
            EffortVerdict::Accepted,
        )]);
        assert!(
            lines.contains(&"- detector: field not parsed (silent)".to_string()),
            "{lines:?}"
        );
    }

    #[test]
    fn budget_forms_report_their_reasoning_tokens_in_the_summary() {
        let row = |value: &str, role, verdict, reasoning| EffortRow {
            form: "thinking_budget",
            value: value.to_string(),
            role,
            status: Some(200),
            finish: None,
            reasoning_tokens: reasoning,
            completion_tokens: None,
            elapsed_ms: 1,
            verdict,
            detail: "-".to_string(),
        };
        let lines = form_summary_lines(&[
            row(
                "1024",
                EffortRole::Budget,
                EffortVerdict::Accepted,
                Some(900),
            ),
            row("1023", EffortRole::Budget, EffortVerdict::Rejected, None),
        ]);
        assert_eq!(
            lines,
            vec!["- `thinking_budget`: field parsed: unknown; budget: 1024=900 1023=-".to_string()]
        );
    }

    // ----- `--effort-smoke`: the adapter path (Phase 51 Task 2, REASON-03) -----

    use paladin_ports::output::llm_port::{
        FinishReason, LlmError, LlmResponse, ProviderCapabilities, ReasoningEffort,
        StreamingResponse, TokenUsage,
    };
    use paladin_ports::output::model_profile::{EffortLevels, EffortSupport, ModelProfile};
    use std::sync::Mutex;

    /// An adapter double: reports the given effort support and answers every `generate` with the
    /// canned result, recording the effort each request carried.
    struct MockPort {
        effort: Option<EffortSupport>,
        answer: fn(&LlmRequest) -> Result<LlmResponse, LlmError>,
        seen: Mutex<Vec<Option<ReasoningEffort>>>,
    }

    impl MockPort {
        fn new(
            effort: Option<EffortSupport>,
            answer: fn(&LlmRequest) -> Result<LlmResponse, LlmError>,
        ) -> Self {
            Self {
                effort,
                answer,
                seen: Mutex::new(Vec::new()),
            }
        }

        fn efforts_sent(&self) -> Vec<Option<ReasoningEffort>> {
            self.seen.lock().expect("lock").clone()
        }
    }

    #[async_trait::async_trait]
    impl LlmPort for MockPort {
        async fn generate(&self, request: LlmRequest) -> Result<LlmResponse, LlmError> {
            self.seen.lock().expect("lock").push(request.reasoning);
            (self.answer)(&request)
        }

        async fn generate_stream(
            &self,
            _request: LlmRequest,
        ) -> Result<
            Box<dyn futures::Stream<Item = Result<StreamingResponse, LlmError>> + Send>,
            LlmError,
        > {
            Err(LlmError::ProcessingError("unused".to_string()))
        }

        async fn validate_model(&self, _model: &str) -> Result<bool, LlmError> {
            Ok(true)
        }

        async fn get_available_models(&self) -> Result<Vec<String>, LlmError> {
            Ok(Vec::new())
        }

        fn get_provider_name(&self) -> &'static str {
            "mock"
        }

        fn get_capabilities(&self) -> ProviderCapabilities {
            ProviderCapabilities::default()
        }

        fn model_profile(&self, _model: &str) -> Option<ModelProfile> {
            self.effort
                .clone()
                .map(|effort| ModelProfile::new().with_effort(effort))
        }
    }

    fn supported(levels: &[ReasoningEffort]) -> Option<EffortSupport> {
        Some(EffortSupport::Supported(EffortLevels::new(
            levels.iter().copied(),
        )))
    }

    fn run_smoke_model(port: &MockPort, key: &str) -> Vec<SmokeRow> {
        tokio::runtime::Builder::new_current_thread()
            .build()
            .expect("runtime")
            .block_on(smoke_model(port, "some-model", key))
    }

    fn canned_ok(request: &LlmRequest) -> Result<LlmResponse, LlmError> {
        let mut response = LlmResponse::new(
            request.id,
            "some-model",
            "SECRET-ANSWER-TEXT 391",
            FinishReason::Length,
            TokenUsage::new(20, 2048).with_reasoning(2040),
        );
        if let Some(effort) = request.reasoning {
            response.metadata.insert(
                REASONING_REQUESTED_METADATA_KEY.to_string(),
                effort.to_string(),
            );
            response.metadata.insert(
                REASONING_EFFECTIVE_METADATA_KEY.to_string(),
                "low".to_string(),
            );
        }
        Ok(response)
    }

    fn canned_refusal(request: &LlmRequest) -> Result<LlmResponse, LlmError> {
        Err(LlmError::unsupported_parameter(
            "reasoning_effort",
            request
                .reasoning
                .map_or_else(|| "-".to_string(), |e| e.to_string()),
            "mock",
            "some-model",
            "the model does not offer that effort level",
        ))
    }

    #[test]
    fn effort_smoke_flags_parse_with_the_optional_caps() {
        let options = effort_options(&[
            "--effort-smoke",
            "--max-tokens",
            "512",
            "--timeout-seconds",
            "30",
            "--models",
            "deepseek=deepseek-v4-pro",
        ]);
        assert!(options.effort_smoke && !options.effort && !options.probe && !options.usage);
        assert_eq!(options.max_tokens, Some(512));
        assert_eq!(options.timeout_seconds, Some(30));
        let plain = effort_options(&["--effort-smoke", "--dry-run"]);
        assert_eq!((plain.max_tokens, plain.timeout_seconds), (None, None));
    }

    #[test]
    fn the_caps_are_parsed_only_with_effort_smoke_and_must_be_positive_integers() {
        for list in [
            ["--max-tokens", "10", "--effort"],
            ["--timeout-seconds", "10", "--probe"],
            ["--max-tokens", "10", "--dry-run"],
        ] {
            let err = parse_args(args(&list)).unwrap_err();
            assert!(err.contains("--effort-smoke"), "{err}");
        }
        for list in [
            ["--effort-smoke", "--max-tokens", "0"],
            ["--effort-smoke", "--max-tokens", "lots"],
            ["--effort-smoke", "--timeout-seconds", "-3"],
            ["--effort-smoke", "--timeout-seconds", "0"],
        ] {
            let err = parse_args(args(&list)).unwrap_err();
            assert!(err.contains("positive integer"), "{err}");
        }
        assert!(parse_args(args(&["--effort-smoke", "--max-tokens"])).is_err());
    }

    #[test]
    fn the_help_text_names_every_effort_flag() {
        for flag in [
            "--effort",
            "--effort-smoke",
            "--max-tokens",
            "--timeout-seconds",
        ] {
            assert!(USAGE.contains(flag), "USAGE does not name {flag}");
        }
    }

    #[test]
    fn the_effort_smoke_dry_run_lists_two_adapter_calls_per_candidate_and_reads_no_credential() {
        let plan = render_effort_smoke_dry_run(
            &[("DeepSeek".to_string(), vec!["deepseek-v4-pro".to_string()])],
            Some(512),
            Some(30),
        );
        assert_eq!(plan.lines().filter(|l| l.starts_with("## ")).count(), 10);
        assert!(plan.contains("no network access"));
        assert!(
            plan.contains("`deepseek-v4-pro`: 2 adapter calls"),
            "{plan}"
        );
        assert!(plan.contains("512") && plan.contains("30 s"), "{plan}");
        // Nothing is planned for a provider with no `--models` candidate.
        assert!(plan.contains("none (pass `--models openai="), "{plan}");
    }

    #[test]
    fn the_smoke_sends_the_lowest_and_the_highest_admitted_level() {
        use ReasoningEffort::{High, Low, Max, Minimal};
        let port = MockPort::new(supported(&[Low, Minimal, Max, High]), canned_ok);
        let rows = run_smoke_model(&port, "k");
        assert_eq!(port.efforts_sent(), vec![Some(Minimal), Some(Max)]);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].requested, "minimal");
        assert_eq!(rows[1].requested, "max");
        // One admitted level is one request, not the same level twice.
        let single = MockPort::new(supported(&[High]), canned_ok);
        assert_eq!(run_smoke_model(&single, "k").len(), 1);
        assert_eq!(single.efforts_sent(), vec![Some(High)]);
    }

    #[test]
    fn an_ok_row_shows_tokens_finish_and_the_two_metadata_values_never_content() {
        use ReasoningEffort::{High, Low};
        let port = MockPort::new(supported(&[Low, High]), canned_ok);
        let rows = run_smoke_model(&port, "k");
        let row = &rows[1];
        assert_eq!(row.outcome, "Ok");
        assert_eq!(row.finish.as_deref(), Some("length"));
        assert_eq!(row.reasoning_tokens, Some(2040));
        assert_eq!(row.completion_tokens, Some(2048));
        assert_eq!(row.meta_requested, "high");
        assert_eq!(row.meta_effective, "low");
        let line = smoke_row_line(&row.model, row);
        for forbidden in ["SECRET", "391"] {
            assert!(!line.contains(forbidden), "{line}");
        }
        assert!(line.contains("2040") && line.contains("high"), "{line}");
    }

    #[test]
    fn a_refusal_row_shows_the_unsupported_parameter_reason() {
        use ReasoningEffort::{High, Low};
        let port = MockPort::new(supported(&[Low, High]), canned_refusal);
        let rows = run_smoke_model(&port, "k");
        assert_eq!(rows.len(), 2);
        for row in &rows {
            assert!(
                row.outcome.starts_with("UnsupportedParameter"),
                "{}",
                row.outcome
            );
            assert!(
                row.outcome
                    .contains("the model does not offer that effort level"),
                "{}",
                row.outcome
            );
            assert_eq!(row.reasoning_tokens, None);
            assert_eq!(row.meta_requested, "-");
        }
    }

    #[test]
    fn a_state_that_is_not_supported_sends_nothing_and_says_why() {
        for (effort, why) in [
            (Some(EffortSupport::Unmeasured), "unmeasured"),
            (Some(EffortSupport::WireUnsupported), "wire unsupported"),
            (Some(EffortSupport::NoReasoning), "no reasoning"),
            (None, "no model profile"),
        ] {
            let port = MockPort::new(effort, canned_ok);
            let rows = run_smoke_model(&port, "k");
            assert!(port.efforts_sent().is_empty(), "{why}: a request was sent");
            assert_eq!(rows.len(), 1, "{why}");
            assert!(
                rows[0].outcome.starts_with("not sent"),
                "{}",
                rows[0].outcome
            );
            assert!(rows[0].outcome.contains(why), "{}", rows[0].outcome);
            assert_eq!(rows[0].requested, "-");
        }
        // A Supported profile that lists no level has nothing to send either.
        let empty = MockPort::new(supported(&[]), canned_ok);
        let rows = run_smoke_model(&empty, "k");
        assert!(empty.efforts_sent().is_empty());
        assert!(rows[0].outcome.contains("no levels"), "{}", rows[0].outcome);
    }

    #[test]
    fn a_key_shaped_string_in_an_error_never_reaches_a_printed_smoke_row() {
        fn leaky(_request: &LlmRequest) -> Result<LlmResponse, LlmError> {
            Err(LlmError::ProcessingError(
                "upstream said: bad request for key zzSECRETKEYVALUE123456".to_string(),
            ))
        }
        use ReasoningEffort::{High, Low};
        let port = MockPort::new(supported(&[Low, High]), leaky);
        let key = "zzSECRETKEYVALUE123456";
        let rows = run_smoke_model(&port, key);
        for row in &rows {
            let line = smoke_row_line(&row.model, row);
            assert!(!line.contains(key), "{line}");
            assert!(!line.contains("zzSECRET"), "{line}");
            assert!(line.contains("[REDACTED]"), "{line}");
            assert!(row.outcome.starts_with("error"), "{}", row.outcome);
        }
    }

    #[test]
    fn every_provider_has_a_smoke_port_builder_and_an_unknown_one_is_an_error() {
        // The environment decides whether a build succeeds (Ollama needs no key), so only the
        // contract is pinned: no builder panics, and a name outside the table is an error.
        let knobs = SmokeKnobs {
            max_tokens: Some(64),
            timeout_seconds: Some(5),
        };
        for p in PROVIDERS.iter() {
            let _ = build_smoke_port(p.name, knobs);
        }
        assert!(build_smoke_port("Nope", knobs).is_err());
    }

    // -----------------------------------------------------------------------------------------
    // `--responses` (Phase 66, plan 66-01)
    // -----------------------------------------------------------------------------------------

    /// A string planted in every text-bearing field of a scripted `/responses` reply; no printed
    /// row may ever contain it.
    const CONTENT_MARKER: &str = "PALADIN-PROBE-CONTENT-MARKER";

    fn responses_options(extra: &[&str]) -> Result<Options, String> {
        let mut list = vec!["--responses", "--models", "openai=gpt-5.5-pro"];
        list.extend_from_slice(extra);
        match parse_args(args(&list))? {
            Command::Run(options) => Ok(options),
            Command::Help => Err("help".to_string()),
        }
    }

    fn one_candidate() -> Vec<String> {
        vec!["gpt-5.5-pro".to_string()]
    }

    #[test]
    fn responses_arguments_parse_in_both_value_forms() {
        let options = responses_options(&[
            "--dry-run",
            "--control-model",
            "gpt-5.4-nano",
            "--max-calls=40",
            "--long-call-cap",
            "4096",
            "--optional=P-14,p-17",
            "--timeout-seconds",
            "900",
            "--abort-after-seconds=30",
        ])
        .unwrap();
        assert!(options.responses && options.dry_run);
        assert_eq!(options.control_model.as_deref(), Some("gpt-5.4-nano"));
        assert_eq!(options.max_calls, Some(40));
        assert_eq!(options.long_call_cap, Some(4096));
        assert_eq!(
            options.optional,
            vec!["P-14".to_string(), "P-17".to_string()]
        );
        assert_eq!(options.timeout_seconds, Some(900));
        assert_eq!(options.abort_after_seconds, Some(30));
        let settings = ResponsesSettings::from_options(&options);
        assert_eq!(settings.timeout_secs, 900);
        assert_eq!(settings.candidates, one_candidate());
    }

    #[test]
    fn a_live_responses_run_without_a_call_ceiling_is_a_usage_error() {
        let err = responses_options(&[]).unwrap_err();
        assert!(err.contains("--max-calls"), "{err}");
        // With the ceiling, or as a dry run, the same arguments parse.
        assert!(responses_options(&["--max-calls", "3"]).is_ok());
        assert!(responses_options(&["--dry-run"]).is_ok());
    }

    #[test]
    fn responses_rejects_the_bad_forms() {
        let err =
            parse_args(args(&["--responses", "--probe", "--models", "openai=a"])).unwrap_err();
        assert!(
            err.contains("--responses") && err.contains("--probe"),
            "{err}"
        );
        assert!(err.contains("mutually exclusive"), "{err}");
        for other in ["--usage", "--effort", "--effort-smoke"] {
            let err =
                parse_args(args(&["--responses", other, "--models", "openai=a"])).unwrap_err();
            assert!(err.contains("mutually exclusive"), "{other}: {err}");
        }
        let err =
            parse_args(args(&["--responses", "--dry-run", "--models", "gemini=g"])).unwrap_err();
        assert!(err.contains("Gemini"), "{err}");
        let err = responses_options(&["--dry-run", "--optional", "P-14,P-99"]).unwrap_err();
        assert!(err.contains("P-99"), "{err}");
        let err = responses_options(&["--dry-run", "--max-calls", "0"]).unwrap_err();
        assert!(err.contains("--max-calls"), "{err}");
        let err = parse_args(args(&["--responses", "--dry-run"])).unwrap_err();
        assert!(err.contains("--models"), "{err}");
        // The mode's flags mean nothing without it.
        let err = parse_args(args(&["--probe", "--max-calls", "3"])).unwrap_err();
        assert!(err.contains("--responses"), "{err}");
    }

    #[test]
    fn responses_plan_for_one_candidate_lists_the_expected_items_and_count() {
        let plan = responses_plan(&one_candidate(), None, None, &[]);
        let mut items: Vec<&str> = plan.iter().map(|c| c.item).collect();
        items.dedup();
        assert_eq!(
            items,
            [
                "P-01", "P-02", "P-03", "P-04", "P-05", "P-07", "P-08", "P-09", "P-10", "P-11",
                "P-15"
            ]
        );
        let count = |item: &str| plan.iter().filter(|c| c.item == item).count();
        assert_eq!(
            [
                count("P-01"),
                count("P-02"),
                count("P-03"),
                count("P-04"),
                count("P-05")
            ],
            [1, 2, 1, 2, 8]
        );
        assert_eq!(
            [
                count("P-07"),
                count("P-08"),
                count("P-09"),
                count("P-10"),
                count("P-11")
            ],
            [2, 5, 8, 2, 2]
        );
        assert_eq!(plan.len(), 34);
        assert!(
            plan.iter().all(|c| c.model == "gpt-5.5-pro"),
            "no id of its own"
        );
    }

    #[test]
    fn the_plan_adds_no_model_id_of_its_own() {
        let plan = responses_plan(&one_candidate(), Some("ctl-model"), Some(2048), &["P-14"]);
        let mut models: Vec<&str> = plan.iter().map(|c| c.model.as_str()).collect();
        models.dedup();
        assert_eq!(models, ["gpt-5.5-pro", "ctl-model"]);
    }

    #[test]
    fn the_call_ceiling_runs_at_the_limit_and_refuses_one_over() {
        let planned = responses_plan(&one_candidate(), None, None, &[]).len();
        assert!(check_ceiling(planned, planned).is_ok());
        let err = check_ceiling(planned + 1, planned).unwrap_err();
        assert!(
            err.contains(&(planned + 1).to_string()) && err.contains(&planned.to_string()),
            "{err}"
        );
    }

    #[test]
    fn every_responses_body_stores_nothing_and_chains_nothing() {
        let plan = responses_plan(
            &["gpt-5.5-pro".to_string(), "gpt-5.4-pro".to_string()],
            Some("ctl-model"),
            Some(4096),
            &RESPONSES_OPTIONAL_ITEMS,
        );
        let mut responses_bodies = 0;
        for call in &plan {
            let body = responses_body(call);
            if call.delivery == Delivery::ChatEndpoint {
                continue;
            }
            responses_bodies += 1;
            assert_eq!(body["store"], json!(false), "{} {}", call.item, call.label);
            for key in RESPONSES_FORBIDDEN_KEYS {
                assert!(body.get(key).is_none(), "{} sends `{key}`", call.item);
                // The plan itself never asks for one either; the builder's strip is only a guard.
                assert!(
                    call.patch.get(key).is_none(),
                    "{} patches `{key}`",
                    call.item
                );
            }
            assert_eq!(
                body["stream"],
                json!(call.delivery == Delivery::Streamed),
                "{}",
                call.item
            );
        }
        assert!(responses_bodies > 40, "{responses_bodies}");
    }

    #[test]
    fn a_hostile_patch_cannot_switch_retention_on_or_chain_a_response() {
        let mut call = responses_plan(&one_candidate(), None, None, &[]).remove(0);
        call.patch = json!({
            "store": true, "previous_response_id": "resp_x", "conversation": "c",
            "tools": [], "tool_choice": "auto",
        });
        let body = responses_body(&call);
        assert_eq!(body["store"], json!(false));
        for key in RESPONSES_FORBIDDEN_KEYS {
            assert!(body.get(key).is_none(), "{key}");
        }
    }

    #[test]
    fn item_mutations_land_in_the_body() {
        let plan = responses_plan(&one_candidate(), None, Some(4096), &[]);
        let body_of = |item: &str, label: &str| {
            let call = plan
                .iter()
                .find(|c| c.item == item && c.label.contains(label))
                .unwrap_or_else(|| panic!("no {item} call with `{label}`"));
            responses_body(call)
        };
        assert_eq!(body_of("P-02", "cap 16")["max_output_tokens"], json!(16));
        assert_eq!(
            body_of("P-05", "xhigh")["reasoning"]["effort"],
            json!("xhigh")
        );
        assert_eq!(
            body_of("P-09", "summary=concise")["reasoning"]["summary"],
            json!("concise")
        );
        assert_eq!(body_of("P-08", "top_p")["top_p"], json!(0.5));
        assert_eq!(
            body_of("P-08", "temperature=1.01")["temperature"],
            json!(1.01)
        );
        assert_eq!(body_of("P-13", "long")["max_output_tokens"], json!(4096));
        let schema = body_of("P-10", "json_schema");
        assert_eq!(schema["text"]["format"]["type"], json!("json_schema"));
        assert_eq!(schema["text"]["format"]["strict"], json!(true));
        assert!(
            schema["text"]["format"].get("json_schema").is_none(),
            "flat, not nested"
        );
        let image = body_of("P-11", "detail=low");
        assert_eq!(image["input"][0]["content"][1]["detail"], json!("low"));
        let chat = body_of("P-15", "chat");
        assert!(chat.get("messages").is_some() && chat.get("input").is_none());
    }

    fn marker_response_body() -> String {
        json!({
            "id": "resp_scripted",
            "status": "completed",
            "model": "gpt-test-pro",
            "instructions": CONTENT_MARKER,
            "output": [
                {"type": "reasoning", "encrypted_content": CONTENT_MARKER,
                 "summary": [{"type": "summary_text", "text": CONTENT_MARKER}]},
                {"type": "message", "phase": "final_answer", "content": [
                    {"type": "output_text", "text": CONTENT_MARKER}]},
            ],
            "usage": {
                "input_tokens": 10, "output_tokens": 20, "total_tokens": 30,
                "input_tokens_details": {"cached_tokens": 0, "cache_write_tokens": 4},
                "output_tokens_details": {"reasoning_tokens": 12},
            },
        })
        .to_string()
    }

    #[tokio::test]
    async fn the_p01_row_records_numbers_and_never_the_content() {
        let mut server = mockito::Server::new_async().await;
        let mock = server
            .mock("POST", "/responses")
            .match_body(mockito::Matcher::PartialJson(
                json!({"model": "gpt-test-pro", "store": false, "stream": false}),
            ))
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(marker_response_body())
            .create_async()
            .await;
        let client = build_responses_client(30).unwrap();
        let call = responses_plan(&["gpt-test-pro".to_string()], None, None, &[]).remove(0);
        assert_eq!(call.item, "P-01");
        let row = run_responses_call(
            &client,
            &server.url(),
            "sk-test-key",
            &call,
            Duration::from_secs(20),
        )
        .await;
        let line = render_responses_row(&call, &row, "sk-test-key");
        mock.assert_async().await;
        assert!(!line.contains(CONTENT_MARKER), "{line}");
        for expected in [
            "| 200 |",
            "status=completed",
            "served_model=gpt-test-pro",
            "output_items=reasoning,message",
            "usage{input=10, output=20, total=30, cached=0, cache_write=4, reasoning=12}",
            "total_minus_input_output=0",
            "reasoning_item=yes",
            "encrypted_content_len=28",
            "summary_len=28",
            "phase=final_answer",
            "body_bytes=",
        ] {
            assert!(line.contains(expected), "missing `{expected}` in {line}");
        }
    }

    #[tokio::test]
    async fn a_rejected_call_prints_only_the_redacted_bounded_body() {
        let mut server = mockito::Server::new_async().await;
        let _mock = server
            .mock("POST", "/responses")
            .with_status(400)
            .with_body(r#"{"error":{"message":"bad value, key sk-test-key echoed"}}"#)
            .create_async()
            .await;
        let client = build_responses_client(30).unwrap();
        let call = responses_plan(&["m".to_string()], None, None, &[]).remove(0);
        let row = run_responses_call(
            &client,
            &server.url(),
            "sk-test-key",
            &call,
            Duration::from_secs(20),
        )
        .await;
        let line = render_responses_row(&call, &row, "sk-test-key");
        assert!(
            line.contains("| 400 |") && line.contains("error:"),
            "{line}"
        );
        assert!(!line.contains("sk-test-key"), "{line}");
    }

    #[test]
    fn the_dry_run_prints_every_call_and_the_counts_with_no_credential() {
        let options = responses_options(&["--dry-run", "--max-calls", "34"]).unwrap();
        let out = render_responses_dry_run(&ResponsesSettings::from_options(&options));
        assert!(out.contains("no credential was read"), "{out}");
        assert!(out.contains("P-01"), "{out}");
        assert!(out.contains("total planned calls: 34"), "{out}");
        assert!(out.contains("within it and would run"), "{out}");
        assert!(out.contains("P-13") && out.contains("left out"), "{out}");
        let options = responses_options(&["--dry-run", "--max-calls", "33"]).unwrap();
        let out = render_responses_dry_run(&ResponsesSettings::from_options(&options));
        assert!(out.contains("WOULD REFUSE"), "{out}");
        assert!(
            out.contains("34") && out.contains("33"),
            "both numbers are named: {out}"
        );
    }

    #[test]
    fn the_responses_timeout_is_its_own_default() {
        assert!(RESPONSES_PROBE_TIMEOUT_SECS > PROBE_TIMEOUT_SECS);
        let options = responses_options(&["--dry-run"]).unwrap();
        let settings = ResponsesSettings::from_options(&options);
        assert_eq!(settings.timeout_secs, RESPONSES_PROBE_TIMEOUT_SECS);
        assert_eq!(settings.abort_after_secs, RESPONSES_DEFAULT_ABORT_SECS);
    }

    // -----------------------------------------------------------------------------------------
    // The streaming recorder and the P-02..P-19 plan (plan 66-01, task 2)
    // -----------------------------------------------------------------------------------------

    fn delta_frame(text: &str) -> String {
        format!(
            "event: response.output_text.delta\ndata: {}\n\n",
            json!({"type": "response.output_text.delta", "delta": text, "obfuscation": "xx"})
        )
    }

    fn terminal_frame(kind: &str, usage: Value, text: &str) -> String {
        format!(
            "event: {kind}\ndata: {}\n\n",
            json!({"type": kind, "response": {
                "id": "resp_s", "status": "completed", "model": "gpt-test-pro",
                "output": [{"type": "message", "content": [
                    {"type": "output_text", "text": text}]}],
                "usage": usage,
            }})
        )
    }

    fn count_of(record: &StreamRecord, kind: &str) -> usize {
        record
            .types
            .iter()
            .find(|(seen, _)| seen == kind)
            .map_or(0, |(_, n)| *n)
    }

    #[test]
    fn the_recorder_reads_split_reads_crlf_and_event_lines_into_types_counts_and_a_terminal() {
        let created = format!(
            "event: response.created\r\ndata: {}\r\n\r\n",
            json!({"type": "response.created", "response": {"usage": null}})
        );
        let delta = delta_frame(CONTENT_MARKER);
        let done = terminal_frame(
            "response.completed",
            json!({"input_tokens": 3, "output_tokens": 5, "total_tokens": 8}),
            CONTENT_MARKER,
        );
        let wire = format!("{created}{delta}{delta}{done}");
        let bytes = wire.as_bytes();
        // Cut inside a `data:` line's JSON, inside the CRLF pair, and mid-way through the last
        // frame, at distinct arrival times.
        let first_cut = created.find("\"type\"").unwrap() + 4;
        let second_cut = created.len() - 2;
        let third_cut = bytes.len() - 10;
        let record = record_stream([
            (5, &bytes[..first_cut]),
            (7, &bytes[first_cut..second_cut]),
            (12, &bytes[second_cut..third_cut]),
            (400, &bytes[third_cut..]),
        ]);
        assert_eq!(count_of(&record, "response.created"), 1);
        assert_eq!(count_of(&record, "response.output_text.delta"), 2);
        assert_eq!(count_of(&record, "response.completed"), 1);
        assert_eq!(record.terminal.as_deref(), Some("response.completed"));
        assert_eq!(record.terminal_usage_null, Some(false));
        assert!(record.event_lines && record.obfuscation);
        assert!(!record.done_line, "the scripted body has no [DONE] line");
        assert_eq!(record.frames, 4);
        assert_eq!(
            record.first_frame_ms,
            Some(7),
            "the created frame's line completed in the second read"
        );
        assert_eq!(record.first_delta_ms, Some(12));
        assert_eq!(
            record.max_gap_ms, 388,
            "the terminal frame arrived 388 ms after the deltas"
        );
        let facts = record.terminal_facts.as_ref().unwrap();
        assert_eq!(facts.status.as_deref(), Some("completed"));
        assert!(facts.visible_text);
        let cells = stream_cells(&record).join("; ");
        assert!(!cells.contains(CONTENT_MARKER), "{cells}");
        for expected in [
            "response.created x1, response.output_text.delta x2, response.completed x1",
            "terminal=response.completed",
            "terminal_usage=populated",
            "done_line=no",
            "event_lines=yes",
            "obfuscation=yes",
        ] {
            assert!(cells.contains(expected), "missing `{expected}` in {cells}");
        }
    }

    #[test]
    fn a_stream_with_no_terminal_event_says_so_and_a_null_usage_terminal_is_reported() {
        let record = record_stream([(
            1,
            format!("{}{}", delta_frame("a"), delta_frame("b")).into_bytes(),
        )]);
        assert_eq!(record.terminal, None);
        assert_eq!(record.terminal_line_bytes, None);
        let cells = stream_cells(&record).join("; ");
        assert!(cells.contains("terminal=no terminal event"), "{cells}");
        assert!(cells.contains("terminal_usage=n/a"), "{cells}");
        assert!(cells.contains("terminal_line_bytes=none"), "{cells}");

        let incomplete = terminal_frame("response.incomplete", Value::Null, "partial");
        let record = record_stream([(1, incomplete.into_bytes())]);
        assert_eq!(record.terminal.as_deref(), Some("response.incomplete"));
        assert_eq!(record.terminal_usage_null, Some(true));
        assert!(
            stream_cells(&record)
                .join("; ")
                .contains("terminal_usage=null")
        );
    }

    #[test]
    fn a_done_line_an_error_terminal_and_frames_after_it_are_all_recorded() {
        let wire = format!(
            "data: {{\"type\":\"error\",\"code\":\"server_error\",\"message\":\"{CONTENT_MARKER}\"}}\n\n\
             data: {{\"type\":\"response.output_text.delta\",\"delta\":\"x\"}}\n\n\
             data: [DONE]\n\n"
        );
        let record = record_stream([(3, wire.into_bytes())]);
        assert_eq!(record.terminal.as_deref(), Some("error"));
        assert_eq!(record.terminal_error_code.as_deref(), Some("server_error"));
        assert!(record.done_line);
        assert_eq!(record.frames_after_terminal, 1);
        assert!(!record.event_lines);
        let cells = stream_cells(&record).join("; ");
        assert!(!cells.contains(CONTENT_MARKER), "{cells}");
        assert!(
            cells.contains("terminal_error_code=server_error"),
            "{cells}"
        );
    }

    #[test]
    fn a_five_mebibyte_data_line_is_recorded_with_its_size_not_dropped() {
        let big = "x".repeat(5 * 1024 * 1024);
        let line = format!(
            "data: {}",
            json!({"type": "response.output_text.delta", "delta": big})
        );
        let size = line.len();
        let wire = format!("{line}\n\n");
        let half = wire.len() / 2;
        let record = record_stream([(1, &wire.as_bytes()[..half]), (2, &wire.as_bytes()[half..])]);
        assert_eq!(record.max_data_line_bytes, size);
        assert_eq!(count_of(&record, "response.output_text.delta"), 1);
        assert_eq!(record.oversize_lines, 0);
        assert!(
            stream_cells(&record)
                .iter()
                .any(|c| c == &format!("max_data_line_bytes={size}"))
        );
    }

    #[test]
    fn a_line_past_the_recorders_own_limit_is_counted_by_size() {
        let mut recorder = StreamRecorder::with_limit(64);
        let line = format!("data: {}\n", "y".repeat(500));
        recorder.push(&line.as_bytes()[..100], 1);
        recorder.push(&line.as_bytes()[100..], 2);
        let record = recorder.finish(3);
        assert_eq!(record.oversize_lines, 1);
        assert_eq!(record.max_data_line_bytes, line.len() - 1);
        assert_eq!(record.frames, 0);
    }

    #[test]
    fn a_terminal_larger_than_every_delta_is_both_the_largest_line_and_the_terminal_line() {
        let delta = delta_frame("small");
        let big_text = "z".repeat(20_000);
        let terminal = terminal_frame(
            "response.completed",
            json!({"input_tokens": 1, "output_tokens": 2, "total_tokens": 3}),
            &big_text,
        );
        let terminal_line = terminal
            .lines()
            .find(|l| l.starts_with("data:"))
            .unwrap()
            .len();
        let record = record_stream([(1, delta.into_bytes()), (2, terminal.into_bytes())]);
        assert_eq!(record.terminal_line_bytes, Some(terminal_line));
        assert_eq!(record.max_data_line_bytes, terminal_line);
        let cells = stream_cells(&record);
        assert!(cells.contains(&format!("terminal_line_bytes={terminal_line}")));
        assert!(cells.contains(&format!("max_data_line_bytes={terminal_line}")));
    }

    #[test]
    fn a_final_unterminated_line_is_still_recorded() {
        let wire = "data: {\"type\":\"response.completed\",\"response\":{\"usage\":null}}";
        let record = record_stream([(9, wire.as_bytes())]);
        assert_eq!(record.terminal.as_deref(), Some("response.completed"));
        assert_eq!(record.terminal_usage_null, Some(true));
    }

    #[tokio::test]
    async fn a_streamed_row_records_the_recorder_fields_and_never_the_content() {
        let wire = format!(
            "{}{}{}",
            delta_frame(CONTENT_MARKER),
            delta_frame(CONTENT_MARKER),
            terminal_frame(
                "response.incomplete",
                json!({"input_tokens": 4, "output_tokens": 16, "total_tokens": 20,
                       "output_tokens_details": {"reasoning_tokens": 16}}),
                CONTENT_MARKER,
            )
        );
        let mut server = mockito::Server::new_async().await;
        let mock = server
            .mock("POST", "/responses")
            .match_body(mockito::Matcher::PartialJson(
                json!({"store": false, "stream": true}),
            ))
            .with_status(200)
            .with_header("content-type", "text/event-stream")
            .with_body(wire)
            .create_async()
            .await;
        let client = build_responses_client(30).unwrap();
        let plan = responses_plan(&["gpt-test-pro".to_string()], None, None, &[]);
        let call = plan
            .iter()
            .find(|c| c.item == "P-04" && c.delivery == Delivery::Streamed)
            .unwrap();
        let row = run_responses_call(
            &client,
            &server.url(),
            "sk-test-key",
            call,
            Duration::from_secs(20),
        )
        .await;
        mock.assert_async().await;
        let line = render_responses_row(call, &row, "sk-test-key");
        assert!(!line.contains(CONTENT_MARKER), "{line}");
        for expected in [
            "| streamed | 200 |",
            "terminal=response.incomplete",
            "response.output_text.delta x2",
            "usage{input=4, output=16, total=20",
            "output_tokens_vs_cap=16/16 (within)",
            "reasoning_share_pct=100",
        ] {
            assert!(line.contains(expected), "missing `{expected}` in {line}");
        }
        assert!(row.reached);
    }

    #[tokio::test]
    async fn a_refused_streamed_call_is_a_redacted_excerpt_not_a_stream() {
        let mut server = mockito::Server::new_async().await;
        let _mock = server
            .mock("POST", "/responses")
            .with_status(400)
            .with_body(
                r#"{"error":{"message":"summary level refused","param":"reasoning.summary"}}"#,
            )
            .create_async()
            .await;
        let client = build_responses_client(30).unwrap();
        let plan = responses_plan(&["m".to_string()], None, None, &[]);
        let call = plan
            .iter()
            .find(|c| c.item == "P-09" && c.delivery == Delivery::Streamed)
            .unwrap();
        let row = run_responses_call(
            &client,
            &server.url(),
            "sk-test-key",
            call,
            Duration::from_secs(20),
        )
        .await;
        let line = render_responses_row(call, &row, "sk-test-key");
        assert!(
            line.contains("| 400 |") && line.contains("summary level refused"),
            "{line}"
        );
    }

    #[tokio::test]
    async fn the_chat_endpoint_item_records_the_vendor_refusal_text() {
        let mut server = mockito::Server::new_async().await;
        let mock = server
            .mock("POST", "/chat/completions")
            .with_status(404)
            .with_body(r#"{"error":{"message":"This model is only supported in v1/responses"}}"#)
            .create_async()
            .await;
        let client = build_responses_client(30).unwrap();
        let plan = responses_plan(&["m".to_string()], None, None, &[]);
        let call = plan.iter().find(|c| c.item == "P-15").unwrap();
        let row = run_responses_call(
            &client,
            &server.url(),
            "sk-test-key",
            call,
            Duration::from_secs(20),
        )
        .await;
        mock.assert_async().await;
        let line = render_responses_row(call, &row, "sk-test-key");
        assert!(
            line.contains("| 404 |") && line.contains("only supported in v1/responses"),
            "{line}"
        );
    }

    #[test]
    fn the_optional_items_and_the_control_model_add_exactly_their_own_calls() {
        let base = responses_plan(&one_candidate(), None, None, &[]);
        let with_optional = responses_plan(
            &one_candidate(),
            Some("ctl-model"),
            Some(4096),
            &RESPONSES_OPTIONAL_ITEMS,
        );
        let count =
            |plan: &[ResponsesCall], item: &str| plan.iter().filter(|c| c.item == item).count();
        for (item, expected) in [
            ("P-13", 1),
            ("P-14", 1),
            ("P-16", 1),
            ("P-17", 2),
            ("P-19", 1),
        ] {
            assert_eq!(count(&base, item), 0, "{item}");
            assert_eq!(count(&with_optional, item), expected, "{item}");
        }
        assert_eq!(with_optional.len(), base.len() + 6);
        // The control model's items never run on a candidate, and vice versa.
        assert!(
            with_optional
                .iter()
                .filter(|c| ["P-16", "P-17", "P-19"].contains(&c.item))
                .all(|c| c.model == "ctl-model")
        );
        // Opting in without a control model adds P-14 only: P-17 and P-19 need one.
        let no_control = responses_plan(&one_candidate(), None, None, &RESPONSES_OPTIONAL_ITEMS);
        assert_eq!(no_control.len(), base.len() + 1);
        assert_eq!(count(&no_control, "P-14"), 1);
        let aborting: Vec<&str> = with_optional
            .iter()
            .filter(|c| c.abort)
            .map(|c| c.item)
            .collect();
        assert_eq!(aborting, ["P-14"]);
        let keyed: Vec<&str> = with_optional
            .iter()
            .filter(|c| c.idempotency_key.is_some())
            .map(|c| c.item)
            .collect();
        assert_eq!(keyed, ["P-17", "P-17"]);
    }

    #[test]
    fn the_full_dry_run_lists_every_item_and_the_long_call_is_left_out_without_its_cap() {
        let full = responses_options(&[
            "--dry-run",
            "--control-model",
            "ctl",
            "--long-call-cap",
            "4096",
            "--optional",
            "P-14,P-17,P-19",
        ])
        .unwrap();
        let out = render_responses_dry_run(&ResponsesSettings::from_options(&full));
        for n in 1..=19 {
            let id = format!("P-{n:02}");
            assert!(out.contains(&id), "{id} missing from {out}");
        }
        let bare = responses_options(&["--dry-run"]).unwrap();
        let out = render_responses_dry_run(&ResponsesSettings::from_options(&bare));
        let p13: Vec<&str> = out.lines().filter(|l| l.starts_with("- P-13")).collect();
        assert_eq!(p13.len(), 1, "{p13:?}");
        assert!(p13[0].contains("left out"), "{}", p13[0]);
        assert!(
            !out.lines()
                .any(|l| l.starts_with("| ") && l.contains("| P-13 |"))
        );
    }

    #[test]
    fn two_p17_responses_are_compared_by_id_without_printing_it() {
        assert_eq!(
            same_response_id_cell(Some("a"), Some("a")),
            "same_response_id=yes"
        );
        assert_eq!(
            same_response_id_cell(Some("a"), Some("b")),
            "same_response_id=no"
        );
        assert_eq!(
            same_response_id_cell(None, Some("b")),
            "same_response_id=unknown"
        );
    }

    #[test]
    fn vendor_tokens_are_bounded_and_stripped_of_free_text() {
        assert_eq!(
            token("response.output_text.delta"),
            "response.output_text.delta"
        );
        assert_eq!(token("a b|c\nd"), "a?b?c?d");
        assert_eq!(token(&"q".repeat(200)).len(), 64);
    }
}
