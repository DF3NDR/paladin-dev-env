# Architecture Research: v0.12.0 "Hardening, Provider Completion and Local Embeddings"

**Domain:** Rust hexagonal multi-agent orchestration framework (Paladin), subsequent milestone on a
shipped 0.11.1 workspace. This document covers only how the NEW work integrates.
**Researched:** 2026-12-02
**Confidence:** HIGH for everything grounded in the tree (file paths, line anchors, the PR #68 diff,
merge-tree conflict result, crates.io metadata read 2026-12-02). MEDIUM for the compile-level effort of
the rmcp 3.x, sqlx 0.9 and utoipa 6 migrations (read from upstream changelogs and manifests, not
compiled here). Items marked **UNVERIFIED** were not measured.

---

## 1. Findings the roadmapper must not miss

1. **`sqlx` 0.9.x declares `rust-version = 1.94.0`; the workspace MSRV is 1.88.** crates.io lists
   `sqlx`, `sqlx-core`, `sqlx-sqlite`, `sqlx-mysql`, `sqlx-postgres` and `sqlx-macros` 0.9.0 and 0.9.1 at
   1.94.0, and sqlx's CHANGELOG says "0.9.0 sets the MSRV to 1.94.0". The security todo does not
   mention this. `Cargo.toml` `[workspace.package] rust-version = "1.88"` and the CI job `MSRV (Rust 1.88)`
   (`.github/workflows/ci.yml:331-366`, runs `cargo check --workspace --all-features --all-targets`)
   will both fail. The only fix for RUSTSEC-2026-0459 is sqlx 0.9 (`sqlx-sqlite` 0.8.6 caps
   `libsqlite3-sys` at `^0.30.1`; `0.9.1` accepts `>=0.30.1,<0.41.0`), so the milestone must either bump
   MSRV to 1.94 (recommended) or keep a governed exception. The dev toolchain (`rust-toolchain.toml`,
   1.97.1) is already above 1.94. rmcp 3.x (1.88) and utoipa 6 (1.88) do not move the floor.
2. **`make api-surface` (`.project/current-exports.txt`) is blind to most of this milestone.** The
   script runs `cargo public-api --simplified` on the facade crate `paladin-ai` with default features
   only, and cross-crate items appear as one `pub use` line (for example line 7538 `pub use
   paladin::core::base`, line 4239 `pub use paladin::config::LlmConfig`). None of `LlmConfig.zai`, the
   base-layer retirement, `RunStatusValue::Cancelled`, the Responses wire, or `LocalEmbeddingAdapter` can
   change that file. The gate that sees them is `scripts/check-semver.sh` (cargo-semver-checks per
   published crate, `--default-features`, pinned `--release-type patch`) plus the
   `MIGRATION.md` register and `.cargo/semver-checks-allowlist.toml`. The PR #68 facade re-export is
   `#[cfg(feature = "local-embeddings")]`, so `make api-surface` will report "unchanged" for it: that is a
   pass that proves nothing, not evidence the surface was reviewed.
3. **Three items are deliberate semver breaks, not one.** (a) `LlmConfig.zai` (paladin-llm, struct is
   public, constructible, not `#[non_exhaustive]`). (b) `paladin-eval::RunStatusValue::Cancelled`
   (FIXES-04): the enum is exhaustive and `scenario.rs:566-578` says so. (c) The base-layer retirement
   (options B or C) removes public items from `paladin-ai-core`, `paladin-ports`, `paladin-storage`,
   `paladin-content`. Each needs a MIGRATION.md `Y` row and an allowlist entry in the same commit, and
   `scripts/check-migration-allowlist.sh` is hard-wired to heading `## 11.2` (awk at line 97), so
   **MIGRATION.md section 12 and the re-pointed script must exist before any of the three lands.** The
   related todo `2026-11-05-migration-allowlist-check-passes-on-missing-heading.md` (the script passes
   silently when its heading is absent) must be fixed first, in the same change that re-points it.
4. **Responses API belongs inside `OpenAIAdapter` as a second wire, not as a second adapter.** The
   per-model choice is a property of the model, not the provider; a second adapter would be a second
   provider name (second `LlmConfig` field, feature flag, factory row, swap-matrix row, Cadence key).
   `OpenAIConfig` and `ModelOverride` are both `#[non_exhaustive]`, so the operator override can be added
   with no break. Details in section 5.
5. **PR #68 placement is correct, and the rebase is cheap.** The embedding port lives in
   `paladin-ports`, the only existing adapter (`OpenAIEmbeddingAdapter`) lives in
   `paladin-llm/src/openai/embedding.rs`, and `paladin-memory` consumes `Arc<dyn EmbeddingPort>` and owns
   no embedding adapter. A trial `git merge-tree` of `origin/main` with the PR head conflicts in exactly
   three files: `Cargo.lock`, `CHANGELOG.md`, `crates/paladin-llm/CHANGELOG.md`. `Cargo.toml`,
   `crates/paladin-llm/Cargo.toml`, `crates/paladin-llm/src/lib.rs`, `src/lib.rs`, and the two docs files
   auto-merge. The real cost is not the conflicts: it is that the PR adds 29 locked packages (`fastembed`,
   `ort`, `ort-sys`, `tokenizers`, `onig_sys`, `ndarray`, ...) that have **never been through `make
   security` / `cargo deny`**, and `deny.toml` runs with `all-features = true`.
6. **The worker outcome-loss defect has a facade-internal fix with a precedent in the same file.** The
   completion and failure paths write `update_status` (to a terminal status) before `record_outcome`; if
   only the second write fails the message is nacked, redelivery lands in `run_once`'s "stale message for
   an already-terminal run" arm (`worker.rs` `_ =>` branch, ack and drop), and the outcome is gone. The
   halted/cancelled branch of the same file already writes `record_outcome` first (`worker.rs:1509-1527`,
   contract clause `record_outcome_before_status_flip_is_accepted`). Extending that order to
   Completed/Failed needs no port change and no semver row.

---

## 2. System overview: where each workstream lands

```
                         published crates (lockstep 0.11.1 -> 0.12.0)
┌──────────────────────────────────────────────────────────────────────────────────────────┐
│ paladin-ai (facade, repo root)   Cargo.toml  src/lib.rs  src/application/...             │
│   [WS5] services/run/worker.rs  submission.rs  cancel_tests.rs  treasurer/mod.rs           │
│   [WS1] infrastructure/adapters/arsenal/mcp_*.rs   (rmcp)                                  │
│   [WS3] infrastructure/web/agent_host.rs  config/agent_runtime.rs  (z.ai skip removed)    │
│   [WS4] src/lib.rs  feature `local-embeddings` + cfg re-export                             │
├──────────────────────────────────────────────────────────────────────────────────────────┤
│ paladin-web  [WS1c] utoipa 6 / utoipa-axum 0.3 / swagger-ui 10   openapi.json + 2 goldens │
├──────────────────────────────────────────────────────────────────────────────────────────┤
│ paladin-llm  [WS2] openai/responses.rs (new)  openai/adapter.rs  registry/seeded.rs       │
│              [WS3] config/llm.rs  bridge.rs  provider_factory.rs  registry/seeded.rs      │
│              [WS4] local/mod.rs, local/embedding.rs (new, feature-gated)                  │
├──────────────────────────────────────────────────────────────────────────────────────────┤
│ paladin-storage [WS1b] sqlx 0.9 (run/ waypoint/ treasury/ webhook/ run_trace/ ...)        │
│                 [WS5] redis_fence.rs (docs/ADR only)   [WS6] content repos (stubs)        │
│                 [WS1d] cron.rs (the ONLY chrono-tz consumer)                              │
│ paladin-memory  [WS1b] sqlx 0.9 (garrison/ vault/ migrations.rs)                          │
│ paladin-eval    [WS5] scenario.rs RunStatusValue::Cancelled + schema_golden                │
│ paladin-content [WS6] file_content_fetcher.rs ingest_content                              │
│ paladin-core    [WS6] base/ (Field, CollectionType, element, 2 versioning services)       │
│ paladin-ports   [WS6] repository_port.rs ContentListRepository   [WS4] embedding_port.rs  │
│                       doc text only                                                       │
└──────────────────────────────────────────────────────────────────────────────────────────┘
        gates that every workstream passes through (all repo-root, not crate-local):
        Cargo.lock | MIGRATION.md section 12 | .cargo/semver-checks-allowlist.toml |
        scripts/check-semver.sh | scripts/check-migration-allowlist.sh | SECURITY-EXCEPTIONS.md,
        .cargo/audit.toml, deny.toml (mirrored, `check-advisory-register.sh`) | CHANGELOGs (root + per crate)
```

