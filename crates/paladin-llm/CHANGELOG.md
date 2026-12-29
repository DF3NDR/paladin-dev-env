# Changelog

All notable changes to `paladin-llm` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project follows lockstep workspace versioning.

## [Unreleased]

### Added

- `LlmProviderFactory::list_available_providers_with_env`, `LlmProviderFactory::get_default_provider_with_env` and `LlmProviderFactory::create_with_env` (HYG-07, plan 69-12): the provider listing, the default-provider pick and construction by name over an injected `&dyn Fn(&str) -> Option<String>` environment lookup, so a caller (a test) can drive them from a map instead of mutating the process environment. `list_available_providers`, `get_default_provider` and `create` keep their signatures and behaviour and delegate with the process environment.

- `local-embeddings` feature (off by default and not part of the facade's `full`): `paladin_llm::local::embedding` with `LocalEmbeddingAdapter`, `LocalEmbeddingConfig`, `LocalModelSpec`, `LOCAL_BGE_SMALL_SPEC` and `LocalEmbeddingError`. An offline `EmbeddingPort`, supported on Linux x86_64 only (another host is refused with `LocalEmbeddingError::PlatformUnsupported`): the model files and the `libonnxruntime.so.1.31.0` library from the GitHub release `onnxruntime-linux-x64-1.31.0.tgz` are read from disk, checked by size and sha256 against the pinned spec (the same bytes are handed to `fastembed`), and a missing, short, altered or symlinked file is refused with the file named. The runtime library is loaded with `ort::init_from(<verified path>)`; the loader-path environment variable is never read. `LocalEmbeddingError` is `#[non_exhaustive]`, returned directly from the constructor, and `is_permanent()` is true for every setup refusal; the four new variants are `PlatformUnsupported`, `RuntimeLibraryMissing`, `RuntimeLibrarySize` and `RuntimeLibraryDigest`. Construction is refused, on every platform, unless `ORT_DISABLE_TELEMETRY=1` is already set (the official runtime's telemetry uploader is on by default and the crate forbids `unsafe`; the guard cites ONNX Runtime's `docs/Privacy.md` and `telemetry_environment.h` at v1.31.0). Every embedding carries the real `token_count` (special tokens included) and `Embedding.truncated`, true when the text exceeds the 512-token window. Inference runs on `spawn_blocking` behind a `Mutex`; `embed_batch` sorts by length, runs sub-batches of 8 and restores the caller's order. New optional dependencies `fastembed =7.1.0` (default features off, `ort-load-dynamic`), `ort =2.0.0-rc.13` (`load-dynamic`) and `sha2`; the exact pins are because fastembed 7.1.0 requires exactly that `ort` and `ort` 2.0 has no stable release. The `local_embedding_deps` test bans `hf-hub`, `ureq` and `reqwest` from the feature's tree.

- `LlmConfig.zai: Option<LlmProviderConfig>` and the `llm.zai` configuration block: the z.ai provider is configured like every other provider. `api_key` takes an exact `${NAME}` placeholder (an unset or blank variable is a startup error naming it); per field the order is the per-agent model, the block, the `ZAI_*` variable, then the compiled default; `reasoning_wire` is refused for a named vendor. z.ai joins the provider swap matrix and the config roundtrip fixtures, and the factory suite has no provider exception list any more. Breaking for a struct literal that names every `LlmConfig` field: add `zai: None` or `..LlmConfig::default()` (root `MIGRATION.md` 12.2, 12.5; ZAI-01, ZAI-02).

- z.ai (Zhipu AI, GLM) provider adapter `paladin_llm::zai` (`ZaiAdapter`, `ZaiConfig`, `ZAI_DEFAULT_BASE_URL`, `ZAI_DEFAULT_MODEL`, `ZAI_FALLBACK_MODELS`; feature `zai`), a preset on the shared OpenAI-compatible `CompatEngine` that passes the shared conformance suite. `LlmProviderFactory` builds it by the name `zai` from the `llm.zai` block, with `ZAI_API_KEY`, `ZAI_BASE_URL`, `ZAI_MODEL` and `ZAI_TIMEOUT_SECONDS` as the per-field fallback (see the `LlmConfig.zai` entry above). Endpoint and request facts come from docs.z.ai, accessed 2026-11-17; the seeded model table and the reasoning wire come from the operator live probe of 2026-12-09 (see the seeded-rows entry below). `ZaiConfig` redacts its key in `Debug` and the adapter never follows a redirect.

- Seeded `ZAI` rows in `registry::seeded` for `glm-5`, `glm-5.1`, `glm-5.2`, `glm-5.3` and `glm-5.4` (`verified_on` 2026-12-09), from the operator live probe of 2026-12-09 (`--probe` UTC 21:44:57Z, `--usage` 21:52:15Z, `--effort` 21:55:19Z, commit `c2b4ad11`), each row citing `.planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md` and pinned to it by `zai_seed_matches_the_transcript`; the effort levels cite `65-EFFORT-PROBE.md`. No context window or maximum output is seeded (the model listing carries neither). The probe date pin test `every_entry_carries_a_recorded_probe_date` now accepts three probe dates. The z.ai quota mapping is still not live-captured: no 429 occurred in the 140 probe calls, so it stays owner-accepted unverified (root `MIGRATION.md` 12.1 M-B-66; ZAI-05).

- `ModelOverride.wire: Option<OpenAiWire>`, `ModelOverride.reasoning_summary: Option<ReasoningSummary>` and `ModelOverride.timeout_seconds: Option<u64>`, with the public `#[non_exhaustive]` enums `registry::OpenAiWire` (`chat`, `responses`) and `registry::ReasoningSummary` (`auto`, `concise`, `detailed`): the per-model YAML keys `llm.openai.models.<id>.wire`, `.reasoning_summary` and `.timeout_seconds` for the OpenAI Responses wire (Phase 66, D-01, D-09, D-13, D-14; RESP-01, RESP-05, RESP-08). They reach `OpenAIConfig.model_overrides` unchanged, are not profile fields (`ModelOverride::apply_to` ignores them), and a misspelt wire or level fails at load naming the valid spellings. Set under any provider other than `openai` they are refused at load with a problem line naming the provider, the model and the key; `ModelOverride::validate` refuses `timeout_seconds: 0`. All three `reasoning_summary` levels (`auto`, `concise`, `detailed`) load from configuration and are sent as `reasoning.summary`: `OPENAI_PROBED_SUMMARY_LEVELS` is those three, because each answered 200 buffered and streamed on every probed id in the 2026-12-10 probe (P-09, `.planning/phases/66-openai-responses-wire/66-SEED-PROBE.md`, owner ruling the same day); it shipped empty in the plan that added the keys. The wire selector, the per-model timeout and the summary request that read them are the Responses wire entry below.

- The OpenAI Responses wire (Phase 66; PROV-05, RESP-01 to RESP-10): the `openai` adapter serves `gpt-5.5-pro`, `gpt-5.4-pro`, `gpt-5.2-pro` and `gpt-5-pro` over `/responses` (the four ids that answered a default Chat Completions call with HTTP 404 on 2026-10-20), chosen per model by `openai::wire::wire_for`: an operator `wire` first, then exact membership in the built-in list, else chat; all 42 pinned chat request bodies are byte-identical. `generate`, `generate_stream`, vision (feature `vision`; `input_text` and `input_image` parts with `detail`) and structured output (flat `text.format`) are served; every request sends `store: false` and has no field for `previous_response_id`, `conversation`, `background`, `tools`, stop or stream options; `max_output_tokens` is sent only when the request sets `max_tokens` (at least 16, otherwise `UnsupportedParameter`), and a default `PromptParameters` carries 1000. A call that may have been sent is never sent again: a timeout, a dropped connection, an HTTP 408 or 5xx, a cut-off body, a stream that ends without its terminal event and a `failed` or unfinished status return `LlmError::PostSendFailure` (`Permanent`, carrying any reported usage as its bill), and only a refused connection is retried. The per-request timeout is the larger of the adapter-wide `timeout_seconds` and 1800 s (kept by the owner on 2026-12-10 although the probe had no long-call evidence; warns once per model per adapter), or the model's own `timeout_seconds`. An `incomplete` answer is `Ok` with `Length` or `ContentFilter` (or `FinishReason::Error("incomplete: <reason>")`), usage is counted once with reasoning as a sub-count, and opted-in reasoning summaries reach `LlmResponse.reasoning` and the stream's `reasoning` fragments. The three probed pro ids are profiled from the 2026-12-10 probe (the seeded rows entry below) and `gpt-5-pro` is not (RESP-09: the probe and the model rows are done; no price row exists because the owner supplied none): an unprofiled Responses-wire id sends no `temperature` or `top_p` unless its override sets that field, and an explicit effort on it is refused until an `effort` override declares it. The adapter runs the shared conformance suite on the Responses wire (root `MIGRATION.md` 12.1 M-B-67, M-B-68, M-B-70, 12.5).

- Seeded `OPENAI` rows in `registry::seeded` for `gpt-5.5-pro`, `gpt-5.4-pro` and `gpt-5.2-pro` (`verified_on` 2026-12-10), from the operator's live probe of 2026-12-10 over the Responses wire (UTC 22:18:56Z, commit `4b6daf44`, 105 of 105 planned calls), each citing `.planning/phases/66-openai-responses-wire/66-SEED-PROBE.md` and pinned to it by `openai_pro_seed_matches_the_transcript`: `temperature` `Fixed(1.0)`, `top_p`, penalties and stop sequences not sent, `json_object` and `json_schema` on, no reasoning text by default, effort `medium`, `high`, `xhigh` and `auto` with off refused. No context window, maximum output or price is seeded (the probe measures none and the owner left them unset). `gpt-5-pro` was dropped from the run and stays unseeded. The probe date pin test `every_entry_carries_a_recorded_probe_date` accepts a fourth probe date. An id on the Responses wire with no seeded row now sends no `temperature` or `top_p` unless its override sets that field (root `MIGRATION.md` 12.1 M-B-71; RESP-09, PROV-05).

- `reasoning_budget::ReasoningBudgetPolicy` (`ignore`, `warn`, `refuse`, `raise`; `#[non_exhaustive]`, `Default` = `Warn`) and `reasoning_budget::ReasoningBudget` (REASON-08): an operator-set policy and floor for the output cap, with no number chosen by Paladin. `ModelOverride.reasoning_budget_policy` / `ModelOverride.reasoning_budget_floor` and `LlmProviderConfig.reasoning_budget_policy` / `LlmProviderConfig.reasoning_budget_floor` (with `with_reasoning_budget_policy` and `with_reasoning_budget_floor`) read them from `llm.<provider>.models.<id>.*` and `llm.<provider>.*`; each of the ten adapter configs gains `reasoning_budget` and `with_reasoning_budget`. Every adapter that carries an output cap judges the effective cap before the request is built: `warn` logs once per model and cap, `refuse` returns `LlmError::UnsupportedParameter` for `max_tokens`, `raise` sends the floor and logs every raised call, `ignore` is silent. A zero floor, and a per-model floor above the model's known maximum, fail at load naming the key. With no floor set the request bytes are unchanged.
- `sampling::MAX_TOKENS_REQUESTED_METADATA_KEY` and `sampling::MAX_TOKENS_EFFECTIVE_METADATA_KEY` (`paladin.max_tokens_requested`, `paladin.max_tokens_effective`): the response metadata keys a raised call carries.
- `pricing::claim_unpriced_model_warning(model) -> bool`, the warn-once set shared by the settle-time warning and the boot and create/publish reports (MODEL-05); it is exact, case-sensitive and bounded at 256 names.
- Documentation (REASON-10): `docs/src/user-guides/reasoning-effort.md` records this crate's output-cap facts: `OPENAI_DEFAULT_MAX_TOKENS` (4096) applies on the OpenAI chat wire only when a request carries no cap, the Responses wire sends no cap unless the request sets one (minimum 16), and the reasoning-budget policy and floor keys are the operator's protection. No code change; the default is unchanged (D-07).

### Changed

- `VisionPort::analyze_image` on an OpenAI Responses-wire model returns `VisionError::PostSendFailure` (the text keeps the billed token counts) for a failure after the send, where it returned `ProviderError`, which a caller could retry and so bill twice (WR-06, D-23). A 429 is still `RateLimitExceeded` and a refused connection `NetworkError`. See MIGRATION 12.2 (RESP-05, RESP-07)


- `LlmConfig::validate` accepts `default_provider: "zai"` like every other provider name, in every build; a build without the `zai` feature reports it when the provider is constructed. A name no build registers is still rejected.

- `CompatEngine::map_finish_reason` maps `sensitive` to `FinishReason::ContentFilter` (an empty `sensitive` answer is `Ok`, not `EmptyCompletion`) and `model_context_window_exceeded` and `network_error` to `FinishReason::Error` carrying that text (not `Unknown finish reason: ...`); an empty named-error finish is an `EmptyCompletion` that carries the billed usage and gives no `max_tokens` advice. Exact, case-sensitive strings, for every compatible preset, buffered and streaming; no new `FinishReason` or `LlmError` variant (root `MIGRATION.md` 12.1 M-B-62; ZAI-03).

- The z.ai preset's `error_override` maps a 429 whose business code is on the closed list of 14 documented balance or plan codes (1113, 1308 to 1311, 1313 to 1321) to `LlmError::UsageLimitExceeded` (provider `zai`, no regain hint): not retried, not paced by Cadence, no fallback hop. 1302, 1305, unknown codes and unreadable bodies stay `RateLimitExceeded`. Inferred from docs.z.ai's business-code page and unit-tested against scripted bodies, not live-captured (root `MIGRATION.md` 12.1 M-B-63; ZAI-04).

- `ZAI_DEFAULT_MODEL` is now `glm-5.4` (was `glm-5.3`) and `ZAI_FALLBACK_MODELS` is `glm-5.4`, `glm-5.3`, `glm-5.2`, `glm-5.1`, `glm-5`; a z.ai provider built with no model set anywhere (no per-agent model, block `default_model` or `ZAI_MODEL`) uses `glm-5.4`. Owner ruling 1 in `.planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md`; pin the model to keep `glm-5.3` (root `MIGRATION.md` 12.1 M-B-64; ZAI-05).

- The z.ai adapter's reasoning wire is now `ReasoningWire::TopLevelEffort` (was `Unsupported`), with per-model levels seeded from `65-EFFORT-PROBE.md` (2026-12-09): `glm-5.3` and `glm-5.4` accept `low`, `high`, `max`, `auto`; `glm-5`, `glm-5.1` and `glm-5.2` accept `minimal`, `low`, `medium`, `high`, `xhigh`, `max`, `auto`. `off`, budgets and any level the probe saw rejected are refused before the call, a request with no effort is byte-identical, and an unseeded id still refuses an explicit effort. No public type, variant or field was added (root `MIGRATION.md` 12.1 M-B-65; ZAI-05).

- The five seeded z.ai models are profiled, so their responses no longer carry `paladin.unprofiled_model`, and `glm-5`, `glm-5.1` and `glm-5.2` carry a stop cap of 4 (`glm-5.3`, `glm-5.4` and unseeded ids keep the floor of 1, which is not a measured cap). `ZAI_QUOTA_CODES`, `regain_hint`, the temperature range and the unsent penalties are unchanged (root `MIGRATION.md` 12.1 M-B-66; ZAI-05).

- OpenAI chat-wire HTTP 404 bodies whose `error.message` contains `not a chat model` or `only supported in v1/responses` return `LlmError::UnsupportedParameter` (param `wire`, value `chat`, naming `llm.openai.models.<id>.wire: responses`) instead of `ModelNotAvailable`, and the chat retry loop no longer re-sends it; every other 404 is unchanged. `llm.openai.models.<id>.wire: chat` is honoured, so a forced chat call reaches `/chat/completions` and returns this error (root `MIGRATION.md` 12.1 M-B-69; RESP-06).

- A Responses-wire call that reports `cache_write_tokens` carries a fourth `paladin.usage_unreconciled` finding, `cache_write:reported=<n>,placement=unmeasured`; the count is placed in neither `prompt_tokens` nor a sub-count (`cache_write_tokens` was 0 on every row of the 2026-12-10 probe, `66-SEED-PROBE.md`, so the owner accepted the placement as unverified). The rustdoc of `USAGE_UNRECONCILED_METADATA_KEY` lists the fourth finding (root `MIGRATION.md` 12.1 M-B-67; RESP-04).

- The Responses vision request sends `OpenAI-Organization` when one is configured; the chat vision request still does not. `VisionPort::is_vision_model` keeps answering for the chat vision allowlist only (root `MIGRATION.md` 12.1 M-B-70; RESP-07).

- The Responses wire marks each send in flight (Phase 66, D-21; RESP-05, RESP-10), so a timer above the adapter that cuts the call (the Paladin wall clock, an Aegis bound on a Battalion or graph node) can tell that a request which may have been billed was cut and refuse to re-send it. No adapter behaviour changes on its own; chat-wire calls are untouched. See MIGRATION 12.1 M-B-73.

- The `LlmError::EmptyCompletion` detail for `finish_reason=length` now reads `... consumed the entire max_tokens budget (effort: <level or not set (vendor default)>; reasoning_tokens: <n or not reported>; max_tokens: <n or none sent>); retry with a larger max_tokens` on every adapter, buffered and streamed (REASON-09). Code that compared the whole text should match the prefix. The detail of every other finish reason is unchanged.
- On the OpenAI Responses wire the 16-token minimum for `max_output_tokens` now judges the effective cap, after the reasoning-budget policy ran, so a `raise` can lift a cap below 16 and a raised cap is still held to 16; a request with no cap still sends none under every policy.
- The retired `gpt-4` id is gone from the crate's config test YAML, `pricing.rs`, `window.rs` and `openai/vision.rs`; they name `gpt-4o-mini` (MODEL-01, MODEL-03).
- `ConformanceFixture::adapter_with_reasoning_budget` is a required method with no default body, and the three reasoning-budget conformance cases fail rather than skip for a full-suite fixture. The conformance module is `#[cfg(test)]` and private to the crate, so no downstream code is affected.

### Fixed

- A dated served snapshot with no price row of its own is now priced from its undated row, so a buffered `gpt-5.5-pro` call (served as `gpt-5.5-pro-2026-04-23`; `gpt-5.4-pro` -> `gpt-5.4-pro-2026-03-05`, `gpt-5.2-pro` -> `gpt-5.2-pro-2025-12-11`, 66-SEED-PROBE.md) settles against the `treasurer.pricing` row keyed by the id you request instead of `cost: None`. One rule on every path (buffered, streamed, billed errors, hopped-past bills): the exact id first, then, for an id ending in `-YYYY-MM-DD`, the id without it; an exact dated row wins; a fallback hop is never priced at the requested model's row. `PriceTable` stays exact and admission still matches the requested id (MIGRATION 12.1 M-B-72; RESP-04, review CR-02).

- An OpenAI Responses request that reqwest could not build (an invalid header value such as an organisation id with a newline, an unparsable URL) is now `LlmError::InvalidPrompt` saying the request was not sent, not a `PostSendFailure` that reads as possibly billed; it is permanent and never retried, and the text carries no URL and no key (Phase 66 review WR-01).

- The OpenAI Responses stream no longer drops the complete lines, including a terminal event, that arrive in the same network read before a line over the stream line cap: the checked SSE reader returns them with the over-long-line error, the terminal settles its usage once, and deltas read before the line are yielded before the single `PostSendFailure` (Phase 66 review WR-05).

## [0.11.1] - 2026-11-06

### Fixed

- `CadenceLlmAdapter` treats a zero provider delay (`Retry-After: 0`, a past HTTP-date, a zero reset header) as no provider delay, so the gate is at least the base back-off and the streak escalates. Before, the zero reached the port as `Some(0)` and opened a zero-length gate, so a gateway answering every 429 with `Retry-After: 0` disabled pacing. A non-zero provider delay is still honoured exactly (43-REVIEW WR-05, WINDOWS row 98, Phase 57 plan 57-15; `MIGRATION.md` section 11.1 `M-B-45`).

- `CadenceLlmAdapter` records a 429 in a task spawned on the current tokio runtime that the call awaits, so dropping the call's future after the provider's response (an outer timeout, a run cancel, a grace-deadline abort) no longer loses the record and the fleet gate. A call that completes still returns only after the 429 is recorded (43-REVIEW WR-04, WINDOWS row 99, Phase 57 plan 57-15; `MIGRATION.md` section 11.1 `M-B-46`).

## [0.11.0] - 2026-10-26

### Added

- Phase 51 (REASON-01, REASON-04; plans 51-17 to 51-20, gap G-2): `LlmPort::check_reasoning`
  overrides on the nine adapters (`DeepSeekAdapter`, `OpenAIAdapter`, `AnthropicAdapter`,
  `GeminiAdapter`, `KimiAdapter`, `QwenAdapter`, `GrokAdapter`, `OllamaAdapter`,
  `OpenAiCompatibleAdapter`), each answering from the same precedence (`in_force`) and admission
  (`EffortSupport::resolve`) path its `generate` runs, with its own profile and provider-level
  defaults; `PricingLlmAdapter` and `CadenceLlmAdapter` forward it; `FallbackLlmAdapter` overrides
  it as the AND of every hop's own `check_reasoning`, the first refusal prefixed
  `fallback hop <index>: `. The conformance suite gains
  `check_reasoning_agrees_with_send_time_admission` (25 cases in all).

- Phase 51 (REASON-03, REASON-06; plans 51-02, 51-10, 51-14): the `live_vendor_smoke` example gains
  `--effort` (raw-wire effort probe, `--dry-run`, `--models`) and `--effort-smoke` (adapter-path
  smoke at the lowest and highest admitted level, `--max-tokens`, `--timeout-seconds`); both print
  numbers, statuses and metadata values only, never response content. The crate's
  `cargo-semver-checks` lint table gains `constructible_struct_adds_field`, the lint measured
  against the published 0.10.1 for `CompatRequestParameters.reasoning`; the
  `CompatRequestParameters` allowlist entry is now two measured entries.
- **Reasoning effort: `FallbackLlmAdapter` pre-flights every hop before the first call (REASON-04,
  REASON-05; D-08; Phase 51 plan 07).** A request that carries `reasoning` is resolved against each
  hop's own `model_profile` (the step's model, else the request's) in chain order; the first hop that
  has no profile or cannot honour or substitute the effort fails the whole request with
  `LlmError::UnsupportedParameter` naming that hop's provider, model and chain index, and no hop is
  called. The serving hop's `paladin.reasoning_requested` / `paladin.reasoning_effective` keys sit
  beside `paladin.served_by` / `paladin.served_model` on the buffered response and on the streamed
  terminal chunk. A request with no effort in force on any hop behaves exactly as before.

- Phase 51 (REASON-01, REASON-02, REASON-04; plan 51-06): all nine adapters honour
  `LlmRequest.reasoning` exactly or refuse it before HTTP (plans 51-03 to 51-05). Provider-level
  default: `reasoning_effort` / `reasoning_fallback` fields and `with_reasoning_effort` /
  `with_reasoning_fallback` builders on the nine `*Config` types (generated once in
  `config_knob_builders!`), and `LlmProviderConfig.reasoning_effort`, `.reasoning_fallback`,
  `.reasoning_wire` with `with_*` builders (YAML `llm.<provider>.reasoning_effort`,
  `reasoning_fallback`, `reasoning_wire`). Resolved per request below the request's own value; a
  refused default names `llm.<provider>.reasoning_effort`. `reasoning_wire` is accepted for
  `ollama` and `openai-compatible` only. No compiled-in default, no environment variable.

- Phase 51 (REASON-02 to REASON-04; plan 51-04): `compat::CompatRequestParameters.reasoning`
  (`ReasoningWire`), `OllamaConfig.reasoning_wire` / `OpenAiCompatibleConfig.reasoning_wire` with
  `with_reasoning_wire(ReasoningWire)`, and the shared compat engine's exact mapping for
  `top_level_effort`, `thinking_object` and `enable_thinking` (refused before HTTP on any other
  effort or an `unsupported` wire). `compat::ReasoningWire` re-exports the enum. See the
  repository `CHANGELOG.md`.
- Phase 51 (REASON-02 to REASON-06; plan 51-03): `paladin_llm::reasoning` (`ReasoningWire` and the
  re-exported `REASONING_REQUESTED_METADATA_KEY` / `REASONING_EFFECTIVE_METADATA_KEY`);
  `registry::ModelOverride.effort` (YAML `llm.<provider>.models.<model-id>.effort`); the DeepSeek
  and OpenAI adapters honour `LlmRequest.reasoning` exactly or refuse with
  `LlmError::UnsupportedParameter` before any HTTP call, and report a `model_profile` whose effort
  data is limited to what their wire can carry. Substitutions warn once per instance and every
  response records the requested and effective effort; an unset effort is byte-identical on the
  wire.
- Phase 50.1 (SURFACE-02, D-05; plan 50.1-02): the `#[must_use]` builders `with_base_url(impl
  Into<String>)` and `with_timeout_seconds(u64)` on all nine `*Config` types, generated by
  `config_knob_builders!`'s shared arm (so a later knob is one more builder in the same place), and
  `deepseek::adapter::DEEPSEEK_DEFAULT_BASE_URL`, now the one copy of the DeepSeek endpoint (used by
  `from_env()` and the `llm.deepseek` bridge). The credential header goes wherever `with_base_url`
  points and redirects are never followed.
- Phase 50.1 (SURFACE-02, D-05; plan 50.1-06): `anthropic::adapter::ANTHROPIC_DEFAULT_BASE_URL`, now the
  one copy of the Anthropic endpoint (used by `new`, `from_env()` and the `llm.anthropic` bridge).
- Phase 50.1 (SURFACE-02, D-06; plan 50.1-05): `openai::adapter::OPENAI_DEFAULT_MODEL`,
  `openai::adapter::OPENAI_DEFAULT_BASE_URL`, the `OpenAIConfig.model` field and
  `OpenAIConfig::with_organization(impl Into<String>)` (the one knob only OpenAI carries, from a
  variant form of `config_knob_builders!`).
- Phase 50.1 (SURFACE-06, D-14, D-15; plans 50.1-08 and 50.1-09): 51 dated `SeededProfile` rows
  from `50.1-SEED-PROBE.md` (2026-10-20): ten Anthropic (including `claude-opus-4-8`), `deepseek-v4-pro`,
  nine Gemini, 17 OpenAI, 11 Qwen and three Grok ids, listed with their values on the
  Switching providers page (guarded by `switching_providers_page_lists_every_seeded_model`). OpenAI
  and Qwen windows and maximum outputs come only from the operator's dated docs evidence; the four
  OpenAI pro-tier ids are not seeded (404 on chat completions). `grok-4.7` is seeded under a
  recorded exception (its `temperature=2.00` probe failed at the vendor in both runs; the range
  stops at 1.99). A model that gains a row now has an explicit parameter its profile does not admit,
  or a `max_tokens` above its seeded maximum output, refused at build; is no longer stamped
  `paladin.unprofiled_model`; appears in Anthropic's and DeepSeek's `validate_model` /
  `get_available_models`; gets a 300 s direct-`new` timeout when seeded as reasoning; and is
  rationed by `Commissary::for_model` against its seeded window. No default-model constant and none
  of the 14 rows dated 2026-10-15 changed. `max_completion_tokens` is now also measured accepted on
  the 17 new OpenAI ids.
- Phase 50 (G-50-5a remainder (a), PARITY-05, PARITY-06; plan 50-30): a hopped-past bill is
  carried, not dropped. `FallbackLlmAdapter` records the `BilledUsage` of every billed error it hops
  past (a `Refusal` under `hop_on_refusal(true)`) into the call's
  `paladin_ports::output::spend_scope::HOPPED_BILLS` collector, at its one hop decision point; an
  exhausted chain's last hop is not recorded, because `AllProvidersFailed` carries that bill. With
  no collector installed it warns once per (provider, model) under `paladin::usage`, token counts
  only (bounded at 256 pairs). `PricingLlmAdapter` prices every unpriced collector entry against
  the entry's own model after `generate` returns, `Ok` or `Err`, and on `generate_stream` once the
  call returns and again at the terminal chunk or an error item; an early `generate_stream` error
  carrying a bill (a fallback chain that ran out) is now priced against the bill's own model.

- `usage_reconcile::USAGE_UNRECONCILED_METADATA_KEY` (`"paladin.usage_unreconciled"`) and the
  compat reconciliation (G-50-5a, Phase 50 plan 50-21): the five compat presets parse the vendor's
  own `total_tokens` on both paths and compare it, and the reasoning and cache containment, with the
  mapped usage. A finding is warned once per (model, check) (target `paladin::usage`) and recorded
  under the key on the buffered response or the stream's terminal chunk; `total_tokens` stays
  `prompt_tokens + completion_tokens`. Plan 50-23 extended the check to the four bespoke
  adapters (see *Changed*).
- Phase 50 (provider parity and configuration-driven model swap; PARITY-01..08; ADR-0061):
  - **Sampling policy and registry.** `sampling` (the one wire filter every request builder calls: an
    explicit value the model cannot honour is refused at build, any other is omitted with a
    `warn!` and `paladin.params_omitted`; `paladin.response_format_adjusted`; the `max_tokens`
    refusal) and `registry` (`ModelOverride`, `UNPROFILED_MODEL_METADATA_KEY`, the dated per-vendor
    seeded tables for Anthropic, OpenAI, DeepSeek, Kimi, Qwen, Grok, Gemini and Ollama, every value
    traced to the 2026-10-15 operator probe; `ANTHROPIC_DEFAULT_MODEL` and
    `DEEPSEEK_DEFAULT_MODEL`). All nine adapters declare `model_profile`; the three decorators
    forward it and a fallback chain reports the intersection of its hops.
  - **Configuration.** `LlmProviderFactory::create_from_config` and `is_configured`; the
    `llm.<provider>` block gains `max_tokens`, `context_window` and `models.<model-id>`, with
    optional `api_key`, exact `${NAME}` placeholders and the 300 s reasoning-model timeout default.
    Each of the nine `*Config` types gains `max_tokens`, `max_retries`, `context_window` and
    `model_overrides` with `with_max_tokens`, `with_max_retries`, `with_context_window` and
    `with_model_overrides` (and redacting `Debug`).
  - **Windows.** `window::effective_capabilities` and `Commissary::for_model` ration against the
    model's own window (per-model override, then adapter-wide `context_window`, then seeded, then
    fallback).
  - **Responses.** `response_guards` (one empty-output rule: `EmptyCompletion`; typed
    `LlmError::Refusal`), reasoning text on `LlmResponse.reasoning` and `StreamingResponse.reasoning`,
    compat `cache_write_tokens`, Anthropic refusal, `stop_details` and thinking text, Gemini on the
    shared guard, and the `paladin.*` keys stamped on a stream's terminal chunk.
  - **Fallback.** `FallbackStep`, `FallbackLlmAdapter::from_steps`, `hop_on_refusal`,
    `SERVED_MODEL_METADATA_KEY` (`paladin.served_model`) and `FallbackChainError::EmptyStepModel`.
  - **Tests and tools.** The conformance suite grows to eighteen cases and measures all nine
    adapters (Anthropic included); `live_vendor_smoke` covers all nine providers with `--probe`,
    `--models` and `--dry-run`.

