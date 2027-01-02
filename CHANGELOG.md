# Changelog

All notable changes to the Paladin project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `RunRepositoryPort::transition_with_outcome` (`paladin-ports`), a required method that applies a run's status transition and its outcome (output, error, final Waypoint id, halt reason) in one atomic compare-and-set step; the in-memory, SQLite and PostgreSQL run repositories implement it. Breaking for implementors of `RunRepositoryPort` (MIGRATION 12.2; FIXES-07).

- `paladin-eval` `RunStatusValue::Cancelled` (serialised `cancelled`), so a scenario can assert `run_status: cancelled`. A downstream exhaustive `match` adds an arm (MIGRATION 12.2; FIXES-04).

- `local-embeddings` (off by default and not part of `full`; opt in with the facade feature `paladin-ai/local-embeddings`, forwarded to `paladin-llm/local-embeddings`): `LocalEmbeddingAdapter`, an offline `EmbeddingPort` over `BAAI/bge-small-en-v1.5` (384 dimensions) on ONNX Runtime, supported on Linux x86_64 only (any other host is refused with `LocalEmbeddingError::PlatformUnsupported`). It downloads nothing: it loads five pinned model files and the `libonnxruntime.so.1.31.0` member of the GitHub release `onnxruntime-linux-x64-1.31.0.tgz` from paths it is given, checks the size and sha256 of every file against a pinned `LocalModelSpec` before use (the bytes it hashed are the bytes it loads), and refuses a missing, short, altered or symlinked file. The constructor returns the typed `LocalEmbeddingError` (re-exported by the facade as `paladin::LocalEmbeddingError`), whose `is_permanent()` is true for every setup refusal, with distinct runtime-library variants (`RuntimeLibraryMissing`, `RuntimeLibrarySize`, `RuntimeLibraryDigest`) that name the artifact. It refuses to construct, on every platform, unless `ORT_DISABLE_TELEMETRY=1` is already in the environment, because the official ONNX Runtime build can report to its vendor otherwise and the crate forbids `unsafe` (so it cannot set the variable); the guard cites ONNX Runtime's `docs/Privacy.md` and `telemetry_environment.h` at v1.31.0. Each embedding reports its real `token_count` (special tokens included, from a count-only second tokenization) and `Embedding.truncated`, true above the 512-token window. `fastembed` is pinned `=7.1.0` and `ort` `=2.0.0-rc.13` because fastembed 7.1.0 requires exactly that `ort` and `ort` 2.0 has no stable release. The model identity carries the revision (`local:BAAI/bge-small-en-v1.5@<revision>`). A default build compiles none of the new crates.

- `LlmConfig.zai: Option<LlmProviderConfig>` (`paladin-llm`) and the `llm.zai` configuration block: the z.ai provider is now configured like every other provider. `api_key` takes an exact `${NAME}` placeholder (an unset or blank variable is a startup error naming it); per field the order is the per-agent model, the block, the `ZAI_API_KEY` / `ZAI_BASE_URL` / `ZAI_MODEL` / `ZAI_TIMEOUT_SECONDS` variable, then the compiled default; `reasoning_wire` is refused for a named vendor. z.ai is in the provider swap matrix and the config roundtrip fixtures, and `config.example.yml` and the configuration guide document the block. A struct literal that names every `LlmConfig` field adds `zai: None` (MIGRATION 12.2, 12.5; ZAI-01, ZAI-02).

- z.ai (Zhipu AI, GLM) provider adapter `paladin_llm::zai` (`ZaiAdapter`, `ZaiConfig`, `ZAI_DEFAULT_BASE_URL`, `ZAI_DEFAULT_MODEL`, `ZAI_FALLBACK_MODELS`; feature `zai`; facade feature `llm-zai`, included in `llm-all` and not in the default set), a preset on the shared OpenAI-compatible engine, re-exported from the `paladin` facade as `ZaiAdapter` and `ZaiConfig`. It is configured through an `llm.zai` block, with `ZAI_API_KEY`, `ZAI_BASE_URL`, `ZAI_MODEL` and `ZAI_TIMEOUT_SECONDS` as the per-field fallback (see the `LlmConfig.zai` entry above). Endpoint and request facts come from docs.z.ai, accessed 2026-11-17; the model table and effort levels come from the operator live probe of 2026-12-09 (see the seeded-rows entry below). The `live_vendor_smoke` example gains a Z.ai row (`ZAI_API_KEY`) that produced that evidence.

- Seeded z.ai model rows `glm-5`, `glm-5.1`, `glm-5.2`, `glm-5.3` and `glm-5.4` (`verified_on` 2026-12-09), measured by the operator live probe of 2026-12-09 (`--probe` UTC 21:44:57Z, `--usage` 21:52:15Z, `--effort` 21:55:19Z, commit `c2b4ad11`) and pinned to the committed transcripts `.planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md` and `65-EFFORT-PROBE.md` by test. Each row carries temperature 0 to 1, `top_p`, reasoning, `json_object` and `json_schema` support, a stop cap and per-model effort levels; no context window or maximum output is seeded because the model listing does not carry them. Usage accounting was measured too: reasoning tokens are inside completion tokens for all five models, which is the engine's default reading, so no usage setting changed. The quota-code mapping in the 429 entry below is still not live-captured: no 429 occurred in the 140 probe calls, so it stays owner-accepted unverified (MIGRATION 12.1 M-B-66; ZAI-05).

- The OpenAI Responses wire (`paladin-llm`, Phase 66; PROV-05, RESP-01 to RESP-10): the four pro-tier ids `gpt-5.5-pro`, `gpt-5.4-pro`, `gpt-5.2-pro` and `gpt-5-pro` (the ids that answered a default Chat Completions call with HTTP 404 on 2026-10-20) are served over `/responses` by the existing `openai` provider, for `generate`, `generate_stream`, vision (feature `vision`) and structured `response_format`. Matching is exact, so a dated snapshot needs `llm.openai.models.<id>.wire: responses`, and `wire: chat` is honoured. Every request sends `store: false` and never chains with `previous_response_id`; a call that may have been sent is never sent again and fails with the new `LlmError::PostSendFailure` (`Permanent`, may carry a bill); the per-request timeout is the larger of the adapter-wide value and 1800 s (kept by the owner on 2026-12-10 without long-call evidence) or `llm.openai.models.<id>.timeout_seconds`. New per-model keys `wire`, `timeout_seconds` and `reasoning_summary` (all three levels load, from the probe of 2026-12-10), the public enums `registry::OpenAiWire` and `registry::ReasoningSummary`, and the `## OpenAI Responses wire` section of the switching-providers guide with matching updates to the reasoning-effort and configuration guides. `gpt-5.5-pro`, `gpt-5.4-pro` and `gpt-5.2-pro` are profiled from the operator's live probe of 2026-12-10 (`.planning/phases/66-openai-responses-wire/66-SEED-PROBE.md`, 105 calls): `temperature` fixed at 1.0, `top_p` not sent, effort `medium`, `high`, `xhigh` and `auto`, both structured-output formats on, and no context window, maximum output or price; `gpt-5-pro` was not run and stays unprofiled. An unprofiled Responses-wire id sends no `temperature` or `top_p` unless its override sets one. All three `reasoning_summary` levels load and reach the wire (P-09). The owner supplied no price on 2026-12-10, so no price row exists (RESP-09's price half is open): a principal with a ceiling is refused on these ids at Treasurer admission (root `MIGRATION.md` 12.1 M-B-67, M-B-68, M-B-70, 12.2, 12.5).

- Workflow node pricing (Phase 67; MODEL-04, MODEL-05): `Treasurer::admit_for_models` (facade; the one item `make api-surface-update` added for plan 67-02) and `AllowanceAdmissionPort::admit_for_models` (`paladin-ports`, a provided method), `WarGraph::node_models` and `WarGraphDoc::node_models` (`paladin-battalion`), `AssistantAdminError::ModelUnpriced { models }` (`paladin-ports`, declared after `Backend`), `ApiError::models_unpriced` (`paladin-web`), and `paladin_llm::pricing::claim_unpriced_model_warning`, the one warn-once set boot, create/publish and settle time share. `AssistantResolver::workflow_node_models` (facade; a provided method that defaults to an empty map, overridden by `CodeWorkflowResolver` and `ChainedResolver`) is the second facade surface change: `make api-surface-update` grew `.project/current-exports.txt` by 14 lines for it in plan 67-06, taking the baseline from 4332 to 4346 items. See MIGRATION 12.1 M-B-74 to M-B-78 and 12.2.
- Operator reasoning-budget policy (Phase 67; REASON-08): the YAML keys `reasoning_budget_policy` (`ignore`, `warn`, `refuse`, `raise`) and `reasoning_budget_floor` under `llm.<provider>` and `llm.<provider>.models.<id>`, `paladin_llm::reasoning_budget::{ReasoningBudgetPolicy, ReasoningBudget}`, the matching `ModelOverride` and `LlmProviderConfig` fields and builders, a `reasoning_budget` field and `with_reasoning_budget` builder on the ten adapter configs, and the response metadata keys `paladin.max_tokens_requested` and `paladin.max_tokens_effective` on a raised call. With no floor set nothing changes. See MIGRATION 12.1 M-B-84, 12.2 and 12.5.
- Reasoning-budget guidance (Phase 67; REASON-10): the Reasoning Effort guide's "Effort, output budget and timeout" section states Paladin's measured facts with their dates (the OpenAI chat wire's compiled 4096 default applies only to a request that carries no cap, every `PromptItem` constructor sets 1000, the Responses wire sends no cap unless the request sets one, and the Phase 66 forced-incomplete rows P-04 and P-18 of 2026-12-10), a method for choosing a floor from your own calls, and a separate `### Vendor guidance` subsection with three vendor quotes, each attributed with its URL and date read and marked as the vendor's advice, not a Paladin measurement. The 1000 default stays (D-07); the protection is the operator's floor and policy. The example configuration shows both keys commented, with no recommended number. See MIGRATION 12.1 M-B-84.

- Injected environment lookup (Phase 69; HYG-07): `paladin::config::env_utils::{EnvLookup, process_env, read_env_from}`, the provided `EnvOverridable::apply_env_overrides_from` (and `apply_env_overrides` is now provided too, each delegating to the other), `Settings::new_with`, `Settings::validate_from`, the twelve `Settings::get_*_config_from` getters (`get_notification_config_from` behind `notifications`), `validate_from` on `RunStoreConfig`, `RunQueueConfig`, `WaypointStoreConfig`, `CadenceConfig` and `TreasurerConfig`, `build_cadence_with_env`, `SystemLogAdapterConfig::from_lookup` and `SystemLogAdapter::from_lookup` (hidden), `render_run_export_with_env` and `render_graph_export_with_env` (behind `cli`), and `LlmProviderFactory::{list_available_providers_with_env, get_default_provider_with_env, create_with_env}` (`paladin-llm`). The original entry points keep their signatures and delegate with the process environment, so production reads are unchanged; tests pass a map instead of calling `set_var`. All additive; see MIGRATION 12.2.
- `paladin-server` worker role (Phase 69; HYG-04): the operator variable `PALADIN_SERVER_ROLE` (`api` by default, `worker`), `ServerRole`, `SERVER_ROLE_ENV` and `build_run_api_for_role` (behind `web-server`). A worker boots with no `http.auth` credentials, answers `401` on every `/v1` route and still enforces `treasurer.allowance` at admission. `k8s/server/worker-secret.yaml.example` creates the `paladin-worker-secrets` Secret the worker Deployment now mounts (MIGRATION 12.1 M-B-90).
- Two gates in `make check-gates` and CI (Phase 69): `scripts/check-env-mutation.sh` (HYG-07) fails on any `set_var` or `remove_var` in `src`, `tests` or `crates` outside a two-entry, reasoned allowlist, and `scripts/check-worker-secrets.sh` (HYG-04) fails when a worker manifest references `paladin-server-secrets`, when the worker configuration carries `http.auth` or API keys, or when the worker role is not set. Each has a red-first harness under `tests/scripts/`, and `tests/shipped_config_boot_test.rs` pins that every shipped configuration boots under the new placeholder refusals.
- Typed refusals instead of stubs (Phase 69; HYG-09): `paladin-ai-core` `TriggerConditionError` (`PayloadConditionsUnsupported`, `CooldownUnsupported`) and `TriggerCondition::validate`, and `paladin` `NotificationSetupError::ChannelAdaptersNotWired` (behind `notifications`). Both enums are `#[non_exhaustive]` (MIGRATION 12.2).
- Documentation gates in `make check-gates` and in the required CI job `License & Dependency Policy` (Phase 70). Three are new: `scripts/check-ignore-inventory.sh` (DOCS-09) fails when the testing guide's inventory and the `#[ignore]` tests differ; `scripts/check-cli-name.sh` (DOCS-11) fails when docs, examples or CLI messages name the command `paladin` instead of `paladin-cli`; `scripts/check-doc-env.sh` (DOCS-11) fails when `README.md` or `docs/src` name an environment variable that no product, script or example code reads, unless `scripts/check-doc-env.allowlist` excuses it with a reason; a name that only a test reads is accepted in the testing guide and nowhere else without such a reason. Two are extended: `scripts/check-version-strings.sh` (DOCS-10) also fails on a Cargo feature name that does not exist, and `scripts/check-codeql-dismissals.sh` (DOCS-14) also fails when a register row's `anchor` text is no longer on the line it names.
- New public items behind the `cli` feature (Phase 70.1): the module `application::cli::env_file` (`EnvFileReport`, `load`, `EnvFileReport::warning`), `application::cli::commands::setup_check::run_setup_check_with_env_file`, and `OutputMode`, `set_output_mode` and `output_mode` in `application::cli::formatters`. All additive; the API-surface baseline does not cover the `cli` feature and is unchanged (HYG-12, HYG-13, MIGRATION 12.1 M-B-100, M-B-103).

### Changed

- The `LlmError::EmptyCompletion` detail for `finish_reason=length` now carries the effort, the reasoning-token count and the cap in a parenthetical before the retry advice, on every adapter, buffered and streamed (REASON-09, Phase 67). Code that compared the whole detail text should match its prefix. See MIGRATION 12.1 M-B-85.
- `make check-doc-models` (and so `make check-gates`) also fails on an OpenAI-shaped model id the seeded registry does not know, in copyable material and in the strings and comments of non-test Rust; test code is not gated and a deliberate site is a reasoned allowlist entry (MODEL-03, Phase 67). See MIGRATION 12.1 M-B-86.
- `paladin-ai-core` `VisionError::PostSendFailure(String)` and `#[non_exhaustive]` on `VisionError`: a possibly-billed vision call on the OpenAI Responses wire reaches `VisionPort` callers as a typed do-not-re-send error, and `execute_with_vision` maps it to `PaladinError::LlmFailure` with `Transience::Permanent` so no retry layer re-sends it (WR-06, D-23). A downstream `match` on `VisionError` needs a wildcard arm. Breaking; see MIGRATION 12.2 (RESP-05, RESP-07)
- `paladin-ports` `Embedding` gains the field `truncated: bool` (`#[serde(default)]`, so JSON without the key reads `false`), the constructor `Embedding::new(vector, model, dimension)` and the builders `with_token_count` and `with_truncated`, and is now `#[non_exhaustive]`: a struct literal no longer compiles outside `paladin-ports`, so build values with the constructor and builders. `truncated` is true when the input exceeded the embedder's token window and was cut before embedding; every embedder that does not truncate reports `false`. Breaking (`struct_marked_non_exhaustive`, allowed crate-wide for `paladin-ports` until the 0.12.0 baseline re-pin); see MIGRATION 12.2 and 12.8 step 35 (EMBED-05). The facade API-surface baseline (`.project/current-exports.txt`) is unchanged: `Embedding` is not part of it.


- An unquoted Treasurer money value (the five price axes and the allowance `amount` and `lifetime`) with more than 15 significant digits is refused at load with an error that names the key and says to quote it, where v0.11.1 silently loaded a rounded figure. Quoted values and short unquoted values load as before (MIGRATION 12.1 M-B-58, 12.5; FIXES-12).

- `LlmConfig::validate` accepts `default_provider: "zai"` like every other provider name, in every build; a build without the `zai` feature reports it when the provider is constructed. A name no build registers is still rejected, with the same message (MIGRATION 12.5; ZAI-01).

- The shared OpenAI-compatible engine maps a `sensitive` finish to `FinishReason::ContentFilter`, so an empty `sensitive` answer is `Ok` instead of `EmptyCompletion`, and maps `model_context_window_exceeded` and `network_error` to `FinishReason::Error` carrying that text instead of `Unknown finish reason: ...` (an empty one is an `EmptyCompletion` that carries the billed usage and gives no `max_tokens` advice). It applies to every compatible preset (z.ai, Kimi, Qwen, Grok, Ollama, `openai-compatible`) on the buffered and the streaming path, from docs.z.ai and scripted-body tests; no live capture (MIGRATION 12.1 M-B-62; ZAI-03).

- A z.ai HTTP 429 whose business code is a documented balance or plan limit (1113, 1308 to 1311, 1313 to 1321) is now `LlmError::UsageLimitExceeded`: not retried, not paced by Cadence, and no hop to the next provider in a fallback chain. 1302, 1305, unknown codes and unreadable bodies stay `RateLimitExceeded`. The code list is inferred from the vendor's business-code documentation and unit-tested against scripted bodies; no live 429 has been captured (MIGRATION 12.1 M-B-63; ZAI-04).

- The z.ai default model is now `glm-5.4` (was `glm-5.3`): `ZAI_DEFAULT_MODEL`, `llm.zai.default_model` in the shipped example and `ZAI_MODEL` in `.env.example` name it, and `ZAI_FALLBACK_MODELS` is now `glm-5.4`, `glm-5.3`, `glm-5.2`, `glm-5.1`, `glm-5`. It is the owner's choice after the 2026-12-09 probe (`.planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md`, owner ruling 1); all five ids answered the probe. Pin `ZAI_MODEL=glm-5.3` to keep the old behaviour (MIGRATION 12.1 M-B-64; 12.8 step 19; ZAI-05).

- An explicit reasoning effort is now accepted for the five seeded z.ai models over the top-level `reasoning_effort` field, with the levels measured on 2026-12-09 (`.planning/phases/65-z-ai-full-provider/65-EFFORT-PROBE.md`): `glm-5.3` and `glm-5.4` accept `low`, `high`, `max` and `auto`; `glm-5`, `glm-5.1` and `glm-5.2` accept `minimal`, `low`, `medium`, `high`, `xhigh`, `max` and `auto`. `off` and a token budget are still refused before any HTTP call, a level the probe saw rejected is still refused, and a request with no effort is byte-identical to before. Any other z.ai model id stays unprofiled and refuses an explicit effort. No public type, variant or field was added (MIGRATION 12.1 M-B-65; 12.8 step 20; ZAI-05).

- The five seeded z.ai models no longer carry `paladin.unprofiled_model` in their responses, and `glm-5`, `glm-5.1` and `glm-5.2` accept up to four stop sequences (four accepted and honoured, five rejected with vendor code 1214 in `.planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md`). `glm-5.3`, `glm-5.4` and unseeded ids keep a cap of one, a floor and not a measured cap, because the two models returned empty content for two and four stop sequences (owner ruling 2; a re-probe with a different stop prompt is an open follow-up, as are an additive variant to recover `off` and a re-probe of `reasoning_effort: "none"`). The z.ai quota code list, `regain_hint` (`None`), temperature range and penalties (not sent) are unchanged (MIGRATION 12.1 M-B-66; 12.8 step 21; ZAI-05).

- The Arsenal MCP client's `rmcp` requirement is now `"3.12"` (caret, ADR-0066), replacing the exact `=2.1.0` pin; the lock holds rmcp 3.12.1 and `auth` stays off (SEC-07, MIGRATION 12.3). `schemars` no longer receives its `chrono04` feature through rmcp; a consumer whose `execute_structured::<T>` type embeds `chrono` values enables it in its own manifest.
- `MCPClient::server_capabilities()` (`#[doc(hidden)]`) returns `Option<Arc<rmcp::model::ServerPeerInfo>>`, whose `server_info` is an `Option`, where it returned `Option<Arc<rmcp::model::InitializeResult>>` (MIGRATION 12.2).
- The MCP `initialize` request advertises protocol `2026-07-28` and the client identity `rmcp 3.12.x`; a server answering `2025-11-25` still works (MIGRATION 12.1).

- `FieldVersionService::create_field_version` (`paladin-core`) takes `(field_id, entity_id, &value, change_type, created_by, change_summary)` and `restore_field_version` no longer builds a field value; `node_id` is `entity_id` on `FieldVersion`, `FieldVersionHistory` and `FieldVersionComparison`, and `get_node_field_versions` is `get_entity_field_versions` on `FieldVersionRepository` and `FieldVersionService`. `FieldVersion` JSON written with `node_id` still loads, a document with both keys is rejected, new writes emit only `entity_id`, and a v0.11.x reader cannot read the new key. `CollectionType` / `Item` and the two versioning services are documented as kept under Option C (ADR-0067), in-memory only. Breaking; see MIGRATION 12.2 (ENTITY-07; ADR-0067).

- The minimum supported Rust version rises from 1.88 to 1.94, because sqlx 0.9.1 declares `rust-version = 1.94.0`. A consumer on 1.88 to 1.93 upgrades the toolchain before taking this release; the build Dockerfiles use `rust:1.97.1-slim-bookworm` (MIGRATION 12.3, 12.8; SEC-10, ADR-0064).
- The workspace moves from sqlx 0.8.6 to 0.9.1 with `runtime-tokio`, `tls-rustls-ring-webpki`, `sqlite-bundled` and `sqlite-unlock-notify`. `SqliteStore::from_pool` takes sqlx 0.9's `SqlitePool` and `MySqlContentRepository::from_pool` takes its `MySqlPool`, so a pool built with sqlx 0.8 no longer type-checks. `sqlx-cli` is re-pinned to 0.9.1 (MIGRATION 12.2, 12.3; SEC-11).
- With the MySQL RSA backend off (`mysql-rsa` is not enabled), an account on `caching_sha2_password` or `sha256_password` must connect over TLS; use `ssl-mode=verify_identity` (or `verify_ca` with `ssl-ca`), because `required` and the default `preferred` also authenticate against a TLS-capable server but accept any server certificate and so do not protect the password from an active man-in-the-middle; a non-TLS connection fails with `RSA auth backend disabled` (MIGRATION 12.1 M-B-60; SEC-11).
- SQLite databases created on sqlx 0.8.6 open and migrate unchanged under sqlx 0.9: the migration history table and its checksums are identical and no operator step is needed (MIGRATION 12.4; SEC-12).
- `paladin-web` moves to `utoipa` 6.0.0, `utoipa-axum` 0.3.0 and `utoipa-swagger-ui` 10.0.2. `agent_openapi_router`, `run_openapi_router` and `thread_openapi_router` now return utoipa-axum 0.3's `OpenApiRouter`, and `build_openapi`, `openapi_spec` and `docs_router` now carry utoipa 6's `utoipa::openapi::OpenApi`, and the request and response types now implement utoipa 6's `ToSchema`, so a consumer that names either type, or lists one of these types or handlers in its own utoipa spec, moves its own `utoipa` and `utoipa-axum` to match. The regenerated `openapi.json` differs only in the member order of nine nullable `oneOf` lists; no schema or property changes (MIGRATION 12.2, 12.3, 12.8; SEC-13).

- On the chat wire, an OpenAI HTTP 404 whose `error.message` contains `not a chat model` or `only supported in v1/responses` returns `LlmError::UnsupportedParameter` (param `wire`, naming `llm.openai.models.<id>.wire: responses`) instead of `ModelNotAvailable`, and is no longer retried; every other 404 is unchanged (root `MIGRATION.md` 12.1 M-B-69; RESP-06).

- A Responses-wire call that reports cache-write tokens carries a fourth `paladin.usage_unreconciled` finding, `cache_write:reported=<n>,placement=unmeasured`, because where OpenAI counts them is unmeasured (`cache_write_tokens` was 0 on every row of the 2026-12-10 probe, `66-SEED-PROBE.md`, so the owner accepted the placement as unverified); the tokens are not priced as a separate axis (root `MIGRATION.md` 12.1 M-B-67, M-B-71; RESP-04).

- A timeout above the adapter that cuts a Responses-wire call while it may have been sent is now `Permanent` and is not re-sent (Phase 66, D-21; RESP-05, RESP-10; review CR-01). The Aegis bound on the legacy Battalion patterns and on a superstep-engine node records the same `Timeout(kind)` node error with `Permanent` transience, and the Paladin execution wall clock (`max_loops * 60 s`, `execute` and `execute_with_vision`) returns `PaladinError::LlmFailure` with `Permanent` transience instead of `PaladinError::Timeout`. A timeout that cuts no such send, every chat-wire call and an `EngineRun` budget cut keep their `Transient` classification. The cut call may have been billed with no usage reported. `docs/src/user-guides/switching-providers.md` and MIGRATION item 22 list every bound on a pro call and how to size `max_loops` and the Aegis timeouts. See MIGRATION 12.1 M-B-73.

- A workflow run on a model with no `treasurer.pricing` row is now refused at admission (`422 model_unpriced`) for a principal with a ceiling, on submit, schedule and fork, and creating or publishing a workflow assistant that names one is refused `422 model_unpriced` with `details.model` and `details.models` while an allowance is configured. A code-registered workflow graph with an unpriced node model stops boot under an allowance (the shipped `paladin-server` registers none, ADR-0039), and boot lists the node models of stored workflow versions. This reverses the Phase 55 contract that workflow assistants are not refused; with no allowance each unpriced model is reported once per process. The boot warning has new text. See MIGRATION 12.1 M-B-74 to M-B-78 and 12.6 (D-09 to D-14).
- Every shipped default model id is now `gpt-4o-mini`, a seeded and priceable model: `PaladinData::default()`, the memory-extraction call, the temperature classifier, the content analysis default, the CLI generators and help text, the `k8s/` manifests and the example configuration files (it was `gpt-4`, or `gpt-3.5-turbo` for content analysis). The Garrison `tokenizer` default stays `gpt-4`: it selects a tiktoken encoding, not a model. See MIGRATION 12.1 M-B-79 to M-B-83.
- The `LlmError::EmptyCompletion` detail for `finish_reason=length` gains a parenthetical naming the effort, the reasoning tokens and the output cap; match its prefix, not the whole string. See MIGRATION 12.1 M-B-85.

- A trigger with payload conditions or a cooldown no longer matches every event: `Trigger::matches_event` returns `false`, `Trigger::start_processing` returns `Err`, and `Orchestrator::create_workflow_listener` and `WorkflowEventListener::create_trigger` refuse such a listener, naming the first bad condition (HYG-09, MIGRATION 12.1 M-B-93).
- Notification setup in a `notifications`-feature build is refused with `NotificationSetupError::ChannelAdaptersNotWired` when `notifications.enabled: true` (or `APP_NOTIFICATIONS_ENABLED=true`) is explicit; no block, or `enabled: false`, boots as before. A programmatic `Settings::default()` now has `notifications: None` (0.11.1 had an enabled block), so it is not an opt-in; code that reads the raw field finds `None` and reads the resolved values through `get_notification_config()` (HYG-09, MIGRATION 12.1 M-B-94).
- The shipped worker Deployment mounts `paladin-worker-secrets` and `paladin-secrets` and sets `PALADIN_SERVER_ROLE=worker`; it no longer references `paladin-server-secrets`. Operators create the new Secret before re-applying the Deployment (HYG-04, MIGRATION 12.1 M-B-90).
- An empty `APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET` is ignored instead of replacing a YAML-configured secret, which supersedes the empty-is-absent entry of 0.11.1 (HYG-03, MIGRATION 12.1 M-B-89).
- The system log adapter builds its logger from the filter it computes (process `RUST_LOG`, else the configured level) and no longer writes `RUST_LOG` into the process environment, the last write outside tests. The effective filter is unchanged (HYG-07, MIGRATION 12.1 M-B-95). A Redis cadence `url_env` holding a non-Unicode value now counts as unset at boot (MIGRATION 12.1 M-B-96).
- Tests no longer write the process environment (Phase 69; HYG-07): 33 `EnvOverridable` impls read an injected lookup, `OverlayEnvGuard` and the shared serial env groups are gone, and the config round-trip test loads through `Settings::new_with` with an empty map, so an ambient `APP_*` variable cannot change it. Two once-only constant writes (`RUST_BACKTRACE`, `NO_COLOR`) stay in test bootstrap under reasoned allowlist entries.
- `paladin-cli --version` now prints `paladin-cli <version>` where it printed `paladin <version>`, and every CLI message, generated template comment, example and documentation page names the installed command, `paladin-cli`; `paladin` is the daemon binary. A script that compares the whole version line must be updated (DOCS-11, MIGRATION 12.1 M-B-99).
- **`paladin-cli` loads `./.env` at start in every build** (Phase 70.1). A variable that is already set wins, also when its value is empty; only the working directory is read, no parent directory; `setup-check` says whether the file was loaded and whether each configured provider key came from the environment or from `.env`; a line that cannot be parsed is a warning by line number, without its text, and that line and the lines after it are not loaded. A file that names a variable starting with `LD_` or `DYLD_` is refused as a whole (owner ruling of 2026-12-31). So is a file with a value that would expand a variable: any `$` outside single quotes that has no backslash before it and is not in a comment, because it could copy an exported secret into a URL that a command requests. The warning names the line and the variable, never the value; a `$` in single quotes or written `\$` loads as text (MIGRATION 12.1 M-B-110). The refusals do not make an untrusted directory safe: the file can still set a base URL or proxy, so a key exported in the shell can still be sent to a host the file names, and a directory can still choose the `rustc` that `setup-check` runs. `paladin` and `paladin-server` still read `.env` in debug builds only (HYG-12, MIGRATION 12.1 M-B-100, 12.5).
- When `.env` exists, `paladin-cli onboarding` lists Merge first and preselects it; Overwrite was the preselected answer (HYG-10, MIGRATION 12.1 M-B-101).
- The global flags `--quiet` and `--verbose` take effect on `paladin-cli`; both were accepted and discarded. With `--quiet`, standard output carries the requested result and nothing else, errors and warnings go to standard error, and exit codes do not change. A `battalion run` of type `maneuver` still asks for its input on a terminal and cannot be captured (HYG-13, MIGRATION 12.1 M-B-103).
- The image built from `Dockerfile.server` now includes `storage-postgres` and `redis-queue`, and `k8s/server/worker-deployment.yaml` selects a Postgres waypoint store next to the run store, which the server requires at boot; the shipped worker refused to start without them. `k8s/README.md` names the `paladin-redis` Service and says that Postgres is the operator's own (HYG-14, MIGRATION 12.1 M-B-104).
- `paladin-cli battalion run` now exits with code 1 for an entry that names a provider other than `openai`, where it sent the request to OpenAI before. It applies to a Formation, a Phalanx, a Conclave (its aggregator included) and a Maneuver, and no request is made. `agent run` is unchanged (owner ruling of 2026-12-31, MIGRATION 12.1 M-B-107).
- `paladin-cli battalion new`, `muster`, the onboarding wizard's battalion samples and the shipped battalion examples no longer write `timeout_seconds` in a Paladin entry, which `battalion run` loads and does not apply. A file that has the key still loads and runs as before; the top-level `timeout_seconds` of a Conclave is applied and stays (DOCS-18, MIGRATION 12.1 M-B-111).

### Removed

- `Field<T>` and the comment-only `base::component::element` module (`paladin-core`). There is no replacement type: model the value in your own `Entity<T>` payload. `Battlefield`'s `FieldName` / `FieldSpec` are a successor concept on graph state, not a drop-in replacement. Breaking; see MIGRATION 12.2 (ENTITY-07; ADR-0067).

- The `ContentListRepository` trait and the required method `ContentIngestionPort::ingest_content` (`paladin-ports`); the port keeps its name and `fetch_content`, and the `ContentList` type stays. An implementor deletes its `ingest_content` method. Breaking; see MIGRATION 12.2 (ENTITY-08; ADR-0067).

- The `ContentListRepository` impls on `SqliteStore` and `MySqlContentRepository` with their typed refusals (`paladin-storage`); no schema change, the `content_lists` and `content_list_items` tables are still created and stay empty. Breaking; see MIGRATION 12.2 (ENTITY-08; ADR-0067).

- `FileContentFetcher::ingest_content` and its unfinished-ingestion refusal (`paladin-content`); `fetch_content` is unchanged. Breaking; see MIGRATION 12.2 (ENTITY-08; ADR-0067).
- The example files `council_basic.yaml`, `council_moderated.yaml`, `grove_keyword.yaml`, `grove_llm.yaml` and `grove_semantic.yaml` under `examples/cli_configs/`. `paladin-cli` has no Council or Grove configuration type, so no command could load them; the Rust examples stay (DOCS-18, MIGRATION 12.1 M-B-106).

### Fixed

- `paladin-cli setup-check` prints its sections in a fixed order (System, Environment, LLM Provider, Service) instead of a random one, and prints one row per unconfigured provider and service without `--verbose`, so no section heading is left empty. Row lines no longer end in a space, and the printed hints name `paladin-cli`. Exit codes are unchanged (DOCS-12, MIGRATION 12.1 M-B-98).
- A dated served snapshot with no price row of its own is now priced from its undated row, so a buffered `gpt-5.5-pro` call (served as `gpt-5.5-pro-2026-04-23`; `gpt-5.4-pro` -> `gpt-5.4-pro-2026-03-05`, `gpt-5.2-pro` -> `gpt-5.2-pro-2025-12-11`, 66-SEED-PROBE.md) settles against the `treasurer.pricing` row keyed by the id you request instead of `cost: None`. One rule on every path (buffered, streamed, billed errors, hopped-past bills): the exact id first, then, for an id ending in `-YYYY-MM-DD`, the id without it; an exact dated row wins; a fallback hop is never priced at the requested model's row. `PriceTable` stays exact and admission still matches the requested id (MIGRATION 12.1 M-B-72; RESP-04, review CR-02).

- A run's terminal status and its outcome are written together, so a run whose terminal write failed part-way is no longer reported `completed` without its output (57-REVIEW CR-01). A terminal write that changes nothing leaves the run `running` and redelivery runs it again under the next attempt (the at-least-once window, so a second LLM call and a second Treasurer settlement are possible). A halted or cancelled run's reason now lands with its status. Runs written by v0.11.x with no stored outcome read back with those fields empty (MIGRATION 12.1 M-B-56; FIXES-07).

- A graph run parked on a Parley whose park write fails now stays parked and can still be answered after redelivery, and a resumed run whose pending answers had already been consumed is completed from its durable Waypoint instead of being recorded `failed`. The fix applies to redeliveries only: a first dispatch on an already-parked thread is still refused. One park can now produce a second `awaiting_input` webhook delivery when its queue message is delivered again, so a receiver must tolerate a repeat, and an answer submitted while a redelivered parked run reads `running` is refused and must be retried (MIGRATION 12.1 M-B-56; FIXES-07, D-20, D-21, D-22).

- A submit or fork whose caller disconnects after admission still writes its run row, enqueues it and settles its admission in a task the disconnect does not cancel, so the run executes and its admission is never given back (57-REVIEW IN-03; MIGRATION 12.1 M-B-57; FIXES-08).

- Onboarding no longer prints `All API keys validated successfully!` after a failed validation or when nothing was validated; it counts the outcomes and prints one summary line (HYG-06, MIGRATION 12.1 M-B-92).
- `.devcontainer/Dockerfile.dev` installs `cargo-release` 1.1.7 with `--locked`, the version `release.toml` records, instead of 1.1.2 (HYG-08). The unpinned installs in `Makefile` and two documentation pages are not changed here.
- A stale `// TODO` in `paladin-battalion`'s `council_service.rs` and the two feature-stub TODOs in `trigger.rs` and `service_runner.rs` are removed or replaced by the typed refusals above (HYG-09).
- Documentation that a user could have acted on (DOCS-10, DOCS-11). The crate map no longer lists the Cargo features `storage-sqlite`, `ml` and `pdf`, which do not exist. The documentation no longer tells an operator to set variables that nothing reads, and says where each setting is made: `APP_LLM_DEFAULT_PROVIDER` (the provider is `llm.default_provider` in `config.yml` or `config.<APP_ENV>.yml`); `APP_ARSENAL_DEFAULT_TIMEOUT_SECONDS` and `APP_ARSENAL_MAX_CONCURRENT_TOOLS` (the `arsenal` keys in the same files); `APP_AUTONOMOUS_PLANNING_ENABLED`, `APP_AUTONOMOUS_PLANNING_MAX_SUBTASKS`, `APP_AUTONOMOUS_PROMPT_GENERATION_ENABLED`, `APP_AUTONOMOUS_DYNAMIC_TEMPERATURE_ENABLED`, `APP_AUTONOMOUS_HANDOFFS_ENABLED` and `APP_AUTONOMOUS_HANDOFFS_STRATEGY` (the `autonomous:` block of an agent's YAML file, the `paladin-cli agent run` flags or `PaladinBuilder`); `OPENAI_API_KEY_FILE` (set `OPENAI_API_KEY` itself); `AWS_REGION` and `SECRET_NAME` (give the `aws` command the region and secret id, and pass the keys it returns as variables); `QDRANT_API_KEY` (Paladin sends no Qdrant API key and nothing configures one); and `PALADIN_REQUEST_TIMEOUT` (removed from the `setup-check` page with no replacement). The CLI pages now say that agent and battalion YAML files are not expanded from the environment, so a `${...}` value is used as written.

- The `.env` written by `paladin-cli onboarding` and the onboarding page now name `APP_MINIO_ENDPOINT`, `APP_MINIO_ACCESS_KEY` and `APP_MINIO_SECRET_KEY` for file storage and `APP_REDIS_HOST` and `APP_REDIS_PORT` for the queue. The object-store names shown before, `MINIO_ENDPOINT`, `MINIO_ACCESS_KEY` and `MINIO_SECRET_KEY`, had no effect. `REDIS_URL` and `QDRANT_URL` are read by `paladin-cli setup-check` only and are now labelled so. A `.env` from an earlier version has to be changed by hand, because the wizard's merge mode does not add these lines (DOCS-11).
- Onboarding Merge no longer drops the rest of `.env`. It wrote a new file from the entered keys, so another provider's key, comments and custom variables were lost. It now edits the file in place: every line stays, only the values of the entered keys change, and missing provider keys and optional settings are added at the end. A key is found in every form the loader accepts (`export` followed by spaces or tabs, spaces around `=`, a quoted value over several lines), so an old value does not stay in front of the new one. Merge now stops the wizard on a `.env` it cannot read as text, instead of treating it as absent and overwriting it. This supersedes the last sentence of the DOCS-11 entry above in part: Merge now adds the queue and file-storage lines, commented out, when the file does not mention them, but a value under an old `MINIO_*` name still has no effect and has to be moved by hand (HYG-10, MIGRATION 12.1 M-B-101).
- The onboarding wizard no longer says the environment is ready after a key failed validation or when none was validated. It ends with `Setup finished with warnings`, names the failed providers and says whether `.env` was merged, created or kept. It also does so when the `.env` it wrote will not load as written (a line that cannot be parsed, or a refused file) or does not give the entered keys, and names the line or variable, never a value (HYG-11, MIGRATION 12.1 M-B-102).
- `k8s/deployment.yaml` passes `APP_REDIS_HOST`, `APP_REDIS_PASSWORD` and `APP_MINIO_ENDPOINT`. It set `REDIS_PASSWORD`, a name the application does not read, and no Redis host or object-store endpoint. A non-empty `REDIS_PASSWORD` in an existing Secret is now sent to Redis (HYG-15, MIGRATION 12.1 M-B-105).
- The troubleshooting page's commands that change one key of `paladin-secrets` no longer drop the others: they recreated the Secret and are now merge patches followed by a restart. The Kubernetes page now shows the same patch (HYG-15).
- `paladin-cli features` prints its feature table; it built the table and discarded it (found under HYG-13, MIGRATION 12.1 M-B-108).
- Paladin configurations on the CLI pages and in `examples/cli_configs/` that did not load, or carried keys the loader ignores (`llm`, `user_name`, a SQLite path outside `garrison.config`, the retired `sse` server type), are corrected, and `paladin_with_rag.yaml` is rewritten as a document-answering Paladin with SQLite memory, with no vector search. The `cli` test target loads each one. The Sentinel page now says that `paladin-cli` cannot send images in this release (DOCS-16).
- The onboarding page described features that do not exist: its sections on resuming a run and on a non-interactive mode are removed (DOCS-17).
- The battalion files that `battalion new`, `muster` and the onboarding wizard wrote, and `battalion run` rejected, now load. The loader accepts a Paladin entry under `inline:` and the spelling `chain_of_command`; every shipped and documented battalion configuration loads, held by the `cli` test target; and the usage page says which types `battalion run` runs: Formation, Phalanx, Conclave and Maneuver, not Campaign or Chain of Command, which it only checks. `muster` returns an error instead of writing a file for a pattern it has no shape for and for a conclave of fewer than three agents, and its page and the usage page's muster section no longer say that it calls an LLM or runs what it writes. A Paladin's `timeout_seconds` is still loaded and not applied, although the shipped and generated files carry it (DOCS-18, MIGRATION 12.1 M-B-106).
- `paladin-cli agent new -p anthropic` and the onboarding wizard write Anthropic Paladin files that run. They named the retired `claude-3-5-sonnet-20241022` with `temperature: 0.7`, which `agent run` refused before any request. They now name the Anthropic adapter's default, `claude-haiku-5-5`, with `temperature: 1.0`, the only value that model takes. An existing file is not rewritten (MIGRATION 12.1 M-B-112).
- `paladin-cli agent run` and `paladin-cli battalion run` run a Paladin with no `temperature` on a model that takes only one temperature, such as `gpt-5-mini` (`claude-haiku-5-5` with `agent run`). Both handed the builder 0.7 as if the file had written it, and the run was refused before any request; the request now carries no `temperature` for such a model. In `battalion run` this covers an entry's plain fields, `inline:` and `file:`. A model that takes 0.7 still receives it, and a value a file writes is checked as before (MIGRATION 12.1 M-B-113).

- The onboarding wizard no longer empties `.env` when writing it fails (a file another user owns, a full disk): it writes a new owner-only file beside it and renames that over `.env`, and a failed write leaves the old file as it was. A symlinked `.env` keeps its link, and a file that is protected against writing is still refused (MIGRATION 12.1).

- `paladin-cli arsenal list` and `arsenal test` no longer panic on a long tool description that holds non-ASCII text: the description is cut between characters.

- Debug builds of `paladin` and `paladin-server` load `.env` with the loader of `paladin-cli`: a value with a NUL byte no longer panics and prints the value, and the same refusals (an `LD_` or `DYLD_` name, a `$` that would expand a variable) and warnings apply. Only `./.env` is read; parent directories are no longer searched (MIGRATION 12.1). Release builds read no `.env`, as before.

- The onboarding wizard writes a key that holds a space, `#`, a quote, a backslash or `$` in quotes, so that `paladin-cli` loads it as entered. Before, such a key was written bare and did not load. Keys without these characters are written as before.

- The onboarding wizard no longer says the environment is ready after Skip when neither the environment nor the kept `.env` gives `paladin-cli` the keys that were entered. It names the providers and counts none as configured.

- `paladin-cli muster` says on standard error, also with `--quiet`, that `--provider` and `--model` have no effect, because it does not call a model. Their help text says the same.

- The onboarding wizard says, before it offers sample files to someone who did not select OpenAI, that the two Battalion samples use OpenAI and need `OPENAI_API_KEY`.

- The Redis queue adapter and the Redis node cache (`paladin-storage`) percent-encode the password in the URL they build, so a password holding `@`, `/`, `:`, `#`, `?`, `%` or a space is sent as configured. A password that was percent-encoded by hand to get around this must now be written as it is (MIGRATION 12.1).

- The run hint `paladin-cli muster` prints quotes a saved path that a POSIX shell would split or expand, so the line can be pasted.

- The onboarding wizard asks for the providers again when none is selected, instead of stopping at the next step with `No providers selected`.

- `paladin-cli battalion new` refuses a name that holds DEL or a C1 control character, with exit code 1 and nothing written, instead of writing a file that does not load.

- `paladin-cli battalion new --help` and `battalion run --help` name all the Battalion types, and say that `run` executes Formation, Phalanx, Conclave and Maneuver.

- `paladin-cli battalion run` on a Campaign or Chain of Command file says that the CLI does not run it, which four types it runs and which library service does, instead of naming an internal task.

- `paladin-cli` error messages hold ANSI colour codes only when standard error is a terminal and `NO_COLOR` is not set (MIGRATION 12.1).

- `paladin-cli muster --quiet` without `--output` prints the path of the file it wrote, alone on standard output. Before, the file held the time in its name and the name was printed nowhere (MIGRATION 12.1).

- `paladin-cli battalion run` refuses a `file:` entry that names an unknown provider before it asks for a key, and says that it supports only `openai`, instead of listing providers it does not run.

- `paladin-cli features` names files that are in the repository in its table and its JSON (pages under `docs/src/`, and one example file); before, 21 of its links named files that do not exist. Sentinel has no link.

- The headers of the example CLI configurations and the RAG example name documentation and configuration files that exist.

- `OutputFormatter::format_battalion_result` with `verbose` no longer panics on a long Paladin output that holds non-ASCII text: the 200-byte preview is cut between characters. No `paladin-cli` command calls it; code that uses the formatter was affected.

- `paladin-cli agent new` writes a name that holds a double quote, a backslash or a line break so that the file loads and gives the name back; before, the file did not load or held another name. It refuses an empty name and a name with DEL or a C1 control character, with exit code 1 and nothing written (MIGRATION 12.1).

- `paladin-cli battalion new` refuses an empty name, with exit code 1 and nothing written, for all six types; before, it wrote a file that did not load. A name that holds U+FFFE or U+FFFF is now escaped, so the file loads, and a space beside U+2028 or U+2029 is no longer lost (MIGRATION 12.1).

### Security

- The Arsenal MCP client moves to rmcp 3.12, closing RUSTSEC-2026-0457 and RUSTSEC-2026-0462; both rows are deleted from `SECURITY-EXCEPTIONS.md`, `deny.toml` and `.cargo/audit.toml`. An MCP response body is now bounded: a JSON body or one SSE event over 16 MiB fails the call, and a non-JSON error body is read only up to a 64 KiB prefix (SEC-08). The caps bound one response or event, not how long a server takes to send it.
- The MCP HTTP client never follows a redirect, same-origin or cross-origin, so the bearer token and custom headers reach only the configured endpoint. The client is built by Paladin with redirects disabled and handed to rmcp, whose own default client would follow a same-origin 307 or 308 (SEC-09).
- MCP error text is redacted before it is bounded: the configured bearer token and custom-header values by exact match, then secret-shaped patterns, then a 512-character cut, so a secret straddling the bound is not left as a readable prefix (SEC-09). A linear-time fix to JWT-shaped redaction in `paladin-llm` (it was quadratic on one long base64url run) ships with it, which also removes the same exposure in tool-error formatting.
- RUSTSEC-2026-0459 (`libsqlite3-sys`) is closed: `paladin-storage` and `paladin-memory` require `libsqlite3-sys >= 0.39.0` on every feature that builds SQLite, and `deny.toml` bans older versions; the lock holds 0.40.0. A consumer graph that pins `libsqlite3-sys` below 0.39 no longer resolves (MIGRATION 12.3; SEC-11).
- RUSTSEC-2023-0071 (`rsa`) is closed because `rsa` and its RustCrypto tail leave `Cargo.lock` with sqlx 0.9 and `mysql-rsa` off; both advisory rows are deleted from `SECURITY-EXCEPTIONS.md`, `deny.toml` and `.cargo/audit.toml` (MIGRATION 12.3; SEC-11).
- Six `zip` advisories are closed (RUSTSEC-2026-0367, RUSTSEC-2026-0368, RUSTSEC-2026-0369, RUSTSEC-2026-0429, RUSTSEC-2026-0545 and RUSTSEC-2026-0548): `zip`, the build-dependency of `utoipa-swagger-ui`, moves 3.0.0 to 9.4.1 with the utoipa 6 move, and the six rows are deleted from `SECURITY-EXCEPTIONS.md`, `deny.toml` and `.cargo/audit.toml` (MIGRATION 12.3; SEC-14).
- Three unsound-class advisories are cleared by lockfile bumps alone, with no manifest change and no register row: RUSTSEC-2026-0221 (`event-listener` 5.4.2), RUSTSEC-2026-0486 (`rustix` 1.1.6) and RUSTSEC-2026-0205 (`scc`, which leaves the lock when `serial_test` moves to 3.5.0). `make security` and CI's Security Audit and License & Dependency Policy jobs now fail on any unsound advisory (`.cargo/audit.toml` `[output] deny`, `deny.toml` `unsound = "all"`); yanked and notice-class findings stay warnings (MIGRATION 12.3; SEC-17).
- OSV-Scanner alert 23 (`serde_with`, GHSA-7gcf-g7xr-8hxj) is fixed by moving the transitive dev-dependency to 3.21.0; alerts 24 (RUSTSEC-2026-0205) and 25 (RUSTSEC-2026-0221) are fixed by the unsound bumps above (MIGRATION 12.3; SEC-17).
- RUSTSEC-2026-0555 (`chrono-tz`, unmaintained) stays under a governed long-term exception: `chrono-tz` remains 0.10.4 and `croner` 2.2.0, because the `croner` 5 with `jiff` replacement was not taken. The register row carries a stale-tzdata note (bundled IANA tzdata 2025b) and a review date of 2027-06-30; DST behaviour of run schedules is now pinned by twelve tests (MIGRATION 12.3; SEC-16, ADR-0065).
- The News API key is sent in a sensitive `X-Api-Key` header on a client that follows no redirect, instead of in the request URL; transport and parse errors drop the URL, the server `status` text is shape-checked before it is echoed, and `Debug` redacts the key (HYG-01; `paladin-content`, MIGRATION 12.1 M-B-87). Whether News API accepts the header form has not been confirmed against the provider.
- A Treasurer webhook secret containing `${` is refused at boot, judged on the final value after the environment overlay, so an unexpanded placeholder can no longer become the literal HMAC key (HYG-02, MIGRATION 12.1 M-B-88).
- `s3_error_code` in `paladin-storage` returns the server's `<Code>` only when the whole token is a well-formed code of at most 64 bytes and not access-key-id shaped; anything else reads `unknown`, and nothing is cut to a prefix (HYG-05, MIGRATION 12.1 M-B-91).
- Worker pods no longer mount the secret that holds the admin API keys: they read their own `paladin-worker-secrets` and boot with a deny-all `/v1` (HYG-04, MIGRATION 12.1 M-B-90).
- When an `APP_*` variable holds a value that is not valid Unicode, `Settings::new()` now names the variable and leaves the value out of the error, where 0.11.1 quoted it. If a 0.11.x log holds that message for a credential, rotate the credential (CR-01, MIGRATION 12.1 M-B-97).
- RUSTSEC-2021-0141 (`dotenv`, unmaintained) is closed: `dotenv` 0.15.0 is replaced by `dotenvy` 0.15.7, and the advisory's row and `deny.toml` entry are deleted. Debug builds of `paladin` and `paladin-server` read three `.env` inputs differently (HYG-12, MIGRATION 12.1 M-B-109 and M-B-114, 12.3).

## [0.11.1] - 2026-11-06

### Added

- `RunWorkerPool::has_engine_factory` reports whether `with_engine_factory` was applied to the pool. It is the boot-time inspector behind the Treasurer wiring refusal below (TENANT-08).

- Boot logs one `warn!` under the `paladin::pricing` target per model that has no `treasurer.pricing` row but is reachable by a metered principal (the code agent registry plus stored agent-kind assistants). Boot is never refused; the line names the model and the classes the check does not cover. Add the named rows (`MIGRATION.md` section 11.1 `M-B-32`, section 11.8; FIXES-06, Phase 55 plan 55-09).

- `Settings::get_trace_config()`, `Settings::get_agent_runtime_config()` and `Settings::get_web_server_config()` return the `trace`, `agent_runtime` and `web_server` sections with their documented `PALADIN_TRACE_*`, `APP_AGENT_RUNTIME_*` and `APP_WEB_SERVER_*` environment overlays applied, like the existing `get_*_config()` accessors. `Settings::load_from_file` still returns file values only (DF-26).

### Changed

- `k8s/server` now delivers the server config as the `config.yml` key of the `paladin-server-secrets` Secret, mounted by both Deployments. `k8s/server/configmap.yaml` and the per-caller API-key env injections and Secret keys are removed. The manifests' labels and image tags read the workspace version, which `make docker-build-server` now also tags (FIRST-01, FIRST-04; `MIGRATION.md` section 11.5).

- `paladin-storage`: every `ContentListRepository` method on the SQLite and MySQL adapters returns `Err(RepositoryError::QueryError(..))` naming the method and backend instead of panicking; content lists were never persisted (`MIGRATION.md` section 11.1 `M-B-30`; FIXES-01, Phase 55).

- An agent-kind run whose model lost its `treasurer.pricing` row between admission and dispatch now records `halted` with `halt_reason` `{"reason":"model_unpriced","model":"<name>"}` and no error, where v0.11.0 recorded `failed`; the webhook event is `halted`, and the call is still never made. A run or schedule whose `webhook.events` subscribes to `failed` but not `halted` no longer receives any delivery for this case; add `halted` to `webhook.events` (existing stored schedules must be updated) and match `halt_reason.reason == "model_unpriced"` (`MIGRATION.md` section 11.1 `M-B-31` and section 11.8 step 7; FIXES-03, Phase 55 plan 55-02).

- `PlanningService` (autonomous planning) no longer invents an expected output for a planned subtask: `Subtask.expected_output` is empty, and the subtask prompt omits its `EXPECTED OUTPUT` line when none is set (`MIGRATION.md` section 11.1 `M-B-35`; FIXES-02, Phase 55 plan 55-06).

- `paladin-server` validates the whole configuration at boot (`Settings::validate()`, right after the load). A value its type rejects now stops the server on the `paladin-server failed to start: invalid configuration: <key> …` line. The refused values are `trace.channel_capacity: 0`, `trace.value_cap_bytes: 0`, `trace.otel.enabled: true` on a build without the `otel` feature, a non-http(s) `trace.otel.endpoint` while enabled, and any invalid `agent_runtime` value. Before, the server booted on them, clamping the trace queue to 1 or exporting nothing. The refusal names the key and never echoes an `otel.headers` value (`MIGRATION.md` section 11.1 `M-B-37`, section 11.8; DF-08, Phase 56 plan 56-12).

### Fixed

- `paladin-cli setup-check` and `onboarding` no longer reject a valid Anthropic key (DF-19). Both probed a retired claude-3 model id, which Anthropic answers with `404`; they now probe the Anthropic adapter's seeded default model. A failed key check names the provider, the model probed (Anthropic), the HTTP status and the provider's reply, credential-redacted and bounded, where `setup-check` used to drop the reply and `onboarding` printed it raw. The OpenAI, Anthropic and DeepSeek probes now share one HTTP client that never follows a redirect, so the key header cannot be forwarded to another host.

- `paladin-server` now applies the environment variables `MIGRATION.md` section 9.5 documents for `trace`, `agent_runtime` and `web_server`. Before, it read those sections from the file only, so for example `PALADIN_TRACE_PERSIST=true` or `APP_AGENT_RUNTIME_TOKEN_BUDGET_ENABLED=true` was silently ignored. The overlays are applied before the boot-time `Settings::validate()`, so an invalid overlaid value now refuses boot naming the key, for example `PALADIN_TRACE_CHANNEL_CAPACITY=0`, or `PALADIN_TRACE_OTEL_ENABLED=true` on a build without `otel` (`MIGRATION.md` section 11.1 `M-B-38`, section 11.8; DF-26, Phase 56 plan 56-14).

- `list_files` on the S3/RustFS file-storage adapter (feature `s3`) now honours `ListOptions.limit` as a page size and returns `has_more` and `continuation_token` from the store. Before, the limit was sent as the S3 delimiter: it was ignored, and every key containing its digits was dropped from the listing. Callers that passed a limit and expected everything must follow `continuation_token` (`MIGRATION.md` section 11.1 `M-B-40`; 45-REVIEW CR-01, Phase 57 plan 57-06).

- A run row written by a newer build (an unknown schema version) as a thread's owner no longer fails every tenant's `GET /v1/threads` with `500`, and no longer reveals that the thread exists (WINDOWS row 85, `MIGRATION.md` section 11.1 `M-B-25`). A thread belongs to the tenant of its earliest attributed run (served by the new `RunRepositoryPort::owner_run_for_thread`; a later Admin, schedule or other-tenant run never moves it, `M-B-24`), so a thread that already holds runs from two tenants goes to the earlier one on upgrade (`MIGRATION.md` section 11.8 step 12). ADR-0063 is amended in place (Phase 57, D-02).

- An agent-kind run no longer announces its terminal event before the outcome is durable (45-REVIEW WR-04, `MIGRATION.md` section 11.1 `M-B-42`). The worker used to emit `RunFinished` (SSE `done` or `error`, the herald line, the persisted trace row) before the status write, outcome write and `ack`, so a failed write left a terminal event for a run that stayed `running` and was redelivered. The event now follows the committed writes and `ack` for completed, failed and halted runs; a failed write logs one warning and nacks the message, and the attempt that commits emits the one terminal event.

- A failed agent-kind run now reports the usage and cost its loop was billed before failing (45-REVIEW WR-06, `MIGRATION.md` section 11.1 `M-B-43`). Its `NodeFinished`, `RunFinished`, SSE `error` figures, herald line and persisted trace used to show zero usage and no cost.

- A won once-per-window operator allowance notice is no longer lost silently (41-REVIEW WR-01, `MIGRATION.md` section 11.1 `M-B-44`). A failed enqueue of its operator delivery now gives the notice back, so the next admission in the same window wins it again and enqueues it; `Treasurer::confirm` and `abandon` now complete even when the caller is dropped, and a run submission dropped by a client disconnect settles its admission (confirm when the run row exists, otherwise give back). A notice failure still never fails or delays a run.

- `paladin-llm`: `CadenceLlmAdapter` treats a zero provider delay (`Retry-After: 0`, a past HTTP-date, a zero reset header) as no provider delay, so the gate is at least the base back-off and the streak escalates. Before, the zero reached the port as `Some(0)` and opened a zero-length gate, so a gateway answering every 429 with `Retry-After: 0` disabled pacing. A non-zero provider delay is still honoured exactly (43-REVIEW WR-05, WINDOWS row 98, Phase 57 plan 57-15; `MIGRATION.md` section 11.1 `M-B-45`).

- `paladin-llm`: `CadenceLlmAdapter` records a 429 in a task spawned on the current tokio runtime that the call awaits, so dropping the call's future after the provider's response (an outer timeout, a run cancel, a grace-deadline abort) no longer loses the record and the fleet gate. A call that completes still returns only after the 429 is recorded (43-REVIEW WR-04, WINDOWS row 99, Phase 57 plan 57-15; `MIGRATION.md` section 11.1 `M-B-46`).

- `paladin-storage`: With the `redis-cache` adapter, the node-cache fence marker now lives `clamp(2 x entry ttl, 5 min, 30 min)` (it was at least one hour and unbounded above), so it can no longer outlive the Redis Cadence's fencing counter and refuse every valid `put_fenced` write of a later lock epoch. A late duplicate write of the same node result is accepted once the marker has expired (43-REVIEW WR-01, WINDOWS row 100, Phase 57 plan 57-16; `MIGRATION.md` section 11.1 `M-B-47`). Both fence TTL rules now live in one crate-private module; no public item changes.

### Security

- Boot refuses a configured Treasurer whose run worker pool has no engine factory, naming the misconfiguration before any worker spawns or listener binds. The shipped `build_run_api` wiring always installs the factory and is unaffected; only an embedder building its own pool wiring can hit the refusal (TENANT-08).
- The reserved literals `open-access` and `unattributed` are refused as an `http.auth.api_keys[].name`, `http.auth.api_keys[].tenant` or enabled `http.auth.bearer_token.tenant`, and `anonymous` as an `http.auth.api_keys[].name`, at config load with a message naming the entry and never the key (TENANT-09). Matching is exact and case-sensitive.
- Boot logs one `warn!` listing schedules with no recorded creator (`NULL created_by`), read-only, with the re-create action; an unreadable schedule row is one fixed `error!` line and never blocks boot (TENANT-10).
- An `http.auth.api_keys[].key` containing `${` is refused at config load, naming the entry and never the value; the text was previously accepted as the key itself, so a key copied from the example config authenticated any caller who sent that text. `config.example.yml` now ships no loadable key, so the `Dockerfile.server` image needs a mounted config with a literal key (FIRST-01; `MIGRATION.md` `M-B-29`).
- The `paladin` binary no longer writes the whole configuration as its first log line (DF-07). It used to log `Loaded configuration: ` followed by the `Debug` of the whole `Settings` at its default `debug` filter, which carried every `http.auth.api_keys[].key`, `llm_api_key`, `queue.redis_password` and both `file_storage` MinIO keys in plaintext; the line shipped in v0.9.0 through v0.11.0. The startup line is now `Loaded configuration: llm_type=…, server=…, agents=…, http.auth.enabled=…, http.auth.api_keys=<count>` (`http=none` when the section is absent), with no key and no URL. As defence in depth, `ApiKeyConfig`, `QueueConfig`, `FileStorageConfig` and `Settings` (and paladin-notifications' `EmailAdapterConfig`) now print `<redacted>` for each set secret in `Debug` (and `""` for an empty one); no field, type or signature changes. Rotate the credentials the old line wrote and purge the logs that collected it (`MIGRATION.md` section 11.1 `M-B-36`, section 11.8).
- `paladin setup-check` no longer prints a malformed `REDIS_URL` or the `QDRANT_URL` of a failed request. A `REDIS_URL` that is not a `redis://` or `rediss://` URL now fails with the fixed text `Invalid Redis URL format: expected a redis:// or rediss:// URL (value not shown)`, where v0.11.0 appended the whole value (a password in it reached the terminal and CI logs, including under `--quiet`), and a failed Qdrant request no longer carries the URL the HTTP client appends to its error. The outcome and exit code are unchanged (`MIGRATION.md` section 11.1 `M-B-48`; 56-REVIEW WR-03).
- The `paladin onboarding` wizard writes `.env` at mode 0600 on unix. v0.11.0 wrote it with the process default (normally 0644, world-readable on a shared host) although it holds provider API keys; an existing wider `.env` is narrowed to 0600 before any key is written. Windows is unchanged, and an `.env` written earlier stays as it is until rewritten (`MIGRATION.md` section 11.1 `M-B-49`; 56-REVIEW WR-04).
- Serialising a loaded `Settings` no longer writes `llm_api_key`, `http.auth.api_keys[].key`, `queue.redis_password`, `file_storage.minio_access_key`, `file_storage.minio_secret_key` or the SMTP `notifications.email.password`, as `llm.<provider>.api_key` and `treasurer.allowance.webhook.secret` already were (`#[serde(skip_serializing)]`). Loading is unchanged, and nothing in the workspace serialises `Settings` outward (`MIGRATION.md` section 11.1 `M-B-50`; 56-REVIEW WR-09).
- Four more config types no longer serialise their plaintext secret: `NodeCacheConfig.redis_password` in the `paladin-ai` facade, and in `paladin-storage` `RedisQueueConfig.redis_password` (feature `redis-queue`), `RedisNodeCacheConfig.redis_password` (feature `redis-cache`), `MinioConfig.access_key` and `MinioConfig.secret_key` (feature `s3`) are now `#[serde(skip_serializing)]`, as `M-B-50` did for `Settings`' members. Loading is unchanged (no serde default was added), and nothing in the workspace serialised these types outward (`MIGRATION.md` section 11.1 `M-B-51`; 56-REVIEW WR-09 class, Phase 58 plan 58-16).
- `RedisQueueConfig` and `MinioConfig` in `paladin-storage` now print `<redacted>` for each set secret in `Debug` (and `""` for an empty one), where v0.11.0 derived `Debug` and printed `redis_password`, `access_key` and `secret_key` in plaintext; no field, type or signature changes. `NodeCacheConfig` and `RedisNodeCacheConfig` already redacted. If a log you keep already holds one of these, rotate that credential and purge the log (`MIGRATION.md` section 11.1 `M-B-52`; DF-07 class, Phase 58 plan 58-16).
- A failed run's `error` is now redacted for secret-shaped substrings (`sk-...`, `Bearer ...`, `AKIA...`, `key=`, `token=`, JWTs) and then bounded to 2,048 characters before it is stored on the run row (`GET /v1/runs/{id}`) or logged by the worker's failed-persist `warn!`; v0.11.0 stored and logged it verbatim, so a provider response body or key embedded in an error could leak. Redaction runs before truncation (`MIGRATION.md` section 11.1 `M-B-39`; 45-REVIEW WR-05, Phase 57 plan 57-05).
- An empty `treasurer.allowance.webhook.secret` or `APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET` is now treated as absent, and boot logs one `warn!` naming `treasurer.allowance.webhook.secret` when the operator webhook has no secret, because its notices are then signed with the empty key and `X-Paladin-Signature` authenticates nothing. The line never carries the URL or a value. Boot is not refused and the signature for a configured secret is unchanged (`MIGRATION.md` section 11.8 step 11; 41-REVIEW WR-05, Phase 57 plan 57-05).
- S3/RustFS file-storage errors now carry only the HTTP status and the S3 error code (for example `HTTP 403 SignatureDoesNotMatch`), never the response body. The body can echo the access-key id and request detail, and v0.11.0 embedded it in the `FileStorageError` text that callers log (45-REVIEW WR-02, Phase 57 plan 57-06).
- A failed reasoning check no longer puts vendor text in the `PaladinBuilder` error (51-REVIEW WR-01). When a port's `check_reasoning` fails with anything but an unsupported-parameter refusal, the `ConfigurationError` now names a fixed kind such as `processing error` or `provider error` instead of the error's full text, which could carry vendor response text, directly or behind a `FallbackLlmAdapter`.

### Documentation

- First-run docs corrections found by walking the published `0.11.0` crates. `installation.md` names the `paladin-llm` feature `openai`, not the non-existent `llm-openai` (DF-14). The install docs carry `cargo install paladin-ai --features cli --locked --bin paladin-cli`, the line that installs the `paladin-cli` binary from crates.io (DF-15). The CLI appendix pages invoke `paladin-cli onboarding` and `paladin-cli setup-check`, the binary that has those subcommands, where they said `paladin` (DF-17). The README and crate-map `# default features:` comments list all three defaults, `llm-openai`, `llm-anthropic` and `llm-deepseek` (DF-11). The Quickstart says `cargo run --example` needs a checkout and how a crates.io user runs `basic_paladin`, which needs `paladin-ports` (DF-12).

## [0.11.0] - 2026-10-26

This root entry is condensed to fit the GitHub Release body limit (Phase 47, B-1). Full per-change detail is in each crate's `CHANGELOG.md` `[0.11.0]` section, in `MIGRATION.md` section 10, and in the uncondensed text at commit `700a92d86f3d6b2e24bbd2c163daec7c307297e0` (`git show 700a92d86f3d6b2e24bbd2c163daec7c307297e0:CHANGELOG.md`).

### Added

**Phase 51 — Adjustable Reasoning Effort**

- `LlmPort::check_reasoning` pre-judges a reasoning effort with no network call: success exactly when the send-time check would admit it, otherwise the same `LlmError::UnsupportedParameter` `generate` returns. Every implementor compiles unchanged (REASON-01, REASON-04; DR-21).
- Reasoning Effort guide page (`docs/src/user-guides/reasoning-effort.md`), ADR-0062 (exact-or-refuse policy, amends ADR-0004) and live evidence: `live_vendor_smoke` gains `--effort` and `--effort-smoke`; the 2026-10-22 transcript is in `.planning/phases/51-adjustable-reasoning-effort/51-EFFORT-SMOKE.md` (REASON-02, REASON-03, REASON-06, REASON-07).
- `MIGRATION.md` gains the additive Phase 51 rows in 10.2, the six configuration keys in 10.5 and DR-20 to DR-26 in 10.8; the four deliberate breaks (`CompatRequestParameters`, `PaladinData`, `AgentDefinition`, `TraceEvent::NodeFinished`) carry cargo-semver-checks 0.50.0 lint ids measured against the published 0.10.1.
- `TraceEvent::NodeFinished` carries `reasoning_requested` and `reasoning_effective` (the effort asked for and the effort run with), read from that attempt's own response metadata; both `None` when no effort is in force, and a `None` pair is not serialised, so older events and stored rows load unchanged (REASON-05, D-11).
- Per-agent YAML in the `agents:` list: `reasoning_effort` (a level, `off`, `auto` or `{budget: N}`) and `reasoning_fallback` (`refuse`, `nearest_lower`, `nearest_higher`); an unknown spelling fails config load naming the field (REASON-01, REASON-04).
- Build-time refusals name the YAML key that set the effort: an agent's own effort its model cannot honour fails at load with an error ending in the YAML key path that set it; a block default is only checked, never copied onto the agent, and a refused one names `llm.<provider>.reasoning_effort` (REASON-04).
- Agent-level effort through `PaladinBuilder::reasoning_effort` and `reasoning_fallback` rides on every model call, beats `llm.<provider>.reasoning_effort` and yields only to the request's own; `PaladinBuilder::build` refuses an effort the model cannot honour with a `ConfigurationError` (REASON-01, REASON-04, REASON-05).
- Fallback-chain pre-flight: `FallbackLlmAdapter::generate` / `generate_stream` resolve the effort against every hop's own profile before the first call, and the first hop that cannot honour or substitute it fails the request with `LlmError::UnsupportedParameter` naming that hop, with no hop called; `paladin.reasoning_requested` and `paladin.reasoning_effective` reach `PaladinResult.run_metadata` (plan 07; revised by plans 51-17 to 51-19).
- Provider-level default: `llm.<provider>.reasoning_effort` and `llm.<provider>.reasoning_fallback`, plus `with_reasoning_effort` / `with_reasoning_fallback` on all nine `*Config` types and `LlmProviderConfig`; applied per request against that request's own model, always yielding to the request's own effort; no provider has a compiled-in default (REASON-01, REASON-02, REASON-04; plan 06).
- `llm.<provider>.reasoning_wire` (`LlmProviderConfig::with_reasoning_wire`) declares the wire of `ollama` and `openai-compatible` endpoints; every other provider refuses it at construction. All nine adapters honour `LlmRequest.reasoning` exactly or refuse before any HTTP call (plans 51-03 to 51-05; REASON-02, REASON-04). Additive: every touched type is `#[non_exhaustive]`.
- The five OpenAI-compatible presets (Kimi, Qwen, Grok, Ollama, generic OpenAI-compatible) declare their wire and send `LlmRequest.reasoning` in exactly that field or refuse before HTTP; `OllamaConfig` and `OpenAiCompatibleConfig` gain `reasoning_wire` and `with_reasoning_wire(ReasoningWire)`; an unset effort leaves every wire body byte-identical (REASON-02, REASON-03, REASON-04; plan 04).
- DeepSeek and OpenAI honour effort exactly or refuse before any HTTP call and before any retry: new module `paladin_llm::reasoning` with `ReasoningWire`; `ModelOverride` gains `effort: Option<EffortSupport>` (YAML `llm.<provider>.models.<model-id>.effort`), validated at adapter construction; a substituting `ReasoningFallback` logs one `warn!` (REASON-02 to REASON-06; plan 03).
- Provider-neutral vocabulary: `ReasoningEffort` (`Off`, `Auto`, `Minimal`, `Low`, `Medium`, `High`, `XHigh`, `Max`, `Budget(u32)`) and `ReasoningFallback` (`Refuse` by default, `NearestLower`, `NearestHigher`); `LlmRequest` gains `reasoning` and `reasoning_fallback` (REASON-01, REASON-02, REASON-04, REASON-06; plan 01).
- One admission rule and the first typed refusal: `ModelProfile` gains `effort: EffortSupport` (fail closed: `Unmeasured`); `LlmError::UnsupportedParameter` is what an effort the model cannot honour produces before any HTTP call. Additive; every touched type is `#[non_exhaustive]`, and the nine raw request bodies an unset effort produces are pinned byte for byte.

**Phase 50.1 — Consumer-Surface Readiness for v0.11.0**

- `with_base_url` and `with_timeout_seconds` on all nine adapter configs: the credential header goes wherever `with_base_url` points, so point it only at a trusted endpoint; redirects are never followed and the value must be `http` or `https`. `with_timeout_seconds` replaces the constructor default (300 s for a seeded reasoning model) and the last call wins (SURFACE-02, D-05).
- Pacing-only composition through the facade: `paladin::infrastructure::cadence::with_cadence` and `paladin::infrastructure::cadence::CadenceWiring` are public re-exports beside `build_cadence` and `compose_llm`, so a consumer that builds adapters directly can pace without pricing; MIGRATION.md section 10.8 gains the matching consumer-guide entries, including M-B-05 (SURFACE-05, SURFACE-04, D-13).
- The Aegis family through the facade: five whole-module re-exports resolve at the same path as in the core crate, and `paladin::prelude` also names `Aegis`, `ErrorHandlerSpec`, `TimeoutPolicy`, `StateDelta`, `NodeError`, `NodeErrorSource`, `TimeoutKind`, `NodeId` and `Transience`, so DR-1, DR-2, DR-8 and DR-9 need no direct core-crate dependency (SURFACE-01, D-01, D-02).
- Seeded profiles for the current model range: 51 models gain a dated `SeededProfile` row from the operator's live probe of 2026-10-20, among them `claude-opus-4-8` and `deepseek-v4-pro`. Not seeded: the four OpenAI pro-tier ids, `gemini-2.5-*` and the rate-limited or struck ids; `grok-4.7` is seeded under a recorded exception (its range stops at 1.99) (SURFACE-06, D-14, D-15).
- Behaviour for a seeded model (MIGRATION.md section 10.8): an explicit parameter its profile does not admit, or a `max_tokens` above its seeded maximum output, is refused at build; `paladin.unprofiled_model` is no longer stamped; a direct `new` defaults a seeded reasoning model to 300 s; `AnthropicConfig::new` still sends `max_tokens` 4,096; `Commissary::for_model` rations against its seeded window; the OpenAI `max_completion_tokens` key is now also measured on the 17 new OpenAI ids (ADR-0061).
- The consumer-surface muster, `tests/consumer_surface_muster.rs`, pins the surfaces a downstream consumer builds and matches; it runs in CI as the `consumer-surface` job (`Consumer-Surface Muster`), which fails if it ran no test (SURFACE-03, D-09, D-10, D-11).

**Phase 50 — Provider Parity & Configuration-Driven Model Swap**

- The bill of a billed-but-failed call rides on the error: `paladin_ports::output::llm_port::BilledUsage { model, usage, cost }` (`#[non_exhaustive]`), the constructors `LlmError::empty_completion(detail)` and `LlmError::refusal(provider, model, detail)`, and `LlmError::with_billed_usage(billed)` and `LlmError::billed_usage()`; the variant shape change is under Breaking Changes (G-50-5a, PARITY-05; plans 50-25, 50-26).
- Attempt spend scope: a Battalion attempt is charged for every call it made, however it ends; a failed or timed-out attempt's `NodeFinished` carries that spend, the superstep settle charges it once per attempt, and a successful Paladin attempt is never double counted. Additive (G-50-5a remainder (b), PARITY-05; plan 50-29).
- Hopped-past fallback bills are settled with the call: when a `FallbackLlmAdapter` hops past an error the vendor billed (a `Refusal` under `hop_on_refusal(true)`), `PricingLlmAdapter` prices the hop's `BilledUsage` against the hop's own model and the call settles in ONE ledger row under the existing `(run_id, ordinal, 1)` key with a per-model `model_breakdown` (ADR-0053 section 4); a chain that runs out (`AllProvidersFailed`) settles every billed hop the same way. Plan 50-32 adds `HoppedBills::install_pricer` and `HoppedBills::count_and_take` (G-50-5a remainder (a), PARITY-05, PARITY-06; plans 50-30, 50-32).
- Usage reconciliation: the five OpenAI-compatible presets parse the vendor's own `total_tokens`, compare it with the mapped `prompt_tokens + completion_tokens` and check reasoning against `completion_tokens` and cache reads plus writes against `prompt_tokens`; a finding is never repaired, only logged once per adapter instance per (model, check) and recorded under `paladin.usage_unreconciled` (`USAGE_UNRECONCILED_METADATA_KEY`), token counts only; plan 50-23 extended it to the four bespoke adapters (G-50-5a; plan 50-21).
- Per-model parameter support (PARITY-02; plan 50-02; ADR-0061, amends ADR-0004): `paladin-ports` gains `ModelProfile`, `ParamSupport`, `StopSupport` and `SamplingParam`, and the defaulted `LlmPort::model_profile(&self, model: &str) -> Option<ModelProfile>` returning `None`, so every existing implementor compiles unchanged. `ParamSupport::admits` is the single admission rule (no clamping, `NaN` never admitted); `PricingLlmAdapter`, `CadenceLlmAdapter` and `FallbackLlmAdapter` forward `model_profile`. Additive only.
- Wire-time sampling filter (PARITY-02, PARITY-04, PARITY-05; plan 50-03; ADR-0061): `sampling::apply` is the one filter every request builder calls; a set parameter reaches the wire only when the model's `ModelProfile` admits it, and any other set value is omitted, never clamped, defaulted or swapped. Every omission is visible: one `warn!` per adapter instance per (model, parameter) and `paladin.params_omitted` on the buffered `LlmResponse`.
- Two more metadata keys and the model registry core: `paladin.response_format_adjusted` (`json_object` or `omitted`) records a `response_format` the profile could not honour, and `paladin.unprofiled_model` records a model with neither a seeded entry nor an override (never a refusal); `registry::ModelOverride` (`deny_unknown_fields`) is the per-model operator statement, laid over the seeded entry field by field. Owner reading R-1 (option-b, plan 50-18) carried the keys onto the stream's terminal chunk.
- The dated per-model registry is seeded from a live probe (PARITY-04; plan 50-06; D-05/D-08): `paladin-llm` gains one dated table per vendor (Anthropic, OpenAI, DeepSeek, Kimi, Qwen, Grok, Gemini, Ollama), every value tracing to the operator's live seed probe of 2026-10-15; a listed model gets its measured facts and its `verified_on` date, and any other model runs on the adapter-wide fallback, visibly unprofiled. Ollama's table is empty because the probe skipped it. New public constants `ANTHROPIC_DEFAULT_MODEL` and `DEEPSEEK_DEFAULT_MODEL`.
- The Commissary and the HistoryTrimmer ration against the model's own window (PARITY-04; plan 50-07; ADR-0061, D-05): paladin_llm::window::effective_capabilities returns the port's `ProviderCapabilities` with `max_context_tokens` replaced by the model profile's `context_window` when it has one, and `Commissary::for_model(port, model, counter, plan)` builds a Commissary over it, so `kimi-k3` is rationed against its seeded 1,048,576-token window instead of the adapter-wide 262,144. The `HistoryTrimmer` resolves its limit the same way; `Commissary::new` and `Commissary::from_port` are unchanged.
- Configuration knobs and config-driven construction (PARITY-03; plans 50-08, 50-09, 50-10; D-12, D-13, D-14, D-00f): each of the nine adapter configs carries `max_tokens`, `max_retries`, `context_window` and `model_overrides` with `#[must_use]` builders; an invalid override or a window below a model's maximum output fails adapter construction naming the provider and model; configs that hold a key (all but `OllamaConfig`) print it as `<redacted>` from `Debug`. `LlmProviderFactory::create_from_config(&LlmConfig, provider, model)` builds any of the nine adapters from its `llm.<provider>` block (new optional keys `max_tokens`, `context_window` and `models.<model-id>`); each input comes from the most specific statement that sets it (per-agent model, block, legacy environment variables, compiled default), and an environment variable never overrides a value written in the block. `api_key` may be empty or an exact `${NAME}` placeholder; an unset placeholder variable is a construction error, never sent to the vendor, and every error names the provider, the model and the variable tried, never a key value; a malformed model id is refused before any adapter is built.
- The facade exports all nine adapter/config pairs and the `llm:` config types (PARITY-03; plan 50-10; D-14, D-00f): `paladin` re-exports the Kimi, Qwen, Grok, Gemini, Ollama and OpenAI-compatible adapter/config pairs behind their `llm-*` features, and `LlmConfig`, `LlmProviderConfig` and `ModelOverride` unconditionally; ADR-0046's default features are unchanged (`llm-openai`, `llm-anthropic`, `llm-deepseek`). `FacadeProvisioner::with_llm_config` carries the operator's `llm:` section to runtime-provisioned agents.
- Typed reasoning text and a constructor for `LlmResponse` (PARITY-05; plan 50-11; D-11): `StreamingResponse` gains `reasoning: Option<String>` (additive: `#[non_exhaustive]`) and the chainable `StreamingResponse::with_reasoning`; `LlmResponse` gains `LlmResponse::new(request_id, model, content, finish_reason, usage)`, leaving the other fields neutral, and the chainable `LlmResponse::with_reasoning`. Both store `None` for text that is empty after trimming; reasoning is a typed field, never `metadata`.
- `LlmError::Refusal` (PARITY-05; plan 50-12; D-09, D-11, D-11a): `LlmError` gains `Refusal { provider, model, detail }`, a vendor's own refusal: permanent (never retried), distinct from a `ContentFilter` finish and from an empty answer; `detail` is the vendor text with credentials removed first and then bounded to 512 characters. The Kimi, Qwen, Grok, Ollama and OpenAI-compatible presets and OpenAI report it.
- Reasoning and cache-write tokens: the compat presets and DeepSeek fill `LlmResponse.reasoning` and each streamed `StreamingResponse.reasoning` from `reasoning_content`, and the compat presets map `prompt_tokens_details.cache_write_tokens` into `TokenUsage.cache_write_tokens`. `MIGRATION.md` 10.1 M-B-16.
- A fallback chain can send each hop its own model (PARITY-06; plan 50-14; D-15, D-10, D-00h): `FallbackStep { port, model }` and `FallbackLlmAdapter::from_steps(Vec<FallbackStep>)` build a chain whose every hop is sent its own model, on `generate` and `generate_stream`, and that model is what the hop is paced under, so a 429 on hop 1 gates `(hop-1 provider, hop-1 model)` only. `FallbackLlmAdapter::new` is unchanged. Every served response records the serving hop's model under `paladin.served_model` beside `paladin.served_by`.
- `FallbackLlmAdapter::hop_on_refusal(bool)` (default `false`) is the explicit opt-in to trying the next step when a hop answers `LlmError::Refusal`; every other permanent error still stops the chain. `FallbackChainError::EmptyStepModel { index }` rejects an empty step model at construction.
- `agent_runtime.model_fallback.steps` (PARITY-06; plan 50-14; D-15): the configuration path sends each fallback hop its own model too, `steps: [{provider, model}]` resolved through `LlmProviderFactory::create_from_config` against the new `AgentRuntimeDeps.llm_config` and built with `ModelFallbackMiddleware::from_steps` / `paced_steps` (names only, never a credential). It is mutually exclusive with `providers` (a validation error naming both keys); a `providers`-only configuration builds as before. `MIGRATION.md` 10.5.
- `PaladinResult.run_metadata` carries the run's `paladin.*` visibility keys (PARITY-02; plan 50-18; ADR-0061 (h), owner reading R-1 = `option-b`): the keys every model call stamped (`paladin.params_omitted`, `paladin.unprofiled_model`, `paladin.response_format_adjusted`, `paladin.served_model`), so an omitted `auto_temperature`, an unprofiled model or a fallback hop is visible on the result without scraping logs. A key without the `paladin.` prefix is never copied; an empty map is absent from the serialised JSON, so a payload written before this field existed is byte-identical; `paladin-web`'s `ExecuteResponse` is not extended.
- Streamed calls carry the same visibility keys on their terminal chunk (PARITY-02; plan 50-18; ADR-0061 (h), owner reading R-1 = `option-b`): `StreamingResponse` gains `metadata: HashMap<String, String>` (additive: `#[non_exhaustive]`; empty and then absent from the serialised JSON). The compat engine, OpenAI, DeepSeek, Anthropic and Gemini stamp the keys their buffered path stamps (`paladin.params_omitted`, `paladin.unprofiled_model`, `paladin.response_format_adjusted`) on the terminal chunk only; an `Err` terminal item (refusal, empty completion) carries none, and a `FallbackLlmAdapter` stream names the serving hop with `paladin.served_by` and `paladin.served_model`.
- `ChunkMetadata` gains `run_metadata: BTreeMap<String, String>` and `ChunkMetadata::with_run_metadata`, populated by the same merge rule as `PaladinResult.run_metadata`; the SSE `done` event of `paladin-web` is not extended.
- The Switching providers page, its drift test, the widened live smoke and the 17-case conformance suite (PARITY-07, PARITY-01, PARITY-08; plans 50-01, 50-04, 50-15, 50-16): `docs/src/user-guides/switching-providers.md` explains the configuration-only swap, the library path, the ADR-0061 parameter policy, the window precedence, the 300 s reasoning default and fallback chains, with per-provider tables for all nine providers; the registry test `switching_providers_page_lists_every_seeded_model` fails when the page and the seeded tables disagree. `tests/provider_swap_matrix.rs` runs one agent definition against all nine providers built from an `llm.<provider>` block (50 cases, none ignored); the shared conformance suite grew from ten to seventeen cases and now measures all nine adapters, Anthropic included.
- The `live_vendor_smoke` example covers all nine providers, credential-gated (`SKIPPED` for an absent credential, never a pass), with `--probe`, `--models` and `--dry-run`. Test and example surface only; no public API change.

**Phase 49 — Downstream Adoption of v0.10.1**

- Consumer-surface muster and library-consumer upgrade note (ADOPT-04, ADOPT-05; plans 49-01, 49-02): `tests/consumer_surface_muster.rs`, a compile-only integration test (`[[test]] consumer_surface_muster`, `required-features = ["llm-anthropic", "llm-deepseek"]`), pins every path, signature, struct shape and trait the downstream consumer takes from Paladin; `make check-consumer-surface` runs it and is not part of `check-gates`. MIGRATION.md section 10.8 gains `### Library consumers: v0.10.1 → v0.11.0` with an eleven-item break list, each item pointing at its existing §10.2 row; no library API, §10.2 row or allowlist entry changes.

**Phase 43 — Rate Pacing**

- The Cadence (PACE-02; plan 43-01): a new `CadencePort` output port (`paladin-ports`), the in-process `InMemoryCadence` (`paladin-storage`) and the `CadenceLlmAdapter` decorator (`paladin-llm`), composed as `Pricing(Cadence(provider))` on every agent the server builds from configuration or provisions at runtime. A provider 429 gates later calls to that provider and model for an exponential back-off with full jitter (500 ms to 30 s); the decorator never retries. On by default, configured under `treasurer.cadence` (`enabled: false` restores the previous behaviour); the OpenAI adapter now surfaces its first 429 instead of retrying it inside its own loop.
- Plans 43-05 and 43-06: streaming calls (`generate_stream`) are paced exactly like buffered ones; the callers one gate releases are spread by up to `min(wait / 10, 1 s)`, never below a provider's explicit delay; `InMemoryCadence` holds at most `DEFAULT_KEY_CAPACITY` (4096) keys; `paladin_storage::cadence::contract_tests` holds every adapter to the same rules; `rand` is now a required dependency of `paladin-llm`. Fallback chains pace first and hop last: `FallbackLlmAdapter::with_cadence` wraps every hop in the Cadence decorator, and a 429 on a hop is retried on the same provider after its gate for up to `treasurer.cadence.fallback_pace_budget_secs` (default 60) before the chain hops; a 5xx, timeout or network error still hops at once. `ModelFallbackMiddleware::paced` builds a paced chain and `AgentRuntimeDeps.cadence` paces every config-built `model_fallback` chain; set it to `None` to opt out.
- Plans 43-07 and 43-08, fleet-wide pacing through Redis (PACE-03, PACE-05): `RedisCadence` and `RedisCadenceConfig` in `paladin-storage`, behind the new `redis-cadence` Cargo feature (also a `paladin-ai` passthrough, in neither `default` nor `full`); a 429 recorded by one worker gates every worker on the same Redis server for that provider and model. One atomic Lua script per operation on the Redis server's own clock; the URL's password is redacted in `Debug` and in every error; every key carries a TTL; the CI job `redis-cadence-integration` fails if it was skipped. `ResilientCadence` makes a Redis outage a degradation, never a failure: it serves from the shared backend while it answers and, on the first error or timeout, from an in-process fallback built with `InMemoryCadence::with_multiplier` (delays multiplied, default 2.0), warns once per outage and probes the backend at most every `DEFAULT_PROBE_INTERVAL` (5 s).
- Plan 43-09, the operator surface (PACE-02, PACE-03, PACE-05): `treasurer.cadence.backend` accepts `{ redis: { url_env: NAME } }`, naming the environment variable that holds the Redis URL (validated at boot; the URL itself is never stored, logged or serialised); on a binary built without `redis-cadence` that backend is a boot error naming the feature. Seven scalar keys gain `APP_TREASURER_CADENCE_*` environment overrides. The run engine's own port is paced, and `paladin-server` builds one wiring shared by the resident agents, the runtime provisioner and the run engine (new: `build_agent_registry_with_cadence`, `paladin_port_from_settings_with_cadence`, `build_run_api_with_cadence`, `FacadeProvisioner::with_cadence`; the existing entry points keep their signatures and stay paced).
- Plans 43-10 to 43-12, stampede lock (PACE-04): `CadencePort` gains `try_lock` and `unlock` with `LockKey` and `FencingToken` (tokens increase strictly per key; `Distributed` from Redis, `Local` from one process; never compared); `ResilientCadence` fails the lock open onto the in-process lock during an outage. `NodeCachePort` gains the defaulted `put_fenced` and `RedisNodeCache` overrides it so a stale lock holder's late write cannot overwrite a newer entry; `WarEngine::with_cadence(port, lock_ttl)` puts the lock around the node cache's miss-to-store window so concurrent identical cache misses execute a cache-policy node once, and a lock error, an elapsed `lock_ttl` or a cancelled run never fails a node. Plan 43-12 records every provider header name and error code the parser depends on against the provider's own documentation, and ADR-0058 (`.planning/decisions/0058-rate-pacing-cadence.md`) records the design; the `RateLimitExceeded` examples in the provider contribution guides now show the real struct variant.
- Known limitations of pacing, which is reactive and bounded, not a guarantee a provider never refuses a call: (1) the Redis namespace is the fixed `paladin:cadence`, with no key for it in `treasurer.cadence`, so two independent fleets on one Redis server share pacing state; (2) during a Redis outage a worker paces from its own `429`s only, with delays multiplied by `degraded_multiplier`, a gate written to Redis before the outage is invisible until recovery, and recovery is detected within one probe interval (5 s); (3) Gemini's body-level `RetryInfo` retry delay is not parsed (`Retry-After` when present, the back-off estimate otherwise); (4) CLI one-shot commands are not paced; (5) a `FallbackLlmAdapter` built by hand and never given `with_cadence` keeps hopping immediately on a 429; (6) the stampede lock is not renewed: `lock_ttl_secs` must exceed the p99 node duration including retries, and the server attaches no node cache today, so it attaches no lock.
- Provider retry delay on a 429 (PACE-01, PACE-02; plan 43-02): `LlmError::RateLimitExceeded` carries the provider's own retry delay and a rate-limit header snapshot, read through `LlmError::retry_after()` and `LlmError::rate_limit_hints()`; the new `RateLimitHints`, `RateLimitDimension`, `RateLimitDimensionKind` and `RetryDelaySource` types (`paladin-ports`) hold parsed numbers and durations only, never a raw header string. A delay is never guessed. The Cadence honours an explicit delay as a minimum and surfaces a delay beyond `treasurer.cadence.max_wait_secs` immediately as a typed `RateLimitExceeded` instead of holding a worker (D-06). The 429 `Display` text and its `Transient` classification are unchanged.
- Provider rate-limit headers on a 429 (PACE-01; plan 43-03): a shared parser, `paladin_llm::rate_limit_headers`, turns a 429's headers into the `RateLimitHints` (`Retry-After` in delta-seconds or HTTP-date form, `retry-after-ms`, OpenAI's `x-ratelimit-*`, Anthropic's `anthropic-ratelimit-*`); the OpenAI and Anthropic adapters read them on the buffered and streaming paths. Parsing is panic-free, every delay is clamped to 24 hours and no raw header value reaches an error or a log line; `map_http_status_with_hints` carries the hints (`map_http_status` is unchanged); `httpdate` is now a direct dependency of `paladin-llm`.

**Phase 42 — Mid-Run Halt & SSE Terminal Status**

- Mid-run allowance halts on the engine path (ALLOW-03; plan 42-02, ADR-0057): `WarEngine` consults a new `SpendGuard` output port (`paladin-ports`) at every superstep boundary, and the `Treasurer` answers through the same ceiling evaluation admission uses, so an allowance exhausted in flight halts the run at its next boundary with its last checkpoint kept: recorded `halted`, no error, a `WaypointStatus::Halted` Waypoint, no node of that superstep runs. Overshoot is at most one top-level superstep's spend, including any nested `Battalion` run.
- `RunOutcome::Halted` carries a typed `HaltCause` (caller cancel, in-process token, or `Spend(HaltReason)`); `RunWorkerPool::with_treasurer` attaches the guard per run for every run that records a submitter. New public surface: `SpendGuard`, `SpendDecision`, `NeverHalts`, `HaltReason`, `WarEngine::with_spend_guard`, `Treasurer::spend_guard` and `TreasurerSpendGuard`; see `MIGRATION.md` §10.2.
- Persisted halt reason (plan 42-03): migration `013_add_run_halt_reason.sql` (both backends) adds one nullable `runs.halt_reason` column (`NULL` for every legacy row); a spend-halted run's `GET /v1/runs/{id}` and `GET /v1/runs` rows carry `halt_reason` (the halted ceiling's figures, the same keys as the `429 allowance_exhausted` `details`, or `{"reason":"ledger_unavailable"}`) and `final_waypoint_id`, with `error` still `null`; the `halted` run webhook gains the same optional `halt_reason` key, other events and the signature unchanged.
- SSE terminal status names the halt reason (plan 42-05): `TraceEvent::RunFinished` gains `halt_reason: Option<HaltReason>` (skipped when `None`; stored `run_traces` rows without it read back as `None`); the `done` event of `GET /v1/runs/{id}/stream` for a spend-halted run carries `halt_reason` on the live, degraded and replay paths; a ledger-unavailable halt is a `done` with `{"reason":"ledger_unavailable"}`, never an `error`. See `MIGRATION.md` §10.2 and §10.6.
- Resumable by fork (plan 42-04): a halted run resumes by forking from its `final_waypoint_id` (`POST /v1/threads/{id}/fork`); the fork re-runs admission, so it is refused `429 allowance_exhausted` with `Retry-After` while the window is exhausted and, once it resets, continues from the Halted Waypoint without re-running a completed superstep. No new public API.
- A halt rung for the operator notice path (plan 42-10): migration `014_add_treasury_notice_kind.sql` (both backends) adds `treasury_notices.notice_kind` (`'warning'` or `'halt'`, default `'warning'`, so every legacy row stays a warning); a second halt notice for the same identity is `AlreadyRecorded`. `NoticeKind` is new, and `NoticeRecord` and `AllowanceNotice` gain a `kind` field (a struct literal must add `kind: NoticeKind::Warning`). `RunEventKind` gains `AllowanceHalted` (`allowance_halted`), an operator-only event signed with the operator notice secret like `allowance_warning`; callers cannot subscribe to it. See `MIGRATION.md` §10.2 and §10.4.
- Mid-run allowance notices (plan 42-11): a run that crosses `warn_at` warns at its first superstep boundary past the threshold (one `allowance_warning` trace event and one operator delivery, once per window), and a spend halt sends the operator one `allowance_halted` delivery per scope, limit, window and ceiling; a `ledger_unavailable` halt notifies nobody, and claims never change the guard's decision. Enable on every replica before relying on it: an older build cannot parse `allowance_halted`. See `MIGRATION.md` §10.6.
- The halt reason in the heralds and a vocabulary guard (plan 42-12): a Treasurer-halted run renders one halt line in the markdown, JSON and table heralds (for a ledger outage, `⛔ halted: allowance could not be evaluated (ledger unavailable)`); it names the scope kind, the figures and the window end, never a tenant id, a key name or a key value. `tests/treasurer_vocabulary_guard.rs` keeps `Treasurer` a framework-only word (ALLOW-05, ADR-0050). The three known windows the Phase 42 entry leaves open are under Known limitations.
- A per-run token budget derived from the remaining allowance (ALLOW-05; plan 42-07, ADR-0057): the `Treasurer` turns what is left of a principal's tightest allowance ceiling into a token count for the agent loop (`floor(remaining * 1_000_000 / dearest price)`, computed in `i128` and saturated to `u32`; `Treasurer::with_pricing`, `Treasurer::derive_budget`, the new defaulted `AllowanceAdmissionPort::admit_for_model`). A free model gets no budget, a zero figure is refused like an exhausted allowance, and a principal with a ceiling calling a model with no price row is refused with the new `AdmissionError::ModelUnpriced`.
- The one existing `TokenBudget` cutoff enforces the tighter of the operator's figure and the derived one; when the allowance binds, including a tie, the run ends with the new `StopReason::AllowanceHalted` (stop reason `allowance_halted`; neither successful nor a failure) after the response that crossed it, keeping that response and the truncation notice. `ModelCallLimit`, `ToolCallLimit` and the Commissary are unchanged. See `MIGRATION.md` §10.2.
- The HTTP agent routes stop on the allowance (plan 42-08): `POST /v1/agents/{id}/execute`, `execute/stream` and `jobs` admit with the agent's model and hand the derived budget to the run; a call whose derived budget is crossed answers `200` with `stop_reason: "allowance_halted"` and a `halt_reason` object (`ExecuteResponse.halt_reason`), keeping the partial output. A true streamed `execute/stream` call is one provider call and is not cut mid-flight; its `done` stays `{ "done": true, "usage" }` byte for byte unless the final chunk's `total_tokens` strictly exceeds the derived figure.
- Plan 42-08 also refuses, on all three routes and before the agent runs, a principal with an allowance ceiling calling an agent whose model has no `treasurer.pricing` row (`422 model_unpriced`, `ApiError::model_unpriced`), and a derived budget of zero (`429 allowance_exhausted`). The frozen v0.9 golden gate carries a fourth sanctioned exception for the two additive wire changes, and `openapi.json` is regenerated; see `MIGRATION.md` §10.2 and §10.6.
- Agent-kind runs stop on the allowance (plan 42-09): a run of an agent-kind assistant (`Runnable::Agent`) is bounded by the caller's allowance. `POST /v1/runs` admits it with the agent's model, so an unpriced model under a ceiling answers `422 model_unpriced` (the new `RunSubmissionError::ModelUnpriced { model }`) and an allowance too small for one token answers `429 allowance_exhausted`, before any run row.
- Agent-kind runs end after the response that crosses the derived budget, recorded `halted` (it was `completed`, unbounded, before) with `error: null` and the partial output kept; a zero or exhausted figure at dispatch, or an unreadable ledger (`ledger_unavailable`), records the same halt without calling the model; a model that lost its price row records `failed` naming the model. Agent-kind runs have no checkpoint: resume by a fresh `POST /v1/runs` (recorded in `.planning/WINDOWS.md`).

**Phase 41 — Admission-Time Allowance Enforcement**

- Facade re-export of the allowance module (plan 41-09, D-20): the `paladin` facade re-exports `paladin::core::platform::container::allowance`, so a facade user needs no direct `paladin-core` dependency; ADR-0056 records the admission model.
- Per-API-key rolling-window allowances, refused at admission (ALLOW-01, ALLOW-02; plan 41-01): a `treasurer.allowance.api_keys.<name>: { period, amount }` config subtree (`period` as `<integer><m|h|d>` from `1m` to `366d`; omitted, it is inert) is checked by the new `Treasurer` service (`AllowanceAdmissionPort`, `paladin-ports`) against the new defaulted `TreasuryLedgerPort::balance` read.
- An exhausted caller is refused by `POST /v1/runs` with `429 allowance_exhausted` (`error.details`: `scope`, `kind`, `balance`, `ceiling`, `window_start`, `window_end`) and a `Retry-After` from the ledger's own clock, before any run is persisted; a request with no principal, or a principal with no allowance entry, is never gated. Windows are tumbling and aligned to the UTC epoch, so a tenant can spend up to twice an allowance across one boundary, by design. New public surface: `RunSubmissionService::with_treasurer`, `RunSubmissionError::AllowanceExhausted`, `ApiError::allowance_exhausted`; see `MIGRATION.md` §10.2 and §10.6.
- Plan 41-03 completes the operator grammar: `treasurer.allowance` also takes `tenants.<id>` entries, an optional `lifetime` cap, `warn_at` (default `80`) and an optional operator `webhook { url, secret }` target (the secret is redacted from `Debug` and `Serialize`; supply it with `APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET`, since a `${VAR}` placeholder in YAML is not expanded). `paladin-server` refuses to boot, naming the path, when an allowance entry is set while `run_store.backend` is `disabled` or names an API key or tenant the authentication configuration does not know.
- Plan 41-04 closes the coverage: the same admission check also gates `POST /v1/threads/{id}/fork` and the three HTTP agent routes that start spend (`POST /v1/agents/{id}/execute`, `/execute/stream` and `/jobs`); an `Admin` principal is bound like any other, and a failing allowance check answers `500` and runs nothing. The `429` is published in `crates/paladin-web/openapi.json`, and the frozen v0.9 golden gate carries a third sanctioned exception for it.
- Plan 41-05, schedule-fired runs: `POST /v1/schedules` records the creating principal's tenant id and API key name (migration `010`), every fired run is attributed to that creator, and a tick whose creator's allowance is exhausted is skipped (`SkipReason::AllowanceExhausted`, counted in `skipped_ticks`). A schedule created before this release has no recorded creator and keeps firing unattributed and ungated.
- Plans 41-06 and 41-07, warn notices: a balance that reaches `warn_at` percent of a ceiling on an admitted request claims one durable notice per scope, limit, window and ceiling (new `treasury_notices` table, migration `011`; new `TreasuryNoticePort`; `Treasurer::with_notices`), enforced by the store so it holds across replicas; raising a ceiling re-arms it, and a notice-store failure never blocks or fails the run. Each won notice becomes exactly one `TraceEvent::AllowanceWarning` (never a tenant id or key name) on the admitted run's own trace stream, emitted on its first dispatch before `RunStarted`, and the heralds render one allowance line. Upgrade every replica before setting `warn_at`: an older build reads the new `run_traces` record kind as unknown. Migration `012` adds a tenant-wide `treasury_ledger (tenant_id, attributed_at)` index.
- Plan 41-08, operator webhook: with `treasurer.allowance.webhook` configured, every notice an admission wins is delivered once to the operator URL through the durable webhook queue with the new `RunEventKind::AllowanceWarning` (`RunEventKind` is now `#[non_exhaustive]`), signed `X-Paladin-Signature: sha256=<hex>` with the operator secret (held on the delivery service, never on the row) and carrying `X-Paladin-Event: allowance_warning`. The twelve-key payload never carries run input, a key value or a secret; a caller cannot subscribe a webhook to `allowance_warning`; `paladin-server` SSRF-checks the URL at boot (a private target needs `webhooks.allow_private: true`).
- **Enable the webhook only after every replica runs this build:** an older replica rejects the unknown `allowance_warning` row for its whole delivery batch. Omitting `webhook` disables only this leg.

**Phase 38 — Design Seams & Pricing/Cost Producer**

- Operator-configured treasurer price table, wired into both production run paths (PRICE-01, PRICE-03; plan 38-03): a per-model price table as decimal strings per 1M tokens under `treasurer.pricing`, validated at boot with a path-precise error naming the offending model and axis by a hand-rolled exact-integer parser (no `rust_decimal`, no new dependency) that rejects negative, malformed, too-fine (>9 decimal places) and overflowing prices. Omitting the section changes nothing (an empty table in `"USD"`); only `treasurer.currency` has an env override (`APP_TREASURER_CURRENCY`). `build_agent_registry`, `FacadeProvisioner` and `paladin_port_from_settings` wrap their resolved `LlmPort` with `paladin_llm::pricing::with_pricing` before any call. Purely additive.
- Treasurer cost arithmetic and the streamed cost producer (PRICE-02, PRICE-03; plan 38-02): `Cost` (`i64` nano-unit amount plus a validated `CurrencyCode`), `PriceRow`/`PriceTable`, the pure `cost_of_call` and `CostTally` (unpriced poisons the run total, never a partial sum); every intermediate product is computed in `i128`, rounded half-up once per call and saturates into `i64`, with no floating point. `PricingLlmAdapter` prices a streamed call's terminal chunk from its own usage, with a warn-once log line per unpriced model; `StreamingResponse` and `ChunkMetadata` gain an additive `Option<Cost>` field (both `#[non_exhaustive]`), and `MarkdownHerald::finalize_stream` renders `0.0450 USD` instead of a hard-coded `$` prefix. Purely additive.
- ADR-0052 and ADR-0053 (PRICE-02, PRICE-03; plan 38-01): metering lives in the `PricingLlmAdapter` decorator at the `LlmPort` boundary on both run paths, with the halt raised at the `WarEngine` superstep boundary and the agent loop's existing `TokenBudget` cutoff; the treasury ledger is append-only with the balance derived on read, `reserve`/`settle`/`release` row kinds and a `(run_id, superstep, attempt)` settlement idempotency key.
- Cost priced on the non-streaming `LlmPort::generate` path (PRICE-03; plan 38-04): `LlmResponse` gains an additive `cost: Option<Cost>` field after `usage`; `PricingLlmAdapter::generate` prices each response from its own served model and usage, surviving a `FallbackLlmAdapter` hop to a differently-named model (D-08).
- JSON and table heralds render cost and currency (PRICE-03; plan 38-05): `JsonHerald::finalize_stream` emits a `currency` field beside `cost_estimate` (`null` for both when unpriced); `TableHerald::finalize_stream` renders the run's real `ExecutionMetadata` in place of four hard-coded placeholder rows.
- Cost carried on the trace stream and summed per run, on both run paths (PRICE-03; plans 38-06, 38-07, 38-08): `TraceEvent::NodeFinished`/`RunFinished` and `PaladinResult` gain additive `cost: Option<Cost>` fields; `TraceDispatcher::total_cost()` folds every priced node synchronously inside `emit()` under the `CostTally` rule (one unpriced call poisons the run total, never a partial sum), so `RunFinished.cost` is a real end-to-end figure on both paths, never a fabricated zero. `ExecutionMetadata::from_run_finished(record, model_used)` and the new `HeraldTraceSink` hand a real `ExecutionMetadata` to an operator-configured `Herald`'s `finalize_stream` on every engine run, via `RunWorkerPool::with_herald` and `settings.herald`. See `MIGRATION.md` §10.2.

**Phase 39 — Spend Ledger**

- `TreasuryLedgerPort`, the durable spend ledger on three adapters behind one contract suite (LEDGR-01; plans 39-01, 39-02, 39-03): `paladin-ports::output::treasury_ledger_port` adds `TreasuryLedgerPort` (`reserve`/`settle`/`release`/`spend`/`store_now`) and `TreasuryLedgerError`; `InMemoryTreasuryLedger`, `SqliteTreasuryLedger` and `PostgresTreasuryLedger` (`paladin-storage::treasury`) all pass one shared contract suite unmodified, including 16 concurrent reserves against a ceiling of 15 admitting exactly 15 and refusing 1 (LEDGR-02).
- Migration `007_create_treasury_ledger_table` is append-only, with `i64` nano-unit amounts with an ISO 4217 currency code, a partial unique settlement index on the settlement key (LEDGR-03) and a `model_breakdown` column (D-02). Production writers stamp the documented `LedgerScope::unattributed()` sentinel scope until Phase 40 replaces its source (D-01).
- Race-proof `reserve` and idempotent `settle`/`release`, serialized per scope (LEDGR-02, LEDGR-03; plans 39-02, 39-03): SQLite opens each reserving transaction with BEGIN IMMEDIATE; Postgres takes a transaction-scoped advisory lock keyed on the scope; the in-memory adapter holds one `tokio::sync::Mutex`; all three admit a hold only when `balance + hold <= ceiling`, refusing with a typed `TreasuryLedgerError::Refused { balance, hold, ceiling }`. A duplicate settlement key is a success (`SettleOutcome::AlreadySettled`), never an error.
- `paladin-cli treasury spend`, queryable spend with no server (LEDGR-04; plan 39-01): a new `treasury` subcommand group reads the configured `RunStoreConfig` store directly (`--since`/`--until`, `--format table|json`); amounts print as four decimals plus the currency code (`0.0450 USD`), and a window spanning two currencies prints one row per currency, never combined.
- Production settle-only writers fill the ledger on both run paths (LEDGR-03, LEDGR-04; plans 39-04, 39-05, 39-07): `WarEngine::with_treasury_ledger(ledger, SettlementContext)` settles exactly one aggregated row per superstep attempt, awaited at the superstep boundary, including nested Battalion child runs and Aegis-retried nodes (only the eventual successful attempt contributes); `PaladinExecutionService::with_treasury_ledger` and the new `AgentLoopSettlement` enum (`EveryCall`/`PlatformRunsOnly`) settle every priced agent-loop model call exactly once, and `PlatformRunsOnly` keeps the run engine's shared agent service from double-charging a node the engine already settled. A ledger failure is logged and never fails, retries or halts a run (the ledger is observational until Phase 41).
- `RunScope::with_run_id` and the production ledger composition points (LEDGR-04; plans 39-05, 39-07): `RunScope` gains a run id and a with_run_id builder; `build_agent_registry_with_ledger`, `FacadeProvisioner::with_treasury_ledger`/`paladin_port_from_settings_with_ledger` and `build_treasury_ledger(&RunStoreConfig)` are the production installation points; the existing ledger-less functions keep their signatures.

**Phase 40 — Tenant Identity & Run-Read Scoping**

- Tenant identity (TENANT-01; plans 40-01, 40-03; ADR-0054): `Principal` (`paladin-web`) gains a required `tenant_id: TenantId`, looked up from operator configuration inside `authenticate()` and nowhere else; no request header, query parameter or body field can name a tenant. The key-to-tenant mapping is `http.auth.api_keys[].tenant` (required on every key) and `http.auth.bearer_token.tenant` (required when bearer auth is enabled); `AuthConfig::validate` checks both at boot and also rejects an empty key value, an invalid or duplicate key `name` and a duplicate key value, never printing a secret. There is no implicit default tenant. See `MIGRATION.md` §10.2, §10.5 and §10.8 step 3.
- Run attribution (TENANT-02; plans 40-01, 40-02, 40-04, 40-05): every run records the submitting tenant and API key (nullable `runs.tenant_id`/`runs.api_key_id` columns, migration `008`, `RUN_SCHEMA_VERSION` unchanged), surfaced by `GET /runs/{run_id}` and `GET /runs` as `RunResponse.submitted_by` (`null` for an unattributed run; never the key value, never the role). Ledger settlements carry the same tenant and API key (`LedgerScope::from_attribution`), and the HTTP agent-execute routes settle under the calling principal through the new defaulted `PaladinExecutorPort::execute_scoped` and `StreamingExecutorPort::execute_stream_scoped` (every existing implementor compiles unchanged). The Phase 39 `unattributed` sentinel is written only where no principal exists (schedule-fired runs, same-process embedders).
- Tenant-scoped run reads with an Admin bypass (PLAT-07; plans 40-01, 40-02, 40-05; ADR-0054): `RunReadScope { All, Tenant(TenantId) }` is the one visibility rule: a principal sees a run iff the run's recorded tenant is its own, or its role is `Admin` (an unattributed run is visible to Admin only). It applies inside every `RunRepositoryPort::list` adapter, and `load_visible_run` gates every `/runs/{run_id}*` route. Another tenant's run answers the byte-identical `404 unknown run` a missing run does, never `403`. Closes `WINDOWS.md` row 32 (WR-03).

**Phase 45 — RustFS Swap & Platform/Observability Deviations**

- The `AdvancedFileStoragePort` multipart trio is implemented on `MinioAdapter` behind an opaque, self-describing upload-id token re-validated on every decode, and the `FileStoragePort` contract suite gains multipart, ETag and exercised-presigned-URL cases, taking it to 11 cases (STORE-02; plan 45-01).

### Changed

**Phase 46 — Docs Currency & Hygiene**

- A Commander running a Maneuver warns when `aegis.on_error` or `aegis.retry` is set (D-24 / WR-04; plan 46-09; `MIGRATION.md` M-B-11): Maneuver reads only `aegis.timeout.run_timeout`, as one whole-flow clock, so the Commander logs one `warn!` per execution naming the Battalion and the ignored field. No behaviour other than the log line changes.
- `make check-gates` and CI pin the `paladin-core` and `paladin-ports` `[dependencies]` to ADR-0015's measured sets (plan 46-05, D-21): the new offline gate `check-dependency-allowlist` (`scripts/check-dependency-allowlist.sh`, the ninth `check-gates` member, and a step in `ci.yml`) fails when either crate's `[dependencies]` table gains or loses a crate outside the allowlist. No public API or dependency changes.

**Phase 51 — Adjustable Reasoning Effort**

- Build, load and chain pre-flight judge the provider-level defaults too (REASON-01, REASON-04; plans 51-16 to 51-20, gap G-2; `MIGRATION.md` 10.2 and 10.8 DR-21): `PaladinBuilder::build` judges the agent's effort, or the port's provider-level default when the agent sets none, through `LlmPort::check_reasoning`, so a Paladin over a directly built adapter whose default its model cannot honour is refused at build (behaviour change A2-51-17: it used to fail on every call). The `FallbackLlmAdapter` pre-flight judges every hop with its own provider-level defaults, and `FallbackLlmAdapter::model_profile` reports effort `Unmeasured` when any hop has no profile. A deployment that sets no effort and no provider-level default is unaffected.
- Native-wire efforts (REASON-02, REASON-03, REASON-04, REASON-05, REASON-06; D-00h, D-01, D-04; plans 11, 12): Anthropic, OpenAI, DeepSeek, Gemini, Kimi, Qwen and Grok accept a reasoning effort on the models the 2026-10-22 live probe measured (`51-EFFORT-PROBE.md`, commit `32ce9dd0`); every other model (`gpt-4o-mini`, `chat-latest`, any id with no row) and any effort the probe did not evidence is refused before HTTP naming the `llm.<provider>.models.<model-id>.effort` override. No public item changed.
- Per-model results of the live probe: OpenAI's 17 probed models, Anthropic's 11, Gemini's 12, Qwen's 13 and the DeepSeek, Kimi and Grok models each take a measured subset of levels, and `off` is refused where the probe showed it (for example `gpt-6.1-sol`, `gpt-6-astra`, `gpt-5`, `gpt-5-mini`, `gpt-5-nano` and `o3`); `deepseek-flash` and `deepseek-v4-pro` refuse `minimal`, `medium` and `xhigh`, because DeepSeek runs them as `low`, `high` and `high`; Qwen takes `auto` and a `Budget(1..=32768)` on 11 models; no Anthropic or Gemini model takes an explicit `Budget`; the per-model table is in the Reasoning Effort guide. The shared conformance suite grows from 21 to 24 cases.
- **BREAKING (`paladin-ai-core`): `TraceEvent::NodeFinished` gains the fields `reasoning_requested: Option<String>` and `reasoning_effective: Option<String>` (REASON-05, D-00b, D-11; plan 09; `MIGRATION.md` 10.2).** Both are serde-defaulted and skipped when `None`; only a constructing struct-variant literal or an exhaustive destructure of `NodeFinished` breaks. Migration: add reasoning_requested: None and reasoning_effective: None to the literal, or match with a rest pattern. There is no deprecated alias.
- Node-cache keys of Paladin nodes include the agent's reasoning effort when one is set (REASON-01; plan 09): the fingerprint appends the agent's `reasoning_effort` and `reasoning_fallback` only when set, so an agent that sets neither composes exactly the key it did before, no existing cache entry is invalidated and `NODE_CACHE_KEY_VERSION` stays `k1`. A provider-level default (`llm.<provider>.reasoning_effort`) is not part of the key; changing it needs a new cache namespace or a version bump.
- **BREAKING (`paladin-ai`): `AgentDefinition` gains the fields `reasoning_effort` and `reasoning_fallback` (REASON-01, D-00b, D-00e; plan 08; `MIGRATION.md` 10.2).** Both are `#[serde(default)]`, so every existing YAML file loads unchanged; only a full struct literal of the definition breaks. Migration: add `reasoning_effort: None, reasoning_fallback: None` to the literal. There is no deprecated alias.
- **BREAKING (`paladin-ai-core`): `PaladinData` gains the fields `reasoning_effort` and `reasoning_fallback` (REASON-01, D-00b, D-00e; plan 07; `MIGRATION.md` 10.2).** Both are serde-defaulted, skipped when `None` and `None` in `Default`, so a stored Citadel snapshot still loads and a Paladin that sets neither serialises byte-identically; only full struct literals break. Migration: add `reasoning_effort: None, reasoning_fallback: None` to the literal, or spread `..PaladinData::default()`. There is no deprecated alias.
- **BREAKING (`paladin-llm`): `CompatRequestParameters` gains a reasoning field of type ReasoningWire, and CompatRequestParameters::all() becomes all(reasoning: ReasoningWire) (REASON-02, D-00b; plan 04; `MIGRATION.md` 10.2).** The type has no `Default` by design. Migration: add `reasoning: ReasoningWire::Unsupported` to the literal, or pass the wire to `all(..)` (`CompatRequestParameters::all(ReasoningWire::Unsupported)` keeps today's behaviour). There is no deprecated alias.

**Phase 50.1 — Consumer-Surface Readiness for v0.11.0**

- A base URL must start with `http://` or `https://` on all nine adapters (WR-03; review fix `5ebd315b`; `MIGRATION.md` 10.8): the OpenAI, DeepSeek, Kimi, Qwen, Grok, Ollama and OpenAI-compatible configs used to accept any `base_url` that began with `http`, so `httpx://host` passed `validate()` and failed later at the HTTP layer; they now apply the full-prefix check Anthropic and Gemini already did, so such a value fails `Adapter::new` with `"Base URL must start with http:// or https://"` (previously `"... with http or https"`).

**Phase 50 — Provider Parity & Configuration-Driven Model Swap**

- Vendor usage totals are reconciled on every adapter (G-50-5a; plans 50-23 and 50-24; `MIGRATION.md` 10.1 M-B-20): the OpenAI, DeepSeek and Gemini adapters parse the vendor's own total (`total_tokens`, `totalTokenCount`) on both paths, compare it with the mapped `prompt_tokens + completion_tokens` and also check reasoning and cache containment; a finding is recorded under `paladin.usage_unreconciled` and logged once per model, as the five compat presets have done since plan 50-21. The total is never copied: `total_tokens` stays `prompt + completion` (D-02). The total is optional on the wire, so a usage object without one now parses on these three instead of failing; the Anthropic adapter reports no vendor total and runs the containment checks only.
- Plan 50-24 applied an operator's live usage probe of 2026-10-18 to every provider's reading of reasoning tokens; no reading changed. Grok's reasoning-beside-completion fold is measured on `grok-4.3`, `grok-4.5` and `grok-4.6` (xAI's billed `cost_in_usd_ticks` matches to the tick); DeepSeek, Kimi and Qwen (`qwen3.8-flash`) were measured reasoning-inside-completion; OpenAI, `qwen-plus`, `gemini-3.5-flash-lite` and Anthropic stayed unsettled and keep their documented readings.
- `llm.<provider>` blocks now take effect: the server builds every agent through `create_from_config` (PARITY-03; plan 50-10; D-12, D-13, D-02; `MIGRATION.md` 10.1 M-B-15 and 10.5). `build_agent_registry*`, `paladin_port_from_settings*` and `FacadeProvisioner` resolve each agent's own `provider` (else `llm.default_provider`) and `model` against the provider's block, then the provider's environment variables, then the adapter default. A block's `default_temperature` is now passed to its agents as an explicit value when the agent sets none; a model that does not accept it refuses the agent at startup naming the provider, the model, `temperature` and the key that set it.
- `validate_config` judges a provider by its block or its environment, so a provider configured only in YAML starts, and a registered provider with no credential fails naming the agent, the provider, the model and the variable (`HostBuildError::Provider`; `HostBuildError::UnknownProvider` is kept for a name this build does not register). `LlmConfig::validate` no longer requires the default provider's block to exist. The agent's `timeout_seconds` is still the per-agent execution timeout, never the provider's HTTP timeout.
- `api_key` may be empty in an `llm.<provider>` block (plan 50-09; A1-50-09): `LlmConfig::validate` no longer rejects an empty key, and a block with no `api_key` key deserializes (it used to fail the whole file); the provider's environment variable fills it, and a key still missing at construction is reported then, naming the provider, the model and the variable. `LlmProviderConfig` prints its key as `<redacted>` from `Debug`.
- The infallible `From<&LlmProviderConfig>` conversions now run the same layering with no environment: the Anthropic default model is `claude-haiku-5-5` (was the retired October-2024 Sonnet id) with the adapter's 60 s timeout (was 300 s), the DeepSeek default model is `deepseek-flash` (was `deepseek-chat`) with 300 s as a reasoning model (was 60 s), and a `${NAME}` key is never carried through as the credential.
- Reasoning models default to a 300 s timeout on the direct config path, and an adapter-wide `context_window` overrides seeded windows (D-13; plan 50-08): `KimiConfig`, `QwenConfig`, `GrokConfig`, `DeepSeekConfig`, `GeminiConfig` and `AnthropicConfig` default `timeout_seconds` to 300 when the configured model is a seeded reasoning model and no `<PROVIDER>_TIMEOUT_SECONDS` is set (so the default timeout of Kimi, Qwen, Grok, DeepSeek and Gemini rises from 60 s); an explicit value always wins. A `context_window` set on a config replaces the adapter's declared window, the fallback window and every seeded model's window; a per-model override still beats it. `LlmProviderConfig.max_retries` is now honoured by the Kimi, Qwen, Grok, Ollama, OpenAI-compatible, Anthropic, DeepSeek and Gemini conversions (it was ignored for them).
- Explicit sampling values are checked against the model's profile; auto and default values are omitted visibly (PARITY-01, PARITY-02, PARITY-05; plans 50-03, 50-05; ADR-0061, amending ADR-0004; `MIGRATION.md` 10.1, M-B-13): an explicit `.temperature()` or `.add_stop_word()` the profile does not admit now fails `build()` with a `ConfigurationError` naming the provider, the model and the parameter. An `auto_temperature` result the profile does not admit is no longer refused (ADR-0004 A2 is superseded): it logs a warning and is omitted at the wire, recorded as `paladin.params_omitted`. A `max_tokens` above a model's profiled maximum output is refused by name before anything is sent, never clamped; the dropped-parameter log moved from `debug!` to `warn!`.
- Per-provider effects: Kimi sends no `temperature`, `top_p` or penalty on any model (before this phase it dropped `temperature` and `top_p` unconditionally and sent both penalties); stop sequences now reach the wire in declared order on the compat presets (except Grok, which refuses them at build), on OpenAI (`stop`, at most 4; more are omitted whole and recorded, never truncated), DeepSeek (`stop`) and Anthropic (`stop_sequences`); a JSON-schema `response_format` is still sent as a plain JSON object and the downgrade is now recorded. OpenAI no longer sends a fabricated `temperature` of 0.7 or `top_p` of 1.0 when the caller set none (`max_tokens` keeps its documented default of 4096); Anthropic's validate-then-discard is gone, so an explicit temperature on an Anthropic agent is refused at build by name and a direct call's value is omitted and recorded. The `paladin-llm` public surface is unchanged.
- Empty output has one meaning on seven providers (PARITY-05; plan 50-12; D-09, D-11a; `MIGRATION.md` 10.1 M-B-16): text that is empty after trimming is now `LlmError::EmptyCompletion` on any finish reason, buffered and streamed, for the five OpenAI-compatible presets, OpenAI and DeepSeek (it was `Ok("")` unless the finish reason was `length`, and a stream with no text now ends in `Err(EmptyCompletion)` instead of an `Ok` terminal chunk). A `content_filter` or function-call finish stays `Ok`, a refusal wins over partial text. The `Display` of `EmptyCompletion` no longer appends max-tokens advice to every message: it reads `Empty completion: {payload}`. OpenAI `tool_calls` now maps to `FinishReason::FunctionCall`.
- Anthropic and Gemini join the response rules (PARITY-05; plan 50-13; D-09, D-11, D-11a; `MIGRATION.md` 10.1 M-B-17): an Anthropic `stop_reason: "refusal"` is now `LlmError::Refusal` (it was reported as an `EmptyCompletion` with max-tokens advice), buffered and streamed, with `detail` built from `stop_details` and redacted before it is bounded. Every Anthropic stop reason has a name (`tool_use` is `FinishReason::FunctionCall`, `pause_turn` is `Error("pause_turn")`, `model_context_window_exceeded` is `Length`, anything else is `Error("unknown: <value>")`), and a streamed response reports its real stop reason instead of an unconditional `Stop`.
- `thinking` text reaches `LlmResponse.reasoning` and `StreamingResponse.reasoning`. An Anthropic or Gemini stream with no text ends in `Err(EmptyCompletion)`; Gemini `STOP` with empty text is `EmptyCompletion` on both paths, and Gemini `RECITATION`, `BLOCKLIST`, `PROHIBITED_CONTENT` and `SPII` map to `FinishReason::ContentFilter` like `SAFETY`. No compat preset gains a usage-cap mapping: none of their quota bodies was captured, and the owner accepted each as unverified (plan 50-17).

**Phase 48 — Base Entity Rename**

- The base version family is renamed to the Entity vocabulary (ENTITY-03; ADR-0060; the Phase 48 rows in `MIGRATION.md` 10.2): `base::service::node_version_service` becomes `base::service::entity_version_service`, and `NodeVersion`, `NodeVersionMetadata`, `NodeVersionRepository`, `NodeVersionService` and `InMemoryNodeVersionRepository` become `EntityVersion`, `EntityVersionMetadata`, `EntityVersionRepository`, `EntityVersionService` and `InMemoryEntityVersionRepository`. `VersioningError::NodeNotFound` becomes `EntityNotFound`; the version record's `node_id` / `node_data` fields become `entity_id` / `entity_data`, and `VersioningConfig.max_versions_per_node` becomes `max_versions_per_entity`.
- `EntityVersion` carries serde read-aliases for the v0.10 keys, so a version record written by v0.10 still loads; new writes emit only `entity_id` / `entity_data`. `.project/current-exports.txt` changes by 14 lines, all of them `ContentItemService` / `ContentItemServiceError`; the unused `Field`, `CollectionType` / `Item`, `element`, `FieldVersionService` and `CollectionVersionService` stay (D-05), only their import path moved.
- Persisted entity JSON is written with new keys and still reads the old ones (ENTITY-01; ADR-0060; `MIGRATION.md` 10.1 M-B-12 and 10.4): the entity payload key `node` becomes `data`, `ContentItem` and `PromptItem` store their entity under `entity` instead of `node`, and a version record stores `entity_id` / `entity_data`. v0.11 reads both spellings and writes only the new ones; a document carrying both spellings of one key is rejected.
- **This is one-way:** a v0.10 binary cannot read what v0.11 wrote, and it cannot read a Citadel snapshot whose Paladin status is `Reasoning`. Back up before upgrading, upgrade readers and queue consumers before writers, and downgrade only by restoring the backup. The read-aliases stay for the whole 0.x line; removing them needs its own ADR. "Node" means a WarGraph or Campaign vertex; "Entity" means the base wrapper.

**Phase 43 — Rate Pacing**

- `LlmError::RateLimitExceeded` is now a struct variant `{ retry_after, hints }`, marked `#[non_exhaustive]` (PACE-01; plan 43-02; `MIGRATION.md` section 10.2). Construct it with `LlmError::rate_limited(None)` (or `rate_limited(Some(delay))` / `rate_limited_with_hints(hints)`), and match it with `LlmError::RateLimitExceeded { .. }`. Its `Display` text and its `Transient` classification are unchanged.
- The Anthropic adapter now surfaces a 429 on its first attempt instead of retrying it inside its own loop, matching OpenAI (D-02; PACE-02; plan 43-03); its network and 5xx retries are unchanged. An account-level quota or spend-cap 429 (OpenAI `insufficient_quota`, Anthropic `enforced_spend_limit_reached`) is now reported as the permanent `LlmError::UsageLimitExceeded` instead of `LlmError::RateLimitExceeded` (`MIGRATION.md` section 10.1).
- The compat engine (Kimi, Qwen, Grok, Ollama and OpenAI-compatible presets), the DeepSeek adapter and the Gemini adapter now also surface a 429 on their first attempt, carrying the provider's `Retry-After`, `retry-after-ms` and generic `x-ratelimit-*` values on the error, on both the buffered and streaming paths (D-02; PACE-01, PACE-02; plan 43-04; `MIGRATION.md` section 10.1); their network, timeout and 5xx retries are unchanged. The shared conformance suite gained a tenth case, `rate_limit_is_surfaced_once_with_its_retry_delay`.

**Phase 42 — Mid-Run Halt & SSE Terminal Status**

- The output of an agent run that ends on the Treasurer's derived allowance figure now carries `[budget] Allowance reached — this response is partial; the run was halted.` instead of the operator-budget text; an operator `token_budget` stop keeps its existing text (review IN-3).
- The operator `agent_runtime.token_budget` now takes effect on the HTTP agent routes (ALLOW-05; plan 42-08): every per-agent `PaladinExecutionService` installs the one `TokenBudget`, so `agent_runtime.token_budget` (documented but, for agents served over HTTP, never applied before) caps their runs when `enabled`, and the budget derived from a caller's allowance composes with it (the tightest wins, a tie goes to the allowance). A deployment with the operator budget disabled (the default) and no allowance is unchanged. `FacadeProvisioner::with_token_budget` carries it for runtime provisioning; `MIGRATION.md` §10.6.
- The SSE `done` says `cancelled` for a caller cancel, and a worker drain emits no terminal event (PLAT-09; plan 42-06): a run a caller cancelled streamed `done` with `status: "halted"` while `GET /v1/runs/{id}` said `cancelled`; the stream now agrees with the row, through a new `RunFinishStatus::Cancelled` (the enum is now `#[non_exhaustive]`). A graceful worker shutdown no longer emits a `halted` `done` for a run that is still `running` and requeued. A client that matched `halted` to detect a cancel must also match `cancelled`. See `MIGRATION.md` §10.2 and §10.6.

**Phase 41 — Admission-Time Allowance Enforcement**

- `SubmitRun.attributed_to` and `CreateRunSchedule.created_by` (plan 41-05) are new `Option<RunAttribution>` fields on plain public structs, so a caller that builds `SubmitRun { .. }` or `CreateRunSchedule { .. }` with a struct literal must add the field (`attributed_to: None` / `created_by: None` keeps today's behaviour). `RunSchedule` gains `created_by` and `with_created_by`, and `SkipReason` gains `AllowanceExhausted`; both types were already `#[non_exhaustive]`. See `MIGRATION.md` §10.2.
- `treasurer:` now rejects unknown keys (plan 41-03): `TreasurerConfig` and every `treasurer.allowance` struct fail the config load on an unrecognised key (for example `allowence:` or `perid:`) instead of silently enforcing nothing; the allowance keys were unreleased, so no published configuration is affected.

**Phase 39 — Spend Ledger**

- `GET /runs/{run_id}` and `GET /runs` carry a ledger-derived `cost: Option<CostDto>`, computed from TreasuryLedgerPort::spend at read time, never persisted on the run row, and `null` when no ledger backend is configured, the run has no settled spend, or its settlements span more than one currency (D-10; LEDGR-04; plan 39-06; `MIGRATION.md` §10.2). The agent execute response (`ExecuteResponse.cost`) carries `PaladinResult.cost` the same way.
- Every ledger row the phase's production writers create carries the documented `LedgerScope::unattributed()` sentinel scope until Phase 40 records a run's real submitting principal (D-01).

**Phase 38 — Design Seams & Pricing/Cost Producer**

- Heralds print a run's cost as four decimals followed by its ISO currency code (e.g. `0.0450 USD`), never a hard-coded `$` (D-04; plans 38-02, 38-05). The table herald's `finalize_stream` renders the run's real `ExecutionMetadata` instead of four hard-coded placeholder rows that ignored the argument, and the agent loop's final streamed chunk always carries an execution metadata payload, whether or not the run was priced.
- `LlmResponse`, `PaladinResult`, `TraceEvent::NodeFinished`/`RunFinished`, `StreamingResponse` and `ChunkMetadata` each gain a `cost: Option<Cost>` field beside `usage`; a full struct literal of the first three needs `cost: None` added (`MIGRATION.md` §10.2; plans 38-02, 38-04, 38-06, 38-07).

**Phase 40 — Tenant Identity & Run-Read Scoping**

- Ledger settlements on both production paths are attributed to the submitting principal's tenant and API key (`LedgerScope::from_attribution`) instead of the Phase 39 `unattributed` sentinel, now written only for a run with no recorded principal; the `007` ledger schema, `TreasuryLedgerPort` and its adapters are unchanged (TENANT-02; plan 40-04).
- The run read routes are tenant-scoped: `GET /runs` returns only the caller's tenant's runs (Admin: all), and every `/runs/{run_id}*` route answers `404` for another tenant's run; `GET /runs/{run_id}/stream`, `POST /runs/{run_id}/cancel` and `GET /runs/{run_id}/webhook-deliveries` also answer `501` when no run store is configured, as `GET /runs/{run_id}` already did (PLAT-07; plans 40-01, 40-05; `MIGRATION.md` §10.6). `WINDOWS.md` row 32 (WR-03) is closed; the `/v1/threads/*` routes remain unscoped and are tracked as a new open row.

**Phase 45 — RustFS Swap & Platform/Observability Deviations**

- The dev/test/CI and reference object store is RustFS (STORE-01, STORE-03; ADR-0055): every live configuration now runs the pinned `rustfs/rustfs:1.0.0` (CI, the compose files, the devcontainer, the Kubernetes manifest and the contract suite's local mode). The store-side variables are now `RUSTFS_ACCESS_KEY` and `RUSTFS_SECRET_KEY`; the application-side `APP_MINIO_*`, `MINIO_*` and `TEST_MINIO_*` names are unchanged, but a local `.env` must rename its two store-side variables.
- Compose services are `rustfs` and `rustfs-test`, and the dev and devcontainer volumes are `rustfs_data` and `rustfs-data`; old MinIO dev volumes are not migrated (remove them with `docker volume rm`). `k8s/minio.yaml` is renamed `k8s/rustfs.yaml` (Service `paladin-rustfs`, label `app: rustfs`); anyone applying the old path must switch, and it stays a single-node reference manifest, not a production store. The `FileStoragePort` contract suite now runs in the Integration Tests and Docker Integration Tests jobs, each checking that at least 11 cases ran.
- `LogTraceSink` skips JSON serialisation when the `paladin::trace` target is filtered and reuses a per-thread buffer when it is enabled; `CompositeSink` hands the record to its last child without cloning (OBS-05; plan 45-03; public API unchanged).

**Phase 44 — Legacy Clean-Break Removal**

- Battalion fault handling moves onto `BattalionConfig.aegis` (LEGACY-01, LEGACY-02; ADR-0059; `MIGRATION.md` 10.1 M-B-06..M-B-11 and the Phase 44 10.2 rows): `BattalionConfig` gains `#[serde(default)] pub aegis: Aegis`, the `with_aegis` builder and a pure `validate_aegis` check run at each service's entry. Formation, Phalanx, Campaign and the Conclave bound every attempt by `aegis.timeout` (the tighter of `run_timeout` and `idle_timeout`) through one crate-private runner, `aegis_attempt`: there is no whole-Battalion clock any more, so a ten-step Formation may run ten times the bound. `BattalionConfig::new` arms no timeout.
- Retries now follow `aegis.retry`, where `max_attempts` counts total attempts (a v0.10 policy of N retries is `max_attempts: N + 1`) and the default `RetryPredicate::TransientOnly` no longer retries `Unknown` failures; continuing past a failed Paladin is `aegis.on_error = Some(ErrorHandlerSpec::Absorb { .. })` (Formation and Phalanx; a Formation that continues passes an empty input to the next Paladin; Campaign has no continue mode and warns once). A timed-out final attempt is a `BattalionError::Node` with a `Timeout` source (Formation, Campaign) or an entry inside `AggregationError` (Phalanx).
- `BattalionResult.node_errors` carries the structured `NodeError`, a one-way door (LEGACY-01; ADR-0059; `MIGRATION.md` 10.1 M-B-08, section 10.4 and the Phase 44 10.2 rows): the element changes from the v0.10 `{ node_name, error }` summary to `{ node_id, attempt, transience, source }` (`source` is an externally tagged `Llm`, `Paladin` or `Timeout` object). A stored v0.10 `BattalionResult` document whose `node_errors` is non-empty no longer deserializes; an empty or absent array still does, and there is no compatibility deserializer. The JSON herald emits the new shape, and the Markdown and Table heralds render attempt, transience and source with no provider or HTTP status.
- The Conclave and the circuit breaker classify by `transience()`, and the Conclave uses the engine backoff (LEGACY-03; ADR-0059; `MIGRATION.md` 10.1 M-B-09, M-B-10): the Conclave retries an expert only when `PaladinError::transience()` is `Transient` (never by message text; `Unknown` is not retried), with the engine's `backoff_delay` shape in place of its private 1, 2, 4, 8, 16 s ladder; `CircuitBreakerOpen`, Garrison storage and tokenization failures and Arsenal timeout and transport failures are now retried. The circuit breaker counts `Transient` failures only, so a `Permanent` failure (a 401 from a bad key) or an `Unknown` one no longer trips it.
- The Commander's defaults (LEGACY-01, LEGACY-02; ADR-0059; `MIGRATION.md` 10.1 M-B-06, M-B-09, M-B-11): a bare `CommanderBuilder` bounds each attempt at 300 s; the Commander no longer wraps `execute()` in a whole-run timeout, so ChainOfCommand and Grove are unbounded unless the caller wraps `Commander::execute()`; its Conclave bridge derives `retry_attempts = max_attempts - 1` from `aegis.retry`; its default Maneuver strategy is `maneuver::ErrorStrategy::FailFast` (set `CommanderBuilder::error_strategy` to keep `ContinueParallel`). The CLI keeps its `timeout_seconds` YAML keys, which now bound each attempt.

### Removed

- The `mc` bootstrap: the compose init containers, the CI client-install and bucket-setup steps
  and the checksum-verified client download. The adapter creates its own bucket.
- The MinIO server and client images from every live configuration.
- The anonymous-public read policy on `paladin-files` and the unused `paladin-analysis`,
  `paladin-reports` and `paladin-backups` buckets from the dev compose.
- The `testcontainers-modules` dev-dependency.
- The `.github/actionlint.yaml` `services.command` suppression, which was dead configuration.
- **The legacy Battalion fault-handling surfaces, a clean break with no shim (Phase 44; LEGACY-01,
  LEGACY-02, LEGACY-03; ADR-0059; LEGACY-01..04; see MIGRATION.md 10.1 M-B-06..M-B-11 and the Phase
  44 10.2 rows).** Each removal names its replacement:
  - The legacy Battalion `RetryPolicy`, `ErrorStrategy` and `NodeError` types in `paladin-core`
    (the same-named Aegis `RetryPolicy`, the Maneuver's `ErrorStrategy` and the structured
    `node_error::NodeError` are different items and stay). Replacements: `BattalionConfig.aegis`
    (`retry`, `on_error`) and the structured `NodeError`.
  - `BattalionConfig`'s `timeout_seconds`, `retry_policy` and `error_strategy` fields and its
    `with_timeout`, `with_retry_policy` and `with_error_strategy` builders. Replacement:
    `BattalionConfig::with_aegis(Aegis { timeout, retry, on_error, .. })`; a v0.10 document
    carrying a removed key is refused at load, naming the key and its `aegis.*` replacement
    (Phase 46, D-23; MIGRATION.md 10.1 M-B-06), and a document without them loads with `aegis`
    as `Aegis::default()`.
  - `BattalionError::Timeout` and `ConclaveError::Timeout`. Replacement: a per-attempt
    `NodeErrorSource::Timeout` on `BattalionError::Node`, or `ConclaveError::AggregatorFailed` for
    the aggregator.
  - `ConclaveConfig::timeout_seconds` and `ConclaveConfig::with_timeout`. Replacement:
    `BattalionConfig.aegis.timeout`, applied to every expert and aggregator attempt.
  - `PaladinError::LlmError`, `PaladinError::is_retryable` and `PaladinError::is_terminal`.
    Replacement: `PaladinError::LlmFailure` built by `llm_failure::to_paladin_error`, and
    `PaladinError::transience()`, the single classification source (`transience() ==
    Transience::Permanent` is the closest read for `is_terminal`; there is no equivalent for the
    old retry set).
  - The `paladin_battalion::retry` module (`should_retry`, `calculate_retry_delay`) and its facade
    re-export `paladin::application::services::battalion::retry`. Replacement: `aegis.retry` with
    `engine::retry::backoff_delay`. The API baseline `.project/current-exports.txt` loses that one
    line.
- **The base entity wrapper's old name, a clean break with no shim (Phase 48; ENTITY-01..05;
  ADR-0060; see `MIGRATION.md` 10.1 M-B-12 and the Phase 48 10.2 rows).** Each removal names its
  replacement:
  - The generic base wrapper `Node<T>` and its module `base::entity::node`. Replacement:
    `paladin_core::base::entity::Entity<T>`, with the payload field renamed from `node` to `data`.
  - The base version family `NodeVersion`, `NodeVersionMetadata`, `NodeVersionRepository`,
    `NodeVersionService` and `InMemoryNodeVersionRepository`, and the module
    `base::service::node_version_service`. Replacement: the `EntityVersion*` family in
    `base::service::entity_version_service` (described under Changed). `VersionHistory`,
    `VersionComparison`, `VersioningConfig`, `ChangeType`, `HashAlgorithm` and `VersioningError`
    keep their names and moved with the module.
  - The Citadel module's placeholder `PaladinData` and `PaladinStatus` and its duplicate `Paladin`
    alias. Replacement: the real types in `platform::container::paladin`; `PaladinState.paladin` is
    now the real `Paladin`. The real `PaladinStatus` adds `Reasoning`.
  - `ContentItem.node` and `PromptItem.node`. Replacement: `.entity`, so a content item's payload is
    read as `item.entity.data`.
  - `NodeId`, `NodeSpec`, `StateNode`, the structured `NodeError` and every other graph item are
    different items and are unchanged. `Field`, `CollectionType` / `Item`, `element`,
    `FieldVersionService` and `CollectionVersionService` are retained pending review and are not
    removed.

- **Default models, the Anthropic and DeepSeek model lists, and reported windows follow the
  dated registry (PARITY-04; Phase 50 plan 50-06; D-05/D-08; `MIGRATION.md` row M-B-14).**
  With no model configured the adapters now default to the operator-identified current model:
  Anthropic `claude-haiku-5-5` (was the retired `claude-3-5-sonnet-20241022`), DeepSeek
  `deepseek-flash` (was `deepseek-chat`), Kimi `kimi-k2.6`, Qwen `qwen3.8-flash`, Grok
  `grok-4.3`, Gemini `gemini-3.5-flash-lite`. `get_capabilities().max_context_tokens` is now the
  default model's seeded window (Anthropic 1,000,000; DeepSeek 1,048,576, was 64,000; Kimi
  262,144; Qwen and Grok 1,000,000). `AnthropicAdapter::get_available_models` and
  `validate_model` serve the Anthropic table (the retired claude-3 and claude-2 lists are gone)
  and `DeepSeekAdapter::get_available_models` serves `deepseek-flash`. Pin a model explicitly to
  keep an earlier one.

### Fixed

- **Release-doc currency (CURR-22; Phase 46 plan 46-01, D-11/D-12/D-13).** CHANGELOG `[0.10.0]` and
  `[0.10.1]` heading dates (root and all eleven crate changelogs) now equal their tag commit dates,
  2026-09-18 and 2026-09-21; the release docs name the twelve publishable crates and carry
  `paladin-eval`'s Trusted Publishing and Credential History rows.

- **Reasoning effort gap closure (REASON-01, REASON-04, REASON-05; Phase 51 plans 51-15 to 51-19).**
  Single-agent runs now carry `reasoning_requested` / `reasoning_effective` on `NodeFinished`
  (51-15, gap G-1). The agent host took the provider block's `reasoning_fallback` before the
  agent's own at load, the reverse of the send-time order; the agent's now wins (51-16, G-2).
  A provider-level `reasoning_fallback` was inert at build and in the chain pre-flight, so an
  agent effort that the fallback would substitute at send time was refused at build (51-17 to
  51-19, G-2, review WR-01).

- **Billed failures, hopped-past fallback bills and failed engine attempts are priced and settled
  (G-50-5a, PARITY-05; Phase 50 plans 50-26 to 50-30; `MIGRATION.md` 10.1 M-B-21).** A vendor
  bills a call that ends in an empty completion or a refusal, but Paladin used to drop that usage
  with the error, so the Treasurer under-charged. Now:
  - every adapter, buffered and streamed, puts the call's usage on the error
    (`LlmError::billed_usage()`), on the served model, else the request model; no usage object
    means no bill (plans 50-26 and 50-27);
  - `PricingLlmAdapter` prices that bill like a success, including an error returned by the call
    that opens a stream (plans 50-27 and 50-30);
  - `PaladinExecutionService` folds it into the run's usage and cost, settles it to the treasury
    ledger under the call's ordinal, and records it in the attempt spend scope, buffered and
    streamed (plans 50-28 and 50-29);
  - a fallback hop moved past after a billed refusal (`hop_on_refusal(true)`) is priced against its
    own model and settled in its call's one ledger row with a per-model breakdown. This holds
    whether a later hop serves or the chain is exhausted, and on every exit of a stream, a dropped
    stream included; the stream's terminal chunk folds the hop bills into its cost, and into its
    usage when the provider reported the served call's usage (plan 50-30);
  - a failed or timed-out Battalion attempt reports the spend it recorded on `NodeFinished`, and
    the superstep settle charges it once; a structured attempt counts every repair call
    (plan 50-29);
  - a hopped-past bill now reaches the attempt's spend at its hop, priced against its own model,
    so a Battalion attempt cut off by its deadline or idle bound while a later hop is still in
    flight is charged for it (review WR-03, plan 50-32).
  `total_tokens` stays `prompt_tokens + completion_tokens` (D-02). A bill on an unpriced model
  keeps `cost: None` and settles nothing. Proved end to end through real adapters by the
  `provider_swap_matrix` case `billed_failures_and_hopped_refusals_reach_the_ledger` (plan 50-31).

- **Gemini tool-use prompt tokens and Anthropic vision cache tokens are counted (G-50-5a; Phase 50
  plan 50-23; `MIGRATION.md` 10.1 M-B-20).**
  - Gemini reports `toolUsePromptTokenCount` beside `promptTokenCount`, and its `totalTokenCount`
    includes it. The Gemini adapter dropped it, so it reported, and the Treasurer priced, fewer
    prompt tokens than Gemini bills. The adapter now folds it into `prompt_tokens` (saturating).
    Repro: prompt 100, candidates 20, tool use 300, thoughts 10 and vendor total 430 used to map
    to prompt 100, total 130. It now maps to prompt 400, total 430. The path is latent today,
    because the adapter sends no tools.
  - The Anthropic vision path ignored `cache_read_input_tokens` and `cache_creation_input_tokens`.
    It now folds them into `prompt_tokens` as the chat path does, on both vision surfaces.

- **Grok reasoning tokens are counted and priced (G-50-5a; Phase 50 plan 50-21; `MIGRATION.md`
  10.1 M-B-19).** xAI reports `completion_tokens_details.reasoning_tokens` beside
  `completion_tokens` (its total is prompt + completion + reasoning), while the shared compat
  engine read every preset with OpenAI's inclusive contract, so every Grok reasoning call dropped
  its reasoning tokens from `total_tokens`, reported more reasoning than completion, and was
  priced by the Treasurer at about half what xAI bills. The Grok adapter now folds the reasoning
  into `completion_tokens` (and so into `total_tokens`), which is priced at the completion rate
  (or the row's reasoning rate). Repro at $1/M input and $10/M output for prompt 663, completion
  50, reasoning 124, vendor total 837: 1_163_000 nanos before, 2_403_000 nanos now, the amount xAI
  bills. `total_tokens` is still `prompt_tokens + completion_tokens` (D-02). xAI's
  reasoning-exclusive `completion_tokens` was live-measured on 2026-10-18 (plans 50-22 and 50-24)
  on `grok-4.3`, `grok-4.5` and `grok-4.6`, and xAI's billed `cost_in_usd_ticks` matched
  reasoning billed at the completion rate. A future model that reads differently would be
  flagged on every reasoning call by the reconciliation below. Kimi, Qwen, Ollama and OpenAI-compatible keep the inclusive reading.

- **The OpenAI adapter sends `max_completion_tokens`, so `gpt-5.4-nano` no longer returns HTTP 400
  (G-50-5b; Phase 50 plan 50-19; `MIGRATION.md` 10.1 M-B-18).** The adapter sent the output limit
  as `max_tokens`, which `gpt-5.4-nano` (the first seeded OpenAI model) rejects with
  `unsupported_parameter`, and the defaults always set a limit, so every request to it failed.
  Every OpenAI chat-completions body (buffered, streamed and every `response_format`) and the
  vision request now carry the limit as `max_completion_tokens` for every model. Measured
  accepting that key: `gpt-5.4-nano` and `gpt-4o-mini` only (2026-10-15); other OpenAI ids and
  non-OpenAI servers behind `OPENAI_BASE_URL` are unmeasured. The Paladin-side names
  (`OpenAIConfig.max_tokens`, `PromptParameters.max_tokens`) and the DeepSeek and compat presets'
  `max_tokens` wire key are unchanged. `live_vendor_smoke` now drives `gpt-5.4-nano` by default.

- **The OpenAI adapter no longer sends an empty user message, and all nine adapters build the user
  turn the same way (PARITY-08; Phase 50 plan 50-01; handoff B-4).** The OpenAI adapter built the
  user message from `UserPrompt::context` only, while `PaladinExecutionService` fills
  `UserPrompt::query` and leaves `context` unset, so every OpenAI request on the main execution
  path went out with `content: ""`. The other adapters read the query only and dropped the
  context. All nine now call one shared rule: the query then the context, each only when
  non-empty after trimming, joined by one blank line and otherwise sent unchanged. A query-only
  prompt is byte-identical to before on the eight adapters that already sent it. Public API
  unchanged.
- A run whose superstep charges cannot be written to the treasury ledger no longer spends
  unmetered while the guard's balance reads keep succeeding (Phase 42 review WR-4). The engine now
  tells an attached `SpendGuard` when a boundary settlement was lost (a ledger error or a currency
  mismatch) through the new defaulted `SpendGuard::note_unsettled_spend`, and `TreasurerSpendGuard`
  answers `Halt(ledger_unavailable)` at its next check for a principal with an applicable ceiling.
  A principal with no allowance, a run with no guard and a guard that does not override the method
  are unchanged: settlement itself still never fails, retries or halts a run. New public surface:
  `SpendGuard::note_unsettled_spend` (`paladin-ports`; defaulted, so not breaking).
- The mid-run boundary guard no longer drops a run's `allowance_warning` after one transient
  notice-store error: a claim enters the in-run memo only once the store has answered `Recorded`
  or `AlreadyRecorded`, so a failed write is retried at the next boundary (Phase 42 review WR-3).
  A halt notice lost to a store error is still not retried by the same run, which ends at once.
- SSE replay of a run on a thread that already hosts another run (the documented fork recovery
  path) no longer ends on the prior run's `RunFinished`: replayed records stamped with a different
  run's id are skipped, and a persisted `RunFinished { Halted }` is skipped when the run row is
  `Completed` or `Failed` (a drained worker's halt record for a run that was requeued and ran on)
  (Phase 42 review WR-2). A terminal record that has a later record of the same run behind it is
  also skipped, whatever the run row says, so a drained worker's stale reasonless `Halted` record
  no longer cuts the replay of a run that was requeued and ended `Halted` or `Cancelled` (Phase 42
  review WR-5).
- A second run on one thread (the documented resume-by-fork path, or a requeued drained run) no
  longer loses the trace records whose `seq` an earlier run already used: the worker seeds the run's
  trace dispatcher from the thread's largest persisted `seq` (`RunTracePort::max_seq`,
  `TraceDispatcher::with_seq_origin`), so the later run's `RunStarted` through `RunFinished` are all
  persisted. Runs already on a thread keep their records; only new dispatches are numbered after
  them (Phase 42 review WR-6).
- PLAT-08 / `WINDOWS.md` row 31 (WR-02): runs against a code-registered agent now stream live SSE
  (`node_started`, `node_finished`, then `done` or `error`) through the same `map_trace_event`
  mapping a graph run uses, persist their trace rows and feed the OTel and herald sinks when
  those are wired, and enqueue `completed`/`failed` webhook deliveries through the same
  SSRF-guarded delivery service. A graph run failing before its engine emits `RunStarted`
  (including a corrupt fork) now enqueues its `failed` delivery too. An agent failure's `error`
  event carries `message: null`, exactly like a graph engine failure — read the text from
  `GET /runs/{run_id}`. Public API unchanged.
- The file-storage adapter's bucket bootstrap is path-style: virtual-hosted bucket creation failed
  on RustFS, and on MinIO without domain configuration. `copy_file` no longer double-prefixes the
  bucket, and the integration harness no longer panics on a hostname endpoint or on a second
  logger initialisation (STORE-01, STORE-02; Phase 45 plan 45-01).
- `paladin-server` now honours the `trace:` config section for Platform API runs: `build_run_api`
  hands `trace` to the run worker pool and, when `trace.persist` is `true`, opens the trace store
  on the run store's own backend, so run traces reach `run_traces`. Previously the pool ran on
  `TraceConfig::default()` whatever was configured and `trace.persist: true` wrote nothing (found
  by the Phase 41 operator UAT). Public API unchanged.
- A `run_started` trace record of a Platform API run is written with one `run_id` key. It used to
  carry the key twice (the record envelope and the event), so the row was stored but
  `RunTracePort::read` failed on it with "duplicate field `run_id`" on SQLite. Rows already
  written with the doubled key still read back. `TraceEvent::RunStarted` no longer serializes
  `run_id` on its own; inside a `TraceRecord` the value is unchanged. Public API unchanged.

### Documentation

- **Treasurer architecture page and one configuration reference (CURR-23; Phase 46 plan 46-07,
  D-07..D-10).** The book gains `docs/src/architecture/treasurer.md` (the price table, the cost
  ledger, per-tenant and per-key allowances, and Cadence), and `configuration.md` carries a single
  `## Treasurer` block covering the key reference, pricing, allowances (including the warn
  threshold) and rate pacing (Cadence).
- **`MIGRATION.md` is a two-part guide, with section 10 "Upgrading from v0.10.1 to v0.11.0" (CURR-23;
  Phase 46 plans 46-10, 46-11, D-01..D-03).** Section 10 (behavioral changes M-B-05 onward, the
  section 10.2 register, the section 10.8 operator checklist and library-consumer table) sits above
  the kept v0.10 record in section 9, and is frozen on the downstream consumer's dogfood report
  against `e28e43b5`. `MIGRATION.md` section 10 is the authoritative v0.11.0 upgrade record.
- **The Upgrading page leads with v0.10.1 to v0.11.0 (CURR-23; Phase 46 plan 46-13, D-05).**
  `docs/src/api-reference/upgrading.md` opens with a condensed behavioral-change table, the
  library-consumer index by topic and the operator checklist, each linking `MIGRATION.md`
  section 10 by anchor; the v0.9.x to v0.10.0 orientation stays below it, and the Migration Guide
  points at the new record.
- **Switching providers: a dated DeepSeek listing note (G-4; Phase 46 plan 46-13, D-03).** The
  page records, as the downstream consumer's live `/models` check of 2026-10-24 (not re-run by
  Paladin), that DeepSeek lists `deepseek-flash` (seeded) and does not list `deepseek-v4-flash`,
  which is unseeded and runs on the adapter-wide fallback profile.

### Security

- **Governed exception for `zip 3.0.0` (RUSTSEC-2026-0367/0368/0369; Phase 50 seal).** The three
  extraction advisories published 2026-10-09/10 (SUID/SGID bits, symlink targets outside the
  destination, permissions through symlinks) reach this workspace only as a build-dependency of
  `utoipa-swagger-ui 9.0.2` under `paladin-web`'s `vendored` Swagger UI bundle. No published
  `utoipa-swagger-ui` release depends on the patched `zip >= 9` (9.0.2 pins `^3.0`, 10.0.x pins
  `^8.6`), so three register rows were added to `SECURITY-EXCEPTIONS.md` (owner, review date
  2026-12-31, build-time-only scope, never-calls-`extract` compensating control) and mirrored into
  `.cargo/audit.toml` and `deny.toml`; `make security` and `scripts/check-advisory-register.sh`
  pass. Revisit when `utoipa-swagger-ui` moves to `zip >= 9`. No `Cargo.lock` change.

- Lockfile-only dependency refresh. `quinn-proto` 0.11.16 -> 0.11.19 (with `quinn` 0.11.12 and
  `quinn-udp` 0.5.16), clearing RUSTSEC-2026-0338, -0339, -0340, -0341 and -0342, the five
  vulnerability advisories that failed the `Security Audit` and `License & Dependency Policy`
  CI jobs. `quinn` is reached only through `reqwest`'s optional `http3` feature, which no
  Paladin crate enables, so no first-party code path was exposed; the bump keeps `cargo audit`
  and `cargo deny` green without adding an exception. The yanked `spin` 0.9.8 and `chacha20`
  0.10.0 releases were replaced with 0.9.9 and 0.10.2 at the same time. No `.cargo/audit.toml`,
  `deny.toml` or `SECURITY-EXCEPTIONS.md` change for these. Public API unchanged.
- A governed `unmaintained`-class exception for RUSTSEC-2024-0449 (`unsafe-libyaml`, the parser
  behind `serde_yaml` 0.9 in `paladin-eval` and the facade's optional `cli` feature), which newly
  failed `cargo deny check` on every branch. `serde_yaml` is deprecated upstream with no upgrade
  that drops the crate; the register row (`SECURITY-EXCEPTIONS.md`, mirrored in `deny.toml`)
  records the local-file-only scope and names the migration to a safe-Rust parser
  (`serde-saphyr`) as the revisit condition. YAML is never parsed from a network or request path.
- `rustls` 0.23.45 -> 0.23.46 (lockfile only), clearing RUSTSEC-2026-0346, -0347, -0348 and -0349,
  the four advisories published 2026-10-14 that re-failed the `Security Audit` and
  `License & Dependency Policy` jobs the same day the `quinn-proto` fix landed. No exception
  added; no manifest change. Public API unchanged.

### Breaking Changes

- **BREAKING (`paladin-ai-core`): a stored v0.10 `BattalionConfig` / `ConclaveConfig` document that still
  carries a removed key is refused at load** (D-23, Phase 46 plan 46-08; MIGRATION.md 10.1 `M-B-06`).
  `BattalionConfig` fails to deserialize when its document carries `timeout_seconds`, `retry_policy` or
  `error_strategy`, and `ConclaveConfig` when it carries `timeout_seconds` or its nested `battalion_config`
  does. One error names every removed key present with its replacement (`aegis.timeout.run_timeout`,
  `aegis.retry`, `aegis.on_error`; `battalion_config.aegis.timeout.run_timeout` for the Conclave's own
  key), cites `M-B-06` and never echoes a value; a key present with `null` is refused too. Phase 44 had
  loaded such a document with the keys ignored, so a run v0.10 bounded loaded as unbounded. There is no
  alias or compatibility mapping (ADR-0059 amended). Unrelated unknown keys still load, the public struct
  shapes and `Serialize` output are unchanged, and the CLI's own conclave YAML `timeout_seconds` key is
  unaffected. Delete or convert the keys in stored documents before upgrading.

- **BREAKING (`paladin-llm`): seven `*Config::new(..)` constructors take `(api_key, model)`**
  (SURFACE-02, D-05, D-06, D-07, D-09; Phase 50.1 plans 02, 04, 05 and 06). `DeepSeekConfig`,
  `GeminiConfig`, `QwenConfig`, `GrokConfig` and `KimiConfig` go from `new(api_key, base_url,
  model)` to `new(api_key, model)`; `OpenAIConfig::new(api_key)` becomes `new(api_key, model)`;
  `AnthropicConfig::new(api_key, base_url, model, max_tokens)` becomes `new(api_key, model)`. There
  is no alias: `new(k, url, m)` becomes `new(k, m).with_base_url(url)`, and an Anthropic caller that
  passed a fourth argument adds `.with_max_tokens(n)`. The first argument is always the API key,
  never a URL. Each endpoint defaults to its constant in the type's `adapter` module
  (`DEEPSEEK_DEFAULT_BASE_URL`, `GEMINI_DEFAULT_BASE_URL`, `QWEN_DEFAULT_BASE_URL`,
  `GROK_DEFAULT_BASE_URL`, `KIMI_DEFAULT_BASE_URL`, `OPENAI_DEFAULT_BASE_URL`,
  `ANTHROPIC_DEFAULT_BASE_URL`); replace it with `with_base_url`, and the timeout with
  `with_timeout_seconds`. Both builders exist on all nine `*Config` types (see *Added*).
  `OllamaConfig::new(base_url, model)` and `OpenAiCompatibleConfig::new(api_key, base_url, model,
  capabilities)` are the two endpoint-only exceptions and are unchanged (D-08). `from_env()` is
  unchanged on every type. Two defaults worth knowing: `OpenAIConfig` gains the public field
  `model` (set by `new`, by `from_env()` to `OPENAI_DEFAULT_MODEL` = `"gpt-5.4-nano"`, and by the
  layered path), a stored label that changes no adapter-wide limit (the window stays
  `context_window` or 128,000), and `OpenAIConfig::with_organization` is new;
  `AnthropicConfig::new` sets `max_tokens` to 4,096 for every model, the value `from_env()` and the
  layered path already used (owner decision `compiled-default`, 2026-10-20), so a model's larger
  seeded maximum output is reachable only through `with_max_tokens`. Registered in `MIGRATION.md`
  section 10.2 (one SURFACE-02 row per type) and section 10.8 (DR-19; DR-12 amended) and the seven
  `paladin-llm | <Type>Config` allowlist entries (`method_parameter_count_changed`, measured with
  cargo-semver-checks 0.50.0 against 0.10.1).
- **BREAKING (`paladin-web`): `Principal` gains the required `tenant_id: TenantId` field and is
  marked `#[non_exhaustive]`** — build it with `Principal::new(id, role, tenant_id)`; a struct
  literal outside the crate no longer compiles (TENANT-01; Phase 40 plan 40-01; `MIGRATION.md`
  §10.2, allowlist entry `paladin-web | Principal`).
- **BREAKING (`paladin-web`): `AgentAuthConfig` gains `bearer_tenant: Option<TenantId>`** — a
  full struct literal must add it (`..Default::default()` sites are unchanged); a verified bearer
  token does not authenticate while it is `None` (TENANT-01; 40-01; `MIGRATION.md` §10.2).
- **BREAKING (config): `http.auth.api_keys[].tenant` is required on every API key, and
  `http.auth.bearer_token.tenant` is required when bearer auth is enabled** — `paladin-server`
  refuses to boot otherwise, naming the key's `name` and never its value; duplicate key names and
  duplicate key values are also rejected at boot. This is the one deliberate exception to the
  "every new config surface defaults to today's behaviour" rule (X-09): there is no implicit default
  tenant (TENANT-01; 40-01, 40-03; `MIGRATION.md` §10.5, §10.8 step 3).
- **BREAKING (`paladin-ports`): `SubmitRun.requested_by`, `ForkRun.requested_by` and
  `RunSubmissionPort::cancel`'s `requested_by` are `Option<PrincipalRef>`** instead of
  `Option<(String, UserRole)>`; `None` keeps its internal-caller meaning (TENANT-01, TENANT-02;
  40-01; `MIGRATION.md` §10.2, register-only entries).
- **BREAKING (`paladin-ports`, new-in-0.10 type): `RunQuery` gains `scope: RunReadScope`** —
  `..Default::default()` sites are unchanged (`All`); a full struct literal must add it (PLAT-07;
  40-02; `MIGRATION.md` §10.2).
- **BREAKING (HTTP API): run reads are tenant-scoped** — another tenant's run answers `404` on
  every `/runs/{run_id}*` route (`GET`, `/stream`, `/webhook-deliveries`, `POST .../cancel`) and is
  absent from `GET /runs`; `/stream`, `/cancel` and `/webhook-deliveries` also answer `501` without
  a run store. Cross-tenant operator reads need an `admin`-role key (PLAT-07; 40-01, 40-05;
  `MIGRATION.md` §10.6).
- **BREAKING (`paladin-ai-core`): the base wrapper is `Entity<T>` with payload `data`, and
  persisted entity JSON is written with the new keys** -- `Node<T>` and `base::entity::node` are
  gone, `ContentItem.node` and `PromptItem.node` are `.entity`, the version family is
  `EntityVersion*`, and the Citadel stores the real `PaladinData` and `PaladinStatus`. v0.11 reads
  the v0.10 keys but a v0.10 binary cannot read v0.11 output (ENTITY-01..05; ADR-0060;
  `MIGRATION.md` 10.1 M-B-12, 10.2 Phase 48 rows, 10.4).
- **BREAKING (`paladin-llm`): the nine adapter configs gain `max_tokens`, `max_retries`,
  `context_window` and `model_overrides` and are marked `#[non_exhaustive]`** (`OpenAIConfig` gains
  `max_tokens`, `context_window` and `model_overrides`; `AnthropicConfig` gains `max_retries`,
  `context_window` and `model_overrides`) -- build one with `new` or `from_env` and set fields or
  call the `with_*` builders; a struct literal outside the crate no longer compiles. Owner
  decision `option-a` (Phase 50 plan 50-08), so Phase 51's `reasoning_effort` is free. Registered
  with the semver measurement in plan 50-10.
- **BREAKING (`paladin-llm`): `LlmProviderConfig` gains `max_tokens`, `context_window` and `models`
  and is marked `#[non_exhaustive]`** -- build one with `LlmProviderConfig::new(api_key)` and the
  `with_*` builders (or deserialize it); a struct literal outside the crate no longer compiles.
  Same owner decision `option-a` as the nine adapter configs (Phase 50 plan 50-09). Registered
  with the semver measurement in plan 50-10.
- **BREAKING (`paladin-ports`): `LlmResponse` gains `reasoning: Option<String>`, directly after
  `cost`** -- the vendor's reasoning text for the response, `None` when it returned none; a full
  struct literal must add `reasoning: None` (D-11, PARITY-05; Phase 50 plan 50-11). The struct
  stays constructible. Build responses with `LlmResponse::new(..)` and `with_reasoning(..)`,
  which name no later field. Legacy JSON without the key deserializes with `reasoning == None`,
  and a response without reasoning serializes byte-identically. Registered on the existing
  `paladin-ports | LlmResponse` `MIGRATION.md` 10.2 row and allowlist entry (the second break
  after `cost`), and in 10.8 DR-6.
- **BREAKING (`paladin-ai`): `ModelFallbackConfig` gains `steps` and `AgentRuntimeDeps` gains
  `llm_config`** -- two fields on constructible root types; a full struct literal must add
  `steps: Vec::new()` or `llm_config: None` (or end in `..Default::default()`, which every
  in-tree literal now does) (D-15, PARITY-06; Phase 50 plan 50-14). Both types still derive or
  implement `Default`. Registered on a new `paladin-ai | ModelFallbackConfig` `MIGRATION.md` 10.2
  row and allowlist entry, and on the existing `paladin-ai | AgentRuntimeDeps` row and entry
  (the second field after `cadence`).
- **BREAKING (`paladin-llm`): `FallbackChainError` gains the `EmptyStepModel { index }` variant**
  -- the enum was already `#[non_exhaustive]`, so a `match` with a wildcard arm is unaffected,
  but its only variant was a unit variant, so a numeric cast of a variant
  (`FallbackChainError::EmptyChain as isize`) stops compiling. Measured by cargo-semver-checks
  as `enum_discriminants_undefined_non_unit_variant` (Phase 50 plan 50-14; D-15, PARITY-06);
  registered on a new `paladin-llm | FallbackChainError` row and entry.
- **BREAKING (`paladin-ai-core`): `PaladinResult` gains `run_metadata: BTreeMap<String, String>`,
  directly after `served_by`** -- a full struct literal must add `run_metadata: BTreeMap::new()`
  (`..Default::default()` sites are unchanged; `Default` and `PaladinResult::new` give an empty
  map) (PARITY-02; Phase 50 plan 50-18, owner reading R-1). The struct stays constructible and
  is still not `#[non_exhaustive]`. Measured by cargo-semver-checks as
  `constructible_struct_adds_field` on `PaladinResult.run_metadata`; registered by extending the
  existing `paladin-ai-core | PaladinResult` `MIGRATION.md` 10.2 row and allowlist entry. The
  consumer takes it in its single move to v0.11.0.
- **BREAKING (`paladin-ports`): `LlmError::EmptyCompletion` and `LlmError::Refusal` are
  `#[non_exhaustive]` struct variants that carry the bill of a billed-but-failed call** (G-50-5a,
  PARITY-05; Phase 50 plans 50-25 and 50-26). `EmptyCompletion(String)` becomes
  `EmptyCompletion { detail, billed }` and `Refusal { provider, model, detail }` gains `billed`, an
  `Option<Box<BilledUsage>>`. The new `BilledUsage { model, usage, cost }` holds the usage of a call
  the vendor answered and charged for even though it returned no text or refused, so it is no
  longer lost. Build the variants with `LlmError::empty_completion(..)` / `LlmError::refusal(..)`
  (plus `with_billed_usage`), match them with `EmptyCompletion { .. }` / `Refusal { .. }`, and read
  the bill with `error.billed_usage()`, which looks through `AllProvidersFailed`. `Display` and the
  `Permanent` classification are unchanged. Every adapter fills the bill on both paths, and it is
  priced and settled (plans 50-27 to 50-30; see *Fixed*). Measured by cargo-semver-checks
  as `enum_tuple_variant_changed_kind` and `enum_variant_marked_non_exhaustive` on
  `EmptyCompletion`, and registered on the `paladin-ports | LlmError` `MIGRATION.md` 10.2 row, its
  allowlist entries and the 10.8 consumer row DR-17.

### Known limitations

- **Phase 50 provider-parity limits (ADR-0061; `MIGRATION.md` 10.1 M-B-13 to M-B-22).** (1) Seven of
  the nine providers were probed on 2026-10-15; Ollama and OpenAI-compatible were skipped (no
  daemon or endpoint), so they have no seeded models and run on adapter-wide values. Every model
  the registry does not list does too, visibly unprofiled (`paladin.unprofiled_model`).
  (2) Usage-cap (quota) mapping is unverified for Kimi, Qwen, Grok, Ollama and OpenAI-compatible:
  no quota body was captured and the owner accepted each as unverified (owner reading R-2,
  2026-10-16); each keeps the shared status mapping and an override is a single `error_override`
  once a body is captured. (3) A caller that builds an `LlmRequest` directly gets omit, `warn!` and
  metadata, not a refusal. (4) Usage and billing: `TokenUsage.total_tokens` stays
  `prompt + completion` (D-02, kept by the owner). Every billed category a vendor reports is folded
  into those two counts, and the vendor's own total is the check on them: a disagreement is
  recorded under `paladin.usage_unreconciled` (plans 50-21 to 50-24; Anthropic, which reports no
  total, runs the containment checks only). Billed failures, hopped-past fallback bills and failed
  or timed-out engine attempts are priced and settled (plans 50-26 to 50-30; see *Fixed*). The one
  open item is Grok's vendor-computed `cost_in_usd_ticks` and `num_sources_used`, which are not
  parsed, so xAI's own cost is not compared with the Treasurer's price; the owner deferred it on
  2026-10-17 and it stays open on the `WINDOWS.md` ledger. (5) The retry counters are not unified: Anthropic and Gemini count total
  attempts, the other seven count retries after the first attempt. (6) The Grok and OpenAI
  temperature upper bounds, and every `top_p` and penalty span, are stated or contract-derived
  rather than measured edges; the Switching providers page labels each.

- **Phase 42 allowance halts are bounded, not exact (ALLOW-03, ALLOW-05; `WINDOWS.md` rows 65-67,
  ADR-0057).** Three limits are accepted and recorded. (1) The mid-run boundary check is a
  check-only read with no reservation, so runs admitted in the same instant can all start and each
  halts at its first boundary after the allowance is exhausted: overshoot is at most one
  top-level superstep's spend per run (including any nested Battalion run that superstep
  contains), and a per-superstep reservation hold is the deferred mitigation.
  (2) A true streamed `execute/stream` call is one provider call and is not cut mid-flight: its
  overshoot is that one call, and its terminal `done` carries an informational `halt_reason` only
  when the final usage crossed the derived figure, so it is not byte-identical to a pre-Phase-42
  `done` in every case. (3) A graph Paladin node on a model with no `treasurer.pricing` row settles
  nothing, so no allowance can bound it; price every model a metered principal can reach.

- **Tracing overhead still exceeds the ≤3% bar after the Phase 45 fixes (OBS-05).** Re-measured
  on the maintainer's machine on 2026-09-30 with the `paladin::trace` target enabled:
  **+19.36%** (log sink) and **+16.19%** (composite sink) against a 120.00µs untraced baseline on
  the same all-Function-node synthetic superstep benchmark. These figures supersede the
  `[0.10.0]` figures (+22.18% / +18.46%) for the next release; the two measurements are not
  distinguishable given the run-to-run noise on a shared machine. Even with serialisation fully
  skipped the sink path costs roughly +16% / +19%, so the remaining cost is not serialisation.
  Tracing sinks stay opt-in and `trace.state_values` stays default-off. The figure is
  accepted-pending the maintainer's acceptance at Phase 45 UAT; the I/O-bound re-scope of the
  bar remains deferred. Evidence:
  `.planning/phases/45-rustfs-swap-platform-observability-deviations/45-BENCH-EVIDENCE.md`;
  ledger row 61 (amends row 35).

## [0.10.1] - 2026-09-21

Patch release. Fixes the two defects that stopped the `v0.10.0` release pipeline partway through
(3 of 12 crates published) and adds the gate that would have caught the ordering defect before
merge. No library source change; no public API change.

### Fixed

- **`make api-surface` drifted off CI's pinned nightly.** The `api-surface` and
  `api-surface-update` Makefile targets called `scripts/extract-public-api.sh` without setting
  `PUBLIC_API_TOOLCHAIN`, so a local run rendered the baseline with the floating `nightly`
  while CI renders it with the dated `nightly-2026-09-20` pin. Once the local nightly moved past
  2026-09-21 (rustdoc now prints derived return types as `-> Self`), `make api-surface` reported
  hundreds of changed lines with no public item added, removed or changed — the exact drift the
  pin exists to prevent, reintroduced through the Makefile. The Makefile now defaults
  `PUBLIC_API_TOOLCHAIN` to the same dated nightly as `ci.yml` and passes it to both scripts;
  `PUBLIC_API_TOOLCHAIN=nightly-YYYY-MM-DD make api-surface` still overrides it. The script
  header and the CI job comment name the Makefile as the second holder of the literal, so the
  next pin move updates both. No public item changed; the baseline is untouched.

- **`paladin-battalion`'s publish-order defect (SHIP-06).** `crates/paladin-battalion/Cargo.toml`
  carried two *versioned* workspace `[dev-dependencies]` (`paladin-llm`, `paladin-storage`) that
  point forward in the publish order — `paladin-battalion` publishes before either of them, so
  `cargo publish` could not resolve them against the live registry, and the real `v0.10.0` release
  stopped there after publishing 3 of 12 crates. Both entries are now path-only, so Cargo omits
  them from the published manifest entirely and imposes no registry-ordering constraint; local
  dev/test builds still resolve them by path, unchanged.
- **`scripts/create-or-reuse-release.sh`'s `_cor_gh_call` EPIPE race.** The status-line extraction
  piped a captured GitHub API response through `head -n1` under `set -o pipefail`; a response body
  larger than the pipe buffer could trigger `head`'s early close and abort the whole script with
  `SIGPIPE` (exit 141) before the release body was ever read — the real failure mode hit on the
  `v0.10.0` release day. The extraction now uses pure bash parameter expansion, removing the
  subprocess and the pipe the race depended on entirely.
- **`API Surface Tracking`'s floating nightly.** The CI job installed whichever `nightly` was
  newest, and its baseline is rustdoc output. On 2026-09-21 a new nightly (rustc `bba531001`)
  began rendering derived return types as `-> Self`, and the required check went red on a
  documentation-only commit: 303 baseline lines differed with no public item added, removed or
  changed. The nightly is now chosen through one variable, `PUBLIC_API_TOOLCHAIN`: `ci.yml` sets it
  to a dated nightly and installs that same name, and `scripts/extract-public-api.sh` passes it to
  cargo as `+<toolchain>` (unset, it is the local `nightly`, as before). A non-nightly value is
  refused, because `cargo-public-api` would silently swap it for plain `nightly`.

### Added

- A new publish-order gate, `scripts/check-publish-order.sh` (wired into `make check-gates` and
  CI), that statically asserts every versioned workspace dependency — normal, build and dev — of
  every crate in the publish order appears earlier in that order, derived from `cargo metadata`
  rather than a second hand-maintained copy of the order. This is the check the `paladin-battalion`
  defect above should have failed before merge; it is proven red against the `v0.10.0` manifests
  and green on the fixed tree.

## [0.10.0] - 2026-09-18

**2026-09-20:** this tag's release run published only 3 of the 12 publishable crates
(`paladin-ai-core`, `paladin-ports`, `paladin-herald`) before stopping at the `paladin-battalion`
publish-order defect described under `[0.10.1]` above. Superseded by `v0.10.1`, which republishes
the full set at one coherent version.

### Behavioral changes

Five user-visible behavior changes ship in this release without requiring a code change. The
first four (`M-B-01`…`M-B-04`) are detailed, with a worked before/after example, in
[`MIGRATION.md` §9.1](MIGRATION.md#91-behavioral-changes-user-visible-without-code-changes); the
fifth (RAG rationing, below) results from the signature break registered in
[`MIGRATION.md` §9.2](MIGRATION.md#92-rust-api-changes-compile-affecting-the-x-10-register)'s
`paladin-memory` rows, with its own worked example in `docs/src/architecture/commissary.md`'s
"In-tree caller: RAG" section rather than a §9.1 table row.

- **M-B-01 — `EdgeCondition::Custom` no longer defaults to `true` when no evaluator is registered
  (BUG-01 fix).** Campaign/graph validation now fails, naming every unregistered condition, before
  any node executes. Register an evaluator via `CampaignExecutionService::with_evaluator` /
  `WarEngine::with_edge_evaluator`, or replace the condition with `Contains`/`Regex`/`Always`.
- **M-B-02 — Graceful shutdown is on by default.** On SIGTERM/SIGINT the process now waits up to
  `shutdown_grace` (default 30s, env `APP_ENGINE_SHUTDOWN_GRACE_SECS`) for in-flight engine runs to
  halt before exiting. Set `terminationGracePeriodSeconds` ≥ 2 × `shutdown_grace` in any Kubernetes
  Deployment manifest before rolling out this upgrade (both shipped manifests already ship `60`).
  Set `APP_ENGINE_GRACEFUL_SHUTDOWN=false` to restore the old immediate-exit behavior.
- **RAG retrieval output now carries a truncation marker and a shed record where it previously
  dropped silently (COMM-01, COMM-02, Phase 33).** `RagRetrievalService::retrieve_context` rations
  retrieved memories through a `Commissary::dispense` call instead of the old inline
  `content.len() / 4` byte-length estimate: a single memory larger than the whole `rag.max_tokens`
  budget is now **retained truncated** with the Commissary's own per-item marker, rather than
  dropped entirely — the exact opposite of the old behavior, which injected nothing for it — and
  every memory that does not survive rationing is recorded in `RagRetrievalResult::shed` and
  surfaced as a trailing omission line in the rendered prompt (both `format_for_prompt` and the
  facade's `format_retrieved_context`) whenever `shed` is non-empty. At an unchanged
  `rag.max_tokens`, the injected volume is now planned at the Commissary's pessimistic ratio (358
  tokens per 1000 bytes), so roughly 30% fewer bytes are planned for injection than the old
  byte-length estimate allowed at the same setting; `RagRetrievalResult::prompt_tokens` /
  `allotted_tokens` / `exact_tally` show the real, measured usage. No `rag.max_tokens` value needs
  to change to get this behavior — it applies at whatever budget is already configured.
- **M-B-03 — `tool_error_mode` defaults to `FeedToModel`, naming v0.9's existing behavior rather
  than changing it.** A failed Arsenal/handoff tool call was always fed back to the model and the
  run continued — that is unchanged. The only observable difference: the fed-back text is now
  redacted (bearer tokens, API-key shapes, `key=`/`token=` values, JWT-shaped triples) before the
  model ever sees it. Set `tool_error_mode = FailRun` to opt into failing the run on a tool error
  instead.
- **M-B-04 — Automatic per-superstep checkpointing for any graph executed through the new
  `WarEngine`.** Every superstep writes one `Waypoint` (a full `Battlefield` snapshot) to whichever
  `WaypointPort` backend is wired in. **Legacy `FormationExecutionService`, `PhalanxExecutionService`,
  `CampaignExecutionService`, and `Commander` execution paths are completely unaffected** — they
  write no Waypoints and their behavior is byte-for-byte unchanged. A v0.9 workflow gains no new
  persistence unless it is explicitly rebuilt against the new engine.

### Changed

- **Workspace MSRV floor raised from 1.85 to 1.88 (X-11.2 stop-and-flag resolution).** The
  declared 1.85 floor could not actually be satisfied: the exact `rmcp = "=2.1.0"` pin's
  `transport-child-process` feature reaches `process-wrap ^9.0`, whose every release requires
  rustc >= 1.87, and clearing RUSTSEC-2026-0009 requires `time` >= 0.3.47, which requires rustc
  >= 1.88. 1.88 is the lowest floor that satisfies both without a new security exception. The
  floor now lives in exactly one place — `workspace.package.rust-version = "1.88"` in root
  `Cargo.toml` — inherited by all ten crate manifests via `rust-version.workspace = true`, and
  `[workspace] resolver = "3"` guards against a future `cargo update` silently re-resolving above
  it. See [`MIGRATION.md` §9.3](MIGRATION.md#93-toolchain--dependencies) for the full dependency
  chain and the two rejected alternatives.

- **Custom edge conditions now fail closed instead of always-routing (M-B-01, BUG-01 fix).**
  `EdgeCondition::Custom(name)` previously evaluated to `true` on every run when no evaluator was
  registered — the edge silently always fired regardless of what the source Paladin actually
  produced. Both consumers (`CampaignExecutionService` and the `WarEngine`) now reject an
  unregistered `Custom` name at validation time, before any node executes, naming every offender.
  Register an evaluator via `CampaignExecutionService::with_evaluator` /
  `WarEngine::with_edge_evaluator`, or replace the condition with `Contains`/`Regex`/`Always`. See
  [`MIGRATION.md` §9.1, M-B-01](MIGRATION.md#91-behavioral-changes-user-visible-without-code-changes)
  for the worked before/after example.

- **Graph fingerprint bumped `v3` → `v4` (HITL-01, D-09).** The new `Gate` node's
  routing-relevant properties (`kind`, `output_field`, `choices`, `on_expire`'s discriminant) are
  now part of the hashed graph shape. A thread suspended under a `v3` fingerprint fails closed
  with `EngineError::GraphMismatch` on resume rather than being silently reinterpreted under the
  new hash — resume it against the graph it suspended with, or restart the run under the
  `v4`-fingerprinted graph.

- **Graph fingerprint bumped `v4` → `v5` (FT-04/FT-06, D-11).** Each node's `Aegis.on_error` and
  `Aegis.cache` (and the graph-wide `default_aegis`) are now part of the hashed graph shape,
  because they change what a run does; `retry` and `timeout` are deliberately excluded, so tuning
  either never makes `resume` fail with `GraphMismatch`. A thread suspended under a `v4`
  fingerprint fails closed on resume exactly as the `v3` → `v4` bump did.

- **Every token-usage carrier now reports the full prompt/completion/cache/reasoning split instead
  of a bare count (ACCT-01/ACCT-02/ACCT-03, Phase 31).** `PaladinResult.usage`,
  `NodeExecutionRecord.usage`, `TraceEvent::NodeFinished.usage`, `TraceEvent::RunFinished.usage`,
  `StreamingResponse.usage` (`#[non_exhaustive]`) and `ChunkMetadata.usage` (`#[non_exhaustive]`)
  all replace their former `token_count`/`total_tokens` bare-count field with a full `TokenUsage`
  (`prompt_tokens`, `completion_tokens`, `total_tokens`, plus optional `cache_read_tokens`,
  `cache_write_tokens`, `reasoning_tokens`). The HTTP edge follows: `ExecuteResponse.usage` is now
  a `TokenUsageResponse` DTO in place of `token_count: u32`. `TokenUsage::from_total` — the
  total-only constructor that discarded the split — is **deleted outright**, with no
  `#[deprecated]` replacement; every accumulator in the tree (the execution service's reasoning
  loop, Formation/Phalanx per-Paladin aggregation, the engine's `TraceDispatcher`) now saturates a
  real `TokenUsage` via its new `Add`/`AddAssign`/`Sum` impls instead of reconstructing a
  zero-split usage from a total. See
  [`MIGRATION.md` §9.2](MIGRATION.md#92-rust-api-changes-compile-affecting-the-x-10-register) for
  the full per-type register and every `cargo semver-checks` suppression.

- **`Commissary::new`/`Commissary::from_port` no longer take a caller-supplied exactness
  argument; the `HistoryTrimmer`/`Commissary` context-window resolvers are now one shared
  function (PRIM-01, PRIM-02, PRIM-04).** `TokenCounterPort` gained a defaulted
  `is_exact(&self) -> bool { false }` method (`TiktokenCounter` overrides it `true`,
  `HeuristicTokenCounter` inherits the default); `Commissary` now reads `Stockpile.exact_tally`
  live from `counter.is_exact()` instead of a fourth constructor argument, so `new` drops one
  positional parameter and `from_port` drops one too. Separately, `paladin_llm::window::resolve_context_window`
  — one pure, four-step precedence function (config table → provider capabilities → framework
  default or caller fallback, with an explicit `WindowFallbackPolicy` instead of a strict-bool
  flag) — now backs both `Commissary::new`'s window resolution (strict policy) and
  `HistoryTrimmer::resolve_limit` (lenient policy), replacing two independent inline `.or(...)`
  precedence walks with one; the facade's local `LimitSource` enum is gone, folded into the
  shared `WindowSource`. Six pre-refactor equivalence fixtures, committed green before either
  consumer was rewired, prove neither Commissary's resolved windows nor HistoryTrimmer's trims
  changed. See [`MIGRATION.md` §9.2](MIGRATION.md#92-rust-api-changes-compile-affecting-the-x-10-register)
  (the `paladin-llm | Commissary` row is marked `N/A` with no allowlist mirror — every
  discovery run recorded zero fired `cargo semver-checks` lints for it; see that section's note).

- **`RagRetrievalService::retrieve_context`/`retrieve_context_with_timeout` return a new
  `RagRetrievalResult` in place of their v0.9.0 return type; `format_for_prompt` now takes that
  struct as its parameter (COMM-01, COMM-02, COMM-04, Phase 33).** `RagRetrievalResult` carries the
  retained memories (each with the post-dispense `body` — render this, never `memory.content`),
  the shed record (`shed: Vec<ShedItem>`), and the Commissary's `Stockpile` accounting
  (`prompt_tokens`/`allotted_tokens`/`exact_tally`). A new `RagRetrievalError` enum surfaces
  Sanctum/Commissary/budget-conversion failures (plus `DuplicateMemoryId` when one search result
  set carries the same memory UUID twice — a typed error rather than a silent overwrite), and a new
  `with_token_counter(Arc<dyn TokenCounterPort>)` builder mirrors
  `PaladinExecutionService::with_token_counter` so a caller can inject an exact counter. No
  forwarding method and no `#[deprecated]` alias ship (ADR-0051 clean break) — see
  [`MIGRATION.md` §9.2](MIGRATION.md#92-rust-api-changes-compile-affecting-the-x-10-register) (the
  two `paladin-memory` rows, both marked `N/A` with no allowlist mirror for the same tool-coverage
  reason as the `Commissary` row immediately above) for the full per-row migration guidance.

### Added

- **Typed error taxonomy (FT-01).** `Transience { Transient, Permanent, Unknown }` in `paladin-core`,
  with table-driven `PaladinError::transience()` and `LlmError::transience()` reading typed fields
  only — never a message. Provider adapters now emit `LlmError::ProviderError { provider, status,
  message }` for every non-2xx status without a dedicated variant (408/429/5xx classify Transient,
  every other 4xx Permanent, by value), through one shared `map_http_status` helper that redacts
  credentials *before* bounding the excerpt. A node's failure travels as one structured
  `NodeError { node_id, attempt, transience, source }` — on the failed Waypoint
  (`WaypointStatus::Failed.node_error`), `RunOutcome::node_error()`, `EngineError::NodeFailed` and
  `BattalionError::Node` — while the persisted display line is unchanged. `PaladinError`, `LlmError`
  and `BattalionError` are now `#[non_exhaustive]` (registered deliberate-breaking in
  [`MIGRATION.md` §9.2](MIGRATION.md#92-rust-api-changes-compile-affecting-the-x-10-register)).
- **Aegis: per-node retry (FT-02).** `Aegis { retry, timeout, on_error, cache }` attaches to a node
  through `WarGraph::set_aegis` / `with_default_aegis` (a node's own entry wins wholesale — no
  field-level merge). `RetryPolicy` retries a failed attempt inside the same superstep with exact
  exponential backoff (`min(initial_interval × backoff_factor^(n−2), max_interval)` plus optional
  uniform jitter), gated by a `RetryPredicate` (`TransientOnly` default, `TransientAndUnknown`, or
  a registered `Custom` evaluator via `WarEngine::with_retry_predicate`). Attempts are isolated —
  a failed attempt's delta never reaches the Battlefield, every attempt reads the same snapshot,
  interceptors run once per attempt, no Waypoint is written between attempts — and are recorded
  as `NodeExecutionRecord.attempts: Vec<AttemptRecord>` with per-attempt `NodeStarted`/`NodeFinished`
  trace events. Retry is per task inside a Muster; a Parley is a success, never retried; a run
  cancelled mid-backoff aborts at once and resumes at attempt 1. See the
  [Aegis guide](docs/src/user-guides/fault-tolerance.md).
- **Per-attempt timeouts and the run-level budget (FT-03).** `TimeoutPolicy { run_timeout,
  idle_timeout }` bounds each attempt with a wall clock and a progress-aware idle window, named by
  a typed `TimeoutKind::{Run, Idle, EngineRun}`; progress flows through a new `HeartbeatHandle`
  (`ctx.heartbeat()` in Function nodes; `PaladinExecutionService` beats on every LLM completion,
  streamed chunk and Armament call through the new defaulted `PaladinPort::execute_observed`).
  `EngineLimits.run_timeout` (`EngineConfig.run_timeout_secs` / `APP_ENGINE_RUN_TIMEOUT_SECS`,
  declared in 0.10's Phase 23) is now enforced as `EngineError::RunTimeoutExceeded`, nesting outside
  every per-attempt bound; an attempt cut by the engine budget records `Timeout(EngineRun)` and is
  never retried.
- **Typed error handlers and compensation (FT-04).** `Aegis.on_error` runs on a node's *final*
  failure: `ErrorHandlerSpec::Route { to, error_field }` writes the structured `NodeError` JSON into
  a declared non-`Sum` field and places `to` in the next Vanguard in place of the failed node's
  static successors; `Absorb { fallback_delta }` merges a schema-validated delta and continues;
  `Custom(name)` awaits an `ErrorHandler` registered via `WarEngine::with_error_handler` over the
  pre-superstep Battlefield and honours whatever `Directive` it returns — including
  `NextStep::Parley`. Routed visits count against `max_node_visits`, so a compensation cycle
  terminates. On a worker template only `Absorb` and a delta-only `Custom` are allowed. Every
  wiring fault is a typed validation error listing all offenders before a node runs.
- **Model fallback: `FallbackLlmAdapter` (FT-05).** An ordered chain of `LlmPort`s exposed as one
  plain `LlmPort` (`paladin_llm::fallback`, ungated): hops on Transient/Unknown errors only,
  short-circuits on Permanent, reports exhaustion as `LlmError::AllProvidersFailed { attempts,
  last }` in chain order, never switches provider after a streamed chunk has been delivered, emits
  `TraceEvent::FallbackHop` plus a `warn!` per hop, and stamps the serving provider into the new
  additive `PaladinResult.served_by` (registered deliberate-breaking, D-26).
- **Node result caching (FT-06).** `Aegis.cache: CachePolicy { ttl, key }` serves a node's stored
  delta instead of executing it, recorded as `cache_hit: true` on the record and trace event. Keys
  are a versioned blake3 digest over the graph fingerprint, node id, rendered input (or Battlefield
  snapshot / `CacheKeySpec::Fields` subset), muster task and the Paladin's configuration, so a
  prompt or graph change is a miss by construction; `ttl` has a closed boundary; only a successful
  `Edges`-routed delta is stored; backend errors are best-effort (a `get` error is a miss, a `put`
  error is logged). New `NodeCachePort` (`paladin-ports`), `InMemoryNodeCache` and, behind the new
  `redis-cache` feature on `paladin-storage` (facade passthrough `redis-cache`, in no default set),
  `RedisNodeCache`; `WarEngine::with_node_cache` wires one, and a `cache` policy with no backend
  fails validation. The schema-level `FieldSpec.cache: CacheMarker::Deny` marker opts a field out
  (the documented `Append`-replay hazard on forks). `NodeCacheConfig` (`src/config/node_cache.rs`,
  `APP_NODE_CACHE_*`) selects the backend and is **off by default**.
- **Node-driven `Directive` routing (CF-02).** A `StateNode::run` now returns a `Directive` — its
  `StateDelta` plus a `NextStep` (`Edges`, `Goto`, `Muster`, `End`, or the not-yet-implemented
  `Parley`) — letting a node author its own routing instead of relying solely on static graph
  edges. `NextStep::Edges` is the default and reproduces pre-CF-02 behavior exactly.
  `NodeSpec::Paladin` nodes opt in via the new `DirectiveParser` (`PlainOutput` default,
  `StructuredDirective` for a documented JSON envelope). See the
  [Control Flow guide](docs/src/user-guides/control-flow.md).
- **Muster: dynamic worker fan-out (CF-03).** `NextStep::Muster` dispatches N worker tasks to a
  node registered via the new `WarGraph::add_worker_template`, each with an isolated payload
  (never merged into the Battlefield) addressed through the new `{muster.payload}` /
  `{muster.task_key}` template namespace. Bounded by the new `EngineLimits::max_muster_tasks`
  (default 100, configurable via `EngineConfig`/`APP_ENGINE_MAX_MUSTER_TASKS`).
- **Subgraph composition via `NodeSpec::Battalion` (CF-04).** A child `WarGraph` can be embedded
  as a single parent node, running to completion within one parent superstep and exchanging state
  only through the new `StateMap`'s declared `inputs`/`outputs` field pairs — everything else the
  child touches stays private.
- **LLM-evaluated edge routing and Commander Semantic strategy selection (CF-05).** The new
  `LlmDecisionEvaluator` resolves an `EdgeCondition::Custom` edge from a live model's answer
  against a closed, author-declared choice list, asking once per decision per superstep. Commander
  gained `StrategySelection::Semantic`, which prompts a model to name a Battalion strategy and
  falls back to the existing heuristic deterministically on any error or unrecognized answer. Both
  are off by default and reached only by constructing one in code — no environment variable or
  config field enables either.
- **`EngineConfig` (`src/config/engine.rs`).** Configures the `WarEngine`'s `EngineLimits` and
  `WaypointDurability`: `max_supersteps`, `max_node_visits`, `run_timeout_secs`,
  `waypoint_durability`, and `max_muster_tasks`, each with an `APP_ENGINE_*` environment override.
  `EngineConfig::default()` converts to exactly today's `EngineLimits::default()` and
  `WaypointDurability::Strict`, so a v0.9 configuration file boots v0.10 with identical behavior.

- **Waypoint retention is a public application-layer service.** `WaypointRetentionService`
  (`application::services::waypoint_retention`) owns the single definition of a protected
  Waypoint — a thread's latest plus every `AwaitingInput` entry — and passes the keep-set into
  the storage routine, which prunes on `WaypointPort::prune_thread` instead of the former
  delete-then-resave loop. `WaypointRetentionConfig` (`config::waypoint_retention`) configures
  it, with env overrides and validation. Additive API only (no pre-existing item changed);
  API-surface baseline regenerated to match.

- **Human-in-the-loop pause and resume: the `Gate` node and typed `resume_with` (HITL-01,
  HITL-02).** `NextStep::Parley` now really suspends a run instead of failing it: the emitting
  superstep's deltas merge, a Waypoint with `status: AwaitingInput { parleys, responses }` is
  persisted, every resource for the run is released, and the run survives full process
  termination — resumable from a different process instance over the same `WaypointPort`. A new
  first-class `NodeSpec::Gate` node renders its prompt/payload from the Battlefield and is the
  primary approval-gate building block: one `Gate` plus two conditional edges is a complete
  approval gate. `WarEngine::resume_with(graph, thread, responses)` validates every submitted
  response totally before persisting anything (unknown/already-answered/wrong-shape/expired, each
  a distinct typed `EngineError`), persists a valid-but-partial submission as a same-superstep
  `AwaitingInput` Waypoint chain, and evaluates each request's `on_expire` policy
  (`FailRun` | `ResumeWithDefault`) lazily at resume time — no background timer. A Paladin node can
  also raise a parley through the structured directive envelope's `next.parley` key and read the
  answer back through a new `parley.` `InputMapping` namespace, reserved at graph-validation time
  exactly like the existing `muster.` namespace. See the
  [Parley & Chronicle guide](docs/src/user-guides/parley-and-chronicle.md).
- **Chronicle: inspectable, forkable execution history (HITL-03).** `Waypoint`/`WaypointSummary`
  gain an additive `fork_of: Option<WaypointId>` branch marker; `WarEngine::replay`/
  `WarEngine::fork` re-enter the superstep loop from any past Waypoint, each producing a new
  branch while the original chain stays byte-identical (a hard, tested invariant) — `fork` merges
  a caller-supplied `StateDelta` edit before the first forked superstep, letting a "what-if" edit
  flip a conditional edge's routing. `ChronicleService::{history, inspect, latest_on_branch}`
  exposes this as a thin, port-only read facade with no engine dependency. A branch's
  `NodeSpec::Battalion` children run under `ThreadId::child_on_branch`, so a fork's subgraph
  children never share Waypoints with the mainline's.
- **Graceful shutdown (HITL-04).** A mid-superstep cancellation now races the whole in-flight
  batch of node tasks against one shared `shutdown_grace` deadline (default 30s, tunable via
  `EngineConfig`) instead of a per-node timeout; a node still running past the deadline is aborted
  and recorded `NodeOutcomeKind::Skipped { reason: "shutdown" }`, its id re-listed in the Halted
  Waypoint's vanguard so `resume` re-executes it exactly once. `ShutdownCoordinator`
  (`paladin-battalion::engine::shutdown`) tracks every in-flight run; both `paladin-server`'s
  `shutdown_signal` and `ServiceRunner::wait_for_shutdown` cancel the same coordinator on
  SIGTERM/SIGINT and wait up to `shutdown_grace` for the batch to drain. Two new env vars:
  `APP_ENGINE_SHUTDOWN_GRACE_SECS` (default `30`) and `APP_ENGINE_GRACEFUL_SHUTDOWN` (default
  `true`; set `false` to restore the old immediate-exit behavior). Both shipped Kubernetes
  manifests now declare `terminationGracePeriodSeconds: 60` (2× the default grace). See
  [`MIGRATION.md` §9.1, M-B-02](MIGRATION.md#91-behavioral-changes-user-visible-without-code-changes)
  for the worked before/after example.
- **Threads over HTTP (HITL-05).** `paladin-web` gains three routes behind the same
  authentication middleware `/v1/agents/*` already uses: `GET /v1/threads/{id}/state`,
  `POST /v1/threads/{id}/resume` (returns `202 Accepted { thread_id, state_url }` immediately —
  the engine continuation runs as a background task, never holding the connection open; a client
  polls `.../state` for the outcome), and `GET /v1/threads/{id}/history` (paginated, `limit` ≤
  100, opaque cursor). `POST /v1/threads/{id}/resume` additionally requires an admin-role
  credential and answers `403` to an authenticated non-admin caller, while
  `GET /v1/threads/{id}/state` and `GET /v1/threads/{id}/history` remain reachable by any
  authenticated role — an interim narrowing of this phase's own D-24 decision, applied because no
  per-thread ownership exists yet to scope against, with PLAT-06 (Phase 27) named as the successor
  that replaces it. See [`MIGRATION.md` §9.6](MIGRATION.md#96-http-api) for the status-code
  registry. Backed by a new `ParleyPort` (`paladin-ports`) with zero `paladin-battalion`
  dependency; `paladin-server` wires a real backend via the new `WaypointStoreConfig`
  (`APP_WAYPOINT_STORE_BACKEND=sqlite|postgres`, disabled by default — every thread route answers
  `501 not_implemented` naming the config key until an operator sets it). `openapi.json`
  regenerated with the three new paths; every pre-existing `/v1/agents/*` path is unchanged.
- **Execution middleware chain (RT-01, RT-02).** `PaladinExecutionService` gains an ordered
  `Vec<Arc<dyn ExecutionMiddleware>>` (`with_middleware`/`with_middleware_chain`) hooking
  `before_model`/`after_model`/`around_tool` — onion-ordered, short-circuiting on `Finish`, with
  per-run state living on the context rather than the (stateless, `Arc`-shared) middleware itself.
  An empty chain reproduces v0.9's rendered prompt bytes, port call count and `PaladinResult`
  exactly. Applies automatically to a `NodeSpec::Paladin` node dispatched through a `WarEngine` —
  no engine-side registry, documented as the second of two independent hook layers alongside
  `NodeInterceptor` (see the [Agent Runtime guide](docs/src/user-guides/agent-runtime.md)).
  Built-ins: `ModelCallLimit`/`TokenBudget` (new `StopReason::CallLimit`/`TokenBudget` variants,
  both `is_successful() == true`), `ToolCallLimit` (denies via `ToolFlow::Deny`, never fails the
  run), `Guardrail` (`Regex`/`Predicate` rules over prompt/response, `Fail`/`Redact`/`Finish`,
  patterns compiled once under an explicit size bound), and retry/fallback middleware delegating
  to Phase 25's `RetryPolicy`/`FallbackLlmAdapter` without duplicating logic. Every built-in is
  configured through one grouped `AgentRuntimeConfig` (`APP_AGENT_RUNTIME_*`), every section
  `enabled: false` by default — a v0.9 config boots v0.10 with an empty chain
  (`build_chain_on_a_default_config_returns_an_empty_chain`).
- **Context-window management (RT-03).** A synchronous, infallible `TokenCounterPort` (heuristic
  default; the existing `content-processing`-gated tiktoken counter now also implements it — no
  new dependency), a stable `HistoryTrimmer` that never splits a message, and a compounding
  `SummarizationMiddleware` persisting summaries to Garrison via the new `GarrisonEntry.is_summary`
  field (`#[serde(default)]`, additive SQLite column `002_add_garrison_is_summary.sql`) —
  degrading to trimming, never failing the run, on summarizer failure.
- **Vault: cross-session namespaced memory (RT-04).** New `VaultPort` (put/get/delete/list/search)
  with `InMemoryVault`, `SqliteVault` (`003_create_vault_tables.sql`) and an ungated `SemanticVault`
  composing an existing `SanctumPort` + `EmbeddingPort`, all sharing one contract suite.
  Confinement is structural: a host-issued `RunScope` grants a `Namespace` subtree, and
  `ConfinedVault` rejects any call outside it with `VaultError::NamespaceDenied` before the inner
  store is ever touched (attack-tested: a sibling or parent namespace is always denied). New
  `vault_get`/`vault_put` Armaments (via the new `InProcessArsenal` closure-backed `ArsenalPort`
  and `CompositeArsenalPort`) take an absolute namespace argument. `PaladinPort::execute_scoped`
  (defaulted) carries the grant through the engine to `NodeContext::vault()`.
- **Structured output (RT-05).** `execute_structured<T: DeserializeOwned + JsonSchema>` via a new
  `StructuredExecutorPort` (deliberately not on `PaladinPort`), schemas from `schemars::schema_for!`
  (new direct facade dependency `schemars = "1.2"`, zero new lockfile packages — already resolved
  via `rmcp`), a bounded repair loop (`PaladinError::StructuredOutputInvalid`, raw output
  preserved), and native `response_format` on `LlmRequest` (new `#[non_exhaustive]` field, wired
  for OpenAI/compat-engine/DeepSeek/Gemini; Anthropic has no native mode and relies on the
  prompt-level instruction block — see the per-provider table in the Agent Runtime guide). A
  `NodeSpec::Paladin.output_schema` writes the engine's parsed JSON to `output_field`
  (`GRAPH_FINGERPRINT_VERSION` bumped `v5` → `v6`).
- **Provider conformance close-out (RT-06).** A shared `ConformanceFixture` +
  `llm_conformance_suite!` macro (`paladin-llm::conformance`) measures the shipped
  OpenAI-compatible/Gemini/Ollama paths against one fixed case list (success, streaming assembly,
  mid-stream errors, `401`/`404`/`400`/`402` dedicated mappings, `408`/`429`/`5xx` transient-by-value,
  credential redaction, no credential-header redirect) and closes only the gaps it measures — no
  adapter rebuilt. The Ollama recipe (env-probed `tests/integration/ollama_docker_test.rs`, CI's
  `ollama-integration` job) is documented in the Agent Runtime guide rather than duplicated.
- **`reasoning_agent` preset and tool-call protocol (RT-07).** `paladin::presets::reasoning_agent(llm,
  arsenal, opts)` assembles a runnable `ReasoningAgent` from an executable `Arc<dyn ArsenalPort>` in
  a ≤15-line, `{{#include}}`-compiled doc example. A prompt-level `ToolCallProtocolMiddleware` +
  `FinishOnPlainAnswerMiddleware` pair (opt-in; installed by the preset) makes the reasoning loop's
  tool branch reachable for a shipped provider without any wire-level change — ADR-0042's deferred
  native tool calling is untouched. `tool_error_mode` (`FeedToModel` default, `FailRun` new opt-in
  raising `PaladinError::ArmamentFailed`) names v0.9's existing feed-back-and-continue behavior
  rather than changing it; the fed-back text is now redacted (bearer tokens, API-key shapes,
  `key=`/`token=` values, JWT-shaped triples) before being bounded — see
  [`MIGRATION.md` §9.1, M-B-03](MIGRATION.md#91-behavioral-changes-user-visible-without-code-changes).
- **`TokenCounterPort::is_exact(&self) -> bool` (PRIM-01).** A defaulted method (`false` by
  default) that lets a counting adapter declare whether its `count` result is the model's own
  exact tokenizer tally or an approximation. `TiktokenCounter` overrides it `true` (scoped to the
  encoding resolved at `new(model)`); `HeuristicTokenCounter` relies on the trait default. See
  [`MIGRATION.md` §9.2](MIGRATION.md#92-rust-api-changes-compile-affecting-the-x-10-register).
- **`paladin-memory` gains an unconditional production dependency on `paladin-llm`
  (`default-features = false`) (COMM-01, Phase 33).** `RagRetrievalService` calls
  `Commissary::dispense` directly to ration retrieved memories — the workspace's first
  unconditional production lateral adapter-to-adapter crate edge (`paladin-battalion` takes
  `paladin-llm` as a dev-dependency only; `paladin-content` takes it optionally behind its `llm`
  feature). No cycle: `paladin-llm` depends only on `paladin-core` and `paladin-ports`; the
  featureless dependency keeps `reqwest`/`rand` out of `paladin-memory`'s build.
- **The Commissary prompt-budgeting types are now re-exported from the `paladin` facade
  (Phase 32).** `Commissary`, `CommissaryError`, `CommissaryPlan`, `Consignment`,
  `ConsignmentItem`, `DispensedItem`, `ShedItem`, and `Stockpile`.
- **The shared context-window resolution types are now re-exported from the `paladin` facade
  (Phase 32).** `ResolvedWindow`, `UnknownContextWindow`, `WindowFallbackPolicy`, `WindowSource`,
  and `resolve_context_window`, sourced from `paladin_llm::window`.

### Removed

- **Legacy fallible `garrison::TokenCounter` trait and `TokenCounterFactory` deleted outright, no
  deprecated replacement (PRIM-03).** `paladin-memory`'s pre-`TokenCounterPort` counting contract
  — the `TokenCounter` trait (`count_tokens`, `model_name`) and its `TokenCounterFactory`
  (`for_model`/`supported_models`/`is_supported`) — is removed with no `#[deprecated]` shim and no
  forwarding alias, per ADR-0051's clean-break authority for Phases 31-33. `TiktokenCounter`'s
  only counting path is now its `TokenCounterPort` implementation, with the BPE lookup and
  per-string cache inlined directly into `count`; `TokenCounterPort` is now the only counting
  contract in the workspace. Both types sit behind the `content-processing` feature, so this
  removal is invisible to a default-features build; enable `content-processing` and migrate any
  caller of the removed trait/factory to `TokenCounterPort` directly. See
  [`MIGRATION.md` §9.2](MIGRATION.md#92-rust-api-changes-compile-affecting-the-x-10-register).

### Fixed

- **`ToolResultFormatter` now redacts-then-bounds every tool text path, not just the `Err` path
  (26-REVIEW.md CR-01/WR-03).** The redact-then-bound control RT-07 introduced for a tool's
  `ArsenalError`/handoff failure text (`format_error`) was not applied to `format_result`'s
  `ArmamentResult { success: false, .. }` business-failure `Error:` field, nor to its successful
  `Output:` field — both embedded tool-supplied text raw. A shared `sanitize_tool_text` helper now
  covers all three: `format_error`, `format_result`'s `Error:` field, and `format_result`'s
  `Output:` field.
- **`key=`/`token=` redaction no longer misfires on ordinary words (26-REVIEW.md WR-01).** The
  pattern matched any word ending in `key`/`token` directly followed by `=` (`monkey=5`,
  `donkey=3`, `turkey=roast`, `jockey=true`), corrupting benign tool-error text fed back to the
  model. A word-boundary check (non-alphanumeric or start-of-string immediately before the marker)
  now excludes these while still catching `api_key=`/`access_token=`.
- **A later `after_model` `Finish` no longer lost to an earlier `before_model` `Finish`
  (26-REVIEW.md CR-02).** When a middleware finished the run early from `before_model`, the reached
  prefix's `after_model` pass still ran (per the onion-chain contract), but its own `Finish` result
  was discarded — the run always reported the *original* `before_model` `Finish`'s `stop_reason`,
  even if a later `after_model` hook (e.g. a `Guardrail` rule) requested a different one. The
  `after_model` pass's own `FinalResult` now wins when present, mirroring the already-correct
  sibling post-model-call path.
- **Two token-usage under-reports corrected (ACCT-02/ACCT-03, Phase 31).**
  1. **Battalion per-Paladin token split was always zeroed.** `Formation`/`Phalanx`'s aggregation
     path built each `BattalionResult.per_paladin_tokens` entry from a bare total via
     `TokenUsage::from_total(total)`, which always left `prompt_tokens`/`completion_tokens` at `0`
     even though the real split was available on the underlying `PaladinResult`. The real
     `result.usage` split is now inserted directly, with no reconstruction step.
  2. **Anthropic's `prompt_tokens` excluded cached input, under-reporting the billed figure.** The
     adapter previously reported `prompt_tokens = input_tokens` alone; Anthropic's own
     `input_tokens` field EXCLUDES cache reads and cache writes, both of which the API still
     bills. `prompt_tokens` is now `input_tokens + cache_read_input_tokens +
     cache_creation_input_tokens` (saturating) — the actual billed input. **Before/after:** a call
     that previously reported `prompt_tokens: 85` with a 512-token cache read now reports
     `prompt_tokens: 597`; a consumer computing its own cost estimate from `prompt_tokens` will see
     a LARGER number for any call that hits the prompt cache, and that larger number is the one
     Anthropic actually billed. See
     [`MIGRATION.md` §9.2](MIGRATION.md#92-rust-api-changes-compile-affecting-the-x-10-register).
- **A failed-tool error's reason is now redacted and bounded like the text already fed back to
  the model.** When a tool call is configured to fail the run rather than report the failure back
  to the model, the resulting error's reason previously carried the upstream tool's raw error text
  verbatim — including anything credential-shaped an upstream tool's own error message happened to
  contain. It now passes through the same redact-then-bound sanitizer the model-facing failure
  path already used, so a credential in an upstream tool's error message no longer reaches the
  error surface unredacted.

### Documentation

- **New guide: WarEngine — Battlefield State & Superstep Execution.** Covers `Battlefield` state
  and superstep merge semantics, `Waypoint` full-snapshot checkpointing after every superstep and
  its `(ThreadId, WaypointId)` addressing scheme, the three `WaypointPort` backends,
  `EngineConfig`/`EngineLimits` (`max_supersteps`, `max_node_visits`, `run_timeout_secs`,
  `waypoint_durability`, `max_muster_tasks`) with their `APP_ENGINE_*` environment overrides, and
  the graph-fingerprint scheme that invalidates a resumed run's checkpoints when its structure
  changes. Linked from the User Guides nav, with runnable, compile-verified examples.
- **Getting Started and API Reference brought current with the v0.10.0 tree.** Every dependency
  pin and MSRV statement now reads v0.10.0 / Rust 1.88; the feature-flag and crate inventories are
  regenerated from the workspace `Cargo.toml` manifests (previously-undocumented flags such as
  `otel`, `dev-ui`, `redis-cache` and `storage-postgres` are now listed); the stable-API catalogue
  is rerooted onto the live crate paths.
- **User Guides and Architecture pages corrected against the shipped API.** Constructor and trait
  samples that no longer compiled (Garrison attachment, Arsenal armament results, the Herald
  trait, Commander construction, RAG retrieval) now run through compile-verified examples; the
  domain-model page documents the engine's new state entities (`Battlefield`, `Waypoint`, `Aegis`,
  `TraceRecord`) alongside the existing ones.
- **Deployment and Operations pages rebuilt on the real CI/CD and tracing surface.** The CI/CD
  guide now tables every job the live workflows actually run instead of an illustrative sample; the
  monitoring and troubleshooting pages point at the tracing export the release ships (an optional
  OpenTelemetry OTLP sink behind the `otel` feature) rather than a dependency that does not exist.
- **Contributing gained an Architecture Decisions index.** A new page tables the ADRs that change
  what a crate consumer or operator sees, linked directly after the retitled Adapter Development
  Guide (previously mislabeled "Architecture Decisions" although it was always an adapter
  walkthrough).
- **Appendix pages rebuilt from live output and corrected import paths.** The CLI reference pages
  now carry verbatim `--help` captures of the shipped `paladin-cli` binary in place of hand-written
  command syntax; the port and adapter import paths used across the appendix's setup and migration
  guides are corrected to the paths that actually compile against the workspace crates.
- **Five appendix pages recorded as historical rather than corrected.** The doc-coverage report,
  the Milestone 7 build-baseline snapshot, the legacy contributing guide, and the `paladin user`
  CLI/REST pages describe surfaces the shipped v0.10.0 binary no longer has (or, for the coverage
  report and build baseline, describe a point-in-time measurement rather than a maintained page).
  Each now carries a banner naming its live replacement — none was deleted; every existing link to
  these pages still resolves.
- **The generated API documentation now builds warning-free, and stays that way.** `cargo doc`
  previously emitted dozens of broken-link and malformed-markup warnings across the workspace
  under both the default feature set and the full feature set; every one is fixed, and the
  zero-warning bar is now enforced in three places so the count cannot silently regrow: locally
  through the code-quality checks, at push time through a pre-push hook, and in CI as part of the
  required lint job.
- **The examples gallery grew fourteen new runnable programs**, covering engine configuration and
  checkpointing, control flow and dynamic routing, human-in-the-loop gating and thread replay,
  graceful shutdown, the agent runtime and its middleware hooks, schema-validated structured
  output, the Platform API client and webhook signature verification, the node-result cache,
  observability and distributed tracing (including OpenTelemetry export), and evaluation
  scenarios. The gallery index now lists every program in the directory, with what it demonstrates
  and how to run it.
- **The two in-process HTTP host examples now mount the same routers the shipped server mounts**,
  so they exercise the real request-handling surface rather than a partial stand-in.
- **The examples gallery index is corrected against the current release**: the stated minimum Rust
  version and the documented result-field names now match what the shipped crates actually
  require and return.
- **Documentation currency work closed six remaining deferred prose defects, filled in the last
  nineteen missing worked examples, and recorded a known documentation-lint gap.** Six mdBook
  pages were corrected against the shipped API: the provider contribution guide's adapter import
  paths, the testing guide's `tests/` directory tree, the CLI configuration appendix's Garrison
  and Arsenal troubleshooting entries, the `OpenAIAdapter` type name corrected everywhere it was
  miscased across the book, and the deployment guide's CI/CD YAML fragments now captioned
  illustrative rather than presented as literal, runnable configuration. Nineteen public builders,
  ports and services gained worked `# Examples` doctests, and a new code-quality gate keeps every
  future one from shipping without one. The decision record for the `cargo doc` zero-warning bar
  now names the eight crate-level documentation-lint suppressions still in force across five
  crates, with their per-crate hidden diagnostic counts and the reason each is knowingly kept for
  this release rather than cleared.

### Known limitations

- **Tracing overhead exceeds the ≤3% bar (Phase 28, PRD 07 acceptance criterion 6).** Measured
  superstep overhead with tracing enabled: **+22.18%** (log sink), **+18.46%** (composite sink), on
  an all-Function-node synthetic superstep benchmark with no LLM latency to amortize against (see
  `.planning/phases/28-observability-tooling/28-BENCH-EVIDENCE.md`). **Accepted as a documented
  deviation for v0.10.0**, per maintainer sign-off at Phase 28 close-out UAT (2026-09-09): tracing
  sinks are opt-in (no sink configured → no overhead) and `trace.state_values` defaults off, so no
  v0.9 workflow and no default v0.10 deployment pays this cost. Follow-up: re-scope the bar to an
  I/O-bound superstep and re-measure. See
  [`docs/src/operations/observability.md`](docs/src/operations/observability.md#known-limitations)
  for the full disposition.

## [0.9.0] - 2026-09-01

**First stable release since 0.5.1 (2026-06-04), and the first cut by the rebuilt release
pipeline.** Versions 0.6.0, 0.7.0 and 0.8.0 were finalized in this changelog but never tagged or
published; 0.8.1 existed only as the rc.1–rc.5 prerelease line used to prove the pipeline work
below (their sections follow this one). From this release forward, release version numbers are
reconciled with the project's planning milestones — 0.9.0 is the "Security Tooling" milestone.

### Security

- **Publishing to crates.io no longer uses a long-lived credential.** The `publish-crates` job
  mints a short-lived token per run from its GitHub OIDC identity via crates.io Trusted
  Publishing, under a `crates-io` GitHub Environment restricted to `v*.*.*` tags. The old
  publish-scoped token was revoked and the `CARGO_REGISTRY_TOKEN` repository secret deleted
  (both 2026-08-27, operator-confirmed at the registry); the branch that let a release finish
  green while silently publishing nothing was removed. All eleven publishable crates —
  `paladin-herald` now included in the publish order — carry a Trust Publisher Configuration.
  See [`docs/src/appendix/release-automation.md`](docs/src/appendix/release-automation.md).
- **CodeQL Rust static analysis runs on every pull request, advisory-only.** The scanner was
  measured against a five-class planted-vulnerability probe before any adoption decision and
  **disqualified as a merge-gating Rust SAST** at CodeQL 2.26.3 / `rust-queries` 0.1.40 (SQL
  injection, path traversal and regex injection never fired, across four independent
  measurements with 385/385-file coverage proven on every run). The scan is retained for its one
  reliably-working class (hardcoded credentials) behind a governed dismissal register
  (`.github/CODEQL-DISMISSALS.md` + offline guard); the manual credential-handling review
  remains the primary control. See `.github/instructions/security.instructions.md`.

### Added

- **A pre-publish consistency gate.** No crate is published until the tag, all eleven manifest
  versions, the root and ten per-crate changelog sections, and the tagged commit's recorded CI
  conclusion agree (`scripts/check-release-consistency.sh`, run as a `release.yml` job that
  `publish-crates` structurally cannot bypass, and locally via `make check-release-consistency`).
  Every mismatch is reported in one pass.
- **Idempotent release re-runs and a recovery runbook.** `create-release` looks the GitHub
  release up by tag and reuses it (no more hard failure on retry); already-published crates are
  detected from crates.io registry state with a bounded index-visibility poll (replacing
  error-prose matching and a fixed `sleep 20`); the publish job emits a per-crate outcome table
  and fails a run in which no crate moved. The stuck-halfway runbook, including the yank policy,
  is at [`docs/src/appendix/release-recovery.md`](docs/src/appendix/release-recovery.md) — and
  was proven by live recovery rehearsals (0.8.1-rc.3/rc.4).
- **Real, verifiable release artifacts.** The release body is extracted from this changelog's
  section for the tagged version (a missing section fails the run — no commit-log fallback);
  `paladin`, `paladin-cli` and `paladin-server` are built with the features their targets
  require, with existence asserts before archiving; the container image is referenced by its
  immutable `sha256:` digest; an aggregated `SHA256SUMS` ships with one-command verification
  instructions; and the attached CycloneDX SBOM is identified as covering the root `paladin-ai`
  package. Proven end-to-end on 0.8.1-rc.5 — the first fully-green release run in this
  project's history.

### Changed

- **The release workflow no longer uses archived actions.** `actions/create-release@v1` and
  `actions/upload-release-asset@v1` (archived upstream since 2021) are replaced by `gh`-CLI
  calls, and the `upload_url` plumbing that served them is removed. Signing/build provenance was
  examined and deferred with recorded reasoning (`actions/attest-build-provenance` is the named
  future candidate).
- **Notable items consolidated from the 0.8.1-rc prerelease line** (full detail in the rc
  sections below): the Qwen adapter's default `base_url` is the Singapore (international)
  DashScope endpoint with `DASHSCOPE_BASE_URL` as the region override, Qwen's declared
  temperature range narrowed to the measured `[0.0, 1.99]`, and the facade's `llm-*` provider
  flags now genuinely gate their adapters (the default build still compiles `openai`,
  `anthropic`, `deepseek` — no consumer action required; ADR-0046).

## [0.8.1-rc.5] - 2026-08-31

## [0.8.1-rc.4] - 2026-08-29

## [0.8.1-rc.3] - 2026-08-28

### Security

- **Publishing to crates.io no longer uses a long-lived repository secret.** The `publish-crates`
  job in `.github/workflows/release.yml` now mints a short-lived (~30 minute) token per run from
  its own GitHub OIDC identity via crates.io Trusted Publishing, under a `crates-io` GitHub
  Environment restricted to `v*.*.*` tags. The old publish-scoped crates.io token ("Paladin") was
  revoked and the `CARGO_REGISTRY_TOKEN` repository secret was deleted, both on 2026-08-27; the
  branch that let a release finish green while silently publishing nothing (an absent secret
  skipping the publish job) was removed rather than reworded — that behavior no longer exists.
  `paladin-herald`, previously absent from the publish order, is now the eleventh crate in it, and
  all eleven crates carry a crates.io Trust Publisher Configuration pointing at this workflow and
  environment. See the credential history in
  [`docs/src/appendix/release-automation.md`](docs/src/appendix/release-automation.md#credential-history)
  for the full record.

## [0.8.1-rc.2] - 2026-08-27

## [0.8.1-rc.1] - 2026-08-26

### Changed

- **The Qwen (Alibaba DashScope) adapter's shipped default `base_url` is the Singapore
  (international) endpoint.** `QWEN_DEFAULT_BASE_URL` resolves to
  `https://dashscope-intl.aliyuncs.com/compatible-mode/v1`. This constant moved twice inside one
  week: Singapore → US (Virginia) on 2026-08-22, then back to Singapore on 2026-08-23, when the
  project's own credential was replaced with a Singapore-scoped key and the Virginia default it
  had just shipped started failing. Neither move settles the question for every operator —
  DashScope API keys are region-scoped and rejected with a well-formed `401` by every region
  except their own, so **whichever region this default names, an operator whose workspace is in
  a different region must set `DASHSCOPE_BASE_URL`** to their own endpoint:
  `https://dashscope-us.aliyuncs.com/compatible-mode/v1` (US/Virginia) or
  `https://dashscope.aliyuncs.com/compatible-mode/v1` (mainland China). See the "Region default"
  and "Reversal record" docs on `QWEN_DEFAULT_BASE_URL` in
  `crates/paladin-llm/src/qwen/adapter.rs` for the full endpoint table and why no single default
  here is ever the whole answer — the override and the diagnostic below are what actually protect
  every operator, not the choice of default.
- **`QWEN_DEFAULT_MODEL` stays `qwen-plus`, now for a stated reason.** Live-verified 2026-08-23
  against the shipped Singapore endpoint alongside the alternative candidate `qwen3.7-plus`: both
  are present in the live catalog and both accept every measured sampling parameter, so
  `qwen-plus` was kept as the rolling, generation-independent alias rather than switched to the
  generation-pinned `qwen3.7-plus`, which a future Qwen generation will eventually retire the way
  `moonshot-v1-8k` and `gemini-2.5-flash` were retired earlier in this phase.
- **Qwen's declared `temperature_range` narrows from `(0.0, 2.0)` to `(0.0, 1.99)`.** Live
  measurement against the shipped endpoint found DashScope's own accepted range is the half-open
  interval `[0.0, 2.0)` — a request carrying `temperature: 2.0` is rejected with
  `HTTP 400 InternalError.Algo.InvalidParameter`. Since `ProviderCapabilities`'s validation gate
  treats both endpoints of a declared range as inclusive, advertising `2.0` verbatim would let a
  legal-looking request through the local gate only to fail on the wire.

### Fixed

- **The facade's `llm-*` provider flags now actually gate their adapters.** Root `Cargo.toml`
  previously declared `llm-openai = []`, `llm-anthropic = []` and `llm-deepseek = []` as empty
  stubs while pulling `paladin-llm` in unconditionally (`Cargo.toml:55`, pre-fix) with
  `features = ["openai", "anthropic", "deepseek", "mock", "vision"]` — every build compiled all
  three provider adapters regardless of which flags were set. Each `llm-<provider>` flag now
  forwards into the matching `paladin-llm` feature (`llm-openai = ["paladin-llm/openai"]`, and the
  same shape for `anthropic`, `deepseek`, and the five providers Phase 17 added — `kimi`, `qwen`,
  `grok`, `ollama`, `gemini`, plus the generic `openai-compatible` provider), and the
  `paladin-llm` dependency line no longer hardcodes any provider feature. **The default build
  compiles the same three providers it did before — `openai`, `anthropic`, `deepseek` — so no
  action is required of any consumer.** See
  [ADR-0046](.planning/decisions/0046-facade-llm-feature-flag-wiring.md).

## [0.8.0] - 2026-08-12

### Changed

- **BREAKING: the agent API's `http.auth` bearer-token config key is renamed, with no
  compatibility alias.** `http.auth.jwt.enabled` is renamed to `http.auth.bearer_token.enabled`;
  the corresponding Rust type `paladin::config::agents::JwtAuthConfig` is renamed to
  `BearerTokenAuthConfig`, and `AuthConfig`'s `jwt` field is renamed to `bearer_token`. No
  `#[serde(alias = ...)]` or other compatibility shim is provided — a `config.yml` naming the old
  `jwt` key (as shipped in v0.6.0/v0.7.0) will fail to deserialize rather than being silently
  accepted. **Remedy:** rename the key from `jwt:` to `bearer_token:` in your `config.yml`. This
  corrects the config surface to match the mechanism it has always run: an opaque, server-issued
  bearer token verified in-process, never a signed or self-describing JWT. See
  [ADR-0040](.planning/decisions/0040-opaque-bearer-token-mechanism.md).

- **Licence: the project is now dual-licensed `MIT OR Apache-2.0`, additive to the existing MIT
  grant.** The root package and all ten library crates (`paladin-ai`, `paladin-ai-core`,
  `paladin-ports`, `paladin-battalion`, `paladin-herald`, `paladin-llm`, `paladin-memory`,
  `paladin-storage`, `paladin-notifications`, `paladin-content`, `paladin-web`) now declare
  `license = "MIT OR Apache-2.0"`. The root `LICENSE` file (MIT text) is renamed to `LICENSE-MIT`
  with its history preserved via `git mv`; a new `LICENSE-APACHE` carries the verbatim Apache
  License, Version 2.0 text. This is an **additional grant to existing consumers, not a
  restriction** — everyone who already depends on the published `0.1.0` crates under MIT keeps
  that permission unchanged, and gains the option to instead rely on the Apache-2.0 grant (which
  includes an explicit patent license). Decided by the repository owner (`DF3NDR`) at a blocking
  checkpoint on 2026-08-08, confirming the licence policy recorded in
  `.project/Milestone_7-Production-Hardening/Epic_4/license-compatibility-decision-checklist.md`.
  See [ADR-0025](.planning/decisions/0025-licence-posture.md).

### Added

- **`GroveConfig.routing_model: Option<String>`** — the operator-configured LLM model used by
  Grove's `RoutingStrategy::LlmRouting` routing decisions, additive to the existing YAML/JSON
  config surface (`#[serde(skip_serializing_if = "Option::is_none")]`).
- **`GroveBuilder::routing_model(..)`** — the fluent setter for the field above.

### Changed

- **Breaking (runtime): Grove LLM routing now requires `routing_model` to be set.** A Grove whose
  `routing_strategy` is `RoutingStrategy::LlmRouting` must set `routing_model` in its
  configuration; until it does, calling `GroveExecutionService::execute()` — the entry point every
  caller uses — returns `BattalionError::RoutingError` naming the missing configuration, instead of
  silently defaulting to OpenAI's `gpt-4` as it did before this change. This configuration error is
  excluded from Grove's routing fallback handling: no `fallback_tree` substitution and no default
  agent selection, regardless of whether either is configured and would otherwise succeed.
  **Migration:** set `routing_model` in the Grove's YAML/JSON configuration (e.g.
  `routing_model: "claude-3-5-sonnet-20241022"` or `routing_model: "deepseek-chat"`), or pass it
  via `GroveBuilder::routing_model(..)` when building the Grove programmatically.
  **Scope:** only Groves that explicitly select `RoutingStrategy::LlmRouting` *and* do not set
  `routing_model` are affected — a default-constructed Grove is unaffected, since
  `RoutingStrategy::default()` is `KeywordMatch`, and every other Grove routing failure (a
  transient LLM call failure, unparseable JSON, a below-threshold confidence, or an absent
  `llm_port`) keeps its existing fallback behaviour unchanged.
  See [ADR-0013](.planning/decisions/0013-grove-routing-model.md).

- **Breaking (build): the `paladin` binary now requires the `cli` feature.** `cargo run` and
  `cargo build --bin paladin` no longer build that binary without `--features cli` — it now
  carries `required-features = ["cli"]`, the same gate its two siblings (`paladin-cli`,
  `paladin-server`) already had, making all three `[[bin]]` targets consistent with
  ADR-0019's three-binary architecture. **Remedy:** run `cargo build --bin paladin --features cli`
  (or `cargo run --features cli`) instead of the bare command. `Dockerfile` and `Dockerfile.chef`
  were updated to pass `--features cli` in their release build stage. Underneath this gate,
  `src/main.rs` was also migrated from `structopt` (removed from the workspace entirely) to
  `clap` v4, with identical flags (`-c` / `--config`, default `config.yml`) and an unchanged
  binary name (`smartcontent-aggregator`) — a caller's invocation and arguments do not change,
  only the feature requirement does. See
  [ADR-0023](.planning/decisions/0023-cli-dependency-isolation.md).
- **Breaking (library): `paladin-herald`'s table and coloured-markdown formatters moved behind
  features.** `paladin-herald` gained its first `[features]` section (`default = []`, `table`,
  `color`). `TableHerald` is now available only under the `table` feature, and `MarkdownHerald`'s
  coloured rendering path (status badges, bold fields, the coloured error heading) is now behind
  the `color` feature — `MarkdownHerald` itself stays constructible and functional without it,
  falling back to plain text. `JsonHerald` and the uncoloured `MarkdownHerald` remain available in
  a default (featureless) build. **Remedy:** add `features = ["table", "color"]` to the
  `paladin-herald` dependency, or depend on the root `paladin` crate's `cli` feature, which enables
  both. Two consequences a downstream consumer can observe: (1)
  `paladin::infrastructure::adapters::herald::TableHerald` is available only when the root `cli`
  feature is enabled; (2) `Settings::create_default_herald()` called with
  `herald.default_formatter = "table"` in a build without `cli` returns the existing
  `Unknown formatter 'table'. Valid options: json, markdown` error instead of constructing a table
  Herald. `paladin-herald` is published on crates.io, so this is a change to its default public
  API. See [ADR-0023](.planning/decisions/0023-cli-dependency-isolation.md).

## [0.7.0] - 2026-08-03

### Phase 12.1 — Complete the Paladin Arsenal MCP client (dogfood)

> **Provenance note (Phase 4, 2026-08-03):** "Phase 12.1" refers to the historical `.project/`-era
> milestone and epic numbering, not a GSD `.planning/phases/` phase. This project's GSD phases are
> numbered 1, 2, 3, 4… with no decimal sub-phases; GSD Phase 12 is unrelated (SUPPLY-01/SUPPLY-02).

Swaps the Arsenal's hand-rolled MCP JSON-RPC engine for the official `rmcp` SDK, adds a
real authenticated remote transport, and un-stubs tool execution — completing the MCP
client this project depends on for its own downstream Arsenal-MCP-client dogfooding.

#### Added

- **`MCPClient::connect_streamable_http`** — a real, authenticated remote MCP transport
  (Streamable-HTTP) with a bounded connect+handshake timeout, distinguishing
  `ArsenalError::AuthFailed` (401/403-shaped rejections) from general transport/protocol
  faults.
- **`MCPStreamableHttpAdapter`** — a thin fluent builder (`new(endpoint).with_bearer_token(..)
  .with_custom_headers(..).connect()`) mirroring `MCPStdioAdapter`'s shape for the remote
  transport. The bearer token is held in a `BearerToken` wrapper that zeroizes on drop and
  never derives `Debug` (redacted `{:?}` only).
- **Config-driven remote servers** — `arsenal.mcp_servers[].type: "streamable_http"` +
  `endpoint` + `auth_token_env` (an env-var NAME, never a literal secret) in `config.yml`/
  `.mcp.json`, and the CLI's `--mcp-streamable-http <url> [--mcp-auth-token-env <VAR>]` flags.
- **`examples/arsenal_streamable_http_tools.rs`** — a runnable example demonstrating the
  authenticated remote transport end-to-end (connect, discover tools, invoke a tool), with
  the bearer token sourced from an environment variable only.
- Hermetic Streamable-HTTP round-trip test against a real in-process `rmcp` server
  (`tests/integration/mcp_streamable_http_test.rs`), plus a `#[ignore]`'d live probe against
  `mcp.etherscan.io` for operator-run verification (`tests/integration/mcp_streamable_http_live_test.rs`).
- `ArsenalRegistry::list()` and a real, un-stubbed `ArsenalExecutionService::invoke` bridge
  routing tool calls through the connected `MCPClient`.

#### Changed

- **MCP engine swap**: the Arsenal's transport now performs the full spec
  `initialize -> notifications/initialized` handshake via `rmcp::ServiceExt::serve()` for
  every transport, closing the #1 correctness gap in the previous hand-rolled engine
  (which never performed this handshake).
- **`PaladinYamlConfig::validate()`** now accepts `arsenal.mcp_servers[].type: "streamable_http"`
  (previously rejected by the schema-validation allowlist before ever reaching the loader —
  a regression discovered while truthing up this changelog/the docs below).
- Documentation truth-up: `docs/src/user-guides/tool-integration.md`, `arsenal-tools.md`,
  `getting-started/configuration.md`, `appendix/cli-usage.md`, `appendix/cli-configuration.md`,
  `api-reference/stable-api.md`, and `appendix/integration-tests.md` now describe the real,
  implemented `streamable_http` + `auth_token_env` + `MCPClient::connect_streamable_http` flow.

#### Removed

- **`MCPSseAdapter`/`mcp_sse_adapter`** (and the `--mcp-sse` CLI flag) — retired entirely.
  This adapter was never real SSE or Streamable-HTTP; it was a mislabeled, unauthenticated
  plain-HTTP-POST adapter. The `"sse"` `server_type` value in `config.yml`/`.mcp.json` now
  fails loud with an actionable migration message ("Use 'streamable_http' instead") rather
  than silently constructing a since-removed adapter.
- The hand-rolled MCP JSON-RPC 2.0 types (`MCPMessage`/`MCPRequest`/`MCPResponse`/
  `MCPNotification`/`MCPCapabilities`/`ServerInfo`/`ToolInfo`/`MCPTransport`) — superseded by
  `rmcp::model::*` and rmcp's own transport abstraction.

## [0.6.0] - 2026-06-10

**Milestone 12 — Web API.** Paladin now ships an HTTP agent API **out of the box**: the
`paladin-server` binary (the `web-server` feature) serves a versioned (`/v1`), authenticated,
OpenAPI-documented surface for executing and managing resident agents — with container, compose,
and Kubernetes artifacts to deploy it. Epics 1–7 below.

### Milestone 12 — Epic 7: Deployment artifacts, examples & documentation

#### Added

- **Container image** — `Dockerfile.server` (multi-stage, `debian:12-slim`, non-root) building and
  running `paladin-server`, plus `docker/docker-compose.server.yml` and a `make docker-build-server`
  target.
- **Kubernetes manifests** — `k8s/server/` Deployment + Service + ConfigMap (+ `secret.yaml.example`)
  with liveness `/health` and readiness `/ready` probes.
- **Runnable example** — `examples/http_service_host.rs` boots the server in-process (hermetic, mock
  LLM) and exercises an agent; the deployment-topology doc-example now embeds the shipped router.
- **End-to-end tests** — `tests/web_server_e2e.rs` covering auth, buffered/streaming/jobs, health,
  errors, and the served spec/UI.

#### Changed

- The **HTTP service-host deployment docs** now describe the shipped `paladin-server` (routes, auth,
  config, Docker/k8s) instead of "compose your own endpoint".
- **Version:** all workspace crates bumped to **0.6.0**.

### Milestone 12 — Epic 6: OpenAPI specification & interactive docs

Publishes a machine-readable contract for the agent API and an interactive explorer, and introduces
the `/v1` version prefix as a stability boundary. Built in `paladin-web` with `utoipa`/`utoipa-axum`.

#### Changed

- **BREAKING (HTTP API):** the agent API now serves under a **`/v1`** prefix — `/v1/agents`,
  `/v1/agents/{id}/execute[/stream]`, `/v1/agents/{id}/jobs[/{job_id}]`. `/health`, `/ready`,
  `/openapi.json`, and `/docs` remain unversioned. (Pre-release; no released consumer is affected.)

#### Added

- **OpenAPI 3.1 spec** at `GET /openapi.json`, derived from the handlers (`#[utoipa::path]`) and DTOs
  (`ToSchema`) via `utoipa-axum`, including the error envelope and the `api_key` (`X-API-Key`) +
  `jwt` (bearer) security schemes.
- **Swagger UI** at `/docs`. Both endpoints are gated by `http.docs.enabled` (default true; unversioned
  and unauthenticated) — set it `false` to omit them in production.
- **Versioning/stability policy** (README): additive-only within `/v1`; breaking changes ship as
  `/v2`.
- **Spec drift guard**: a committed `crates/paladin-web/openapi.json` baseline and a test that fails
  on divergence; regenerate with `make openapi`.

#### Build

- `paladin-web` adds `utoipa`, `utoipa-axum`, and `utoipa-swagger-ui`.

### Milestone 12 — Epic 5: API security & authorization

Secures the agent HTTP API with authentication, per-agent authorization, and an admin gate on
runtime registration. Built in `paladin-web` (the JWT `AuthPort` impl is injected by the binary —
no facade dependency).

#### Added

- **Authentication** (`paladin_web::{AgentAuthConfig, Principal}`): a configured **API-key** list
  (`X-API-Key` header, constant-time match) and the existing **JWT** bearer path (`AuthPort`). Either
  credential authenticates; failures return `401` via the unified `ApiError` envelope.
- **Per-agent authorization**: an agent's optional `allowed_roles` restricts invocation (empty ⇒ any
  authenticated caller); a disallowed role gets `403`.
- **Admin gate**: `POST /agents` and `DELETE /agents/{id}` require an `admin` role (`403` otherwise).
- **Config** (`http.auth`): `enabled` (default true), `api_keys: [{ key, name, role }]`, `jwt`, plus
  per-agent `allowed_roles`. `paladin-server` maps these onto the auth layer and wires
  `InMemoryTokenAuthAdapter` for the JWT path.

#### Security

- **Fail-closed posture**: with auth enabled and no credentials configured, `paladin-server` refuses
  to start with an actionable error. `auth.enabled: false` serves open with a logged warning.
- `GET /health` and `GET /ready` remain unauthenticated.
- Credentials are never logged (the request logger emits no headers/bodies) and never echoed in error
  responses; discovery endpoints never return prompts/keys.

#### Changed

- The user-management routes' `401`/`403` responses now use the unified `ApiError` envelope, matching
  the agent API.

### Milestone 12 — Epic 4: API cross-cutting concerns

Adds production middleware to the agent HTTP API: a unified error model, health/readiness probes,
request logging, and configurable CORS / body-limit / timeout / rate-limit layers.

#### Changed

- **BREAKING (HTTP API):** error responses now use a structured envelope
  `{ "error": { "code", "message", "details" } }` with a stable machine-readable `code`, replacing
  the previous flat `{ "error": "<message>" }` (and the user controller's `ApiResponse` error form).
  Applies to all `paladin-web` controllers (agent, user-management, content-delivery) and SSE
  `error` events. Success bodies are unchanged.

#### Added

- **`ApiError`** (`paladin_web::ApiError`): the unified error type (`IntoResponse`) with
  constructors per status and stable codes.
- **Health/readiness**: `GET /health` (`{ "status": "ok" }`) and `GET /ready`
  (`{ "status": "ready", "agents": N }`), suitable for Kubernetes probes.
- **Request logging**: an `x-request-id` is generated (or echoed) and returned on every response;
  each request is logged with method, path, status, and latency via `log`.
- **Edge layers** (`paladin_web::{HttpLayersConfig, with_http_layers}`): configurable CORS, a
  request body-size limit (`413`), an optional global request timeout (non-streaming routes only —
  SSE is never cut off), and an optional per-IP rate limiter (`tower-governor`, `429`, off by
  default). Configured via the new `http:` section in `config.yml`; `paladin-server` serves with
  `ConnectInfo` so the limiter keys on the peer IP.

#### Build

- `paladin-web` adds `tower`, `tower-http` (cors/limit/timeout), and `tower_governor`.

### Milestone 12 — Epic 3: Streaming & asynchronous execution

Adds token streaming, execution timeouts/cancellation, and in-process async jobs to the agent
HTTP API. All additive — the buffered `execute` path and `PaladinExecutorPort` are unchanged.

#### Added

- **`StreamingExecutorPort`** (`paladin-ports`): a focused streaming counterpart to
  `PaladinExecutorPort` (`execute_stream → PaladinStream`). `PaladinExecutionService` now implements
  it over `LlmPort::generate_stream`.
- **SSE streaming endpoint** `POST /agents/{id}/execute/stream`: real incremental tokens as
  Server-Sent Events (`chunk` events + a terminal `done`/`error`). Agents without a streaming
  backend fall back to a buffered single `chunk` + `done`. The registry entry carries an optional
  streaming handle, wired by the config builder and the runtime provisioner.
- **Execution timeouts & cancellation**: per-request `timeout_seconds`, per-agent
  `timeout_seconds`, and a server-wide `timeouts` policy (`default_seconds`/`max_seconds`), resolved
  request → agent → default and clamped to the max. On expiry the in-flight work is cancelled and
  the call returns `504` (buffered/job) or a terminal `error` SSE event.
- **In-process async jobs**: `POST /agents/{id}/jobs` (returns `202` + `job_id`) and
  `GET /agents/{id}/jobs/{job_id}` (status `running`/`completed`/`failed`/`timed_out` + result).
  Backed by a bounded, in-memory `JobStore` (ephemeral; durable/distributed jobs remain the
  queue/worker topology).
- `config.example.yml` gains a `timeouts` section and a per-agent `timeout_seconds`.

#### Notes

- The new agent routes remain **unauthenticated** in this milestone (auth → Epic 5). `paladin-web`
  adds `futures` + `async-stream` for the SSE deadline race.

### Milestone 12 — Epic 2: Configurable web host & `paladin-server` binary

Makes the HTTP service-host topology runnable with no Rust required: a config schema, a
registry-from-config builder, a runtime provisioner, and a server binary that serves the agent
API from Epic 1.

#### Added

- **`agents` configuration** (`config.yml`): a list of `AgentDefinition`s
  (`id`/`model`/`system_prompt` required; optional `provider`/`temperature`/`max_loops`/
  `stop_words`). The bind address reuses the existing `server` (`host`/`port`) section. API keys
  continue to come from the `llm:` provider env vars, never the agent definitions.
- **Registry-from-config builder** (`paladin::infrastructure::web::agent_host`):
  `build_agent_registry`, `build_agent`, `validate_config` (fail-fast, key-free pre-flight:
  non-empty fields, no duplicate ids, provider available), and `bind_address`. Agents are
  **LLM + prompt only** (no garrison/arsenal this epic).
- **Runtime provisioner** (`paladin::infrastructure::web::facade_provisioner::FacadeProvisioner`):
  the concrete `AgentProvisioner` so `POST /agents` builds and registers agents at runtime, sharing
  the same build path as config load.
- **`paladin-server` binary** (`--features web-server`): loads `config.yml`, builds the agents,
  serves the `/agents/*` API with `axum`, logs the bound address + agent ids, and shuts down
  gracefully on Ctrl-C / SIGTERM. Config path via `PALADIN_CONFIG` or the first CLI argument.

#### Build

- Added an **optional `axum`** dependency to `paladin-ai`, gated by the `web-server` feature (used
  only by the `paladin-server` binary).

### Milestone 12 — Epic 1: Agent registry & execution API (`paladin-web`)

The HTTP service-host topology previously shipped no agent-execution endpoint — consumers had to
hand-write the registry and handlers. This adds that surface to `paladin-web`, so agents can be run
over HTTP out of the box. The web layer depends only on the `PaladinExecutorPort` trait and the
`Paladin` entity (no dependency on the `paladin-ai` facade).

#### Added

- **Agent registry** (`paladin_web::AgentRegistry`): thread-safe, in-memory map of id →
  `(Arc<Paladin>, Arc<dyn PaladinExecutorPort>)` (per-agent executor) with `get`/`list`/`insert`
  (no-overwrite)/`remove`/`contains`; poison-safe, never holds its lock across `.await`.
- **Provisioning seam** (`paladin_web::{AgentProvisioner, AgentSpec, ProvisionError}`): the trait the
  composition root implements to build agents for runtime registration, keeping `paladin-web`
  decoupled from the facade.
- **Agent-execution HTTP API** (`paladin_web::agent_controller`, mounted via
  `paladin_web::agent_router` / `app::create_app_router_with_agents`):
  - `POST /agents/{id}/execute` — run an agent (`200` + output/metadata; `404`; `400`; `502` on
    execution failure).
  - `GET /agents` and `GET /agents/{id}` — discovery with a safe `AgentSummary` (no secrets; system
    prompt reduced to a short description preview).
  - `POST /agents` — runtime registration via the provisioner (`201`; `409`; `422`; `400`; `501`
    when no provisioner is wired).
  - `DELETE /agents/{id}` — deregistration (`204`/`404`).
- Wire types `ExecuteRequest`/`ExecuteResponse` and a `create_app_router_with_agents` composer that
  merges the agent routes alongside the user/auth and delivery routers.

#### Notes

- Agent routes are intentionally **unauthenticated** in this epic; authentication and per-agent
  authorization arrive in Milestone 12, Epic 5. Config-driven hosting and a runnable server binary
  (including the concrete `AgentProvisioner`) arrive in Epic 2.

### Milestone 8 — Epic 7: `paladin-web` single web framework (axum)

`paladin-web` depended on **two** HTTP frameworks (axum + actix-web) but served everything through
axum; the actix code was orphaned (never mounted). This consolidates on axum, revives the
content-delivery endpoints as real served routes, and guards against framework sprawl.

#### Added

- **Content-delivery axum routes** (`paladin_web::delivery_controller`): `POST /api/delivery/deliver`,
  `GET /api/delivery/status/{delivery_id}`, and `GET /api/delivery/stats`, exposed via
  `create_delivery_routes` and merged into `create_app_router` as public routes (parity with the
  previous, never-mounted actix handlers). Backed by the existing `ApiContentDeliverer`.

#### Changed

- `paladin_web::app::create_app_router` now also takes an `Arc<ApiContentDeliverer>` and mounts the
  delivery routes alongside the user-management API.

#### Removed

- **`actix-web` dependency** from `paladin-web` (its only user). The orphaned actix `configure()` +
  handlers in `api_content_deliverer.rs` were deleted; the reqwest-based `ApiContentDeliverer`
  service is unchanged. `Cargo.lock` drops ~450 lines of actix transitive dependencies.

#### Build

- `deny.toml` now bans `actix-web` so a second web framework cannot be reintroduced without a
  deliberate, reviewed change.

### Milestone 11 — Documentation Overhaul & Publish (Epic 6: Deployment Topologies)

#### Documentation

- **New "Deployment Topologies" book section** answering "how do I run a number of different
  agents?" A decision-matrix landing page (comparison table + Mermaid flowchart) plus one page
  per topology: **embedded library**, **Battalion orchestration**, **HTTP service host**,
  **queue / worker (distributed)**, and **sidecar (separate process)**. Each carries a
  compile-verified example pulled from `paladin-doc-examples` via mdBook `{{#include}}`.
- **Honest gap callouts** where the framework provides no first-class mechanism: the HTTP-host
  page documents a *consumer-composed* `axum` endpoint (the shipped `create_app_router` is the
  user/auth API, not an agent runner), and the sidecar page states plainly that no IPC/RPC
  transport ships (the pattern composes the HTTP host + an HTTP client).
- `crates/doc-examples` gained `axum`, `reqwest`, `serde` (derive), and `paladin-storage`
  (`redis-queue`) so the new topology examples compile against the live API. No shipped-library
  crate or public API changed.

### Milestone 8 — Facade Cleanup & Shim Resolution (completion)

Finishes the relocations that Milestone 8 Epic 3 had deferred and removes the dead/duplicate code
left behind by the earlier workspace decomposition. ~10,250 net LOC removed; the facade is reduced
to a true composition root. No external consumers exist, but the facade's public API surface
changed — see **Removed** / **Changed** below.

#### Added

- **New `paladin-herald` crate** — the `Herald` output formatters (`JsonHerald`, `MarkdownHerald`,
  `TableHerald`) now live here with their presentation dependencies (`comfy-table`, `colored`),
  keeping `paladin-core` dependency-light. Still reachable via
  `paladin::infrastructure::adapters::herald::{JsonHerald, MarkdownHerald, TableHerald}` (re-export).
- `paladin-storage` gained `s3` (MinIO/S3) and `redis-queue` (Redis) features, and is now a
  non-optional facade dependency with `sqlite` always enabled.

#### Changed

- **Persistence consolidated in `paladin-storage`.** The MinIO/S3 file-storage adapter and the
  Redis queue adapter moved out of the facade into `paladin-storage` (behind the `s3` and
  `redis-queue` features); the facade re-exports them under its existing `s3-storage` / `redis-queue`
  features, so `crate::infrastructure::adapters::file_storage::minio` and `...::queue::redis`
  paths are unchanged. `paladin-storage` bumped to `edition = "2024"`.
- **`FileCitadel` moved to `paladin-memory`** (`paladin_memory::citadel::file_citadel`); re-exported
  by the facade at the same path.
- **`paladin-storage` is now non-optional** with SQLite always compiled — `sqlx` is now part of the
  default build. The facade's local SQLite repository fallbacks were deleted; the SQLite repos are
  always sourced from `paladin-storage`.
- Facade adapter modules for relocated implementations are now `pub use` re-exports rather than
  local `pub mod` (citadel, herald, sqlite repositories).
- Service/infrastructure status `println!` output converted to `log::*` (CLI output unchanged).

#### Removed

- **`paladin::infrastructure::adapters::paladin_registry`** (and `HashMapPaladinRegistry`) — the
  registry was consolidated into `paladin-battalion`. Use
  `paladin_battalion::in_memory_registry::HashMapPaladinRegistry` instead. **(breaking — facade API)**
- **`paladin::infrastructure::repositories::file_content_repository`** — unused, deleted.
- The half-built `user` CLI command, the placeholder TensorFlow ML adapter, and the now-unused `ml`
  feature flag — removed and documented for future reintroduction in
  `project/Milestone_8-Facade-Cleanup-Shim-Resolution/deferred-features.md`.
- The dead facade-local notification fallback adapters and orphaned/duplicate adapter files left
  behind by earlier extractions.

## [0.5.1] - 2026-06-04

### Fixed

- **Release pipeline: `linux-arm64` binary.** The `Build Binaries` job ran the host x86_64 `strip`
  on the cross-compiled aarch64 binary and failed (`strip: Unable to recognise the format`), so
  v0.5.0 shipped without the `paladin-linux-arm64` asset. The strip step now uses the matching
  aarch64 cross strip (`binutils-aarch64-linux-gnu`) for that target. No library code changed.

## [0.5.0] - 2026-06-03

The **v0.5.0** release completes **Milestone 11 — Documentation Overhaul & Publish**, consolidating
the work of Milestones 8–11 (orchestrator completion, facade cleanup, CI hardening, and the full
documentation rebuild) into the first release with a published, compile-verified documentation site.
No public API changed; this is a documentation, packaging, and release-readiness milestone.

### Added

#### Documentation site (Milestone 11)

- **Published mdBook** at <https://df3ndr.github.io/paladin-dev-env/> — the complete reorganized
  documentation (getting started, user guides, architecture, deployment, operations, API reference,
  contributing) deployed to GitHub Pages via `.github/workflows/docs.yml`.
- **New user guides** — a comprehensive **Orchestration** guide (all Battalion patterns + job
  scheduling + the event/trigger system), a **Content Processing** guide, and a standalone
  **Agent ↔ Orchestrator Bridge** guide with four end-to-end recipes.
- **Crate Map & Feature-Flag reference** (`api-reference/crate-map.md`) — every workspace crate with
  purpose, layer, and key exports; a Mermaid dependency graph; per-crate feature-flag tables; and
  copy-paste `Cargo.toml` consumer profiles.

#### Compile-verified documentation examples (Milestone 11)

- **`paladin-doc-examples` crate** — the substantive code examples in the guides now live in a real
  workspace crate and are pulled into the markdown via mdBook `{{#include}}`, so `cargo check`
  guarantees every documented example compiles against the current API.
- **`scripts/check-doc-examples.sh`** now compiles that crate as the primary gate (and keeps the
  README Quick Example in sync with its compiled source), and **`scripts/check-doc-config.sh`**
  validates every fenced YAML config snippet. Both run in CI (`docs.yml`) and as pre-push hooks.
- **Root `LICENSE`** (MIT) added.

### Changed

- **Root `README.md`** rewritten as a concise landing page (badges, a compile-verified quick
  example, crate-ecosystem table, and links to the published docs) — down from ~1,000 lines.
- **Workspace version → 0.5.0** (lockstep across all crates); documentation version references
  synchronized to 0.5.0.
- The `documentation` metadata now points at the published mdBook site.

### Fixed

- Corrected numerous documentation inaccuracies surfaced by compiling the examples: wrong
  `BattalionResult`/`Phalanx`/`Campaign`/`ChainOfCommand` APIs, a non-existent file fetcher, and
  incorrect queue/aggregation types, among others.
- Replaced stale `yourusername/paladin` placeholder URLs with the real repository, removed dead
  "TODO: Add link" stubs, and fixed mislabeled code-fence languages.

### Documentation

- Every existing documentation file was audited (current / stale / delete), migrated into the mdBook
  chapter structure, and rewritten so that all code examples compile and all internal links resolve
  (`mdbook build` passes with linkcheck `warning-policy = "error"`, zero broken links).

## [0.4.3] - 2026-06-01

## [0.4.2] - 2026-06-01

## [0.4.1] - 2026-05-31

### Added

#### Release Branch Protection — Tag-from-Main Enforcement (Milestone 10, Epic 5)

- **`verify-tag-source` CI guard** — `release.yml` now fails the entire release pipeline before any
  publishing if the tagged commit is not contained in `main` (`git merge-base --is-ancestor`). The
  `test` and `create-release` jobs depend on it, so Docker, binary, SBOM, and crates.io publishing
  are all gated.
- **`make release` main-branch guard** — refuses to bump/tag unless run from an up-to-date `main`;
  documented `RELEASE_ALLOW_ANY_BRANCH=1` override for hotfix branches (CI guard remains
  authoritative).
- **Importable GitHub rulesets** — `.github/rulesets/protect-main-branch.json` (PR + status checks,
  no force-push/deletion) and `.github/rulesets/protect-release-tags.json` (restrict `v*` tag
  creation to admins).
- **`docs/BRANCH_PROTECTION.md`** — policy rationale, the three enforcement layers, and ruleset
  import instructions (GitHub UI and `gh api`).
- Updated `CONTRIBUTING.md` `## Releasing` to document the main-only release policy.

## [0.4.0] - 2026-05-31

### Added

#### CI Hardening: Pre-commit / Pre-push Hook Framework (Milestone 10, Epic 1)

- **`.pre-commit-config.yaml`** — commit-stage hooks: `cargo fmt --check`, `cargo clippy`,
  `gitleaks` secret detection, TOML/YAML/JSON validation, large-file and merge-conflict checks,
  trailing-whitespace and end-of-file normalization.
- **Pre-push stage** — `cargo build --workspace` and `cargo test --workspace --lib` run
  automatically on every `git push`.
- **`make hooks`** Makefile target — installs both the commit and push hook stages in one command.
- Provisioned `pre-commit` (4.6.0) and `gitleaks` in `.devcontainer/Dockerfile.dev`; hooks are
  available immediately when the dev container is (re)built.
- Normalized trailing-whitespace and end-of-file markers across all source files.
- Added pre-commit hook instructions to `CONTRIBUTING.md` (Git Hooks section).

#### Dependency Security and License Compliance (Milestone 10, Epic 2)

- **`.cargo/audit.toml`** — exception list for known advisories; `cargo audit` exits 0 with all
  exceptions documented (rationale and affected crates recorded inline).
- **`deny.toml`** — `cargo-deny` configuration with a license allow-list
  (MIT / Apache-2.0 / BSD-2-Clause / BSD-3-Clause / ISC / Zlib) and per-crate exceptions for
  MPL-2.0, CC0-1.0, CDLA-Permissive-2.0, and 0BSD; advisory ignore list mirrors `audit.toml`.
- **CycloneDX SBOM** — `release.yml` now generates a JSON SBOM artifact via
  `cargo cyclonedx --all --format json` on every tagged release.
- **OSV-Scanner** — annotate-only job in `ci.yml` surfaces new advisories without blocking CI.
- **`make security`** / **`make audit`** / **`make deny`** / **`make sbom`** Makefile targets.
- **`docs/SECURITY_SCANNING.md`** — full tooling overview, license policy, and advisory
  exception process.
- Updated `CONTRIBUTING.md` with Security subsection and cross-references.

#### Release Automation (Milestone 10, Epic 3)

- **`release.toml`** — `cargo-release` workspace config: `shared-version = true`,
  `publish = false`, `push = false` for lockstep workspace versioning.
- **Tag-triggered `publish-crates` CI job** in `release.yml` — publishes in dependency order
  (paladin-ai-core → paladin-ports → leaf crates → paladin); supports dry-run and skip modes;
  20 s gaps between publishes to avoid crates.io index propagation races.
- **`workflow_dispatch` `dry_run` input** added to `release.yml` for manual pipeline exercises.
- **`make release VERSION=`** Makefile target — validates semver, runs the full quality gate
  (`fmt`, `clippy`, tests, audit, release build), bumps all crates lockstep via
  `cargo release version`, finalizes `CHANGELOG.md`, commits, tags, and pushes.
- **`make publish-dry-run`** target — runs `cargo publish --dry-run` for every crate in
  dependency order.
- **`docs/RELEASE_AUTOMATION.md`** — tooling decision document and operator guide (cargo-release
  vs release-plz comparison, install instructions, publish order, required secrets).
- Updated `docs/RELEASE_CHECKLIST.md` with a cross-reference to `RELEASE_AUTOMATION.md`.
- Updated `CONTRIBUTING.md` with `## Releasing` section covering the `make release` workflow.
- Provisioned `cargo-release` (1.1.2), `cargo-deny` (0.19.8), and `cargo-cyclonedx` (0.5.9) in
  `.devcontainer/Dockerfile.dev` and `make setup` so rebuilt dev images ship the tools locally.

#### Finalization (Milestone 10, Epic 4)

- **`CONTRIBUTING.md` — "Adding a New Dependency" section** — step-by-step guide: `cargo add`,
  license check (`make deny`), vulnerability check (`make audit`), exception documentation in
  `deny.toml` / `.cargo/audit.toml`, `CHANGELOG.md` update, CI gate expectations.
- **`CONTRIBUTING.md` Table of Contents** — added missing `Releasing` and
  `Adding a New Dependency` entries.
- **Lockstep version bump** — all workspace crates bumped from `0.3.0` to `0.4.0`.

### Fixed

- **`paladin-content` module rename** (Milestone 8, Epic 6): Renamed `use_cases` → `services`
  inside the `paladin-content` leaf crate to align with the naming convention established by
  Epic 4. The directory `crates/paladin-content/src/use_cases/` is now
  `crates/paladin-content/src/services/`; `lib.rs` now declares `pub mod services;`.
- **Resolved six latent `E0432` unresolved import errors** in the facade re-export bridge
  (`src/application/services/content/mod.rs`). The bridge already referenced
  `paladin_content::services::*` (correct post-Epic-4 path), but the leaf crate had not been
  updated. The errors were previously masked by the `content-processing` feature gate and did
  not surface in default `cargo test` runs.

---

## [0.3.0] - 2026-05-31

Milestone 9 — Classic Orchestrator, Content Pipeline, and Agent-Orchestrator Bridge.
This release makes the time- and event-driven orchestration paths functional end-to-end, bridges
the content pipeline and AI agents into the `Orchestrator`, and completes the user/admin system with
authentication and role-based access control.

### Added

#### Orchestration (Milestone 9, Epic 1)

- **Workflow execution loop**: the `Orchestrator` now executes workflows end-to-end rather than
  simulating them. Jobs are dispatched, their outcomes aggregated into a `WorkflowExecutionResult`,
  and the configured error strategy is honored when a job fails.
- **Workflow state persistence & resume**: in-progress workflow state is persisted so incomplete
  workflows can be resumed after a restart.
- **Real `TaskService` behavior**: simulated task implementations were replaced with real dispatch
  and error-strategy handling, validated by a full-lifecycle integration test.

#### Scheduler & Queue (Milestone 9, Epic 2)

- **Validated scheduler tick loop**: `next_run` computation for `Schedule::Interval`,
  `Schedule::Cron`, and `Schedule::Once` is verified, disabled jobs are skipped, and
  `last_run`/`run_count`/`next_run` advance correctly after each dispatch.
- **Validated `QueuePort` contract**: the in-memory queue and the `RedisQueueAdapter` are exercised
  against the same `QueuePort` contract, including retry and dead-letter behavior.
- **Validated event → trigger → job pipeline**: a matching event produces exactly one trigger per
  matching listener, which is converted to a job and executed via the Epic 1 dispatch path.

#### Content Pipeline (Milestone 9, Epic 3)

- **`PaladinContentProcessor`**: a content → agent bridge that routes ingested content through a
  Paladin agent.
- **`BattalionContentProcessor`**: a content processor backed by a Battalion for multi-agent content
  enrichment.
- **Orchestrator wiring**: the content processors are wired into the `Orchestrator`, with an
  ingestion → enrichment pipeline integration test.

#### Agent–Orchestrator Bridge (Milestone 9, Epic 4)

- **`OrchestratorPort`**: a new bridge interface in `paladin-ports` that lets agents invoke
  orchestrator workflows.
- **`OrchestratorBridgeAdapter`**: an adapter implementing `OrchestratorPort` over the concrete
  `Orchestrator`.
- **`PaladinExecutionService` integration**: agents can now drive orchestrator workflows through the
  port, validated by an agent → orchestrator bridge integration test.

#### User/Admin System & Security (Milestone 9, Epic 5)

- **Role-based access control**: a `UserRole` (`Admin`/`User`) was added to the user domain and is
  persisted by the SQLite user repositories.
- **`AuthPort` authentication abstraction**: a new port in `paladin-ports` defining token issuance,
  verification, and revocation (`AuthToken`, `AuthClaims`, `AuthError`).
- **In-memory opaque-token auth adapter**: a concrete `AuthPort` implementation issuing opaque
  bearer tokens (random token material, only SHA-256 hashes stored, configurable expiry).
- **User CRUD & token-issuing login**: the user service gained `delete_user` and `list_users`, and
  login now issues an authentication token.
- **Axum auth middleware & RBAC guards**: bearer-token authentication middleware (`require_auth`),
  an admin guard (`require_admin`), and self-or-admin authorization, all returning non-revealing
  `401`/`403` responses.
- **Protected routes & app router**: a `create_app_router` composition exposing public routes
  (register, login), self-scoped routes (`GET`/`PUT /users/{id}`), and admin-only routes
  (`GET /users`, `DELETE /users/{id}`), validated by authentication + RBAC integration tests.

### Changed

- Workspace version bumped to `0.3.0` across the root crate and all member crates.

---

## [0.2.0] - 2026-05-30

### Breaking Changes

- **Services Directory Rename** (Milestone 8, Epic 4): `src/application/use_cases/` renamed to
  `src/application/services/`. All module paths under `paladin::application::use_cases` are now at
  `paladin::application::services`. No logic was changed; this is a pure path rename.

  | Old path | New path |
  |----------|----------|
  | `paladin::application::use_cases::paladin::*` | `paladin::application::services::paladin::*` |
  | `paladin::application::use_cases::battalion::*` | `paladin::application::services::battalion::*` |
  | `paladin::application::use_cases::arsenal::*` | `paladin::application::services::arsenal::*` |
  | `paladin::application::use_cases::content::*` | `paladin::application::services::content::*` |
  | `paladin::application::use_cases::herald::*` | `paladin::application::services::herald::*` |
  | `paladin::application::use_cases::orchestration::*` | `paladin::application::services::orchestration::*` |
  | `paladin::application::use_cases::log_orchestrator::*` | `paladin::application::services::log_orchestrator::*` |
  | `paladin::application::use_cases::notification_orchestrator::*` | `paladin::application::services::notification_orchestrator::*` |
  | `paladin::application::use_cases::queue_orchestrator::*` | `paladin::application::services::queue_orchestrator::*` |
  | `paladin::application::use_cases::sanctum::*` | `paladin::application::services::sanctum::*` |
  | `paladin::application::use_cases::analysis::*` | `paladin::application::services::analysis::*` |

### Added
- **CLI Feature Flag** (Milestone 4, Epic 3): Gate the `paladin-cli` binary and `application::cli` module behind the new `cli` feature flag
  - New feature: `cli = ["dep:clap", "dep:dialoguer", "dep:indicatif", "dep:console", "dep:serde_yaml"]`
  - CLI-only dependencies (`clap`, `dialoguer`, `indicatif`, `console`, `serde_yaml`) are now `optional = true`
  - The `application::cli` module is now `#[cfg(feature = "cli")]`-gated in both `src/application/mod.rs` and `src/lib.rs`
  - The `paladin-cli` binary now requires `required-features = ["cli"]` in Cargo.toml
  - The `full` convenience flag includes `cli`
  - New integration test suite: `tests/cli_isolation_test.rs` — 9 regression tests verifying library compiles without CLI deps
  - Dedicated `cli-isolation` CI job verifies library-only and CLI-enabled builds
  - **Benefit**: Library consumers who don't use the CLI avoid compiling `clap` and associated TUI dependencies

### Changed
- **Facade Crate Documentation** (Milestone 8, Epic 5): Documented facade crate role as the
  application assembly point and composition root. Added `src/README.md` with full module layout
  reference. Updated `src/lib.rs` `//!` docs with a new `## Facade Crate Role` section explaining
  what the facade contains (ServiceRunner, services, config, CLI, binaries), what it does not
  contain (business logic, port traits, adapters), and the dependency-flow rule (facade → leaf
  crates; one direction only).

### Removed
- **Storage Re-export Shims** (Milestone 8, Epic 3): Deleted `src/application/storage/` (3 files:
  `sql_store.rs`, `user_store.rs`, `mod.rs`). These files contained only `pub use` re-exports of port
  traits that already live in `paladin_ports`. Six internal consumers were updated to import directly
  from the canonical crate paths.

  | Removed shim path | Replacement canonical path |
  |-------------------|---------------------------|
  | `paladin::application::storage::sql_store::ContentRepository` | `paladin_ports::output::repository_port::ContentRepository` |
  | `paladin::application::storage::sql_store::ContentListRepository` | `paladin_ports::output::repository_port::ContentListRepository` |
  | `paladin::application::storage::sql_store::MigrationManager` | `paladin_ports::output::repository_port::MigrationManager` |
  | `paladin::application::storage::sql_store::RepositoryError` | `paladin_ports::output::repository_port::RepositoryError` |
  | `paladin::application::storage::sql_store::RepositoryStats` | `paladin_ports::output::repository_port::RepositoryStats` |
  | `paladin::application::storage::sql_store::SqlStore` | `paladin_ports::output::repository_port::SqlStore` |
  | `paladin::application::storage::sql_store::TransactionManager` | `paladin_ports::output::repository_port::TransactionManager` |
  | `paladin::application::storage::user_store::UserRepositoryPort` | `paladin_ports::output::user_repository_port::UserRepositoryPort` |

- **Facade Short-path Aliases** (Milestone 8, Epic 2): Removed zero-consumer `pub use` re-export aliases
  from `src/lib.rs`. These aliases had no workspace consumers; the underlying types are unchanged and
  remain accessible via their canonical crate paths.

  The following short-path aliases (`paladin::<Type>`) have been removed. Use the crate-level paths shown instead:

  | Removed short-path alias | Replacement canonical path |
  |--------------------------|---------------------------|
  | `paladin::LlmError` | `paladin_ports::output::llm_port::LlmError` |
  | `paladin::LlmPort` | `paladin_ports::output::llm_port::LlmPort` |
  | `paladin::LlmRequest` | `paladin_ports::output::llm_port::LlmRequest` |
  | `paladin::LlmResponse` | `paladin_ports::output::llm_port::LlmResponse` |
  | `paladin::ProviderCapabilities` | `paladin_ports::output::llm_port::ProviderCapabilities` |
  | `paladin::TokenUsage` | `paladin_ports::output::llm_port::TokenUsage` |
  | `paladin::LlmProviderError` | `paladin_llm::error::LlmProviderError` |
  | `paladin::PromptItem` | `paladin_core::platform::container::prompt::PromptItem` |
  | `paladin::GarrisonError` | `paladin_ports::output::garrison_port::GarrisonError` |
  | `paladin::GarrisonPort` | `paladin_ports::output::garrison_port::GarrisonPort` |
  | `paladin::GarrisonStats` | `paladin_ports::output::garrison_port::GarrisonStats` |
  | `paladin::LongTermGarrisonPort` | `paladin_ports::output::garrison_port::LongTermGarrisonPort` |
  | `paladin::SanctumError` | `paladin_ports::output::sanctum_port::SanctumError` |
  | `paladin::SanctumFilter` | `paladin_ports::output::sanctum_port::SanctumFilter` |
  | `paladin::SanctumPort` | `paladin_ports::output::sanctum_port::SanctumPort` |
  | `paladin::SanctumQuery` | `paladin_ports::output::sanctum_port::SanctumQuery` |
  | `paladin::SanctumSearchResult` | `paladin_ports::output::sanctum_port::SanctumSearchResult` |
  | `paladin::SanctumEntry` | `paladin_core::platform::container::sanctum::SanctumEntry` |
  | `paladin::InMemoryGarrison` | `paladin_memory::garrison::InMemoryGarrison` |
  | `paladin::SqliteGarrison` | `paladin_memory::garrison::SqliteGarrison` |
  | `paladin::InMemorySanctum` | `paladin_memory::sanctum::InMemorySanctum` |
  | `paladin::QdrantSanctumAdapter` | `paladin_memory::sanctum::QdrantSanctumAdapter` |
  | `paladin::ExtractedMemory` | `paladin_memory::services::ExtractedMemory` |
  | `paladin::MemoryExtractionService` | `paladin_memory::services::MemoryExtractionService` |
  | `paladin::MemoryExtractionStrategy` | `paladin_memory::services::MemoryExtractionStrategy` |
  | `paladin::RagConfig` | `paladin_memory::services::RagConfig` |
  | `paladin::RagRetrievalService` | `paladin_memory::services::RagRetrievalService` |
  | `paladin::RetrievalTrigger` | `paladin_memory::services::RetrievalTrigger` |
  | `paladin::Embedding` | `paladin_ports::output::embedding_port::Embedding` |
  | `paladin::EmbeddingError` | `paladin_ports::output::embedding_port::EmbeddingError` |
  | `paladin::EmbeddingPort` | `paladin_ports::output::embedding_port::EmbeddingPort` |
  | `paladin::ArsenalPort` | `paladin_ports::output::arsenal_port::ArsenalPort` |
  | `paladin::ArsenalRegistry` | `paladin_ports::output::arsenal_port::ArsenalRegistry` |
  | `paladin::ArsenalError` | `paladin_core::platform::container::arsenal::ArsenalError` |
  | `paladin::CitadelPort` | `paladin_ports::output::citadel_port::CitadelPort` |
  | `paladin::CitadelError` | `paladin_core::application::errors::citadel_error::CitadelError` |
  | `paladin::CitadelServiceError` | `paladin_core::application::errors::citadel_error::CitadelError` |
  | `paladin::QueuePort` | `paladin_ports::output::queue_port::QueuePort` |
  | `paladin::QueueError` | `paladin_core::application::use_cases::queue_orchestrator::QueueError` |
  | `paladin::NotificationDeliveryPort` | `paladin_ports::output::notification_port::NotificationDeliveryPort` |
  | `paladin::NotificationTemplatePort` | `paladin_ports::output::notification_port::NotificationTemplatePort` |
  | `paladin::Notification` | `paladin_ports::output::notification_port::Notification` |
  | `paladin::NotificationChannel` | `paladin_ports::output::notification_port::NotificationChannel` |
  | `paladin::NotificationPortError` | `paladin_ports::output::notification_port::NotificationPortError` |
  | `paladin::NotificationPriority` | `paladin_ports::output::notification_port::NotificationPriority` |
  | `paladin::NotificationStatus` | `paladin_ports::output::notification_port::NotificationStatus` |
  | `paladin::NotificationTemplate` | `paladin_ports::output::notification_port::NotificationTemplate` |
  | `paladin::FileStorageError` | `paladin_ports::output::file_storage_port::FileStorageError` |
  | `paladin::FileStoragePort` | `paladin_ports::output::file_storage_port::FileStoragePort` |
  | `paladin::PaladinPort` | `paladin_ports::output::paladin_port::PaladinPort` |
  | `paladin::PaladinResult` | `paladin_ports::output::paladin_port::PaladinResult` |
  | `paladin::StopReason` | `paladin_ports::output::paladin_port::StopReason` |
  | `paladin::BattalionPort` | `paladin_ports::output::battalion_port::BattalionPort` |
  | `paladin::BattalionResult` | `paladin_core::platform::container::battalion::BattalionResult` |
  | `paladin::BattalionStatus` | `paladin_core::platform::container::battalion::BattalionStatus` |
  | `paladin::paladin_battalion` | `paladin_battalion` (direct crate dependency) |
  | `paladin::ContentIngestionPort` | `paladin_ports::input::content_input_port::ContentIngestionPort` |
  | `paladin::DocumentPort` | `paladin_ports::input::document_port::DocumentPort` |
  | `paladin::MlPort` | `paladin_ports::input::ml_port::MlPort` |
  | `paladin::Campaign` | `paladin_battalion::campaign::Campaign` |
  | `paladin::ChainOfCommand` | `paladin_battalion::chain_of_command::ChainOfCommand` |
  | `paladin::Formation` | `paladin_battalion::formation::Formation` |
  | `paladin::Phalanx` | `paladin_battalion::phalanx::Phalanx` |
  | `paladin::Armament` | `paladin_core::platform::container::arsenal::Armament` |
  | `paladin::ArmamentCall` | `paladin_core::platform::container::arsenal::ArmamentCall` |
  | `paladin::ArmamentResult` | `paladin_core::platform::container::arsenal::ArmamentResult` |
  | `paladin::CommanderBuilder` | `paladin_battalion::commander::CommanderBuilder` |
  | `paladin::PaladinBuilder` | `paladin_core::application::use_cases::paladin::PaladinBuilder` |
  | `paladin::CouncilBuilder` | `paladin_battalion::council::CouncilBuilder` |
  | `paladin::GroveBuilder` | `paladin_battalion::grove::GroveBuilder` |
  | `paladin::PaladinError` | `paladin_core::application::use_cases::paladin::error::PaladinError` |
  | `paladin::CollectionType` | `paladin_core::base::entity::collection::CollectionType` |
  | `paladin::Field` | `paladin_core::base::entity::field::Field` |
  | `paladin::Message` | `paladin_core::base::entity::message::Message` |
  | `paladin::Node` | `paladin_core::base::entity::node::Node` |

  **Still exported as short-path aliases** (confirmed workspace consumers):
  - `paladin::MockLlmAdapter`, `paladin::MultiStepMockLlmPort` — used in 13+ tests and examples
  - `paladin::OpenAIAdapter`, `paladin::OpenAIConfig` — used in examples and integration tests
  - `paladin::AnthropicAdapter`, `paladin::AnthropicConfig` — used in examples and integration tests
  - `paladin::DeepSeekAdapter`, `paladin::DeepSeekConfig` — used in integration tests
  - `paladin::OpenAIEmbeddingAdapter`, `paladin::OpenAIEmbeddingConfig` — used in embedding tests
  - `paladin::LlmProviderFactory` — used in integration tests
  - `paladin::Paladin`, `paladin::PaladinData`, `paladin::PaladinStatus` — used in 17+ consumers
  - `paladin::PaladinConfig`, `paladin::BattalionConfig`, `paladin::BattalionError` — used in `cli_isolation_test`

  **Also removed** — 26 empty/orphaned source files from `src/` (Milestone 8, Epic 2, Tasks 2.0–4.0):
  - Application layer: `notifications/` directory (3 files), `storage/` stubs (4 files),
    `use_cases/content/` empties (3 files), `use_cases/subject/` directory (5 files + mod.rs)
  - Core layer: `core/platform/manager/admin/` (4 files), `core/platform/manager/user/` (4 files)
  - Infrastructure layer: `adapters/logs/access_log_adapter.rs`, `adapters/notifications/push_notification_adapter.rs`

### Changed - BREAKING
- **Default Feature Flags Revised**: Default features changed from `["redis-queue", "s3-storage", "openai-embeddings"]` to `["llm-openai"]` only
  - **Impact**: Applications relying on Redis queue, S3 storage, or OpenAI embeddings in default builds must now explicitly enable these features
  - **Migration**: Add required features to `Cargo.toml`: `paladin = { version = "0.1", features = ["redis-queue", "s3-storage"] }`
  - **Reason**: Enables minimal builds for pure orchestration use cases, reduces compile times and binary sizes
  - See [docs/MIGRATION.md](docs/MIGRATION.md) for complete migration guide

### Changed
- **Internal Type Visibility**: Applied `#[doc(hidden)]` to ~60 adapter and repository types (Milestone 4, Epic 2, Task 7.0)
  - **Affected Types**: All LLM adapters, Garrison adapters, Sanctum adapters, Arsenal adapters, Herald formatters, Repository implementations, and infrastructure adapters
  - **Impact**: No breaking changes - types remain accessible but hidden from documentation
  - **Strategy**: Used `#[doc(hidden)]` instead of `pub(crate)` to maintain compatibility with examples/tests/benchmarks (separate crates)
  - **User Guidance**: Consumers should use port traits (e.g., `LlmPort`, `GarrisonPort`) instead of concrete adapter types
  - **No import path changes required** - all existing code continues to work unchanged
  - See [project/DEPRECATIONS.md](project/DEPRECATIONS.md) for API transition strategy

### Added
- **Feature Flag System**: Comprehensive feature flags for controlling compiled dependencies
  - LLM Provider Flags: `llm-openai`, `llm-anthropic`, `llm-deepseek`, `llm-all`
  - Subsystem Flags: `vision`, `content-processing`, `web-server`, `notifications`
  - Infrastructure Flags: `redis-queue`, `s3-storage`, `openai-embeddings`, `qdrant`
  - Convenience Flag: `full` (enables all optional features)
  - See [docs/FEATURE_FLAGS.md](docs/FEATURE_FLAGS.md) for complete reference
- **CI Feature Matrix**: GitHub Actions workflow testing 15 feature combinations
  - Tests: no-default, default, all-features, full, individual providers and subsystems
  - Ensures all feature combinations compile and pass tests
  - See [.github/workflows/feature-flags.yml](.github/workflows/feature-flags.yml)

### Fixed
- **Live API Tests**: All OpenAI and Anthropic live API tests now passing (10/10 essential tests)
  - OpenAI: Fixed model assertion to handle versioned models (e.g., "gpt-3.5-turbo-0125")
  - OpenAI: Added graceful streaming error handling for incomplete JSON chunks
  - Anthropic: Fixed struct deserialization by removing underscore-prefixed fields
  - Anthropic: Updated test model to claude-3-haiku-20240307 (wider API tier access)
  - Anthropic: Added graceful streaming error handling
  - All tests verified with real API calls and comprehensive output validation
  - See **Milestone 3: Post-Epic 24 Completion** section below and `project/Milestone_3-Completion/Post-Epic_24-cleanup/LIVE_API_TESTS_SUCCESS.md` for complete documentation

### Removed
- **Legacy OpenAI Adapter**: Removed unused `openai_llm_adapter.rs` from `infrastructure/adapters/output/`
  - All functionality migrated to `infrastructure/adapters/llm/openai_adapter.rs`
  - Updated documentation references in `docs/HERALD.md`
  - Updated code examples in `examples/llm_provider_selection.rs`
  - Zero functional impact - adapter had no actual usage in codebase
  - See **Milestone 3: Post-Epic 24 Completion** section below for complete cleanup details
- **Legacy Root Benchmark Files**: Removed obsolete root-level benchmark files that no longer match the workspace benchmark ownership model
  - Removed `benches/battalion_benchmarks.rs` and `benches/garrison_benchmarks.rs` in favor of planned crate-local replacements under `paladin-battalion` and `paladin-memory`
  - Removed `benches/herald_benchmarks.rs` because Herald formatting is outside Epic 3's approved critical-path benchmark scope
  - Removed `benches/paladin_benchmarks.rs.disabled` and `benches/arsenal_benchmarks.rs.disabled` because they target outdated architectural boundaries and would require out-of-scope rewrites
  - Benchmark migration continues under Milestone 7 Epic 3 with crate-owned replacements

---

## Milestone 3: Post-Epic 24 Completion & Test Hardening

**Status**: ✅ Complete
**Branch**: `bugs/epic-24-post-fixes`
**Documentation**: `project/Milestone_3-Completion/Post-Epic_24-cleanup/`

This section documents the comprehensive cleanup, hardening, and bug fixes performed after Epic 24 to finalize Milestone 3. All work focused on ensuring production-readiness through integration test fixes, infrastructure improvements, and code quality enhancements.

### Added - Post-Epic 24 Completion

#### DevContainer Docker Compose Integration
- **Full docker-compose integration** for development services
  - Configured DevContainer to use `docker-compose.yml` for service orchestration
  - Services: Redis (queue), MySQL (storage), MinIO (S3-compatible storage)
  - Automatic service startup on container creation
  - Network: `paladin-network` for inter-service communication
- **DevContainer configurations**:
  - Features: rust, docker-in-docker, git
  - Mounts: cargo cache, target directory, git config
  - Post-create commands: install cargo-nextest, restore dependencies
  - VS Code extensions: rust-analyzer, crates, better-toml, GitLens
- **Service health checks and readiness**:
  - Redis: automatic connection test on startup
  - MySQL: root user with full privileges
  - MinIO: S3-compatible API on port 9000, console on 9001
- **Documentation updates**:
  - Updated `.devcontainer/README.md` with service details
  - Service connection information and credentials
  - Troubleshooting guide for common DevContainer issues

### Fixed - Post-Epic 24 Completion

#### Integration Test Fixes
- **Redis Queue Integration Tests** (all tests now passing):
  - Fixed Redis connection to use external docker-compose service instead of testcontainers
  - Updated connection from localhost to `redis` service hostname
  - Modified tests to support persistent Redis service (clear existing queues before tests)
  - Added proper cleanup: `FLUSHDB` command to reset state between tests
  - Removed testcontainers dependency from Redis queue tests (simplified infrastructure)
  - All 6 Redis queue integration tests passing
  - Tests documented: enqueue/dequeue, priority, batch operations, error handling

- **SQLite Garrison Integration Tests** (all tests now passing):
  - Fixed path resolution for in-memory SQLite databases
  - Changed from `:memory:` to unique file-based paths for test isolation
  - Added proper cleanup: remove test database files after completion
  - Fixed concurrent test execution issues (unique DB per test)
  - All 12 garrison integration tests passing
  - Tests documented: CRUD operations, search, TTL, concurrent access

- **LLM Provider Integration Tests** (modernized API):
  - Updated OpenAI integration test to use current `OpenAIAdapter` API
  - Fixed import paths from legacy `output::openai_llm_adapter` to `llm::openai_adapter`
  - Updated type names: `OpenAILlmAdapter` → `OpenAIAdapter`
  - Fixed configuration API: `OpenAIConfig::new()` now takes single argument (api_key)
  - Corrected provider name assertion: expects lowercase "openai"
  - Removed duplicate `cfg` attributes in live API tests
  - All integration tests compile and run successfully

#### Code Quality & Cleanup
- **Dead Code Warnings Resolved**:
  - Added `#[allow(dead_code)]` for deserialization-only fields in `OpenAIAdapter`
  - Suppressed warnings for: `OpenAIResponse.id`, `OpenAIChoice.index`, `OpenAIStreamChunk.id`, `OpenAIStreamChoice.index`, `OpenAIStreamDelta.role`
  - Added `#[allow(dead_code)]` for `RedisContainer.container` field (required for RAII)
  - All fields necessary for proper struct deserialization or resource management

- **Test Code Cleanup**:
  - Removed superfluous `vec![]` in test assertions (use direct comparison)
  - Fixed formatting inconsistencies in test files
  - Removed unused imports and dead test helper code
  - Cleaned up deprecated test patterns

- **Provider Factory Test Fixes**:
  - Fixed `test_case_insensitive_provider_names` to be environment-agnostic
  - Test now handles both success (API key present) and ConfigurationMissing (API key absent)
  - No longer assumes API keys are missing in test environment
  - Properly validates case-insensitive provider name matching

#### DevContainer Configuration
- **Formatting and Structure**:
  - Reformatted `.devcontainer/devcontainer.json` for consistency
  - Added inline comments explaining each configuration section
  - Standardized indentation and JSON structure
  - Improved readability of mounts and features configuration

- **Settings Corrections**:
  - Fixed rust-analyzer settings for better IDE experience
  - Corrected cargo check settings for faster feedback
  - Updated file associations for better file type recognition
  - Aligned editor settings with project conventions

### Changed - Post-Epic 24 Completion

#### Test Infrastructure
- **Integration Test Strategy**:
  - Redis tests: external service via docker-compose (no testcontainers)
  - SQLite tests: file-based databases with unique paths (better isolation)
  - LLM tests: feature-gated `live-api-tests` with proper `#[ignore]` markers
  - Clear separation: unit tests (always run) vs integration tests (opt-in)

- **Service Architecture**:
  - Redis: persistent service (not ephemeral testcontainer)
  - Requires explicit state cleanup in tests (`FLUSHDB`)
  - Better reflects production environment (persistent service)
  - Faster test execution (no container startup time)

- **Documentation**:
  - Added comprehensive test fix documentation in `Post-Epic_24-cleanup/`
  - `BUILD_TEST_FIXES.md`: Details all test compilation fixes
  - `LEGACY_CLEANUP_SUMMARY.md`: Legacy adapter removal summary
  - `LIVE_API_TESTS_SUCCESS.md`: Comprehensive live API test fixes
  - `QUICK_SUMMARY.md`: Quick reference for test status
  - `SESSION_SUMMARY.md`: Complete session chronicle
  - `verify_live_api_tests.sh`: Automated verification script

### Technical Debt Resolution

#### Resolved Issues
1. ✅ Legacy OpenAI adapter confusion (removed 580+ lines of dead code)
2. ✅ Integration test failures (Redis, SQLite, LLM providers - all fixed)
3. ✅ DevContainer service integration (docker-compose working)
4. ✅ Live API test robustness (graceful streaming error handling)
5. ✅ Code quality warnings (all dead_code warnings properly addressed)
6. ✅ Test environment dependencies (Redis testcontainer removed)

#### Quality Metrics
- **All unit tests passing**: 1606/1606 (100%)
- **All integration tests passing**: Redis 6/6, SQLite 12/12, LLM providers 10/10
- **Live API tests**: OpenAI 6/6, Anthropic 4/4 (100% essential tests)
- **Build status**: Clean compilation with `cargo check`
- **Code quality**: Zero clippy warnings with `cargo clippy -- -D warnings`
- **Formatting**: All code formatted with `cargo fmt`

### Production Readiness

#### Milestone 3 Completion Criteria
✅ **All Epic 24 tests passing** (100% test success rate)
✅ **Live API integration verified** (OpenAI, Anthropic with real API calls)
✅ **DevContainer fully operational** (docker-compose services working)
✅ **Integration tests hardened** (Redis, SQLite, Qdrant, LLM providers)
✅ **Code quality standards met** (zero warnings, all formatting checks pass)
✅ **Documentation complete** (comprehensive cleanup docs in Post-Epic_24-cleanup/)
✅ **Legacy code removed** (580+ lines of unused code eliminated)

#### Coverage Statistics
- **Total tests**: 1,628 (1606 unit + 22 integration)
- **Test execution time**: < 10 seconds for full test suite
- **CI-ready**: All tests deterministic, no flaky tests
- **API independence**: Core tests run without API keys

---

### Added - Epic 23: CLI, Config & Infrastructure Completion

#### Garrison Configuration
- Complete garrison (memory) configuration support from YAML files
- Support for `in_memory` garrison type: fast, temporary memory storage
- Support for `sqlite` garrison type: persistent memory with database backing
- Configuration options: `max_entries`, `ttl_seconds`, `path` for SQLite
- Garrison wiring in CLI agent command (resolved TODO at line 293)
- 9 comprehensive unit tests covering all configuration scenarios
- Example configurations in `examples/cli_configs/paladin_with_garrison.yaml`
- Comprehensive error handling with actionable error messages

#### Arsenal/MCP Configuration
- Complete arsenal (external tools) configuration support from YAML files
- Support for STDIO MCP servers: command-line tools via stdin/stdout
- Support for SSE MCP servers: HTTP-based tools via Server-Sent Events
- Automatic tool discovery and registration from MCP servers
- Support for environment variable substitution in configs (`${VAR_NAME}`)
- Arsenal wiring in CLI agent command (resolved TODO at line 296)
- 8 comprehensive unit tests covering STDIO, SSE, and validation scenarios
- Example configurations in `examples/cli_configs/paladin_with_arsenal.yaml`
- Integration examples: web search, filesystem, GitHub, custom APIs

#### Mock LLM Infrastructure
- **MockLlmAdapter** for CI-ready testing without API keys (`tests/helpers/mock_llm_adapter.rs`)
- Configurable responses: text, tool calls, streaming, and error injection
- Invocation recording for test assertions and verification
- Tool call simulation for arsenal integration testing
- Builder pattern for fluent mock configuration
- Support for sequential response queues
- Zero external dependencies for core test suite

#### Mock Arsenal Infrastructure
- **MockArsenalPort** for in-process tool testing (`tests/helpers/mock_arsenal_adapter.rs`)
- Tool registration with schemas and response configuration
- Success and error response simulation
- Invocation tracking with argument capture
- 9 unit tests for mock infrastructure validation
- Enables comprehensive tool integration testing in CI

#### CLI Integration Tests
- **84 comprehensive CLI integration tests**, all passing
- 6 Paladin execution tests: basic, with garrison, with arsenal, with config
- 4 Formation execution tests: sequential flow, output chaining, error propagation
- 5 Phalanx execution tests: parallel execution, result aggregation, error handling
- 8 Tool integration tests: LLM ↔ Arsenal ↔ result loop (Task 4.6)
  - Core flow: function call → Arsenal execution → result
  - Error handling: no arsenal, unknown tool, invalid arguments, execution errors
  - Advanced: sequential tool chains, garrison+arsenal integration
- 14 Error handling tests: configuration errors, execution failures, validation
- 9 Garrison configuration tests: in-memory, SQLite, validation, errors
- 8 Arsenal configuration tests: STDIO, SSE, tool registration, errors
- All tests use mock infrastructure - **zero API keys required**
- **CI-ready**: complete in < 5 seconds, no external dependencies

#### Scheduler Integration
- Production-ready scheduler using tokio-cron-scheduler v0.13
- **SchedulerPort trait** (`src/application/ports/output/scheduler_port.rs`):
  - Methods: `schedule_job()`, `cancel_job()`, `list_jobs()`, `get_job_info()`
  - Types: JobId, JobSpec, JobInfo, JobStatus, SchedulerError
  - 6 inline tests for trait contract
- **TokioCronSchedulerAdapter** (`src/infrastructure/adapters/scheduling/tokio_cron_adapter.rs`):
  - Full cron expression support for scheduling
  - Job lifecycle management (create, cancel, list, query)
  - Error handling and logging
  - 13 inline tests for adapter implementation
- **APIContentDeliverer integration**:
  - Replaced scheduler stub (resolved TODO at line 297)
  - `schedule_delivery()` creates real scheduled jobs
  - `cancel_delivery()` cancels pending deliveries
  - Returns JobId for job tracking
- **Configuration support**:
  - SchedulerConfig in `src/config/application_settings.rs`
  - Fields: `enabled`, `default_cron`, `channel_size`
  - YAML configuration support
- 21 total scheduler tests (16 unit + 5 integration)

#### Documentation
- **CLI Configuration Guide** (`docs/cli/CONFIGURATION.md`, 500+ lines):
  - Comprehensive guide for garrison, arsenal, and scheduler configuration
  - Complete YAML configuration examples with detailed comments
  - Environment variable usage and substitution
  - Troubleshooting section with common errors and solutions
  - Integration examples for popular MCP servers
- **CLI Testing Guide** (`docs/cli/TESTING.md`) updates:
  - Mock infrastructure documentation (MockLlmAdapter, MockArsenalPort)
  - Test tier strategy (no deps, Docker-gated, API-key-gated)
  - Test coverage statistics and categories
  - Best practices for writing tests with mocks
- **CLI Usage Guide** (`docs/CLI_USAGE.md`) updates:
  - References to new CONFIGURATION.md guide
  - Updated with garrison and arsenal capabilities
  - Example usage patterns

#### Configuration Examples
- `examples/cli_configs/paladin_with_garrison.yaml` - In-memory and SQLite garrison examples
- `examples/cli_configs/paladin_with_arsenal.yaml` - STDIO and SSE MCP server examples
- `examples/cli_configs/paladin_full_config.yaml` - Complete configuration with all features
- All examples include extensive inline comments and usage instructions
- Examples tested and validated for out-of-the-box functionality

### Changed - Epic 23: CLI, Config & Infrastructure Completion

#### Configuration Loading
- Extended `PaladinYamlConfig` with garrison and arsenal configuration structures
- Enhanced ConfigLoader with garrison and arsenal parsing methods
- Added environment variable resolution for sensitive configuration values
- Improved error messages with actionable guidance

#### CLI Command Infrastructure
- Removed TODO at `src/application/cli/commands/agent.rs` line 293 (garrison wiring)
- Removed TODO at `src/application/cli/commands/agent.rs` line 296 (arsenal wiring)
- Garrison adapter instantiation based on YAML config
- Arsenal registry population from MCP server configs
- Integration with PaladinBuilder for full feature wiring

#### Content Delivery Infrastructure
- Removed scheduler stub at `src/infrastructure/adapters/output/api_content_deliverer.rs` line 297
- Integrated SchedulerPort for scheduled content delivery
- Added cancellation support for pending scheduled deliveries
- JobId tracking for scheduled tasks

#### Test Organization
- Implemented three-tier test strategy:
  - **Tier 1**: Core functionality, no dependencies (84 tests, runs in CI)
  - **Tier 2**: Docker-gated service tests (#[ignore], clear skip messages)
  - **Tier 3**: API-key-gated provider tests (feature flag + #[ignore])
- All Tier 1 tests CI-ready with deterministic execution
- Test helper module exports: MockLlmAdapter, MockArsenalPort, MockPaladinPort

### Fixed - Epic 23: CLI, Config & Infrastructure Completion

#### Code Quality
- Resolved all Epic 23 scope TODOs (3 total: agent.rs lines 293, 296; api_content_deliverer.rs line 297)
- All code passes `cargo clippy -- -D warnings` with zero warnings
- All code formatted with `cargo fmt` - zero formatting issues
- Zero compilation warnings in Epic 23 changes

#### Test Coverage
- Closed critical test coverage gap: LLM ↔ Arsenal ↔ result tool call loop (8 tests added)
- Added missing garrison configuration tests (9 tests)
- Added missing arsenal configuration tests (8 tests)
- Added missing error handling tests (14 tests)
- **Test count:** 84 new CLI integration tests, all passing

#### Deferred Task Completion
- **Epic 9, Task 5.8**: Garrison configuration wiring ✅
- **Epic 9, Task 5.9**: Arsenal/MCP configuration wiring ✅
- **Epic 10, Tasks 13.4-13.6**: CLI integration tests for Paladin, Formation, Phalanx ✅
- **Epic 18, Tasks 9.1-9.7**: End-to-end testing and test documentation ✅
- **All Milestone 3 deferred tasks now complete**

### Added - Epic 22: Battalion & Commander Hardening

#### Commander Metadata Export
- Commander now exports detailed execution metadata to JSON files when `metadata_output_dir` is configured
- JSON files use naming convention: `{strategy}_{timestamp}_{uuid_short}.json`
- Metadata includes: battalion_id, battalion_name, strategy_used, timestamps, final_output, paladin_results
- Per-paladin execution metrics: execution times and token usage independently tracked
- Comprehensive metadata structure for audit trails, debugging, and performance analysis
- Automatic directory creation and validation with detailed error messages
- Integration test coverage for end-to-end metadata export validation

#### Enhanced Phalanx Metrics Collection
- Phalanx now tracks per-paladin execution times in `per_paladin_times: HashMap<String, u64>`
- Per-paladin token usage tracked in `per_paladin_tokens: HashMap<String, TokenUsage>`
- Total token aggregation across all parallel executions in `total_tokens: u64`
- Success/failure counts: `paladin_success_count` and `paladin_failure_count`
- Metrics collected concurrently for accurate parallel execution profiling
- Enhanced BattalionResult with comprehensive performance data
- 100% test coverage for metrics collection across all Battalion patterns

#### Test Infrastructure Improvements
- MockLlmAdapter test infrastructure with configurable response queueing
- Call count tracking and state management for repeatable tests
- Helper functions: `create_mock_with_responses()`, `create_test_paladin_with_mock()`
- Strategy-specific mock implementations (MockChainOfCommandPort for delegation testing)
- Comprehensive test coverage for Campaign and ChainOfCommand orchestration patterns
- Error handling tests: FailFast, ContinueOnError, RetryThenContinue, partial failure scenarios
- Integration test for Commander metadata export with JSON validation
- All 1590 lib tests passing, 211 doctests passing, 19 integration tests

#### Paladin Registry Foundation
- PaladinRegistry trait defining standard interface for Paladin lookup and management
- HashMapPaladinRegistry implementation with thread-safe concurrent access via RwLock
- O(1) average case lookup performance for Paladin retrieval by ID
- Methods: `register()`, `unregister()`, `get()`, `contains()`, `list_ids()`, `clear()`, `count()`
- Duplicate ID prevention with detailed error reporting
- Full rustdoc with usage examples and performance characteristics
- Ready for Council and Grove integration (implementation in Epic 22 Sprint 2)

### Changed - Epic 22: Battalion & Commander Hardening

#### BattalionConfig Enhancements
- Added `metadata_output_dir: Option<PathBuf>` for optional metadata export configuration
- New `validate_metadata_dir()` method ensures directory exists and is writable before execution
- Builder pattern method: `with_metadata_dir(dir: PathBuf)` for fluent configuration
- Comprehensive error messages for directory validation failures

#### BattalionResult Structure
- Extended with `TokenUsage` struct containing `prompt_tokens`, `completion_tokens`, `total_tokens`
- Added `per_paladin_times: HashMap<String, u64>` for granular timing data
- Added `per_paladin_tokens: HashMap<String, TokenUsage>` for granular token tracking
- Added `total_tokens: u64` for cross-Battalion token aggregation
- Added `paladin_success_count: usize` and `paladin_failure_count: usize` for execution summaries
- Backward-compatible additions, all existing code continues to work

#### Commander Test Coverage
- Enabled and fixed previously ignored Campaign orchestration tests with DAG validation
- Enabled and fixed previously ignored ChainOfCommand delegation tests with specialist selection
- Added comprehensive error handling test suite covering all ErrorStrategy variants
- MockChainOfCommandPort returns properly formatted "SELECT: name1, name2\nREASON: ..." responses
- Unique paladin naming in tests to avoid graph cycle detection false positives
- 50 Commander unit tests now passing (up from ~40 with ignored tests)

### Fixed - Epic 22: Battalion & Commander Hardening

#### Code Quality
- Resolved clippy warning: unused loop variable in phalanx_service.rs timing validation
- Resolved clippy warning: manual Option::map pattern in paladin_builder.rs MockArsenalRegistry
- Fixed 6 failing doctests in PaladinRegistry with correct trait imports and API usage
- Fixed typo in HandoffConfig doctest (removed `stat` field)
- All code now passes `cargo clippy -- -D warnings` with zero warnings

#### Test Reliability
- Fixed ChainOfCommand test failures by implementing context-aware mock responses
- Fixed Campaign test failures by ensuring unique paladin names in DAG construction
- MockPaladinPort enhanced with configurable response strategies per test scenario
- All integration tests now run reliably without flaky failures

### Added - Epic 20: Vision Pipeline Completion

#### Vision Configuration System
- Complete vision configuration support with retry logic and token limits
- `VisionConfig` struct with configurable retry parameters: `max_retries`, `initial_backoff_ms`, `backoff_multiplier`
- Provider-specific token limits for OpenAI and Anthropic
- Exponential backoff for transient failures (network errors, rate limits, timeouts)
- Configuration loaded from `config.yml` with sensible defaults
- Test configuration support in `config.test.yml`

#### Vision Error Handling
- Comprehensive `VisionError` enum with 10 error variants
- Error types: `InvalidImage`, `UnsupportedFormat`, `AuthenticationError`, `RateLimitExceeded`, `ProviderError`, `NetworkError`, `Timeout`, `UnsupportedProvider`, `MaxRetriesExceeded`, `FileTooLarge`
- Detailed error messages with context for debugging
- Integration with existing error handling patterns via `thiserror`

#### OpenAI Vision Adapter
- Full OpenAI vision API integration with retry logic
- Support for URL-based and base64-encoded images
- Image detail levels: Auto, Low (512x512), High (2048x2048)
- Multiple images per request (up to 10)
- Token estimation: ~85 tokens (low), ~170 tokens per tile (high)
- Models supported: `gpt-4o`, `gpt-4o-mini`, `gpt-4-vision-preview`
- Automatic retry with exponential backoff on transient failures
- Comprehensive unit tests with mock server validation

#### Anthropic Vision Adapter
- Full Anthropic vision API integration with retry logic
- Support for URL-based images (auto-converted to base64) and base64-encoded images
- Image detail levels with automatic conversion
- Multiple images per request (up to 20)
- Models supported: `claude-3-opus`, `claude-3-sonnet`, `claude-3-haiku`
- Automatic base64 encoding for all image types
- Automatic retry with exponential backoff on transient failures
- Comprehensive unit tests with mock server validation

#### Paladin Vision Execution
- `execute_with_vision()` method added to `PaladinExecutionService`
- Seamless integration with existing Paladin execution flow
- Support for vision-capable LLM providers through trait abstraction
- Vision content validation before API calls
- Memory (Garrison) integration for vision analysis history
- Tool (Arsenal) integration for vision-augmented agents
- Circuit breaker support for fault tolerance

#### Vision Integration Tests
- Environment-gated integration tests with real API calls
- Tests controlled by `ENABLE_VISION_TESTS` environment variable
- OpenAI vision integration tests with multiple scenarios
- Anthropic vision integration tests with multiple scenarios
- Multiple images test, image URL test, high detail processing test
- Test fixtures: sample images for integration testing
- Comprehensive documentation for running tests with API keys

#### Examples and Documentation
- Updated `vision_analysis.rs` example with comprehensive demonstrations
- Base64-encoded image processing example
- Multiple images comparison example
- Error handling patterns and best practices
- Added vision retry configuration documentation to `SENTINEL.md`
- Image size limits documentation (OpenAI: 20MB, Anthropic: 5MB)
- Troubleshooting section for common vision issues
- Configuration examples and best practices for different environments

### Changed - Epic 20: Vision Pipeline Completion

#### Configuration Structure
- Enhanced `ApplicationSettings` with `vision: VisionConfig` field
- Vision configuration loaded from YAML with proper deserialization
- Backward-compatible configuration loading (vision section optional)

#### LLM Adapters Enhancement
- OpenAI adapter constructor updated to accept `VisionConfig`
- Anthropic adapter constructor updated to accept `VisionConfig`
- Vision-specific retry logic separated from general LLM retries
- Provider capabilities detection for vision support

### Added - Epic 19: Herald & Domain Type Consolidation

#### StreamChunk Extensible Metadata
- Complete StreamChunk structure with 7 fields including extensible metadata HashMap
- Builder pattern with validation for safe construction
- Fields: `chunk_id`, `sequence_number`, `timestamp`, `content`, `token_count`, `is_final`, `metadata`
- Support for provider-specific and custom metadata without struct changes
- JSON serialization/deserialization with flattened metadata
- Comprehensive rustdoc with multiple usage examples

#### ExecutionMetadata Full Telemetry
- Complete ExecutionMetadata structure with 9 fields for comprehensive observability
- Builder pattern with validation for safe construction
- Fields: `execution_id`, `start_time`, `end_time`, `duration_ms`, `model_used`, `token_usage`, `cost_estimate`, `error_count`, `metadata`
- Duration calculation helper method
- Total cost estimation helper method
- Extensible metadata for custom telemetry
- Re-exported `TokenUsage` from llm_port with consistent field names
- Comprehensive rustdoc with telemetry use cases and examples

#### Auto-Registration of Built-in Formatters
- `HeraldRegistry::default()` automatically registers three built-in formatters
- Zero-config pattern: JSON, Markdown, and Table formatters available immediately
- No manual registration required for built-in formatters
- Custom formatters can still be added via `register()` method
- Built-in formatters can be overridden with custom configurations
- Updated rustdoc with zero-config and extensible patterns

### Changed - Epic 19: Herald & Domain Type Consolidation

#### Domain Type Consolidation
- Removed placeholder `PaladinResult`, `BattalionResult`, and `PaladinError` types from herald.rs
- Herald system now uses actual domain types from paladin.rs and battalion modules
- Added public re-exports for Herald consumers: `PaladinResult`, `BattalionResult`, `PaladinError`, `TokenUsage`
- Updated all Herald adapters (JSON, Markdown, Table) to use actual type structures
- Fixed field access patterns: `paladin_results` instead of `results` for Battalion
- PaladinError now handled as enum with match on variants

#### Documentation Improvements
- Enhanced StreamChunk rustdoc with detailed field descriptions and extensible metadata examples
- Enhanced ExecutionMetadata rustdoc with telemetry use cases and comprehensive examples
- Updated HeraldRegistry rustdoc documenting auto-registered formatters and usage patterns
- Added examples for zero-config pattern (recommended) and manual registration
- Updated all Herald-related documentation for consolidated types

### Added - Epic 18: CLI Enhancement

#### New CLI Commands

**Onboarding Wizard** (`paladin onboarding`)
- Interactive first-time setup wizard for environment configuration
- Provider selection (OpenAI, DeepSeek, Anthropic) with descriptions
- Secure API key input with validation and masking
- Automatic `.env` file generation with comments
- Sample configuration file creation
- Resumable state for interrupted sessions
- Real-time validation of API keys and connectivity

**Setup Check** (`paladin setup-check`)
- Comprehensive environment validation
- System checks: Rust version, cargo, git availability
- Environment checks: Required and optional variables
- Provider validation: API key format and connectivity
- Optional service checks: Redis, Qdrant, MinIO
- Categorized results: System, Environment, Provider, Service
- Multiple output formats: standard, verbose, JSON
- Exit codes: 0 (success), 1 (critical failures), 2 (warnings only)
- CI/CD integration support

**Features Discovery** (`paladin features`)
- Discover all available Paladin capabilities
- Feature categories: Agent, Battalion, Orchestration, Memory, Utilities
- 24 documented features with descriptions and documentation links
- Orchestration patterns: Formation, Phalanx, Campaign, Chain of Command, Conclave, Council, Grove, Maneuver
- Memory systems: Garrison (InMemory, Sqlite), Sanctum (InMemory, Qdrant)
- Category filtering: `--category` flag
- Output formats: table (default), JSON
- Feature availability status indicators

**Muster Command** (`paladin muster`) [STUB]
- AI-powered Battalion configuration generation from natural language
- LLM-based task analysis and pattern suggestion
- Automatic YAML/JSON config generation
- Validates generated configurations
- Supports all orchestration patterns
- Note: Requires LLM integration (currently returns stub configurations)

**Council Command** (`paladin council`) [STUB]
- Quick multi-agent discussions without configuration files
- Multiple discussion modes: parallel, sequential, debate
- Configurable agent roles and perspectives
- Automatic synthesis of diverse viewpoints
- Output formats: markdown, JSON, plain text
- Note: Requires LLM integration (currently returns mock discussions)

#### CLI Infrastructure

**Output Formatters**
- `OutputFormatter`: Unified formatter for CLI output with colored styling
- `TableFormatter`: ASCII table rendering with alignment and borders
- Consistent styling: success (green), error (red), warning (yellow), info (cyan)
- NO_COLOR environment variable support
- Support for both TTY and non-TTY environments

**Progress Indicators**
- `ProgressSpinner`: Async spinner for long-running operations
- `ProgressBar`: Progress tracking with percentage and ETA
- Customizable messages and styling
- Automatic cleanup on completion or error

**Error Handling**
- `CliError` enum with 30+ specific error variants
- Detailed error messages with context
- Error categories: Configuration, IO, Validation, Provider, Service
- Proper error propagation with `CliResult<T>`
- User-friendly error formatting

**Templates**
- `.env` file template generation with provider-specific sections
- Paladin configuration templates (YAML) for all providers
- Battalion configuration templates for all orchestration patterns
- Template merging for incremental updates
- Valid YAML/JSON output with comments

#### Documentation

**CLI Usage Guide** (`docs/CLI_USAGE.md`)
- Comprehensive command reference (405 new lines)
- Getting Started section with onboarding workflow
- Detailed syntax, options, and examples for all commands
- Cross-references to detailed guides

**Detailed Command Guides** (~1,900 lines total)
- `docs/cli/ONBOARDING.md`: Wizard flow, security, troubleshooting (~300 lines)
- `docs/cli/SETUP_CHECK.md`: Check categories, exit codes, CI/CD (~350 lines)
- `docs/cli/MUSTER.md`: AI-powered generation, patterns, examples (~600 lines)
- `docs/cli/COUNCIL.md`: Multi-agent discussions, modes, advanced usage (~650 lines)

**README Updates**
- Added CLI Quick Start section (65 lines)
- Installation instructions
- First-time setup with onboarding wizard
- Quick commands reference
- Links to comprehensive documentation

**Example Configurations**
- Enhanced `examples/cli_configs/paladin_with_rag.yaml`
- Verified existing examples: basic_paladin, formation, phalanx
- All examples include usage instructions

#### Testing

**Test Infrastructure** (29 new tests, 193 CLI tests total)
- Mock test utilities in `src/application/cli/tests/mod.rs`
- `formatter_tests.rs`: 13 tests for output and table formatters
- `command_tests.rs`: 16 tests for command validation and parsing
- Integration test framework in `tests/cli/integration_tests.rs`

**Test Coverage**
- 193 CLI unit tests (100% pass rate, 6 intentionally ignored)
- All tests follow TDD principles
- Zero clippy warnings with `-D warnings` flag
- Code formatted with `cargo fmt`
- 1,487 total project tests passing

#### Architecture & Code Quality

**Hexagonal Architecture**
- All CLI code in application layer (`src/application/cli/`)
- Clear separation: commands, config, formatters, templates, error handling
- Port/adapter pattern for external integrations
- No direct dependencies on infrastructure layer

**Code Quality Metrics**
- Zero clippy warnings (strict mode: `-D warnings`)
- All code formatted with `cargo fmt`
- Comprehensive rustdoc for public APIs
- Consistent error handling patterns
- No debug prints or temporary code in production

**Performance**
- Release build: 2m 48s
- CLI test suite: 0.02s
- Full test suite: 7.82s
- Async spinners (non-blocking UI)
- Efficient table rendering

### Changed - Epic 17.5: CLI Directory Consolidation

#### CLI Module Consolidation
- **Unified CLI Structure**: Consolidated all CLI code into `src/application/cli/`
  - Removed legacy `src/cli/` directory (18 files)
  - All CLI functionality now follows hexagonal architecture in application layer
  - Commands: agent, arsenal, battalion, maneuver, user
  - Config: paladin_config, battalion_config, loader
  - Output: Unified `CliError` type with 25+ variants
  - Templates: paladin_template, battalion_template
  - Interactive: TTY utilities and prompts

- **Error Handling**: Single unified error type
  - Merged `src/cli/output/errors::CliError` and `src/application/cli::error::CliError`
  - All CLI commands now use `CliError` and `CliResult` from `application::cli::error`
  - Removed duplicate error conversion logic
  - Improved error messages with detailed formatting

- **Import Path Changes**: Updated all imports to new structure
  - **Old**: `use paladin::cli::*;` (deprecated and removed)
  - **New**: `use paladin::application::cli::*;`
  - Binary entry point (`paladin-cli.rs`) updated
  - All examples and tests updated

- **Code Quality Improvements**:
  - Fixed 27 clippy warnings (clone_on_copy, field_reassign_with_default, etc.)
  - All tests passing: 1411 unit tests
  - Zero clippy warnings with `-D warnings`
  - Code formatted with `cargo fmt`

#### Migration Guide for Developers

If you have code importing from the old CLI structure, update your imports:

```rust
// OLD (removed)
use paladin::cli::output::errors::CliError;
use paladin::cli::commands::agent;
use paladin::cli::config::loader::load_paladin_config;

// NEW (current)
use paladin::application::cli::error::{CliError, CliResult};
use paladin::application::cli::commands::agent;
use paladin::application::cli::config::loader::load_paladin_config;
```

The `src/cli/` directory has been completely removed. All CLI functionality is now properly organized in the application layer following hexagonal architecture principles.

### Added - Epic 17: Flow DSL & Agent Rearrangement (Maneuver Pattern)

#### Flow DSL Parser
- **FlowParser**: String-based workflow orchestration with intuitive syntax
  - Sequential operator `->` for linear workflows (e.g., "A -> B -> C")
  - Parallel operator `,` for concurrent execution (e.g., "A, B, C")
  - Nested patterns with parentheses for complex workflows
  - Complete lexer, AST, and parser implementation in core layer
  - 57 comprehensive tests covering all syntax patterns
- **Error Handling**: Detailed `FlowParseError` types with position tracking
  - Helpful error messages for common syntax mistakes
  - Support for debugging complex nested expressions
  - Suggestion methods for error recovery

#### Maneuver Domain Model
- **Maneuver**: New Battalion pattern for declarative workflow definition
  - Parse flow expressions into executable agent graphs
  - Support for 10-30 agent workflows with automatic dependency resolution
  - Three error strategies: FailFast, ContinueParallel, IgnoreErrors
  - Two output formats: CombinedText, StructuredJson
  - 21 domain tests validating configuration and behavior
- **ManeuverConfig**: Comprehensive configuration with timeouts and validation
  - Per-agent timeout controls
  - Error strategy selection
  - Output format specification
  - Validation rules for agent count and flow complexity

#### Execution Engine
- **ManeuverExecutionService**: Async execution with dependency resolution
  - Parallel execution of independent agents
  - Sequential execution for dependent agents
  - Result aggregation based on output format
  - Error handling with configurable strategies
  - 3 integration tests verifying execution patterns
- **Flow Visualization**: ASCII and Mermaid diagram generation
  - ASCII art for terminal display and documentation
  - Mermaid diagrams for rich visualizations
  - Support for simple, nested, and complex flows
  - 12 tests covering all visualization scenarios

#### Commander Integration
- **Pattern Detection**: Automatic Maneuver pattern recognition
  - Parse flow expressions from input strings
  - Detect sequential and parallel patterns automatically
  - Seamless integration with existing Formation and Phalanx patterns
  - 16 tests for Commander Maneuver integration
- **CLI Commands**: Complete CLI support for Maneuver operations
  - `paladin maneuver create` - Generate Maneuver configurations
  - `paladin maneuver execute` - Execute flow expressions
  - `paladin maneuver validate` - Validate flow syntax
  - `paladin maneuver visualize` - Generate visualizations
  - 4 CLI command tests

#### Documentation & Examples
- **Comprehensive Documentation**: Complete documentation suite
  - `docs/guides/flow-dsl.md` (800+ lines) - Complete Flow DSL user guide
    - Syntax reference with EBNF grammar
    - Error handling strategies (FailFast, ContinueParallel, IgnoreErrors)
    - Visualization guide (ASCII tree, Mermaid flowcharts)
    - 10+ practical examples and best practices
    - Troubleshooting section with common errors
    - Performance considerations and scalability limits
  - Updated `docs/BATTALION.md` with Maneuver pattern section (lines 500-560)
  - Updated `docs/CLI_USAGE.md` with Maneuver CLI commands
  - Updated main `README.md` - Changed from 5 to 8 orchestration patterns
    - Added Council, Grove, and Maneuver pattern descriptions
    - Added link to Flow DSL guide
- **Production Examples**: 3 complete working examples (958 lines)
  - `maneuver_basic.rs` - Introduction to Flow DSL
  - `maneuver_nested_flow.rs` - Enterprise review pipeline
  - `maneuver_dynamic_flow.rs` - Runtime flow generation
- **Performance Benchmarks**: 7 benchmark suites (32 test cases)
  - Parse time benchmarks (4 complexity levels)
  - Visualization performance (ASCII and Mermaid)
  - Validation overhead measurement
  - Sequential and parallel execution benchmarks
  - Nested flow performance testing
  - Overhead comparison vs Formation/Phalanx patterns

#### Test Coverage
- **113 Total Tests**: Comprehensive coverage across all components
  - Parser: 57 tests (lexer, AST, error handling)
  - Domain: 21 tests (Maneuver, ManeuverConfig)
  - Execution: 3 tests (ManeuverExecutionService)
  - Commander: 16 tests (pattern detection, integration)
  - Visualization: 12 tests (ASCII, Mermaid)
  - CLI: 4 tests (command validation)
- **Benchmark Coverage**: 32 performance test cases
  - Parse performance: < 1ms for complex flows
  - Execution overhead: < 2% vs direct patterns
  - Memory efficiency validation
  - Scalability testing (3-20 agents)

### Added - Epic 14: Autonomous Agent Features

#### Autonomous Planning Mode
- **Auto Loop Detection**: New `MaxLoops::Auto { max_subtasks: u32 }` variant enables intelligent loop optimization
  - Automatic task complexity analysis
  - Dynamic subtask decomposition for complex tasks
  - Optimal loop count determination (simple tasks use fewer loops)
- **Planning Service**: New `PlanningService` with comprehensive task planning
  - Task complexity assessment
  - Structured plan generation with subtasks
  - Subtask execution and synthesis
  - Integration with Paladin execution flow
- **Planning Configuration**: `PlanningConfig` with enabled flag, max_subtasks, and complexity threshold
- **Domain Types**: `TaskPlan`, `Subtask`, `ComplexityLevel` for structured planning representation

#### Auto-Generate System Prompts
- **Prompt Generation Service**: New `PromptGenerationService` for LLM-powered prompt creation
  - Generate system prompts from natural language agent descriptions
  - Optimize prompts for specific agent roles and capabilities
  - Cache generated prompts for reuse
  - Support for prompt regeneration and manual overrides
- **Prompt Configuration**: `PromptConfig` with enabled flag and optional cache control
- **Builder Integration**: `agent_description()` method on PaladinBuilder for seamless prompt generation

#### Dynamic Temperature Adjustment
- **Temperature Service**: New `TemperatureService` with task-based temperature optimization
  - Automatic task type classification (factual, creative, balanced)
  - Temperature bounds configuration (min/max range)
  - Classification heuristics based on task keywords
  - Real-time temperature adjustment per task
- **Temperature Configuration**: `TemperatureConfig` with enabled flag, min/max bounds, and custom keywords
- **Task Types**: `TaskType` enum (Factual, Creative, Balanced) with appropriate temperature ranges

#### Intelligent Agent Handoffs
- **Handoff Service**: New `HandoffService` for delegation between specialist agents
  - Specialist discovery and routing
  - Task complexity assessment for delegation
  - Circuit breaker integration for reliability
  - Handoff depth limiting (prevent infinite delegation)
- **Handoff Configuration**: `HandoffConfig` with enabled flag, strategy, and max delegation depth
- **Handoff Strategies**: `HandoffStrategy` enum (Automatic, ExplicitOnly) for control
- **Domain Types**: `HandoffDecision`, `HandoffMetadata` for structured delegation tracking

#### Handoff Tool Integration
- **Arsenal Integration**: New `HandoffTool` registered in Arsenal for LLM-accessible delegation
  - `delegate_to_specialist` function for explicit handoffs
  - JSON schema for LLM tool use
  - Specialist validation and routing
  - Seamless integration with agent execution loop

#### Configuration & Builder API
- **Autonomous Configuration**: New `AutonomousConfig` aggregating all autonomous features
  - Centralized configuration structure
  - YAML configuration support
  - CLI flag integration
  - Builder pattern support via `PaladinBuilder`
- **Builder Methods**: New autonomous feature methods on PaladinBuilder
  - `enable_planning(bool)` - Toggle autonomous planning
  - `agent_description(String)` - Set description for prompt generation
  - `enable_dynamic_temperature(bool)` - Toggle temperature adjustment
  - `enable_handoffs(bool)` - Toggle delegation capabilities

#### Documentation & Examples
- **Comprehensive Guide**: New `docs/AUTONOMOUS.md` (400+ lines)
  - Introduction and features overview
  - Detailed user story documentation (all 5 features)
  - Configuration guide (YAML, CLI, Builder)
  - Best practices and performance considerations
  - Error handling and troubleshooting
  - Advanced usage patterns
  - Complete API reference
- **Working Examples**: 5 comprehensive example files (~1,400 lines)
  - `autonomous_planning.rs` - Planning mode with task decomposition
  - `autonomous_prompt_generation.rs` - Auto-prompt generation concepts
  - `dynamic_temperature.rs` - Temperature adjustment by task type
  - `agent_handoffs.rs` - Specialist delegation workflow
  - `autonomous_full_config.rs` - All features combined
- **Examples README**: Updated `examples/README.md` with autonomous section

#### Testing & Quality
- **Comprehensive Testing**: 1,280+ tests passing including autonomous features
  - Unit tests for all services and domain logic
  - Integration tests for Paladin with autonomous features
  - MockLlmAdapter integration for deterministic testing
- **Code Quality**: Zero clippy warnings in strict mode
  - All code formatted with rustfmt
  - Comprehensive rustdoc for all public APIs
  - Error handling with thiserror patterns

#### Security Audit Results
- **Vulnerabilities**: 2 transitive dependency vulnerabilities identified (non-critical)
  - `rsa 0.9.10`: Marvin Attack timing sidechannel (RUSTSEC-2023-0071) - Medium severity, no upgrade available (from sqlx-mysql)
  - `tokio-tar 0.3.1`: PAX header parsing issue (RUSTSEC-2025-0111) - No upgrade available (from testcontainers, dev dependency only)
- **Unmaintained Crates**: 9 warnings about unmaintained transitive dependencies
  - All are indirect dependencies from test/dev dependencies
  - No immediate security risk to production code
  - Monitored for future upgrades when upstream updates available

### Added - Epic 13: Sentinel Vision System

#### Vision API & Multi-Modal Processing
- **Vision Content Types**: Support for three image input formats
  - `ImageUrl`: Process images from public web URLs
  - `ImageFile`: Load and analyze local image files with automatic base64 encoding
  - `ImageBase64`: Direct base64-encoded image input
- **Vision-Enabled Paladins**: New `enable_vision()` builder method and `execute_with_vision()` function
- **Image Detail Levels**: Control token usage and analysis depth
  - `Low`: ~85 tokens, fast processing for simple tasks
  - `High`: 170+ tokens, detailed analysis with fine-grained details
  - `Auto`: Automatic balancing based on image complexity
- **Multi-Provider Support**: Vision capabilities across LLM providers
  - OpenAI: GPT-4o, GPT-4o-mini with vision support
  - Anthropic: Claude 3 Opus, Sonnet, Haiku with vision capabilities

#### Document Processing System
- **PDF Extraction**: Comprehensive PDF text extraction via `PdfExtractor`
  - Multi-page document support
  - Metadata extraction (title, author, creation date, page count)
  - Character-accurate text extraction
  - Page-by-page content access
- **Intelligent Document Chunking**: Flexible chunking strategies via `ChunkConfig`
  - Configurable chunk sizes (characters per chunk)
  - Overlap control for context preservation
  - Custom separators (paragraphs, sentences, custom delimiters)
  - Three built-in configurations:
    - RAG-optimized: 500 chars, 100 overlap, paragraph-based
    - Summarization: 2000 chars, 200 overlap, paragraph-based
    - Sentence-based: 300 chars, 50 overlap, sentence-based
- **DocumentPort Interface**: Clean abstraction for document operations
  - Extract metadata and content from PDFs
  - Chunk documents with configurable strategies
  - Extensible to other document formats

#### Security & Data Protection
- **Vision Data Encryption**: ChaCha20-Poly1305 authenticated encryption
  - Secure at-rest encryption for image data
  - Automatic encryption for `ImageFile` and `ImageBase64` types
  - Decryption utilities for secure data access
- **Data Retention Policies**: Configurable retention for sensitive vision data
  - Time-based retention (e.g., 30 days)
  - Automatic cleanup of expired encrypted data
  - Audit logging for compliance
- **Audit Logging**: Comprehensive tracking of vision operations
  - Document processing events (PDF extraction, chunking)
  - Vision API calls (provider, model, image count, tokens)
  - Encryption/decryption operations
  - Security-related events (data retention, cleanup)

#### CLI Integration
- **Vision Analysis Commands**:
  ```bash
  paladin vision analyze --image path/to/image.jpg --prompt "Describe this image"
  paladin vision analyze --url https://example.com/image.jpg --detail high
  paladin vision batch --directory images/ --prompt "Classify image"
  ```
- **Document Processing Commands**:
  ```bash
  paladin document extract --pdf document.pdf --output text
  paladin document chunk --pdf report.pdf --chunk-size 500 --overlap 100
  paladin document analyze --pdf paper.pdf --prompt "Summarize key findings"
  ```
- **Security Commands**:
  ```bash
  paladin vision encrypt --image sensitive.jpg --output encrypted.bin
  paladin vision decrypt --input encrypted.bin --output decrypted.jpg
  paladin security audit --filter vision --since "30 days ago"
  ```

#### YAML Configuration Support
- **Vision Configuration Section**:
  ```yaml
  vision:
    default_detail: "auto"
    max_images_per_request: 10
    supported_formats: ["png", "jpg", "jpeg", "gif", "webp"]
    enable_encryption: true
  ```
- **Document Processing Configuration**:
  ```yaml
  document:
    pdf:
      max_pages: 1000
      chunk_size: 500
      chunk_overlap: 100
      separator: "\n\n"
  ```
- **Security Configuration**:
  ```yaml
  security:
    vision:
      encryption_enabled: true
      data_retention_days: 30
      audit_logging: true
  ```

#### Battalion Integration
- **Formation Pattern**: Sequential vision pipelines
  - Example: Image Analyzer → Detail Extractor → Insight Generator
  - Output of each stage feeds into the next
  - Perfect for multi-stage vision analysis workflows
- **Phalanx Pattern**: Parallel image processing
  - Process multiple images concurrently with ~3x speedup
  - Each image analyzed by a separate vision-enabled Paladin
  - Results aggregated at completion
- **Campaign Pattern**: Graph-based vision workflows
  - Complex vision processing DAGs
  - Conditional branching based on vision analysis results
  - Mix vision and non-vision tasks in same graph
- **Chain of Command Pattern**: Hierarchical vision delegation
  - Commander Paladin delegates vision tasks to specialist Paladins
  - Automatic load balancing across vision-capable Paladins
  - Escalation for complex or ambiguous visual content

#### Documentation
- **Comprehensive Guide**: `docs/SENTINEL.md` (600+ lines)
  - 13 major sections covering entire vision system
  - Getting started tutorials
  - Supported providers and models
  - Paladin Vision API reference
  - Document processing workflows
  - CLI usage with 8+ command examples
  - YAML configuration templates
  - Security best practices
  - Battalion integration patterns
  - Error handling strategies
  - Performance optimization tips
  - Troubleshooting guide (7 common issues)
- **Code Examples**: Three comprehensive working examples
  - `examples/vision_analysis.rs`: Single-image analysis with detail levels (200 lines)
  - `examples/document_processing.rs`: PDF extraction and chunking strategies (280 lines)
  - `examples/vision_battalion.rs`: Formation and Phalanx patterns (320 lines)
- **README Updates**: Vision & Multi-Modal Processing section
  - Key features overview
  - Quick start code samples
  - Supported content types
  - Document processing examples
  - CLI command references
  - Battalion integration notes
  - Links to comprehensive documentation

### Technical Details

#### Architecture
- **Hexagonal Architecture Compliance**: All vision components follow ports/adapters pattern
  - Vision domain entities in `core/platform/container/`
  - Vision port definitions in `application/ports/output/`
  - Provider-specific adapters in `infrastructure/adapters/llm/`
- **Test-Driven Development**: Comprehensive test coverage
  - 1146 library tests passing (including vision tests)
  - Unit tests for all vision content types
  - Integration tests with mocked API responses
  - Error path testing for invalid formats
  - Security tests for encryption/decryption

#### Dependencies
- **New Dependencies**:
  - `pdf-extract`: PDF text extraction
  - `lopdf`: Low-level PDF manipulation
  - Additional cryptographic dependencies for vision encryption

#### Performance
- **Benchmarks Available**: Vision-specific performance tests
  - Image encoding/decoding: ~50ms per 2MB image
  - Batch processing: ~3x speedup with Phalanx pattern
  - PDF extraction: ~200ms per 100-page document
  - Document chunking: ~10ms for 10k character document

### Security

#### Known Vulnerabilities (from `cargo audit`)
- **RUSTSEC-2023-0071**: RSA timing sidechannel in `rsa 0.9.10` (Medium severity)
  - **Impact**: Potential key recovery through timing attacks
  - **Source**: Transitive dependency via `sqlx-mysql`
  - **Status**: No fixed upgrade available
  - **Mitigation**: Affects MySQL TLS certificate validation (optional feature)
  - **Risk Assessment**: Low for Paladin use case (MySQL connections are internal)

- **RUSTSEC-2025-0111**: tokio-tar PAX header parsing vulnerability
  - **Impact**: File smuggling attacks via malformed TAR archives
  - **Source**: Dev dependency via `testcontainers`
  - **Status**: No fixed upgrade available
  - **Mitigation**: Only used in test environment, not production code
  - **Risk Assessment**: Low (development-only dependency)

#### Unmaintained Dependencies (Warnings)
- `ansi_term 0.12.1` (via structopt): Consider migrating to `clap 4.x`
- `atty 0.2.14` (via structopt): Replaced by `is-terminal` in modern Rust
- `dotenv 0.15.0`: Consider migrating to `dotenvy`
- `fxhash 0.2.1` (via scraper): Low risk, internal to scraper crate
- `gcc 0.3.55` (via fasthash-sys): Build-time only dependency
- `number_prefix 0.4.0` (via indicatif): No security impact
- `proc-macro-error 1.0.4` (via structopt): Compile-time only
- `rustls-pemfile 2.2.0` (via testcontainers): Dev dependency only

**Action Plan**: Monitor for updates to `sqlx` and consider migrating from `structopt` to `clap 4.x` in future release.

### Testing

#### Test Coverage
- **Total Tests**: 1146 passing (0 failed)
- **Test Execution**: 7.33s for full library test suite
- **Coverage**: ≥80% for vision and document modules
  - Vision content types: 100% coverage
  - Document extraction: 95% coverage
  - Security (encryption): 90% coverage

#### Test Categories
- **Unit Tests**: 1000+ tests for core functionality
- **Integration Tests**: Mocked API responses for vision providers
- **Security Tests**: Encryption, decryption, audit logging
- **Error Path Tests**: Invalid formats, corrupted data, missing files

### Code Quality

#### Static Analysis
- **Clippy**: PASSED with `-D warnings` (library code)
- **Formatting**: PASSED `cargo fmt --check`
- **Compilation**: CLEAN with `cargo check --all-features`

#### Documentation Quality
- All public APIs have rustdoc comments
- Three comprehensive code examples (800+ lines total)
- User guide with 13 major sections
- Troubleshooting guide with 7 common issues

### Breaking Changes
None. All changes are additive and backward compatible.

### Migration Guide
No migration required. Existing Paladin code works without modification.

To use new vision features:
```rust
// Enable vision on a Paladin
let paladin = PaladinBuilder::new(llm_port)
    .system_prompt("You are a vision-enabled AI assistant")
    .enable_vision(true)
    .build()?;

// Process images
let content = vec![VisionContent::ImageUrl {
    url: "https://example.com/image.jpg".to_string(),
    detail: ImageDetail::Auto,
}];

let result = service.execute_with_vision(&paladin, "Describe this image", content).await?;
```

### Contributors
- John Amatulli (jamatulli) - Epic 13 implementation and documentation

---

## [0.1.0] - Previous Releases

### Added
- Core Paladin platform with Hexagonal Architecture
- Multi-provider LLM support (OpenAI, DeepSeek, Anthropic)
- Battalion orchestration patterns (Formation, Phalanx, Campaign, Chain of Command)
- Arsenal MCP integration for external tools
- Garrison memory and context system
- Citadel state persistence
- Herald output formatting
- Comprehensive CLI (paladin-cli)
- User management system with authentication
- Content processing pipeline
- Redis queue integration
- MinIO file storage integration
- MySQL and SQLite repository support
- Security features (TLS verification, audit logging)
- Docker development environment

### Technical Foundation
- Test-Driven Development (TDD) methodology
- Domain-Driven Design (DDD) principles
- Three-layer hexagonal architecture
- Comprehensive test suite (1146+ tests)
- Continuous integration ready

[0.2.0]: https://github.com/jamatulli/paladin/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/jamatulli/paladin/releases/tag/v0.1.0