Dependency direction is unchanged by anything in this milestone: core <- ports <- adapters <- facade.
Nothing here needs a new crate. The Responses wire and the local embedder both sit in the existing
adapter crate `paladin-llm`.

---

## 3. Per-item integration

### WS1. Dependency migrations (security todo `2026-11-18-security-advisory-upgrade.md`)

#### 3.1 rmcp `=2.1.0` -> `>= 3.9.0` (live exposure, RUSTSEC-2026-0462)

| Aspect | Finding |
|---|---|
| Crates | **Facade only.** Root `Cargo.toml` `[dependencies]` (client features) and `[dev-dependencies]` (server features). `paladin-eval` and `paladin-battalion` mention rmcp only in comments about the shared `schemars` 1.2 resolution. |
| Modules (all modified, none new) | `src/infrastructure/adapters/arsenal/mcp_protocol.rs` (555 lines, `MCPClient` over `RunningService<RoleClient, ClientInfo>`), `mcp_stdio_adapter.rs`, `mcp_streamable_http_adapter.rs`, `src/application/services/arsenal/arsenal_execution_service.rs`, `src/application/cli/config/loader.rs:252`, `examples/arsenal_stdio_tools.rs`, tests `tests/integration/mcp_stdio_test.rs`, `mcp_streamable_http_test.rs` (587 lines, hand-written `ServerHandler`, `StreamableHttpServerConfig`), `mcp_streamable_http_live_test.rs`, `tests/unit/mcp_protocol_test.rs`. |
| Cargo features | Unchanged names: `client`, `transport-child-process`, `transport-streamable-http-client`, `transport-streamable-http-client-reqwest`, `reqwest`, plus dev `server`, `transport-streamable-http-server` all exist in 3.9.0. The edit is a version change, not a feature rework. |
| MSRV | 3.0.0 through 3.12.0 all declare 1.88. No MSRV effect. The comments at `Cargo.toml:14-17` and `ci.yml:342-348` that blame rmcp's `=2.1.0` pin (process-wrap) for the floor become stale and must be rewritten (rmcp now needs `process-wrap ^10.0`). |
| Upstream breaking changes that touch Paladin | Spec 2026-07-28 default; `serve()` legacy initialize path is retained, so `ClientInfo::default().serve(transport)` (`mcp_protocol.rs:209-210`) should keep compiling. Server-side test fixture is the likelier break: `stateful_mode` is renamed `legacy_session_mode`; `call_tool`/`list_tools` handlers return MRTR-aware result enums; metadata types split into `MetaObject`/`RequestMetaObject`. APIs deprecated before 3.0 are removed. (rmcp 3.0.0 release notes, read 2026-12-02.) |
| Transitive effects | `reqwest ^0.13.2` is unchanged, so the `reqwest_mcp` alias (`Cargo.toml:128`) and the OTLP sink that reuses it (`src/infrastructure/telemetry/otel_sink.rs:445`) stay valid. rmcp 3.x pulls `sha2 ^0.11` and `base64 ^0.23` (the workspace has `sha2 0.10.9`/`base64 0.22`): expect duplicate-version warnings only (`deny.toml` `multiple-versions = "warn"`). rmcp 3.12 drops the mandatory `chrono` dependency (it uses `jiff`); 3.9.0 still requires it. |
| Public API / semver | `MCPClient` is `#[doc(hidden)]`, so rmcp types do not appear in `.project/current-exports.txt` (grep for `rmcp` and `server_capabilities` finds nothing) and cargo-semver-checks ignores doc-hidden items. Record it in MIGRATION 12.3 (dependencies), no `Y` row. `MCPStreamableHttpAdapter::with_custom_headers` exposes `http::HeaderName`; `http` stays 1.x. |
| Security bookkeeping | Delete `RUSTSEC-2026-0457` and `-0462` from `SECURITY-EXCEPTIONS.md`, `.cargo/audit.toml`, `deny.toml` in the same commit (`scripts/check-advisory-register.sh` enforces agreement). |
| Pin choice | Floor is 3.9.0 (fixes -0462), latest is 3.12.0 (2026-11-26). rmcp ships a minor roughly weekly; keep the project's exact-pin habit and pin the newest 3.x that passes the full `mcp_*` suite. **UNVERIFIED:** whether 3.10 to 3.12 fixed further advisories. |

Isolation: this is the one migration that touches no shared crate. It can run first and in parallel with
everything else.

#### 3.2 sqlx 0.8 -> 0.9.1 (RUSTSEC-2026-0459 via `libsqlite3-sys`)