- Phase 43 (rate pacing, the Cadence; PACE-01, PACE-02; ADR-0058): `CadenceLlmAdapter`,
  `CadenceSettings`, `CadenceWiring` and `with_cadence` (the `cadence` module), a stateless `LlmPort`
  decorator that holds a call while its per-(provider, model) gate is closed and reports a provider
  429 to the `CadencePort`; it never retries, refuses a wait beyond `max_wait` without calling the
  provider, paces `generate_stream` like `generate`, and spreads the callers one gate releases. It
  composes as `Pricing(Cadence(provider))`. The `rate_limit_headers` module
  (`hints_from_headers`, `parse_retry_after`, `parse_go_duration`, `RateLimitHeaderFamily` and the
  header-name constants) turns a 429's headers into `RateLimitHints`: `Retry-After` in
  delta-seconds or HTTP-date, `retry-after-ms`, OpenAI's `x-ratelimit-*` and Anthropic's
  `anthropic-ratelimit-*`, every name verified against the provider's own documentation. The
  `map_http_status_with_hints` function carries those hints through the shared status mapping
  (`map_http_status` is unchanged). `FallbackLlmAdapter::with_cadence` wraps every hop in the
  decorator. Conformance case 10, `rate_limit_is_surfaced_once_with_its_retry_delay`, joins the
  shared adapter suite. `httpdate` is now a direct dependency and `rand` a required one.
- `Commissary` — a prompt-budgeting service that pre-flight-guards an assembled prompt
  against a provider's declared context window (`Commissary::verify_fits`) and
  bounded-allocates caller-prioritised material into a `Stockpile` (`Commissary::dispense`),
  never dropping shed items silently; see `src/services/commissary.rs`.
- `pricing` module: `PricingLlmAdapter`/`with_pricing`, a `FallbackLlmAdapter`-shaped `LlmPort`
  decorator that prices every call — streaming and non-streaming — at the served model's own
  usage, with a process-wide, capacity-bounded warn-once log line per unpriced model name
  (PRICE-02, PRICE-03).

### Fixed

- `PricingLlmAdapter` installs its hop-bill pricer on the active `HOPPED_BILLS` collector before
  `generate` and `generate_stream` delegate (plan 50-32, review WR-03). A billed refusal a
  `FallbackLlmAdapter` hops past is therefore priced against its own model and counted into the
  attempt's spend at the hop, not when the whole call returns. The after-call pricing passes stay
  as an idempotent safety net.

- OpenAI and DeepSeek bill a buffered body with no `choices` (WR-04, Phase 50 iteration 2). They
  used to fail it as `LlmError::ProcessingError` ("No choices in response" / "DeepSeek response
  contained no choices"), which dropped the parsed `usage` and read as `Transience::Unknown`, so the
  retry loop could re-send a request the vendor had already billed. It is now
  `LlmError::EmptyCompletion("Response contained no choices")` carrying `billed_usage()` on the
  served model (else the request model) -- the shape the shared engine and Gemini already return --
  and is `Transience::Permanent` (`MIGRATION.md` 10.1 M-B-22).
- Every adapter bills its empty and refused calls (G-50-5a, Phase 50 plan 50-27). OpenAI,
  DeepSeek, Anthropic, Gemini and the shared engine (Kimi, Qwen, Grok, Ollama, OpenAI-compatible)
  map usage before the shared guard and put it on `LlmError::EmptyCompletion` /
  `LlmError::Refusal` (`billed_usage()`), on the buffered path and on the stream's terminal error
  item. The buffered bill names the served model, else the request model; a stream's bill names the
  request model. The compat "no choices" and Gemini "no candidates" failures bill the usage they
  report. No usage object means no bill, never a zero one.
- `PricingLlmAdapter` prices a billed error as it prices a success (G-50-5a, Phase 50 plans 50-27
  and 50-30): `generate` against the bill's model, a stream's error item against its bill's model
  (the request's model only when the bill names none; WR-01), and an error returned by
  `generate_stream` itself against its bill's model. It also prices
  every hopped-past bill a `FallbackLlmAdapter` recorded, against each hop's own model (see
  *Added*). An unpriced model keeps `cost: None` and its existing warn-once line.

- Gemini `toolUsePromptTokenCount` is folded into `prompt_tokens` (G-50-5a, Phase 50 plan 50-23).
  Gemini counts it in `totalTokenCount`, and the adapter used to drop it. Repro 100/20/300/10
  (total 430) mapped to prompt 100, and now maps to prompt 400. The Anthropic vision path now
  folds `cache_read_input_tokens` and `cache_creation_input_tokens` into `prompt_tokens`.
- Grok reasoning tokens are counted and priced (G-50-5a, Phase 50 plan 50-21): xAI reports
  `reasoning_tokens` beside `completion_tokens`, so the Grok adapter now folds them into
  `completion_tokens` and `total_tokens`, priced at the completion rate. Repro at $1/M input and
  $10/M output (prompt 663, completion 50, reasoning 124, vendor total 837): 1_163_000 nanos before,
  2_403_000 now. Live-measured 2026-10-18 on `grok-4.3`, `grok-4.5` and `grok-4.6` (plans 50-22
  and 50-24), with xAI's billed cost matching reasoning billed at the completion rate.
- The OpenAI adapter sends its output limit as `max_completion_tokens` on every chat-completions
  body (buffered, streamed, every `response_format`) and on the vision request (G-50-5b, Phase 50
  plan 50-19), so `gpt-5.4-nano` no longer answers HTTP 400. Measured accepting the key:
  `gpt-5.4-nano` and `gpt-4o-mini` only (2026-10-15). `OpenAIConfig.max_tokens` and
  `PromptParameters.max_tokens` keep their names; DeepSeek and the compat presets still send
  `max_tokens`.
- Phase 50 code-review fixes:
  - A typed `LlmError::Refusal` is no longer retried by the Anthropic, shared-engine, DeepSeek and
    Gemini retry loops (it is permanent and re-billed the whole prompt on every attempt).
  - A streamed SSE event split across network reads is reassembled instead of dropped, in all five
    streaming paths (Anthropic, OpenAI, DeepSeek, Gemini, shared engine); a multi-byte character
    split at a read boundary is decoded intact.
  - `max_retries` above 10 and `timeout_seconds` of 0 are refused when a provider is resolved from
    its `llm.<provider>` block or environment, and the OpenAI, DeepSeek and shared-engine back-off
    saturates at 10 s instead of overflowing or growing without bound.
  - `LlmProviderConfig.api_key` is no longer written by `Serialize`.

### Changed

- Phase 51 (REASON-01, REASON-04; plans 51-17 to 51-19, gap G-2): `FallbackLlmAdapter`'s
  pre-flight is `check_reasoning`, so each hop is judged against its own step model and its own
  provider-level `reasoning_effort` / `reasoning_fallback`; a request with no effort can be
  refused by a hop's default. `FallbackLlmAdapter::model_profile` reports effort `Unmeasured` (and
  no `effort_verified_on`) when any hop reports no profile; the sampling intersection is
  unchanged. The send-time refusal under an in-force `Refuse` fallback on an unlisted level now
  ends with the same "set a reasoning_fallback" hint the build-time check gives.