| Aspect | Finding |
|---|---|
| Crates | `[workspace.dependencies]` `sqlx` (root `Cargo.toml:44`); consumers: facade (`sqlx = { workspace = true }`), `paladin-storage` (optional; features `sqlite`, `mysql`, `postgres`), `paladin-memory` (optional, `sqlite`). 23 `.rs` files reference `sqlx::`: `crates/paladin-storage/src/{run,waypoint,treasury,webhook,run_trace,run_schedule,assistant}/{sqlite,postgres}.rs`, `sqlite_content_repository.rs`, `mysql_content_repository.rs`, `sqlite_user_repository.rs`, `sqlite_workflow_repository.rs`, `crates/paladin-memory/src/{garrison,vault,migrations.rs}`, facade `src/infrastructure/web/run_api_wiring.rs`, `src/core/platform/manager/...`. |
| **Feature break** | `runtime-tokio-rustls` (the workspace feature at `Cargo.toml:44`) **no longer exists in 0.9.1**; crates.io 0.9.1 features are `runtime-tokio` + `tls-rustls` (alias of `tls-rustls-ring` -> `tls-rustls-ring-webpki`). Use `runtime-tokio` + `tls-rustls-ring-webpki` to keep the same ring crypto provider and avoid a second provider next to reqwest 0.12. |
| Feature behaviour | In 0.9 `sqlite` = `sqlite-bundled` + `sqlite-deserialize` + `sqlite-load-extension` + `sqlite-unlock-notify`. Keep `sqlite` (it reproduces 0.8's always-on unlock-notify); do not narrow it without a test on concurrent writers. **UNVERIFIED** that 0.8 enabled unlock-notify unconditionally; confirm before narrowing. MySQL RSA auth now needs the separate `mysql-rsa` feature: the workspace does not appear to need it, which may remove `rsa 0.9.10` (RUSTSEC-2023-0071, currently an exception) from the lock. Verify with `cargo tree -i rsa`. |
| Query API | All `query*()` take `impl SqlSafeStr` (`&'static str` or `AssertSqlSafe`). A grep for non-literal SQL finds only `crates/paladin-storage/src/run/postgres.rs:1503` (a test passing `half`) and the `QueryBuilder` in `run/postgres.rs:369` (builder path, unaffected). 281 `query`/`query_as`/`query_scalar` call sites are otherwise literal. Low risk. |
| Migrations | `sqlx::migrate!` is used in at least 8 modules (`webhook`, `waypoint`, `run_schedule`, `run_trace`, ... both `migrations/sqlite` and `migrations/postgres`). The `Migrate` trait changed "significantly" in 0.9.0. **Required test:** open a database created by a released 0.11.1 build under the 0.9 build (checksum validation of already-applied migrations in `_sqlx_migrations`). This is a persistence-compat gate, not a compile gate. |
| Public API / semver | `paladin-storage` exposes sqlx pool types: `SqliteStore::from_pool(SqlitePool)` (`sqlite_content_repository.rs:62`) and `MySqlContentRepository::from_pool(MySqlPool)` (`mysql_content_repository.rs:66`). A major dependency bump changes those types' identity: MIGRATION 12.3 row, and a `Y` row is defensible. Both are in the base-layer retirement scope (WS6), so retire-or-keep should be decided before sqlx so the migration is not spent on code about to be deleted. `.project/current-exports.txt` contains zero `sqlx` lines. |
| Lock side effects | `libsqlite3-sys` 0.30.1 -> >= 0.39 (bundled SQLite >= 3.54), `event-listener` 5.4.1 (via `sqlx-core 0.8.6`; RUSTSEC-2026-0221, OSV alert) likely leaves with sqlx 0.8. `scc 2.4.0` comes from `serial_test`, not sqlx: needs a separate `cargo update -p scc`. |
| MSRV | **1.94.0. See section 1.1 and 8.1.** |

#### 3.3 utoipa 5 -> 6, utoipa-swagger-ui 9 -> 10 (lifts `zip` 3.0.0 -> 9.x)

| Aspect | Finding |
|---|---|
| Crates | `crates/paladin-web` only (`Cargo.toml:38,39,44`). 11 source files reference utoipa. |
| **Third crate the todo omits** | `utoipa-axum = "0.2"` (`paladin-web/Cargo.toml:39`) must move to **0.3.0**, which depends on `utoipa ^6.0.0`. `utoipa-swagger-ui 10.0.2` needs `utoipa ^6.0.0` and `zip ^9.0` (build). The three must be bumped together. |
| Public API | `paladin-web` publishes `pub fn run_openapi_router(...) -> utoipa_axum::router::OpenApiRouter` (`run_controller.rs:1376`) and `pub fn thread_openapi_router(...)` (`thread_controller.rs:1489`). Those are third-party types in a published signature, so the utoipa-axum 0.2 -> 0.3 bump is a public type-identity change: MIGRATION 12.3, `Y` row defensible. `paladin-web` is optional in the facade, so `.project/current-exports.txt` does not see it. |
| Upstream breakage | utoipa 6.0.0: the only item its changelog labels breaking is `yaml` (`to_yaml` error type; Paladin does not use it), MSRV 1.88, removal of expression-ignore in `ToSchema`/`IntoParams`, camelCase serialisation of Link Object fields, OpenAPI 3.2 support added. Smaller than the version jump suggests. |
| **Real risk: the OpenAPI goldens** | `crates/paladin-web/openapi.json` is regenerated by `openapi_matches_committed_baseline` (`src/openapi.rs`), and `tests/openapi_golden_v0_9.rs` compares a restricted slice of the live spec against the frozen `tests/fixtures/openapi-v0.9.0.json` with **no regeneration escape hatch** by design. Any utoipa-6 output change in the six v0.9 paths or their `$ref` closure fails that gate and needs a deliberate, documented normalisation like the existing Phase 31/41/42 exceptions. CI also feeds `openapi.json` to `openapi-generator-cli` (`ci.yml:1254-1315`) to prove SDK generation. Treat spec byte-diff review as a deliverable of this item. |
| Security bookkeeping | Deletes `RUSTSEC-2026-0367/-0368/-0369/-0429/-0545/-0548` (six `zip 3.0.0` rows) from the three mirrored files. |
| MSRV | utoipa 6.0.0 declares 1.88. No effect. |

#### 3.4 chrono / chrono-tz disposition

`chrono` 0.4.44 is a dependency of every published crate and of rmcp 2.x, sqlx 0.8, `croner`, `schemars`,
`tokio-cron-scheduler`, `serde_with`, `atom_syndication` (255 files use `chrono::`). `chrono-tz` has exactly
one consumer: `crates/paladin-storage/src/cron.rs` (`chrono_tz::Tz::from_str` at line 143), which feeds
`croner` (itself chrono-based). **Recommendation: a governed unmaintained-crate exception for `chrono`**
(owner, review date, compensating control, mirrored into `deny.toml` as the todo's step 4 says). A
replacement of `chrono` would be a workspace-wide public-API break (chrono types are in public signatures
across crates) for an advisory class that fails only `cargo-deny`. `chrono-tz` is a separable, cheaper
question, but `croner` still drags `chrono`, so replacing `chrono-tz` alone retires neither advisory.
Record the decision once, in `SECURITY-EXCEPTIONS.md`; no code change. Confidence: MEDIUM (the advisory
text for -0543/-0555 was not re-read; the todo's "no patched version" was taken at face value).

---

### WS2. OpenAI Responses API (PROV-05)

See section 5 for the placement decision. Integration summary:

| Aspect | Finding |
|---|---|
| Crates | `paladin-llm` only. No change to `paladin-ports` (`LlmPort`, `LlmRequest`, `LlmResponse`, `StreamingResponse` already carry everything the Responses wire needs; `LlmRequest` has no tool field and the adapter declares `supports_tool_calling: false`, `openai/adapter.rs:589-596`). |
| New | `crates/paladin-llm/src/openai/responses.rs` (private wire types, request builder, response parser, SSE event mapper) and a crate-private wire selector. |
| Modified | `openai/adapter.rs` (4443 lines; `generate` at 1256, `generate_stream` at 1320, `make_single_request` at 1045 and `make_streaming_request` at 1086 hard-code `{base_url}/chat/completions`): dispatch seam in `generate`/`generate_stream` only. `openai/mod.rs`. `registry/seeded.rs` `openai_table` (pro-tier rows are intentionally absent today: the module comment at line 611 says the four pro ids 404 on chat completions and "are not seeded"). `reasoning.rs` `ReasoningWire` (add a variant for `reasoning: { effort }`; the enum is `#[non_exhaustive]`, additive). `examples/live_vendor_smoke.rs` (`--probe` must learn the wire). |
| Semver | **Additive.** `OpenAIConfig` is `#[non_exhaustive]` (`adapter.rs:120-121`), `ModelOverride` is `#[non_exhaustive]` (`registry/mod.rs:373-374`), `ModelProfile` is `#[non_exhaustive]`. A `wire` knob on either, or a new profile field, is a minor-compatible addition. It does not force 0.12.0 by itself. |
| Shared plumbing it must reuse, not copy | Redacting no-redirect client built in `OpenAIAdapter::new`; `snapshot_rate_limit_hints` before body read (Cadence 429 pacing); `map_error_with_hints`; `classify_completion` (refusal, empty completion, `finish_reason=length`); `usage_log` reconcile (`USAGE_UNRECONCILED_METADATA_KEY`); `bill(...)` for billed-usage-on-error; `sampling`/`reasoning` profile checks (ADR-0061, ADR-0062); `SseLines` reassembly. The Responses stream uses typed events (`response.output_text.delta`, `response.completed`, ...) instead of `data: [DONE]`, so the stream mapper is new code; everything around it is shared. |
| Evidence rule | ADR-0061: a model is seeded only when measured end to end. So the order inside this item is: wire implementation against a mock vendor, `live_vendor_smoke --probe` on the operator's key for the four pro ids, then seed rows. Seeded rows need a live key, so they are a human-gated step. |
| Gotcha | Pro-tier calls can run for minutes. The existing reasoning-model timeout default and `OpenAIConfig.timeout_seconds` (300) apply; confirm against the probe. **UNVERIFIED**: whether `background` mode is needed. |

---

### WS3. z.ai `llm.zai` config block (deliberate `LlmConfig` break)

| Aspect | Finding |
|---|---|
| Crates | `paladin-llm` (break lives here), facade (consumers), docs. |
| Modified in `paladin-llm` | `config/llm.rs` (field `zai: Option<LlmProviderConfig>`, `get_provider_config`, `validate`, `Default`, rustdoc at lines 251-254 that says "no `llm.zai` block"), `config/bridge.rs` (`ZAI_ENV`, `zai_from_layers`, `From<&LlmProviderConfig> for ZaiConfig`), `provider_factory.rs` (`construct_zai`, `CONFIG_RECOGNISED_SPELLINGS`), `registry/seeded.rs` (`ZAI` table is empty until live evidence), `examples/live_vendor_smoke.rs`, `README.md`, `CHANGELOG.md`. |
| Modified in the facade | `src/infrastructure/web/agent_host.rs:2338` (delete the `if name == "zai" { continue; }` skip; the test then requires a `llm.zai` block in `config.example.yml`), `src/config/agent_runtime.rs:1249`, `config.example.yml`, `tests/provider_swap_matrix.rs`, `tests/config_example_roundtrip.rs`, `tests/fixtures/config/config.example.full.yml`, `tests/unit/llm/provider_factory_test.rs`. Docs pages that "pin tables to the nine seeded providers" (drift tests). |
| In-repo literal sites | All use `..LlmConfig::default()` (`agent_host.rs`, `facade_provisioner.rs:115` doctest, `agent_runtime.rs:2169,2321`), so adding the field does not break the repository's own code. |
| Semver | `constructible_struct_adds_field` on `paladin-llm::config::llm::LlmConfig`. Needs: MIGRATION.md `12.2` `Y` row (crate cell is the published name `paladin-llm`), `.cargo/semver-checks-allowlist.toml` entry, and the crate-wide allow in `crates/paladin-llm/Cargo.toml` `[package.metadata.cargo-semver-checks.lints]` that the allowlist script cross-checks. **This is the item that forces 0.12.0.** |
| Do NOT | Do not make `LlmConfig` `#[non_exhaustive]` "to stop this recurring". The repository's own doctest and 6+ call sites rely on `..LlmConfig::default()` struct-update syntax, which is rejected across crates for a non-exhaustive struct. Accept one break per added provider, or add a builder in a later milestone. |
| Dependency on live evidence | Registry rows, effort profile and the stop-sequence cap (1 vs `maxItems: 4`) need a real `ZAI_API_KEY` run of `live_vendor_smoke`. The config block can land without them (unprofiled models are fail-closed). Split the item: config block and matrix first; seeding as a human-gated tail. |

---

### WS4. Local embedding adapter (PR #68)

| Aspect | Finding |
|---|---|
| Placement | Correct. `EmbeddingPort` is `crates/paladin-ports/src/output/embedding_port.rs`; existing adapter `crates/paladin-llm/src/openai/embedding.rs` behind feature `openai-embeddings` (`paladin-llm/Cargo.toml:31`), re-exported from the facade at `src/lib.rs:187-188`. `paladin-memory` consumers (`vault/semantic.rs`, `services/rag_retrieval_service.rs`, `memory_extraction_service.rs`) hold `Arc<dyn EmbeddingPort>` and ship no adapter. PR adds `paladin-llm/src/local/{mod,embedding}.rs` (970 lines), feature `local-embeddings`, and a mirrored facade feature and cfg re-export. The `embedding_port.rs` module rustdoc already names a `LocalEmbeddingAdapter` (lines 28-31), so the PR makes that text true. |
| New | `crates/paladin-llm/src/local/{mod.rs,embedding.rs}`, tests `local_embedding_deps.rs` (runs `cargo tree` and bans `hf-hub`, `ureq`, `reqwest` from the feature tree) and `local_embedding_real.rs` (ignored, real weights). |
| Modified | `Cargo.toml` (facade feature `local-embeddings`, added to `full`), `crates/paladin-llm/Cargo.toml` (feature + optional `fastembed =7.1.0`, `ort =2.0.0-rc.13`, `sha2 0.10`, dev `tempfile`), `crates/paladin-llm/src/lib.rs` (cfg-gated `pub mod local`), `src/lib.rs`, both CHANGELOGs, `docs/src/architecture/crate-map.md`, `docs/src/user-guides/memory-management.md`. |
| Not updated by the PR (gaps to close in the rebase) | `docs/src/api-reference/feature-flags.md` (rows at lines 85, 126, 301: `full` row now stale), `docs/src/getting-started/installation.md` (lines 94, 125, 132), `crates/paladin-llm/src/lib.rs:25` feature table, `crates/paladin-llm/README.md`. No drift test enforces these, so they will not fail CI; they will be wrong. |
| Public API / semver | Additive and feature-gated. Neither `make api-surface` nor `check-semver.sh` (both default-features) compile it, so neither sees it. It does not force 0.12.0. |
| Gate coverage | `ci.yml:71` (`clippy --all-features -D warnings`), `:82` (`cargo doc --all-features`), `:366` (MSRV `--all-features`) and `deny.toml` (`all-features = true`) all compile or scan it. The coverage job (`--features integration-tests,llm-all`, `scripts/coverage.sh:101`) does not, so the 82% floor is unaffected. |
| MSRV interplay | The PR pins `fastembed =7.1.0` because "7.7.x needs `ort` rc.15, which needs rustc 1.92". If WS1b raises MSRV to 1.94 that rationale lapses and a later bump becomes possible. Do not change the pin during the rebase. |
| Safety posture to preserve | `#![deny(unsafe_code)]` (`paladin-llm/src/lib.rs:48`) is why the adapter refuses to start unless `ORT_DISABLE_TELEMETRY=1` is already set; sha256 and size pinned per file; one runtime library per process. These are the right defaults; flag the telemetry refusal in the docs as an operator-facing prerequisite. |

---

### WS5. Durable-runtime correctness defects

All in the facade or `paladin-storage`; none needs a port change if the recommended fixes are used.

| Defect | Location | Recommended fix | Public surface |
|---|---|---|---|
| Worker nack-and-redeliver outcome loss (57 CR-01) | `src/application/services/run/worker.rs`: agent completion block `~1815-1870` (`update_status` Completed at 1816, `record_outcome` at 1824, nack at 1863); `persist_failure` `2088-2136` (Failed at 2101, outcome at 2104); graph path else-branch `1519-1529`; redelivery lands in the `_ =>` stale-ack arm of `run_once` (`~1243-1250`). | Write `record_outcome` first for every terminal transition, as `persist_agent_halt` (`1996-2013`) and the halted/cancelled branch already do. Accepted window (a `Running` row carrying an outcome until redelivery overwrites it) is already documented at `1509-1518` as narrower and self-healing. Add a test per path with a repository that fails the SECOND write. | None. MIGRATION 12.1 behavioural row. |
| Alternative | `RunRepositoryPort` in `paladin-ports` + `run/{in_memory,sqlite,postgres}.rs` + `contract_tests.rs` | An atomic `finish(run_id, status, outcome)` port method. Correct but touches three adapters and `paladin-web`'s two fake repositories, and is sqlx code. Prefer the reorder; keep this as the escalation. | If added: default-method trait addition, non-breaking. |
| `AdmissionSettlement::drop` refund of a committed run (57 IN-03) | `src/application/services/run/submission.rs:194-262`, residual list in `src/application/services/treasurer/mod.rs:25-26` | The Drop path reads the row and abandons when absent, but a dropped caller's `persist_and_enqueue` insert can still be in flight, so the row is absent at read time and appears afterwards. Make the persist-and-enqueue step uncancellable (run it in a spawned task and settle from inside it), so Drop only handles the "never started" case. Update the residual list in `treasurer/mod.rs`. | None (private struct). |
| Fence marker TTL cap (57 IN-05) | `crates/paladin-storage/src/redis_fence.rs:45-64` (`pub(crate)`, feature `redis-cache`) | The todo's own instruction: no code change if ADR-0058 (g) holds. Deliverable is a decision: re-read ADR-0058 (g), and either confirm and close, or add an ADR exception for nodes that can produce a non-deterministic result. Not default-feature code. | None. |
| `cancel_tests` timing races | `src/application/services/run/cancel_tests.rs:308` (`local_cancel_signals_token`) and `:366` area (`cross_instance_cancel_probe`, 30 s timeout wrapper) | Test-only. A gate the engine factory holds until `cancel()` has returned; drop the wall-clock bound on the probe; keep the D-09 no-fixed-sleeps rule. | None. |
| Adjacent, same phase | `crates/paladin-eval/src/scenario.rs:566-578` `RunStatusValue::Cancelled` (FIXES-04); `src/application/cli/commands/treasury.rs` `treasury_spend_prints_one_row_per_currency` flake | FIXES-04 is a **deliberate break** (see section 4). The flake is test-only. | FIXES-04: yes. |

Why these are independent of the dependency migrations: the worker, submission, cancel tests and eval
changes compile against `RunRepositoryPort` and `RunQueuePort`, which do not mention sqlx. Their test
suites run on the in-memory and SQLite adapters, which makes them a regression net for WS1b if they land
first.

---

### WS6. Base-layer retirement (`2026-11-05-retire-base-layer-items.md`)

| Aspect | Finding |
|---|---|
| Inventory | `crates/paladin-core/src/base/entity/{field,collection}.rs` (`Field<T>`, `CollectionType<T>`/`Item<T>`), `base/component/element.rs` (comment-only), `base/service/{field_version_service,collection_versioning_service}.rs` (658 and 1224 lines). `entity/wrapper.rs`, `entity_version_service.rs`, `message*`, `component/{action,event}.rs`, `analysis_service.rs` are live and must stay (`Entity<T>`, `EntityVersion`). Fenced content stubs: `crates/paladin-storage/src/{sqlite,mysql}_content_repository.rs` (20 refusing `ContentListRepository` bodies), trait in `crates/paladin-ports/src/output/repository_port.rs`, `paladin-content` `file_content_fetcher.rs::ingest_content`, `PlanningService` placeholder. Guard: `tests/entity_rename_guard.rs` (needs a new rule). |
| Decision gate | `55-BASE-LAYER-REVIEW.md` leaves A (finish), B (retire all) and C (partial) to "the next-minor milestone". The roadmapper cannot plan the phase without the owner choosing. The todo and the review both say a consumer count is not the reason. **This item needs a discuss-phase before planning.** Recommendation if forced: **C-minus**: retire `Field`, `element`, `FieldVersionService`, the 20 `ContentListRepository` refusals and `ingest_content`; keep `CollectionType`/`Item` only if a named consumer exists, else B. |
| Public surface | `make api-surface` shows only `pub use paladin::core::base` (line 7538), so it will not change. `check-semver.sh` will: removals in `paladin-ai-core`, `paladin-ports`, `paladin-storage`, `paladin-content`. Each removed or renamed public item (including the entity-sense renames `Field.nid`, `FieldVersion.node_id`, `get_node_field_versions`) needs a `Y` row plus an allowlist entry, and the crate-wide lint allows must be added to each crate's `[package.metadata.cargo-semver-checks.lints]`. Many rows: budget the MIGRATION.md writing. |
| Interplay | `from_pool(SqlitePool)` / `from_pool(MySqlPool)` live in the content repositories this item may delete: decide WS6 before WS1b so the sqlx type-identity row is not recorded for deleted code. MySQL remaining use: `storage-mysql` feature. |

---

## 4. Public-API and 0.12.0 forcing matrix

"api-surface" = `make api-surface` / `.project/current-exports.txt` (facade, default features,
`--simplified`). "semver gate" = `scripts/check-semver.sh` (per published crate, default features, pinned
`--release-type patch`). A `Y` row is a MIGRATION.md `12.2` row mirrored in
`.cargo/semver-checks-allowlist.toml`.

| Item | Visible to api-surface | Visible to semver gate | MIGRATION row | Forces 0.12.0 |
|---|---|---|---|---|
| rmcp 2.1 -> 3.x | No (`MCPClient` is `#[doc(hidden)]`) | No | 12.3 (dependency), no `Y` | No (security-driven, but 0.12.0 is happening anyway) |
| sqlx 0.9 | No | Possibly (`from_pool` signatures) | 12.3 + `Y` row defensible for `paladin-storage` | Contributes |
| sqlx MSRV 1.88 -> 1.94 | No | No | 12.3 toolchain row | Convention: yes, treat as breaking for consumers on older toolchains |
| utoipa 6 / utoipa-axum 0.3 | No (paladin-web optional) | Possibly (`*_openapi_router` return types) | 12.3 + HTTP-API 12.6 if spec bytes change | Contributes |
| chrono / chrono-tz | No | No | `SECURITY-EXCEPTIONS.md` row | No |
| Responses API | No | No (additive on non-exhaustive types) | 12.1 behavioural note | No |
| z.ai `llm.zai` | No (`LlmConfig` is a cross-crate `pub use`) | **Yes** (`constructible_struct_adds_field`, `paladin-llm`) | **`Y`** | **Yes** |
| Local embeddings | No (default features; cfg-gated re-export) | No (default features) | 12.x additive note | No |
| Worker / settlement / cancel / fence fixes | No | No | 12.1 behavioural rows | No |
| FIXES-04 `RunStatusValue::Cancelled` | No | **Yes** (`enum_variant_added` on exhaustive enum, `paladin-eval`; also `Assertion` per the rustdoc) | **`Y`** | **Yes** |
| Base-layer retirement (B/C) | No | **Yes** (removals) | **Many `Y` rows** | **Yes** |

Mechanics that already exist and must be reused: `check-semver.sh` pins `--release-type patch` precisely so
that a manifest moving to 0.12.0 does not silently skip every lint (the "0 checks: 0 pass" tripwire in its
header). `scripts/check-migration-allowlist.sh` reads only the `Y` rows under the `## 11.2` heading. Both
the heading and the baseline need updating for 0.12.0: see build order step 0.

---

## 5. Responses API placement: one adapter, two wires

**Decision: a transport switch inside `OpenAIAdapter`, selected per model, behind the unchanged `LlmPort`.**

Why:

1. **The provider identity is `openai`.** The seeded table (`registry/seeded.rs` `openai_table`),
   `LlmProviderFactory` registration, `LlmConfig.openai` block, `ProviderCapabilities`, the Cadence's
   per-(provider, model) pacing key (`cadence.rs`, ADR-0058) and the swap matrix are all keyed on that
   name. A separate adapter registered as, say, `openai-responses` would need a new `LlmConfig` field (a
   second deliberate semver break), a feature flag and facade `llm-*` forwarder (ADR-0046), a factory
   row, a swap-matrix row, and would split one vendor's 429 budget across two Cadence keys.
2. **Which wire to use is a fact about the model.** `gpt-5.5-pro` and siblings are Responses-only;
   `gpt-5.5` is both. The current rows are chosen per request model (`request.model` decides what is sent,
   `OpenAIConfig.model` is only the default). The dispatch belongs where the model is already inspected.
3. **Everything except the wire format is shared** (client, auth header, organisation header, redirect
   refusal, 429 hint snapshot, error mapping, refusal and empty-completion classification, usage
   reconciliation, billed-usage-on-error, redaction). A second adapter would copy or re-export all of it.
4. **Tools are not in play.** `LlmRequest` has no tool field and the OpenAI adapter does not send `tools`,
   so the Responses API's item model (function-call items, `previous_response_id`, stored responses) is
   not needed. The wire surface is: `instructions`/`input`, `max_output_tokens`, `reasoning.effort`,
   `text.format` (for `response_format`), `stream`, and mapping `output[]` text plus `usage` back.

Suggested structure (naming indicative):

```rust
// crates/paladin-llm/src/openai/responses.rs   (new, pub(crate))
pub(crate) enum OpenAiWire { ChatCompletions, Responses }

// adapter.rs: the only change to the hot path
async fn generate(&self, request: LlmRequest) -> Result<LlmResponse, LlmError> {
    match self.wire_for(&request.model) {
        OpenAiWire::ChatCompletions => self.generate_chat(request).await, // today's body, unchanged
        OpenAiWire::Responses       => self.generate_responses(request).await,
    }
}
```

`wire_for` consults, in order: an operator override on `ModelOverride` (new optional field, additive
because the struct is `#[non_exhaustive]` and `deny_unknown_fields` only affects unknown YAML keys), then a
crate-private list of Responses-only model ids, else Chat Completions. Keep the selection table **out of
`paladin-ports::ModelProfile`**: a wire name is vendor protocol detail and the pro-tier models cannot have
a seeded profile until they are probed, so the selector must work for unprofiled models. Fail closed and
loud (ADR-0061/0062 style): an id on neither list stays on Chat Completions and returns the vendor's 404
mapped through the shared error path; do not auto-retry on `v1/responses` after a 404, which would turn a
typo into a billed call.

Structure `adapter.rs` first: at 4443 lines it already holds config, request building, retry loop,
chat transport, SSE assembly, and about 3000 lines of tests. Extract the shared HTTP and error plumbing
into a small private helper module before adding the second wire, in a separate commit that changes no
behaviour, so the Responses diff is reviewable.

---

## 6. PR #68 rebase from v0.11.0 to main

Measured with `git merge-tree --write-tree origin/main origin/feature/local-embeddings` in a throwaway
clone (nothing in this repository was checked out or merged). Merge base is `70657919` (v0.11.0); main is
189 commits ahead (`1539637`).

| File | Result | Resolution |
|---|---|---|
| `Cargo.lock` | **Conflict** | Do not hand-merge. Take main's lock, then `cargo check -p paladin-llm --features local-embeddings` so cargo appends the 29 new packages (`fastembed 7.1.0`, `ort/ort-sys 2.0.0-rc.13`, `tokenizers 0.23.2`, `onig/onig_sys`, `ndarray 0.17.2`, `safetensors`, `libloading 0.9.1`, `base64 0.13.1`, ...). Re-do it after the WS1 migrations land, so there is one resolution against the final graph. |
| `CHANGELOG.md` | **Conflict** | Both sides add `## [Unreleased]` / `### Added`. main's `[Unreleased]` already holds the z.ai entry (and a `### Changed`). Merge into one `### Added` list. |
| `crates/paladin-llm/CHANGELOG.md` | **Conflict** | Same shape (z.ai adapter entry on main). |
| `Cargo.toml` (root) | Auto-merges | The `local-embeddings` feature line and the `full` list are on lines that main did not touch in the same hunk; main's `llm-zai` additions (lines 530, 535) are outside the PR's hunks. Re-read the merged `full = [...]` anyway. |
| `crates/paladin-llm/Cargo.toml` | Auto-merges | The PR's context line shows `paladin-core ... version = "0.11.0"`; main has 0.11.1, and the merge takes main's. |
| `crates/paladin-llm/src/lib.rs`, `src/lib.rs` | Auto-merge | The PR's `pub mod local` and the facade re-export are additive hunks. z.ai's cfg lists (every `feature = "qwen"` list gained `zai`) are elsewhere in the file. |
| `docs/src/architecture/crate-map.md`, `docs/src/user-guides/memory-management.md` | Auto-merge | |

Post-rebase work that is not a textual conflict:

1. Run `make security` against the merged lock. The PR never did, and `deny.toml` uses
   `all-features = true`, so `fastembed`'s tree is in scope. Expect new `multiple-versions` warnings
   (`base64 0.13.1`); licence allow-list failure is possible for any crate outside the permissive list
   (`onig` is MIT, `tokenizers` Apache-2.0, **UNVERIFIED** for the rest). **UNVERIFIED:** `cargo audit` and
   `cargo deny` were not available in the research environment, so no advisory status for the 29 new
   packages was read.
2. `make clean-code` with `--all-features` (clippy `-D warnings` and `cargo doc` under all features both
   compile the new 970-line module).
3. `make api-surface` and `make check-semver`: expected unchanged. Record that this is because the feature
   is off in both gates, not because it was reviewed.
4. Close the docs gaps listed in WS4 (`feature-flags.md`, `installation.md`, `lib.rs:25`, README).
5. `onig_sys` is a C build dependency under `all-features`: confirm the CI images in `ci.yml` (full,
   all-features, MSRV, cross-compile `vendored-openssl` path) have a C toolchain. **UNVERIFIED.**
6. The PR's `local_embedding_deps` test shells out to `cargo tree --offline`. It needs the packages in the
   local registry cache; it will fail on a cold CI cache for that job only if the lock changes
   mid-pipeline. Keep it in the crate's own test target (it is `required-features`-gated).

---

## 7. Cross-cutting integration concerns

### 7.1 MSRV decision

Take the bump: set `workspace.package.rust-version = "1.94"`, update the CI job name and toolchain strings
in `.github/workflows/ci.yml` (`MSRV (Rust 1.88)`, `RUSTUP_TOOLCHAIN`, `dtolnay/rust-toolchain@1.88`,
`key: msrv-1.88`), the explanatory comments in `Cargo.toml:14-17` and `ci.yml:331-348`, and every doc that
states 1.88 (`README.md`, `examples/README.md`, `docs/src/appendix/cli-*.md`, MIGRATION.md 9.3 and a new
12.3). The `MSRV (Rust 1.88)` check is not in `.github/rulesets/protect-main-branch.json` (the required
contexts there are `Semver Checks (vs v0.11.0)`, `Security Audit`, `License & Dependency Policy`,
`OSV Scanner`, ...), so renaming it does not strand a required check. **The `Semver Checks (vs v0.11.0)`
name is required**, though, and re-pinning it (todo R-78) must rename the script variable
`SEMVER_BASELINE_VERSION`, the `ci.yml` job name and the ruleset context together, with the live GitHub
ruleset changed in the same window. That is an admin action outside the repository.

The alternative (stay on sqlx 0.8 with a governed exception for -0459) leaves a bundled-SQLite advisory
on the default storage backend and contradicts the owner's "make security green on no interim exceptions"
milestone goal. Recommend the bump; get the owner's explicit sign-off because it is a consumer-facing
toolchain break.

### 7.2 Version bump mechanics

`0.11.1` is hard-coded in: `[workspace.dependencies]` path entries for all ten crates
(`Cargo.toml:34-43`), `[package] version`, the `paladin-llm`/`paladin-eval` path dependencies in
`[dependencies]`/`[dev-dependencies]` (`Cargo.toml:94,187,304`), each crate manifest and its
cross-crate `version = "0.11.1"` constraints, `README`s, `docs/src`, `k8s/`, and
`crates/paladin-web/openapi.json` (`info.version`; `ci.yml:178` and `openapi_matches_committed_baseline`
regenerate it on a version bump). `scripts/check-version-strings.sh`, `check-release-consistency.sh`,
`check-publish-order.sh` and `check-changelogs.sh` are the gates. Do the bump in the release phase, not
earlier: the `[Unreleased]` changelog convention and `check-semver.sh`'s pinned `patch` mode both assume
manifests stay at the previous version until release. `paladin-eval` and `doc-examples` are workspace
members and participate.

### 7.3 Security-exception bookkeeping is part of each item

The three files `SECURITY-EXCEPTIONS.md`, `.cargo/audit.toml`, `deny.toml` are mirrors enforced by
`scripts/check-advisory-register.sh` (ADR-0024). Delete rows in the commit that makes them obsolete, never
in a trailing cleanup: rmcp (2 rows), sqlx (1 row, plus possibly `RUSTSEC-2023-0071` if `rsa` leaves),
utoipa-swagger-ui (6 zip rows), chrono (2 rows converted from "interim" to a governed disposition).

---

## 8. Recommended build order

Dependencies and the reasoning behind each ordering decision:

```
Step 0  Gate scaffolding (small, first)
        - MIGRATION.md section 12 skeleton (12.1-12.8) with the 12.2 register heading
        - re-point scripts/check-migration-allowlist.sh to 12.2/12.3 AND require exactly one
          window-opening heading (todo R-35) + harness case
        - repin SEMVER_BASELINE_VERSION to 0.11.1 (script + ci.yml job + ruleset context together)
        - findings-log / crate-wide-allow / release-body gate-script false passes (cheap, same area)
              |
   +----------+-----------------------------+--------------------------------+
   |                                        |                                |
Step 1  rmcp 3.x  (live exposure)     Step 2  Runtime defects           Step 3  Owner decisions
   facade only, MSRV-neutral             worker reorder, settlement        (no code): base-layer
   delete 2 exception rows               detach, cancel_tests gates,       A/B/C, chrono exception,
   (independent of everything)           treasury flake, FIXES-04*         MSRV 1.94 sign-off
                                         fence ADR note                           |
                                         (*FIXES-04 needs step 0)                 |
              |                                  |                                |
              +----------------+-----------------+--------------------------------+
                               |
Step 4  Base-layer retirement (if B/C chosen)   -- before sqlx: removes the `from_pool` content
                               |                   repositories and ~20 stub bodies the migration
                               |                   would otherwise touch
Step 5  sqlx 0.9 + MSRV 1.94 + chrono exception  -- one lock churn, one CI MSRV rename,
                               |                   persistence-compat test on a 0.11.1 database
Step 6  utoipa 6 + utoipa-axum 0.3 + swagger-ui 10  -- paladin-web only; spec byte-diff review
                               |
Step 7  PR #68 rebase + `make security` + docs gaps  -- after 1, 5, 6 so Cargo.lock is resolved once
                               |                          and `make deny` runs on the final graph
Step 8  z.ai llm.zai block (Y row)  ->  Responses API (adapter refactor, then wire)
        both in paladin-llm; z.ai first because it is the semver `Y` row and swap-matrix change;
        Responses second so its refactor commit does not rebase over z.ai's factory edits
        live-evidence tail (z.ai seed rows, pro-tier rows): human-gated, can slip to the release gate
                               |
Step 9  Remaining Phase 58 re-home register (docs, hygiene, model-id sweep, registry-membership check,
        credential hygiene) + maintainer items (Codecov, bare-host coverage, R-73 sign-off box, HANDOFF.json)
                               |
Step 10 Release: version bump to 0.12.0, openapi.json regeneration, CHANGELOG finalise,
        check-semver (Y rows set-equal), make api-surface, make security, Trusted Publishing
```

Rationale for the contested orderings:

- **rmcp before anything else, but not blocking anything.** It is the only item with a live exposure
  (an operator-configured remote MCP server can exhaust process memory). It touches no shared crate, so it
  costs nothing to run first or in parallel with Steps 0, 2 and 3. Only the root `Cargo.toml` and
  `Cargo.lock` are shared, and lock conflicts are regenerable.
- **Runtime defect fixes before sqlx.** The fixes are behaviour changes on the in-memory and SQLite paths.
  Landing them first gives the sqlx migration a stronger test net (the new "second write fails" tests plus
  the existing `contract_tests.rs`), and keeps `bisect` honest: a failure after the sqlx step is the
  migration, not a half-landed behaviour change. If instead the escalation (atomic `finish` port method)
  is chosen, it touches `run/{sqlite,postgres}.rs`, and then it must land BEFORE sqlx for the same reason.
- **sqlx and the MSRV bump are one step.** They cannot be separated: sqlx 0.9 does not compile at
  1.88, so the MSRV CI job must be renamed and moved in the same PR.
- **Base-layer retirement before sqlx.** The only sqlx-typed public functions (`from_pool`) belong to the
  content repositories that retirement may delete. Deciding first avoids documenting and testing a
  type-identity change for code that is about to go. If the owner decides "keep everything" (option A,
  or another deferral), drop this ordering constraint; nothing else depends on it.
- **PR #68 after the security migrations, not before.** It is functionally independent of everything
  (additive, feature-gated, new module), so it can be reordered if the contributor's timeline matters.
  The reason to wait is Cargo.lock and `make deny`: rebasing early means re-resolving the lock three more
  times (rmcp, sqlx, utoipa) and running `make security` on a graph that is about to change.
- **z.ai before Responses.** Both edit `paladin-llm` (`registry/seeded.rs`, `lib.rs` cfg lists,
  `provider_factory.rs` vs `openai/adapter.rs`) and both need the live-key probe harness. z.ai carries the
  `Y` row and the swap-matrix change; the Responses refactor commit is a no-behaviour extraction of
  `adapter.rs`. Doing the refactor second keeps z.ai's diff small.
- **FIXES-04 and base-layer rows depend on Step 0**, not on each other.

Parallelisable: Step 1 || Step 2 || Step 3; Step 6 can overlap Step 5 if two people are working
(disjoint crates: `paladin-web` vs `paladin-storage`/`paladin-memory`), with `Cargo.lock` regenerated at
each merge.

Phase-level research flags for the roadmapper:

| Phase | Needs deeper research or a decision before planning |
|---|---|
| sqlx 0.9 + MSRV | Yes: owner sign-off on MSRV 1.94; verify unlock-notify and `mysql-rsa` feature assumptions; migration-checksum compat test design. |
| Base-layer retirement | Yes: owner picks A/B/C; no design record exists beyond the todo. |
| utoipa 6 | Light: spec byte-diff against the v0.9 golden is the unknown. |
| rmcp 3.x | Light: compile-fix the test server fixture; pick the exact pin. |
| Responses API | Medium: live probe needs an operator key; confirm streaming event set and timeouts with a mock first. |
| z.ai | Light for the block; live key needed for the seeding tail. |
| PR #68 | Light: `make security` verdict on the new tree is the unknown. |
| Runtime defects | Standard patterns; one design check on the settlement fix (spawn vs reorder). |

---

## 9. Anti-patterns for this milestone

### Anti-pattern 1: Treating a green `make api-surface` as evidence the public surface was reviewed

**What people do:** Run `make api-surface`, see "unchanged", and skip the MIGRATION register.
**Why it's wrong:** The baseline is facade-only, default-features, and shows cross-crate items as one
`pub use` line. It cannot see `LlmConfig`, `RunStatusValue`, base-layer items, `paladin-web` signatures or
any feature-gated re-export.
**Do this instead:** For each item, name the published crate and run `scripts/check-semver.sh --package
<published name>` (note `paladin-ai-core`, not `paladin-core`) and update section 12.2 in the same commit.

### Anti-pattern 2: A second adapter for the second wire

**What people do:** Add `OpenAIResponsesAdapter` as its own provider.
**Why it's wrong:** A new provider name is a new `LlmConfig` field (another break), another feature flag
and swap-matrix row, and a split Cadence budget for one vendor and key.
**Do this instead:** Section 5.

### Anti-pattern 3: Making `LlmConfig` `#[non_exhaustive]` as a fix for the recurring break

**Why it's wrong:** It forbids `..LlmConfig::default()` across crates, which the facade's own code, a public
doctest, and tests use.
**Do this instead:** Accept the single `Y` row for z.ai.

### Anti-pattern 4: Bumping sqlx and discovering MSRV in CI

**Do this instead:** Make the MSRV bump an explicit, signed-off part of the sqlx item, and move the CI MSRV
job in the same PR.

### Anti-pattern 5: Resolving `Cargo.lock` by hand during the PR #68 rebase

**Do this instead:** Take main's lock and let cargo add the new packages, once, after the dependency
migrations.

### Anti-pattern 6: Landing a deliberate break before the allowlist script can see it

**Why it's wrong:** `check-migration-allowlist.sh` reads only `## 11.2`, and passes silently if the heading
is missing. A `Y` row under a new `## 12.2` heading would not be compared at all.
**Do this instead:** Build order step 0.

---

## 10. Integration points

### Internal boundaries

| Boundary | Communication | Notes |
|---|---|---|
| facade `RunWorkerPool` <-> `RunRepositoryPort` / `RunQueuePort` | async trait calls | WS5 defects live on this seam; fix by reordering writes, not by widening the port. |
| facade `RunSubmissionService` <-> `AllowanceAdmissionPort` (Treasurer) | `admit` / `confirm` / `abandon` | The settlement guard must settle only through the port, as its doc says. |
| `paladin-llm` `OpenAIAdapter` <-> shared plumbing (`sampling`, `reasoning`, `response_guards`, `usage_reconcile`, `cadence`, `redaction`, `sse`) | direct module calls | The Responses wire must go through these, not around them. |
| `paladin-llm` `LlmProviderFactory` <-> `LlmConfig` <-> facade `agent_host.rs` | config struct | z.ai block is read at both ends; remove the facade's skip. |
| `EmbeddingPort` (ports) <-> `LocalEmbeddingAdapter` (llm) <-> `SemanticVault` (memory) | `Arc<dyn EmbeddingPort>` | Consumers are unchanged. A Sanctum snapshot built with one embedder is refused by another (model identity carries the revision). |
| `paladin-web` public routers <-> `utoipa-axum` | `OpenApiRouter` in public signatures | Version bump is a public type change. |
| `paladin-storage` public `from_pool` <-> `sqlx` | pool types in public signatures | Same. |
| Root manifests <-> `Cargo.lock` <-> `SECURITY-EXCEPTIONS.md` / `audit.toml` / `deny.toml` | mirrored by `check-advisory-register.sh` | Per-item row deletion. |

### External services

| Service | Integration | Notes |
|---|---|---|
| Remote MCP servers | rmcp Streamable HTTP client over reqwest 0.13 | Bounded response body is the 3.9.0 fix; confirm the configured limit and that `resource_controls.rs` caps are still the first line. |
| OpenAI `/v1/responses` | New wire in `OpenAIAdapter` | Same base URL, key, org header; no-redirect client. |
| z.ai `docs.z.ai` / API | Existing `ZaiAdapter` preset | Live probe needs the operator's key. |
| ONNX Runtime shared library + BGE model files | Operator-provisioned on disk | Adapter downloads nothing; refuses unless `ORT_DISABLE_TELEMETRY=1`. |

---

## 11. Open questions (unresolved by research)

1. Does the owner accept MSRV 1.94? Without it, sqlx 0.9 cannot land and `RUSTSEC-2026-0459` stays an
   interim exception.
2. Base-layer: A, B or C? Without a choice the retirement phase cannot be planned.
3. Exact rmcp pin: 3.9.0 (floor) versus 3.12.0 (latest). Not determined whether 3.10-3.12 contain further
   advisories or protocol-level behaviour changes.
4. Does utoipa 6 change the serialised spec for the six frozen v0.9 paths? Only a build answers it.
5. Do the 29 PR #68 packages pass `cargo deny` (licences, advisories) and have a C toolchain in every CI
   image that compiles `--all-features`?
6. Does `mysql-rsa` stay off and thereby retire `RUSTSEC-2023-0071`?
7. The `v0.11.1` crates.io availability was assumed from PROJECT.md ("shipped 2026-11-06"); the semver
   repin (R-78) needs it to be true.

---

## Sources

- Repository tree at `claude/inspiring-rubin-pf3kvg` (HEAD `1539637`, main `4b71657`): `Cargo.toml`,
  `crates/*/Cargo.toml`, `Cargo.lock`, `deny.toml`, `.cargo/audit.toml`, `.cargo/semver-checks-allowlist.toml`,
  `scripts/{check-semver,check-api-surface,extract-public-api,check-migration-allowlist,publish-crates}.sh`,
  `.github/workflows/ci.yml`, `.github/rulesets/protect-main-branch.json`, `MIGRATION.md`,
  `.project/current-exports.txt`, `rust-toolchain.toml`.
- The twelve todo files under `.planning/todos/pending/` named in the task, plus the R-78, R-35, R-13 todos and
  `.planning/milestones/v0.11.1-phases/55-correctness-fixes-test-hygiene-lint-bar/55-BASE-LAYER-REVIEW.md`.
- PR #68: `git fetch origin feature/local-embeddings`, `git diff main...FETCH_HEAD`, `git show FETCH_HEAD:<path>`,
  and `git merge-tree --write-tree --name-only` in a throwaway clone (HIGH).
- crates.io API (read 2026-12-02): `rmcp` versions/features/dependencies (3.9.0, 3.12.0; MSRV 1.88),
  `sqlx`, `sqlx-sqlite` and siblings 0.9.0/0.9.1 (`rust_version` 1.94.0; features including removal of
  `runtime-tokio-rustls`), `utoipa` 6.0.0 (1.88), `utoipa-axum` 0.3.0, `utoipa-swagger-ui` 10.0.2,
  `libsqlite3-sys` 0.39-0.40 (1.88). HIGH.
- rmcp 3.0.0 release notes (github.com/modelcontextprotocol/rust-sdk, rmcp-v3.0.0) via fetch. MEDIUM
  (summary, not source read).
- sqlx `CHANGELOG.md` (raw.githubusercontent.com/launchbadge/sqlx/main), first 100k characters only. MEDIUM.
- utoipa `utoipa/CHANGELOG.md` 6.0.0 section. MEDIUM.

---
*Architecture research for: Paladin v0.12.0 integration*
*Researched: 2026-12-02*