- Anthropic, OpenAI, DeepSeek and Gemini accept a reasoning effort on the models the 2026-10-22
  live probe measured (Phase 51 plan 51-12, REASON-02 to REASON-06; `51-EFFORT-PROBE.md`, commit
  `32ce9dd0`). The four native wires keep their documented capabilities (verdict: confirmed).
  OpenAI: 17 probed models take `low`..`xhigh` (`gpt-5.1` to `high`; `gpt-5`, `gpt-5-mini`,
  `gpt-5-nano` take `minimal`..`high`), `off` as `none` on 11 and `auto` where the default call
  reasoned. Anthropic: 11 models take `low`..`max` through `output_config.effort` (`xhigh`
  rejected on `claude-opus-4-6` and `claude-sonnet-4-6`); `claude-opus-4-8`, `claude-opus-4-7`,
  `claude-opus-4-6` and `claude-sonnet-4-6` pair it with adaptive thinking. DeepSeek:
  `deepseek-flash` and `deepseek-v4-pro` take `low`, `high`, `max`, `off`, `auto`; `minimal`,
  `medium` and `xhigh` are refused (the vendor runs them as another level). Gemini: 12 models take
  `low`..`high` in lowercase, six also `minimal`. No native model takes an explicit `Budget` (no
  vendor-documented maximum). Models the probe did not cover refuse an explicit effort. The
  conformance suite gains three cases (24 in all) and the required fixture method
  `ConformanceFixture::effort_wire_value`.
- Kimi, Qwen and Grok accept a reasoning effort on the models the 2026-10-22 live probe measured
  (Phase 51 plan 51-11, REASON-02, REASON-03, REASON-04, REASON-06; `51-EFFORT-PROBE.md`, commit
  `32ce9dd0`). Kimi keeps the `thinking.effort` wire and never sends a top-level
  `reasoning_effort` (the vendor ignored an invalid value there): `kimi-k3` and `kimi-k2.6` take
  `low`, `high`, `max`, `off`, `auto`. Qwen keeps `enable_thinking` / `thinking_budget`: all 13
  probed models take `off`, 11 also `auto` and `Budget(1..=32768)` (`qwen-max` and
  `qwen-plus-latest` `off` only), and no named level. Grok's wire changes from `Unsupported` to the
  top-level `reasoning_effort`: `grok-4.3`/`4.6`/`4.7` take `minimal` to `xhigh` and `auto`,
  `grok-4.5` `minimal` to `high` and `auto` (`xhigh` refused as coerced), `grok-4.20-reasoning`
  `auto` only. Models the probe did not cover refuse an explicit effort. No further public item changed beyond those listed in this section.
- BREAKING: `compat::CompatRequestParameters` gains the field `reasoning: ReasoningWire` and
  `CompatRequestParameters::all()` becomes `all(reasoning: ReasoningWire)` (Phase 51 plan 51-04,
  REASON-02). Migration: state `reasoning: ReasoningWire::Unsupported` in the literal, or pass the
  wire to `all(..)`. No alias.
- Every `*Config::validate()` now requires the base URL to start with `http://` or `https://`
  through one shared `registry::is_http_url` (WR-03, Phase 50.1 review fix `5ebd315b`). OpenAI,
  DeepSeek, Kimi, Qwen, Grok, Ollama and OpenAI-compatible used to test only `starts_with("http")`,
  so `httpx://host` or `http-gateway.internal/v1` was accepted; it is now refused by
  `Adapter::new` with `"Base URL must start with http:// or https://"` (the old text ended
  `"http or https"`). Anthropic and Gemini already checked the full prefix and are unchanged.
- DeepSeek's `EmptyCompletion` detail no longer embeds the provider-reported token counts (G-50-5a,
  Phase 50 plan 50-27). The message used to end in `(provider-reported usage: prompt_tokens=..,
  completion_tokens=.., total_tokens=..)`; that annotation (`annotate_with_usage`) is removed, and
  the counts are on the typed bill, `billed_usage()`. Code that read them from the text must read
  the bill.
- A billed empty or refused completion on the shared engine's buffered path (Kimi, Qwen, Grok,
  Ollama, OpenAI-compatible) now carries its usage on the error (G-50-5a, Phase 50 plan 50-26).
  The response's usage is mapped before the shared guard classifies it, and the guard's
  `LlmError::EmptyCompletion` / `LlmError::Refusal` gets `billed_usage()`: the served model (else
  the request model), the mapped `TokenUsage` and no cost. A body with no `usage` object yields no
  bill, never a zero one. An empty or refused body that omits `usage` now reaches the guard instead
  of failing as a schema mismatch; a successful body without `usage` is still that schema-mismatch
  `ProcessingError` (`MIGRATION.md` 10.1 M-B-22). Every other adapter path bills from plan 50-27.
- Vendor usage totals are reconciled on every adapter (G-50-5a, Phase 50 plans 50-23 and 50-24).
  - The OpenAI, DeepSeek and Gemini adapters parse their vendor total on both paths. The total is
    now optional on the wire, so a usage object without one parses. They record any disagreement,
    and any reasoning or cache containment breach, under `paladin.usage_unreconciled`, the same
    key the compat presets use.
  - The Anthropic adapter runs the containment checks only, because it gets no vendor total.
  - No total is ever copied.
  - The 2026-10-18 live usage probe was applied to every provider's reasoning reading, and changed
    none. Grok (beside completion, with billed cost confirmed), DeepSeek, Kimi, Qwen and Gemini
    are now labelled measured in code and in the guide. OpenAI, Anthropic, Ollama and
    OpenAI-compatible are labelled not live-measured.
- Phase 50: every adapter builds the user turn through one shared rule (the query, then the
  context, each only when non-empty after trimming, joined by one blank line); the OpenAI adapter
  previously sent an empty user message when only the query was set (PARITY-08). OpenAI no longer
  sends a fabricated `temperature` or `top_p`. The Kimi preset sends no `temperature`, `top_p`
  or penalty on any model: the seeded Kimi models and the adapter-wide fallback for an unseeded id
  both state `not sent`. Compat presets send
  stop sequences, except Grok. Default models and windows come from the registry (Anthropic
  `claude-haiku-5-5`, DeepSeek `deepseek-flash`, Kimi `kimi-k2.6`, Qwen `qwen3.8-flash`, Grok
  `grok-4.3`, Gemini `gemini-3.5-flash-lite`), and a direct `*Config` constructor defaults a seeded
  reasoning model to 300 s. An adapter-wide `context_window` now beats seeded windows. Gemini's
  `RECITATION`, `BLOCKLIST`, `PROHIBITED_CONTENT` and `SPII` finishes are `ContentFilter` (they
  were `Error`). The `llm.<provider>` blocks now take effect in the server, and a block's
  `default_temperature` is judged against the model's profile.

- Every adapter now surfaces its first 429 instead of retrying it inside its own loop (the OpenAI
  adapter, the compat engine, the Anthropic adapter and, beyond the original scope, DeepSeek and
  Gemini), carrying the provider's `Retry-After` and rate-limit headers on
  `LlmError::RateLimitExceeded`; network, timeout and 5xx retries are unchanged. An OpenAI 429
  coded `insufficient_quota` and an Anthropic 429 coded `enforced_spend_limit_reached` map to
  `UsageLimitExceeded`, not to a rate limit. A `FallbackLlmAdapter` built with `with_cadence` now
  retries a 429 on the same hop after its gate, for up to the pace budget, before hopping; a 5xx,
  timeout or network error still hops at once, and a chain built without `with_cadence` is unchanged
  (Cadence persona, ADR-0058).

### Breaking Changes

- Phase 50.1 (SURFACE-02, D-05, D-06, D-07; plans 50.1-02, -04, -05, -06): seven `*Config::new(..)`
  constructors take `(api_key, model)`, with no alias. `DeepSeekConfig`, `GeminiConfig`,
  `QwenConfig`, `GrokConfig` and `KimiConfig` drop `base_url`; `OpenAIConfig::new(api_key)` gains
  `model` (and `OpenAIConfig` the public field `model`, a label that changes no adapter-wide
  limit); `AnthropicConfig::new(api_key, base_url, model, max_tokens)` drops `base_url` and
  `max_tokens`. Each endpoint defaults to the type's `*_DEFAULT_BASE_URL` constant
  (`with_base_url` replaces it) and the timeout to 300 s for a seeded reasoning model and 60 s
  otherwise (`with_timeout_seconds` replaces it). `AnthropicConfig::new` sets `max_tokens` to 4,096
  for every model, as `from_env()` and the layered path already did (owner decision
  `compiled-default`, 2026-10-20); `with_max_tokens` is the override. `new(k, url, m)` becomes
  `new(k, m).with_base_url(url)`. `OllamaConfig::new` and `OpenAiCompatibleConfig::new` are the two
  endpoint-only exceptions and are unchanged; `from_env()` is unchanged on every type. Registered in
  `MIGRATION.md` section 10.2 and 10.8 (DR-19) and the crate's `cargo-semver-checks` lints table
  (`method_parameter_count_changed`).
- Phase 50 (PARITY-03, PARITY-06; owner decision option-a): the nine `*Config` types and
  `LlmProviderConfig` are `#[non_exhaustive]`, so a struct literal outside the crate no longer
  compiles; use `new(..)` or `from_env()` plus the `with_*` builders or field assignment (the `new`
  signatures are unchanged). `FallbackChainError` gains the struct variant `EmptyStepModel { index }`
  (a numeric cast of `EmptyChain` no longer compiles). Registered in `MIGRATION.md` section 10.2 and
  the crate's `cargo-semver-checks` lints table.

## [0.10.1] - 2026-09-21

Patch release carried by the workspace-wide version bump (0.10.0 -> 0.10.1). No source
change in this crate — see the root `CHANGELOG.md`'s `[0.10.1]` section for the two
release-pipeline defects this patch fixes.

## [0.10.0] - 2026-09-18

### Added
- `FallbackLlmAdapter` — a new `LlmPort` implementation that hops across a configured provider
  chain on `Transient`/`Unknown` failures only, with a first-chunk streaming rule and a
  per-hop `FallbackHop` trace event; records the serving provider on `PaladinResult::served_by`
  (paladin-core, FT-05).
- A shared LLM conformance suite (`26-14`) measuring the OpenAI, Anthropic and DeepSeek adapters
  against the same contract (0 gaps at landing).
- Gemini native JSON mode and `response_format` wiring across the OpenAI, compat-engine, and
  DeepSeek wire adapters (RT-05, D-28).

### Changed
- Every provider adapter's non-2xx handling now routes through a shared `map_http_status` helper,
  redacting the response body before bounding it and returning a typed `LlmError::ProviderError
  { status, .. }` in place of the legacy untyped `ProcessingError(String)` (FT-FR-01, FT-FR-16;
  applies to openai, deepseek, anthropic, kimi, qwen, gemini, grok, ollama, openai_compatible).
- All 36 remaining `LlmRequest` construction sites in this crate migrated to the
  `LlmRequest::new` + `with_*` builder pattern (paladin-ports RT-FR-17).

### Fixed
- Redirects are refused on the OpenAI/Anthropic/DeepSeek HTTP clients so a credential header
  cannot be forwarded to an attacker-influenced host (CR-02).
- Anthropic usage-cap and parse-failure response bodies are redacted before being bounded/excerpted
  into an error, and the DeepSeek adapter's credential-redaction routine was deduplicated (CR-01,
  WR-01 follow-ons).
- Credential-shaped redaction markers (`key=`/`token=`) now require a preceding word boundary,
  avoiding a false-positive redaction inside an unrelated token (WR-01).

## [0.9.0] - 2026-09-01

## [0.8.1-rc.5] - 2026-08-31

## [0.8.1-rc.4] - 2026-08-29

### Added
- Crate-level release artifacts for Epic 4 API stabilization.
- Feature-flag release notes tracking for provider families (`openai`, `anthropic`, `deepseek`, `mock`, `vision`, `openai-embeddings`).

### Changed
- Provider API stability documentation aligned with crate-tier stability expectations.

### Fixed
- Crate metadata and README linkage validated for crates.io release preparation.
