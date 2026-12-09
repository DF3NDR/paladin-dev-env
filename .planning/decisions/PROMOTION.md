# ADR Conventions and Promotion

This file is the small shared index that every phase appending to `.planning/decisions/` reads
before writing an ADR. It answers four questions the numbering scheme, the required headings, and
the supersession mechanism raise once — so Phases 5, 7, 10 and 13 do not have to re-derive them.

## Numbering scheme

ADR files use a **flat, zero-padded, monotonic counter**: `NNNN-kebab-slug.md`.

Chosen over a phase-scoped prefix (`p01-…`, `p05-…`) because a phase prefix breaks the moment an
ADR is superseded by a *later* phase's ADR — the reader would have to know which phase number is
"newer" rather than just comparing the counter. A flat counter surviving Phases 1, 5, 7, 10 and 13
needs only one shared piece of state: the next free number, tracked below.

## Numbering index

Reserved for Phase 1 (this phase authors ADR-0005 only; 0001-0004 and 0006 are reserved slots for
the plans that follow in this same phase):

| Number | Slug | Subject |
|---|---|---|
| 0001 | `battalion-config` | `BattalionConfig` field set (RECON-02) |
| 0002 | `battalion-result` | `BattalionResult` field set (RECON-03) |
| 0003 | `formation-min-paladins` | Formation minimum Paladin count (RECON-04) |
| 0004 | `temperature-validation` | Provider-aware temperature range (RECON-05) |
| 0005 | `herald-trait` | `Herald` trait signature (RECON-06) |
| 0006 | `coverage-gate` | Project-wide test coverage gate (RECON-07) |
| 0007 | `battalion-cancellation-deferral` | Battalion-wide cancellation deferred to Phalanx-only, per D-05/D-08 (Phase 2) |
| 0008 | `workspace-version-0-7-0` | Workspace version converges on 0.7.0, per D-01/D-02 (Phase 4) |
| 0009 | `workspace-rust-edition-2024` | Workspace Rust edition converges on 2024, per D-04/D-06 (Phase 4) |
| 0010 | `milestone-3-epic-numbering` | Milestone 3 epic numbering (Phase 5) |
| 0011 | `vision-port-surfaces` | Vision port surfaces and the encryption-at-rest disposition (Phase 5) |
| 0012 | `live-api-test-key-behaviour` | Live-API-test missing-key behaviour (Phase 5) |
| 0013 | `grove-routing-model` | Grove routing model from configuration, per D-01/D-02/D-03 (Phase 6) |
| 0014 | `milestone-4-6-tier-numbering` | Milestone 4-6 tier numbering convention (Phase 7) |
| 0015 | `core-ports-dependency-allowlist` | `paladin-core` / `paladin-ports` dependency allowlist and purity invariant (Phase 7) |
| 0016 | `port-value-type-ownership` | Port value-type ownership — `paladin-core` canonical (Phase 7) |
| 0017 | `llm-config-bridge-location` | LLM configuration bridge location (Phase 7) |
| 0018 | `m6-facade-reexport-policy` | Milestone 6 facade re-export policy and its version consequence (Phase 7) |
| 0019 | `binary-target-architecture` | Binary-target architecture and per-binary purpose (Phase 7) |
| 0020 | `build-benchmark-per-scenario` | Build-time benchmark target restated per scenario (Phase 7) |
| 0021 | `cli-application-layer-placement` | CLI placement in the application layer (Phase 7) |
| 0022 | `deprecation-requirement-withdrawal` | Milestone 4 Epic 2 FR-8 deprecation requirement withdrawn (Phase 8) |
| 0023 | `cli-dependency-isolation` | CLI dependency isolation and the binary/Herald surface (Phase 8) |
| 0024 | `rustsec-exception-governance` | RustSec exception governance register, schema and disposition (Phase 9) |
| 0025 | `licence-posture` | Project licence posture — `MIT OR Apache-2.0` (Phase 9) |
| 0026 | `crate-name-collision-guard` | crates.io package-name collision guard (Phase 9) |
| 0027 | `dockerfile-chef-planner-stage` | `Dockerfile.chef` planner-stage supersession of M7 Epic 2 FR-01 (Phase 9) |
| 0028 | `m8-reconciliation-authoritative` | Milestone 8's authoritative account — the 2026-06-04 reconciliation supersedes the Epic 1 audit and Epic 3 disposition record (Phase 10) |
| 0029 | `version-trajectory-history` | Version trajectory — `v0.1.0-rc.1` recorded as closed history, with a `## Trajectory` table extended by Phase 13 (Phase 10) |
| 0030 | `milestone-7-self-numbering` | Milestone 7's self-numbering collision — directory numbering is authoritative, citing ADR-0010 and ADR-0014 (Phase 10) |
| 0031 | `extracted-crate-dependency-rule` | The extracted-crate dependency rule restated as a default-build invariant (Phase 10) |
| 0032 | `pdf-extraction-capability` | PDF extraction is unconditional; the inert `pdf` feature deleted and the `RUSTSEC-2026-0187` reachability path corrected (Phase 10) |
| 0033 | `cargo-doc-warning-bar` | One `cargo doc` bar ratified, the measured warning residue recorded with an owner, DEBT-03 discharged (Phase 10) |
| 0034 | `d1-d4-facade-relocation-disposition` | D1–D4 verdicts — `src/core/` shims defer, the `user_service.rs` split withdrawn, D3/D4 defer-with-trigger under ADR-0031 (Phase 11) |
| 0035 | `paladin-ml-leaf-crate-placement` | The `paladin-ml` leaf-crate placement condition for a future ML adapter, promoted out of DOC precedence (Phase 11) |
| 0036 | `audit-suppression-single-source-topology` | The audit-suppression single-source topology invariant — which files may legally carry a `cargo audit`/`cargo deny` suppression — promoted out of PRD precedence (Phase 12) |
| 0037 | `agent-route-surface-v1` | The agent API route surface is `/v1`-prefixed; four Milestone 12 Epics' unprefixed route text is superseded provenance, not a live contract (Phase 13, plan 13-08) |
| 0038 | `agent-provisioner-placement` | `AgentProvisioner` stays in `paladin-web`; `AgentSpec` is an OpenAPI-annotated HTTP request DTO (`utoipa::ToSchema`), and `paladin-ports` carries no `utoipa` dependency, against ADR-0015 Decision (i) (Phase 13, plan 13-09) |
| 0039 | `http-topology-no-garrison-no-arsenal` | The absence of Garrison and Arsenal on HTTP-served agents is a permanent property of the shipped topology, not planned scope; the deployment-topology docs now state the limitation in prose (Phase 13, plan 13-09) |
| 0040 | `opaque-bearer-token-mechanism` | Opaque server-issued bearer tokens ratified as the agent API's token mechanism; M12 Epic 5 Open Question 4 dissolved, not answered (Phase 14, plan 14-05) |
| 0041 | `in-process-token-store-single-replica-scope` | The shared-store requirement scoped to the `AuthPort` credential path, not the replica count; WEB-02's own two literal exits declined and the deviation stated explicitly; the shared store deferred with a named trigger (Phase 14, plan 14-05) |
| 0042 | `llm-native-tool-calling-deferred` | LLM-native tool calling (Deferred-QA Epic 27) recorded as a future capability improvement, not built, with a named reintroduction trigger and owner (Phase 14, plan 14-06) |
| 0045 | `additional-llm-provider-selection` | The additional-LLM-provider selection study — Kimi, Qwen, Grok, Ollama and Gemini build; Meta/Llama dispositioned via Ollama; Groq/Together/Mistral/Fireworks/Bedrock rejected as already covered by the generic operator-configured provider, not deferred (Phase 17, plan 17-02) |
| 0046 | `facade-llm-feature-flag-wiring` | The facade's `llm-*` provider flags wired for real, with the default build preserved (D-11 amended, option-b) — a `Fixed` CHANGELOG entry, not `BREAKING` (Phase 17, plan 17-06) |
| 0047 | `architecture-appendix-disposition` | `docs/src/appendix/design-and-architecture.md` recorded historical, superseded by `docs/src/architecture/` plus `docs/src/appendix/sentinel.md`; FR-26.1's metric re-anchored to 18 of 19 → 19 of 19 against the live chapter, naming Sentinel; three of the four named Mermaid diagrams withdrawn as genuinely unanswered by the existing SVG inventory, the fourth mapped to existing artifacts (Phase 16, plan 16-06) |
| 0048 | `paladin-eval-composition-crate` | `paladin-eval` classified a composition crate (not an extracted crate) under ADR-0031's own extracted-crate scope language, published with a `cli`-gated upward facade edge and a deliberate `semver` job exclusion (Phase 28, plan 28-17) |
| 0049 | `commissary-design-and-rename` | `Commissary` design (`verify_fits` guard + `dispense` allocator, fail-loud/never-silent) and the Quartermaster→Commissary rename rationale, with the nine-name rejected list, reconstructed from the abandoned-branch historical record and the port commits (Phase 30, plan 30-01) |
| 0050 | `treasurer-reservation` | `Treasurer` reserved for cross-run spend governance (allowances, pricing, `cost_estimate` production, pacing), installs rather than replaces the per-run `TokenBudget`, built in Milestone 14, with the downstream `GarrisonTreasury` guardrail (Phase 30, plan 30-02) |
| 0051 | `token-economy-versioning-x03-supersession` | Token-economy Phases 31-33 land as clean breaks inside the untagged v0.10.0, superseding corpus rule X-03 for those three phases only, on the operator's 2026-09-14 decision (Phase 30, plan 30-02) |
| 0052 | `mid-run-treasurer-enforcement` | Mid-run Treasurer enforcement attachment point across `WarEngine` and `PaladinExecutionService` — metering at the `LlmPort` pricing decorator on both paths, halt at the engine superstep boundary and the agent-loop `TokenBudget` cutoff (D-13, Phase 38, plan 38-01) |
| 0053 | `ledger-balance-model` | Treasury ledger balance model — append-only, derive-on-read; reserve/settle/release row kinds; `i64` nano-unit amounts with ISO 4217 currency; settlement idempotency key `(run_id, superstep, attempt)` with superstep-aggregate settlement granularity, D-15 kept unamended (D-14/D-15, Phase 38, plan 38-01) |
| 0054 | `tenant-scoped-run-reads` | Tenant identity is server-derived (no header, query or body field can assert it) and every API key or bearer deployment maps to exactly one tenant with no implicit default; run reads are tenant-scoped through one shared `RunReadScope` rule applied by `RunQuery.scope` in every adapter and by `load_visible_run` on every `/runs/{run_id}*` route, with an operator (Admin) bypass and a hidden run answering the missing-run `404`, never `403` (D-02/D-05/D-11/D-12/D-13, Phase 40, plan 40-06) |
| 0055 | `dev-test-reference-object-store-rustfs` | The dev/test/CI and reference Kubernetes object store is RustFS, pinned to `rustfs/rustfs:1.0.0` (exact tag plus manifest-list digest) in every live configuration; the existing `rust-s3` adapter is reused and proven by the 11-case `FileStoragePort` contract suite, the adapter's own path-style `ensure_bucket_exists` replaces the `mc` bootstrap, health is `/health` and `/health/ready`, and `k8s/rustfs.yaml` (renamed from the MinIO manifest) is the one manifest for the smoke test and the reference deployment, with production pointing the same adapter at AWS S3, a managed endpoint or MinIO (D-03/D-05/D-08/D-11/D-12, Phase 45, plan 45-06) |
| 0056 | `allowance-admission-model` | Allowance admission model — tumbling UTC-epoch windows read from the store clock only (up to 2x boundary burst accepted), every configured limit must fit in the fixed order key-window → key-lifetime → tenant-window → tenant-lifetime, check-only admission with no hold (the same-instant over-admission race accepted and closed by Phase 42's reservation, ADR-0052), no role bypass, fail closed when an allowance applies, and once-per-window notices enforced by a unique index with `''`/epoch sentinels (claim-before-insert with abandon); records the 41-01 checkpoint outcome (option-b, operator webhook payload amended to twelve keys) (D-01/D-03/D-05/D-09/D-10/D-16, Phase 41, plan 41-09) |
| 0057 | `mid-run-halt-contract` | Mid-run halt contract — a check-only balance read at every superstep boundary (no reservation; the same-instant over-admission race accepted, bounded to one superstep per run, superseding ADR-0056's reserve-at-the-boundary line), fail closed with `ledger_unavailable`, policy behind the `SpendGuard` port with a memoised first halt, a typed `HaltCause` on `RunOutcome::Halted` with `RunFinishStatus::Cancelled` and `RunFinished.halt_reason`, a persisted `runs.halt_reason` with one `HaltReason::wire_json` builder (discriminator `reason`), resume as a fork from the halted Waypoint (agent-kind runs have no checkpoint), the dearest-axis derived agent budget (tightest wins, tie to the Treasurer, `StopReason::AllowanceHalted`, `422 model_unpriced`), the drain-emits-no-`done` rule, and a `notice_kind` halt rung for operator notices; every overspend guarantee bounded (one superstep, one model response); records the 42-01 checkpoint outcome (option-b, informational `halt_reason` on the true streamed `done`) (D-01..D-12/D-15/D-18, G1..G17, Phase 42, plan 42-01) |
| 0058 | `rate-pacing-cadence` | Rate pacing (the Cadence) — a `CadenceLlmAdapter` that gates per-`(provider, model)` and never retries (`Pricing(Cadence(provider))`, `Pricing(Fallback(Cadence(hop)..))`), adapters surface the first 429 (D-02 extended to DeepSeek and Gemini), fallback chains pace first and hop last within `fallback_pace_budget_secs`, reactive full-jitter back-off with the provider's delay as a minimum and a `max_wait` refusal, quota-class 429s mapped to `UsageLimitExceeded`, on by default with one shared wiring per server process, fleet pacing through `RedisCadence` (server-clock Lua, relative waits, fixed `paladin:cadence` namespace) behind `redis-cadence`, a `ResilientCadence` degraded mode (stricter multiplier, a `log` warning under `paladin::cadence` and no `TraceEvent` variant), and a fail-open stampede lock on `CadencePort` with fencing at the cache through the defaulted `NodeCachePort::put_fenced` (the one deliberate reading of D-00d/D-11), no lock renewal and `lock_ttl_secs = 120`; records the planner's resolutions of research Open Questions 1-7, the 43-07/43-08 flagged assumptions, the known limitations and the 43-12 provider-header evidence (D-00a..D-00f, D-01..D-14, Phase 43, plan 43-13) |
| 0059 | `legacy-clean-break-removal` | Legacy clean break — corpus rule X-03 superseded for Phase 44 only (not inherited from ADR-0051); the legacy Battalion `RetryPolicy` / `ErrorStrategy` / `NodeError`, the whole-run timeout wrappers, `BattalionError::Timeout` / `ConclaveError::Timeout`, the stringly `PaladinError` LLM variant, the two legacy predicates `is_retryable()` / `is_terminal()` and the legacy `paladin_battalion::retry` module leave the tree; replaced by `BattalionConfig.aegis` with per-attempt bounds through one crate-private runner, structured `node_errors` (one-way), and the Conclave and the circuit breaker on `transience()` (Transient only); supersedes ADR-0001 and ADR-0002; records the planner's resolutions of research Open Questions 1-10 (D-00a..D-00f, D-01..D-21, Phase 44, plan 44-02) |
| 0060 | `base-entity-rename` | Base entity rename — corpus rule X-03 superseded for Phase 48 only (not inherited from ADR-0051 or ADR-0059); the base-layer wrapper `Node<T>` becomes `Entity<T>` with payload `data` and serde read-aliases (`node`, `node_id`, `node_data`) for persisted JSON only (no API shim), `ContentItem` / `PromptItem` carry `entity`, the version family becomes `EntityVersion*`, and the citadel placeholder `PaladinData` / `PaladinStatus` and duplicate `Paladin` alias are unified with the real types; the five unused base items (`Field`, `Collection`, the `element` module, `FieldVersionService`, `CollectionVersionService`) are retained pending the content / general data orchestration review; "node" is reserved for the graph sense, pinned by `tests/entity_rename_guard.rs` (D-00a..D-00e, D-01..D-15, Phase 48, plan 48-02) |
| 0061 | `per-model-parameter-support-policy` | Per-model parameter support policy, amending ADR-0004 -- an explicit sampling parameter the target model cannot honour is refused by name at build time, an auto-selected one is omitted with a `warn!` and `paladin.params_omitted` response metadata; the additive `#[non_exhaustive]` `ModelProfile` / `LlmPort::model_profile` shape, `Fixed`/`NotSent` semantics and the single `admits` rule, profile precedence, decorator forwarding, and owner readings R-1/R-2 recorded pending (D-00c, D-01..D-04a, D-13, Phase 50, plan 50-02) |
| 0062 | `reasoning-effort-fail-loud-policy` | Reasoning effort fail-loud policy, amending ADR-0004 and extending ADR-0061 -- one provider-neutral `ReasoningEffort` (nine values) set per request, per agent and per provider, honoured exactly or refused before HTTP with `LlmError::UnsupportedParameter` (an unmeasured model refuses, naming the `llm.<provider>.models.<id>.effort` override); effort data only from the dated live probe `51-EFFORT-PROBE.md` and a wire that cannot be confirmed ships `Unsupported`; the opt-in level-for-level `ReasoningFallback`; per-hop chain pre-flight and build-time checks; operator-declared self-hosted wires; requested/effective metadata and trace fields; unset byte-identical with no compiled-in default; owner checkpoints of 2026-10-22 recorded (D-00c..D-00i, D-01..D-11, Phase 51, plan 51-13) |
| 0063 | `thread-and-job-tenant-visibility` | Thread and job tenant visibility, amending ADR-0054 -- a thread belongs to the tenant of its latest run (`RunReadScope::permits_thread`, newest `submitted_at`, `run_id` tiebreak, zero-run threads Admin-only, thread birth open on submit and fork), every `/v1/threads/{id}*` route enters `load_visible_thread` before `require_admin` with hidden equal to missing and fail-closed without a run store, `GET /v1/threads` is a bounded walk (500 examined threads per request in batches of 100, short pages with a cursor), a job is visible to its enqueuing agent id and tenant or an Admin (`get_job_scoped`; `get_job` kept unrouted and undeprecated until the next minor), an unreadable row is the missing-object 404 for a tenant and the fixed 500 for an Admin through one `redact_store_error_for_scope`; accepted residuals recorded (D-15, D-00e, Phase 53, plan 53-07) |
| 0064 | `msrv-1-94` | Minimum supported Rust version rises from 1.88 to 1.94 for 0.12.0 (`sqlx` 0.9 publishes 1.94.0; RUSTSEC-2026-0459 cleared only through it); one-way, consumer-visible raise recorded with the full literal inventory Phase 63 moves in one commit, including the three Dockerfiles at `rust:1.93` (a floor rule, not equality) (D-01, Phase 59, plan 59-01) |
| 0065 | `chrono-chrono-tz-disposition` | `chrono` stays on 0.4.x under a governed unmaintained-crate exception (RUSTSEC-2026-0543) with three event triggers and a plain review date, no future milestone committed to leaving it; `chrono-tz` (RUSTSEC-2026-0555) gets one `croner` 5 + `jiff` spike in `cron.rs` in Phase 64, timeboxed to one plan and one session, taken only if behaviour-identical, with the governed exception and a stale-tzdata note as the valid fallback (D-02, D-20..D-22, Phase 59, plan 59-01) |
| 0066 | `rmcp-pin-policy` | `rmcp` is required with the caret `"3.12"` (floor 3.12.0, `Cargo.lock` holds the exact version) in both manifest entries once on 3.x, replacing the exact pin so a 3.x advisory fix is a lockfile bump; the `auth` feature stays off, no custom Streamable HTTP client bypasses rmcp's size caps, enforcement is GATE-06 plus Phase 60 tests with no new guard; `rmcp` only, `fastembed =7.1.0` and `ort =2.0.0-rc.13` out of scope for Phase 68; costly to reverse (D-07..D-09, Phase 59, plan 59-01) |
| 0067 | `base-layer-retirement` | Base-layer retirement under Option C -- corpus rule X-03 superseded for Phase 62 only (not inherited from ADR-0051, ADR-0059 or ADR-0060); `Battlefield`'s `FieldName` / `FieldSpec` are the successor concept (not a drop-in or API replacement) for the base-layer `Field` and `element`, which are removed; `CollectionType` / `Item` and both versioning services are kept with the review closed; `node_id` becomes `entity_id` and `get_node_field_versions` becomes `get_entity_field_versions` with a one-way `node_id` serde read-alias; `ContentListRepository` and `ContentIngestionPort::ingest_content` are deleted with their impls (D-00a, D-03..D-12, Phase 62, plan 62-01) |

**Next free ADR number: 0068**

*Dated note, 2026-12-07 (plan 62-01, ADR-0067):* the line advances by **one**, from 0067 to 0068, because Phase 62 plan 62-01 authored ADR-0067 (base-layer retirement under Option C: the Phase 62-only X-03 supersession, the `FieldName` / `FieldSpec` successor-concept confirmation for ENTITY-06, the `Field` and `element` removals, the `node_id` to `entity_id` renames with a serde read-alias, the `ContentListRepository` and `ingest_content` deletions, the guard extension and the register reading, D-00a..D-12) as the phase's first plan, before any removal lands; `ls .planning/decisions/0067-*.md` run before writing confirmed no other file held the number, so numbers stay never reused.

*Dated note, 2026-12-02 (plan 59-01, ADR-0066):* the line advances by **one**, from 0066 to 0067, because Phase 59 plan 59-01 authored ADR-0066 (the `rmcp` caret pin policy: `"3.12"` with a 3.12.0 floor and the exact version in `Cargo.lock`, the `auth` feature off, no size-cap-bypassing Streamable HTTP client, enforcement by GATE-06 and Phase 60 tests with no new guard, `rmcp` only, D-07..D-09) before the phase that applies it opens. `ls .planning/decisions/0066-*.md` (re-run before writing this note, and before the file was written) confirmed no other file held the number, so it is not skipped or reused, and no existing index row above was renumbered, reworded or reordered; the 0066 row was appended after 0065.

*Dated note, 2026-12-02 (plan 59-01, ADR-0065):* the line advances by **one**, from 0065 to 0066, because Phase 59 plan 59-01 authored ADR-0065 (the `chrono` / `chrono-tz` disposition: `chrono` 0.4.x under a governed exception with three event triggers and a review date, the one-plan one-session `croner` 5 + `jiff` spike terms for Phase 64, and the behaviour-identical acceptance list, D-02 and D-20..D-22) before the phase that executes the spike opens. `ls .planning/decisions/0065-*.md` (re-run before writing this note, and before the file was written) confirmed no other file held the number, so it is not skipped or reused, and no existing index row above was renumbered, reworded or reordered; the 0065 row was appended after 0064.

*Dated note, 2026-12-02 (plan 59-01, ADR-0064):* the line advances by **one**, from 0064 to 0065, because Phase 59 plan 59-01 authored ADR-0064 (the MSRV rise from 1.88 to 1.94 for 0.12.0, with the `sqlx` 0.9 evidence, the full literal inventory Phase 63 must move including the three Dockerfiles, and the one-way reversibility line, D-01) as the phase's first plan, before the phase that implements it opens. `ls .planning/decisions/0064-*.md` (re-run before writing this note, and before the file was written) confirmed no other file held the number, so it is not skipped or reused, and no existing index row above was renumbered, reworded or reordered; the 0064 row was appended after 0063.

*Dated note, 2026-10-31 (plan 53-07, ADR-0063):* the line advances by **one**, from 0063 to 0064, because Phase 53 plan 53-07 authored ADR-0063 (thread and job tenant visibility amending ADR-0054: the latest-run thread owner rule, the `load_visible_thread` gate and its fail-closed no-run-store rule, the bounded `GET /v1/threads` walk with its 500-thread examination cap, the `(agent id, tenant)` job rule with `get_job` kept and its `#[deprecated]` attribute deferred to the next minor, the role-dependent unreadable-row mapping, and the accepted residuals, D-01 to D-15 and D-00e) as the phase's closing documentation plan, after plans 53-01 to 53-06 built what it records. `ls .planning/decisions/0063-*.md` (re-run before writing this note, and before the file was written) confirmed no other file held the number, so it is not skipped or reused, and no existing index row above was renumbered, reworded or reordered; the 0063 row was appended after 0062.

*Dated note, 2026-10-22 (plan 51-13, ADR-0062):* the line advances by **one**, from 0062 to 0063, because Phase 51 plan 51-13 authored ADR-0062 (the reasoning-effort fail-loud policy amending ADR-0004: one neutral `ReasoningEffort`, exact-or-refuse before HTTP, effort data only from the dated live probe, the opt-in nearest-level `ReasoningFallback`, per-hop pre-flight and build-time checks, operator-declared self-hosted wires, observability, unset byte-identical with no compiled-in default, D-00c to D-00i and D-01 to D-11, with the owner's checkpoint answers of 2026-10-22) as the phase's closing documentation plan, after plans 51-01 to 51-12 built what it records. `ls .planning/decisions/0062-*.md` (re-run before writing this note, and before the file was written) confirmed no other file held the number, so it is not skipped or reused, and no existing index row above was renumbered, reworded or reordered; the 0062 row was appended after 0061.

*Dated note, 2026-10-15 (plan 50-02, ADR-0061):* the line advances by **one**, from 0061 to 0062, because Phase 50 plan 50-02 authored ADR-0061 (the per-model parameter-support policy amending ADR-0004: refuse an explicit value the target cannot honour, omit an auto-selected one visibly, the additive `ModelProfile` / `LlmPort::model_profile` shape, D-01..D-04a, with owner readings R-1 and R-2 recorded pending) as the phase's licence plan, before any implementation exists. `ls .planning/decisions/0061-*.md` (re-run before writing this note) confirmed no other file held the number, so it is not skipped or reused, and no existing index row above was renumbered, reworded or reordered; the 0061 row was appended after 0060.

*Dated note, 2026-10-13 (plan 48-02, ADR-0060):* the line advances by **one**, from 0060 to 0061, because Phase 48 plan 48-02 authored ADR-0060 (the Phase 48-only X-03 supersession and the base entity rename: `Entity<T>`, the `data` and `entity` fields with serde read-aliases for persisted JSON, the `EntityVersion*` family, the citadel unification, the five base items retained pending review, and the node/Entity vocabulary rule, D-00a..D-00e and D-01..D-15) as the phase's licence plan, before any removal exists. `ls .planning/decisions/0060-*.md` (re-run before writing this note) confirmed no other file held the number, so it is not skipped or reused, and no existing index row above was renumbered, reworded or reordered; the 0060 row was appended after 0059.

*Dated note, 2026-10-09 (plan 44-02, ADR-0059):* the line advances by **one**, from 0059 to 0060, because Phase 44 plan 44-02 authored ADR-0059 (the Phase 44-only X-03 supersession and the legacy clean-break design: `BattalionConfig.aegis`, per-attempt bounds, structured `node_errors`, the Conclave and circuit breaker on `transience()`, D-00a..D-00f and D-01..D-21, with the planner's resolutions of research Open Questions 1-10) as the phase's licence plan, before any removal exists. ADR-0059 is the first ADR to use the supersession mechanism below: ADR-0001 and ADR-0002 now read `Superseded` and ADR-0059 carries a `## Supersedes` section. `ls .planning/decisions/0059-*.md` (re-run before writing this note) confirmed no other file held the number, so it is not skipped or reused, and no existing index row above was renumbered, reworded or reordered; the 0059 row was appended after 0058.

*Dated note, 2026-10-09 (plan 43-13, ADR-0058):* the line advances by **one**, from 0058 to 0059,
because Phase 43 plan 43-13 authored ADR-0058 (rate pacing, the Cadence: the gate-not-retry decorator, fleet pacing
through Redis, the fail-open stampede lock and its fence, D-00a..D-00f and D-01..D-14, with the planner's resolutions
of research Open Questions 1-7) as the phase's closing plan, after plans 43-01 through 43-12 built what it records.
`ls .planning/decisions/0058-*.md` (re-run before writing this note) confirmed no other file held the number, so it is
not skipped or reused, and no existing index row above was renumbered, reworded or reordered; the 0058 row was
appended after 0057.

*Dated note, 2026-10-06 (plan 42-01, ADR-0057):* the line advances by **one**, from 0057 to 0058,
because Phase 42 plan 42-01 authored ADR-0057 (the mid-run halt contract: check-only boundary, typed halt
cause, fork-as-resume, derived agent budget, D-01..D-12/D-15/D-18) as the phase's opening plan, before any
Phase 42 code exists. `ls .planning/decisions/0057-*.md` (re-run before writing this note) confirmed no other
file held the number, so it is not skipped or reused, and no existing index row above was renumbered,
reworded or reordered; the 0057 row was appended after 0056.

*Dated note, 2026-10-04 (plan 41-09, ADR-0056):* the line advances by **one**, from 0056 to 0057,
because Phase 41 plan 41-09 authored ADR-0056 (the allowance admission model: tumbling UTC windows,
check-only admission, every-limit composition, store-deduped notices, D-01/D-03/D-05/D-09/D-10/D-16)
after plans 41-01 through 41-08 landed the model it records. `ls .planning/decisions/0056-*.md` (re-run
before writing this note) confirmed no file held the number, so it is not skipped or reused, and no
existing index row above was renumbered, reworded or reordered.

*Dated note, 2026-09-30 (plan 45-06, ADR-0055):* the line advances by **one**, from 0055 to 0056,
because Phase 45 plan 45-06 authored ADR-0055 (the dev/test and reference object store is RustFS,
D-03/D-05/D-08/D-11/D-12) after plans 45-01, 45-04 and 45-05 landed the swap it records. `ls
.planning/decisions/0055-*.md` (re-run before writing this note) confirms the file exists with the
expected number, not skipped or reused, and no existing index row above was renumbered, reworded
or reordered.

*Dated note, 2026-09-29 (plan 40-06, ADR-0054):* the line advances by **one**, from 0054 to 0055,
because Phase 40 plan 40-06 authored ADR-0054 (tenant identity is server-derived; run reads are
tenant-scoped with an operator (Admin) bypass, D-02/D-05/D-11 and the `404`-not-`403` rule) after
plans 40-01 through 40-05 landed the model it records. `ls .planning/decisions/0054-*.md` (re-run
before writing this note) confirms the file exists with the expected number, not skipped or reused,
and no existing index row above was renumbered, reworded or reordered.

*Dated note, 2026-09-25 (plan 38-01, ADR-0053):* the line advances by **one**, from 0053 to 0054,
because Phase 38 plan 38-01 authored ADR-0053 (the treasury ledger balance model, D-14/D-15) after
the settlement granularity checkpoint resolved by operator decision on 2026-09-25
(superstep-aggregate, D-15's key `(run_id, superstep, attempt)` kept unamended). `ls
.planning/decisions/0053-*.md` (re-run before writing this note) confirms the file exists with the
expected number, not skipped or reused, and no existing index row above was renumbered, reworded
or reordered.

*Dated note, 2026-09-25 (plan 38-01, ADR-0052):* the line advances by **one**, from 0052 to 0053,
because Phase 38 plan 38-01 authored ADR-0052 (the mid-run Treasurer enforcement attachment point,
D-13). `ls .planning/decisions/0052-*.md` (re-run before writing this note) confirms the file
exists with the expected number, not skipped or reused, and no existing index row above was
renumbered, reworded or reordered.

*Dated note, 2026-09-14 (plan 30-02):* the line advances by **two**, from 0050 to 0052, because
Phase 30 plan 30-02 authored ADR-0050 (the `Treasurer` reservation, with the downstream guardrail,
VOCAB-04) and ADR-0051 (the X-03 clean-break supersession for Phases 31-33, VOCAB-07) — plan 30-01
having already advanced 0049 → 0050 for ADR-0049. `ls .planning/decisions/00{49,50,51}-*.md`
(re-run before writing this note) confirms all three files exist with contiguous numbers, none
skipped or reused, and no existing index row above was renumbered, reworded or reordered.

*Dated note, 2026-09-14 (plan 30-01):* the line advances by **one**, from 0049 to 0050, because
Phase 30 plan 30-01 authored ADR-0049 (the `Commissary` design, rename rationale and rejected-name
record, VOCAB-02). `ls .planning/decisions/0049-*.md` (re-run before writing this note) confirms
the file exists with the expected number, not skipped or reused, and no existing index row above
was renumbered, reworded or reordered.

*Dated note, 2026-09-09 (plan 28-17):* the line advances by **one**, from 0048 to 0049, because
Phase 28 plan 28-17 authored ADR-0048 (the `paladin-eval` composition-crate classification,
D-27). `ls .planning/decisions/0048-*.md` (re-run before writing this note) confirms the file
exists with the expected number, not skipped or reused, and no existing index row above was
renumbered, reworded or reordered.

*Dated note, 2026-08-24 (plan 16-06):* the line advances by **one**, from 0047 to 0048, because
Phase 16 plan 16-06 authored ADR-0047 (the architecture-appendix disposition — archive, metric
re-anchoring naming Sentinel, and the diagram-clause withdrawal with its SVG mapping, all three
D-04 sub-decisions in one ADR). `ls .planning/decisions/0047-*.md` (re-run before writing this note)
confirms the file exists with the expected number, not skipped or reused, and no existing index row
above was renumbered, reworded or reordered.

*Dated note, 2026-08-17 (plan 17-06):* the line advances by **one**, from 0046 to 0047, because
Phase 17 plan 17-06 authored ADR-0046 (the facade `llm-*` flag-wiring fix, D-11 as amended to
option-b — the default build is preserved, so the entry is `Fixed` rather than `BREAKING`).
`ls .planning/decisions/0046-*.md` (re-run before writing this note) confirms the file exists with
the expected number, not skipped or reused, and no existing index row above was renumbered,
reworded or reordered.

*Dated note, 2026-08-17 (plan 17-02):* the line advances by **one**, from 0045 to 0046, because
Phase 17 plan 17-02 authored ADR-0045 (the additional-LLM-provider selection study, `PROV-01`). The
line advances by **two** across the whole phase, not one — plan 17-06 authors a second, ADR-0046
(D-11's breaking default-build flag change), per D-00g's one-ADR-per-contested-position rule, so
this note only accounts for this plan's own single allocation. `ls .planning/decisions/0045-*.md`
(re-run before writing this note) confirms the file exists with the expected number, not skipped or
reused, and no existing index row above was renumbered, reworded or reordered.

*Dated note, 2026-08-12 (plan 14-07):* the line advances by **three**, from 0040 to 0043, because
Phase 14 authored all three of ADR-0040 through ADR-0042 across its own plans — plan 14-05 authored
ADR-0040 (opaque server-issued bearer tokens ratified as the agent API's token mechanism, `conforms`,
the code already matching per plan 14-01) and ADR-0041 (the in-process token store's shared-store
requirement scoped to the `AuthPort` credential path, `conforms`, the code already matching per plan
14-04); plan 14-06 authored ADR-0042 (LLM-native tool calling recorded as a deferred future
capability with a named trigger and owner, `conforms` — no code change is made by the record itself).
A seventh phase, after Phases 1, 8, 9, 10, 12 and 13, whose executing phase is also each ADR's owning
phase. `ls .planning/decisions/004{0,1,2}-*.md` (re-run before writing this note) confirms all three
files exist with contiguous numbers, none skipped or reused, and no existing index row above was
renumbered, reworded or reordered.

*Dated note, 2026-08-10 (plan 13-13):* the line advances by **three**, from 0037 to 0040, because
Phase 13 authored all three of ADR-0037 through ADR-0039 across its own plans — plan 13-08 authored
ADR-0037 (the `/v1` agent route surface, `must change`, executed by the same plan against
`docs/src/deployment-topologies/sidecar.md`); plan 13-09 authored ADR-0038 (the `AgentProvisioner`
placement, `conforms`) and ADR-0039 (Garrison/Arsenal absence on HTTP-served agents, `must change`,
executed by the same plan against `docs/src/deployment-topologies/http-service-host.md` and
`overview.md`) — a sixth phase, after Phases 1, 8, 9, 10 and 12, whose executing phase is also each
ADR's owning phase. `ls .planning/decisions/003{7,8,9}-*.md` (re-run before writing this note)
confirms all three files exist with contiguous numbers, none skipped or reused, and no existing index
row above was renumbered, reworded or reordered.

**Both Part B dispositions from this phase's allocation are stated explicitly, per D-20 and T-13-27's
mitigation, rather than left for a reader to notice a gap:**

- **Candidate 8 — the `AgentProvisioner` placement** (`Milestone_12/Epic_1/prd-agent-registry-execution-api.md`
  §7 + OQ-2) — **closed by ADR-0038** (`0038-agent-provisioner-placement.md`), ratified at plan
  13-09's blocking checkpoint, dated 2026-08-10. See that candidate's own Part B row below for the
  updated closure record.
- **Candidate 9 — the Milestone 9 Epic 4 agent/orchestrator bridge decision**
  (`Milestone_9/Epic_4/prd-agent-orchestrator-bridge.md` §6.1) — **NOT promoted this phase.**
  D-20's locked three-ADR allocation (0037, 0038, 0039) stays intact, and no ORCH requirement's
  `Derives` list reaches that PRD section, so there is no requirement-level mandate to promote it
  here. This candidate's own "Owner phase: Phase 13" assignment is **redirected to Phase 14**, per
  `13-RESEARCH.md`'s own recommendation: Phase 14's WEB-01 and WEB-02 (the opaque-token mechanism and
  the multi-replica store) already sit in the same Milestone 9 Epic 4/5 neighbourhood as this
  inventory's own candidate 10 (the opaque-bearer-token decision, itself owned by Phase 14), so
  grouping candidate 9 with candidate 10 under one owner phase is the natural fit rather than a
  redirection with no rationale. This disposition was obtained interactively from a human operator
  during the `/gsd-execute-phase 13` orchestrator session, dated 2026-08-10, via the runtime's
  `AskUserQuestion` mechanism — recorded in full, including the options presented and the provenance
  mechanism, in `13-09-SUMMARY.md` §Checkpoint Status (D-00i). This advancing note cites that record
  rather than re-deriving or re-deciding it. See that candidate's own Part B row below for the updated
  disposition.

**ORCH-01, ORCH-02 and ORCH-05 deliberately produced no ADR.** A ledger (ORCH-01), a set of checkbox
verdicts (ORCH-02), and an append to an existing trajectory table plus a citation of an existing ADR
(ORCH-05, appending to ADR-0029 and citing ADR-0030) are not contested positions requiring a new
protected decision — they are records of what the tree and the corpus already settled. ORCH-05
amended ADR-0029 in place and cited ADR-0030 rather than authoring a rival numbering ADR (D-00g,
D-16, D-17, D-20).

*Dated note, 2026-08-09 (plan 12-04):* the line advances by **one**, from 0036 to 0037, because
Phase 12 authored ADR-0036 (plan 12-03, the audit-suppression single-source topology invariant). The
ADR carries a `conforms` verdict, so — like Phase 11's two — it instructs no code change: this phase
changed zero executable Rust. `ls .planning/decisions/0036-*.md` (re-run before writing this note)
returned `.planning/decisions/0036-audit-suppression-single-source-topology.md`, confirming the file
exists with a contiguous number, none skipped or reused, and no existing index row above was
renumbered, reworded or reordered. This is the first advancing note since Phase 7's to cover exactly
**one** ADR rather than a multi-ADR batch. And unlike Phase 11's note above, which stated that
neither of its ADRs closed an inventory entry — **this ADR does close a Part B entry**, candidate 7,
noted at its own entry below.

*Dated note, 2026-08-08 (plan 11-05):* the line advances by **two** in one phase, from 0034 to
0036, because Phase 11 authored ADR-0034 (plan 11-02, the D1–D4 disposition set) and ADR-0035
(plan 11-03, the `paladin-ml` placement condition) across its own plans. Both carry `conforms`
verdicts, so unlike Phase 10 neither instructs a code change (D-13 — this phase changed zero
executable Rust). `ls .planning/decisions/0034-*.md .planning/decisions/0035-*.md` (re-run before
writing this note) confirms both files exist with contiguous numbers, none skipped or reused, and
no existing index row above was renumbered, reworded or reordered. **Neither ADR closes an entry
in Part B's eleven-candidate inventory below** — `deferred-features.md` is not among the eleven
listed candidates, so no Part B "Closed by" note is added by this phase.

*Dated note, 2026-08-08 (plan 10-11):* the line advances by **six** in one phase, from 0028 to
0034, because Phase 10 authored all six of ADR-0028 through ADR-0033 across its own plans — a
fifth phase, after Phases 1, 8 and 9, whose executing phase is also each ADR's owning phase.
Plan 10-02 authored ADR-0028; plan 10-03 authored ADR-0029 and ADR-0030 (citing ADR-0010 and
ADR-0014 as its own two precedents); plan 10-04 authored ADR-0031; plan 10-05 authored ADR-0032;
plan 10-06 authored ADR-0033. This matches the precedent Phase 9's own note above established for
four ADRs in one phase, now extended to six. **Two of the six carry `must change` verdicts,
executed by the same phase that authored them:** ADR-0032 (`must change`, the `pdf = []` feature
deletion and the two config corrections, executed by plan 10-05) and ADR-0033 (`must change` for
the `Makefile` fix only, executed by plan 10-06 — the warning residue itself is left to Phase 16 /
DOCS-03, not executed here). `ls .planning/decisions/00{28,29,30,31,32,33}-*.md` (re-run before
writing this note) confirms all six files exist with contiguous numbers; none of the six was
skipped or reused, and no existing index row above was renumbered, reworded or reordered.

*Dated note, 2026-08-08 (plan 09-07):* the line advances by **four** in one phase, from 0024 to
0028, not by the single number a reader might expect from one phase's close-out. Phase 9 authored
all four of ADR-0024 through ADR-0027 across its own plans (09-02, 09-05, 09-04, 09-03
respectively) — a fourth phase, after Phases 1 and 8, whose executing phase is also each ADR's
owning phase. None of the four numbers was skipped or reused; each is a distinct decision (the
RustSec exception register, the licence posture, the crates.io name-collision guard, and the
Dockerfile planner-stage supersession) that this phase's own plans both authored and executed the
code consequences of, matching the precedent Phase 8's D-22 established for 0022/0023.

*Dated note, 2026-08-06 (plan 07-13):* the line advances to **0022**, not 0021, because D-25a
(`07-CONTEXT.md`) allocated an eighth ADR — 0021, promoting Part B candidate 2 below — beyond the
seven D-25 originally reserved (0014-0020). A reader who expects the jump from thirteen prior ADRs
to land on 0021 should read this note rather than treat 0022 as a skipped number.

*Dated note, 2026-08-06 (plan 08-09):* the line advances again, to **0024**. Phase 8 consumed both
0022 and 0023 — the first two ADRs in this corpus whose executing phase is their own (D-22): Phase 8
both authored them (plan 08-04) and performed the `must change` work they record (plans 08-06, 08-07,
08-08). Neither number was skipped or reused.

Phases 5, 7, 10 and 13 take the next free number from this line when they author further ADRs —
they do not need to `ls` the directory to find it. Each phase updates this line when it appends.

## Required heading set

Every ADR uses the following H2 headings, in this order:

- `## Status`
- `## Context`
- `## Decision`
- `## Considered Options`
- `## Code Locations`
- `## Code Conformance`
- `## Downstream Consumers`

`## Code Locations` and `## Considered Options` are **bulleted lists, never prose paragraphs** —
`.claude/gsd-core/bin/lib/adr-parser.cjs`'s `splitEntries` only yields structured entries from
bullet or numbered lines; a paragraph collapses into one opaque blob and defeats the whole point of
citable, checkable entries.

`## Code Conformance` and `## Downstream Consumers` have no synonym in `adr-parser.cjs`'s
`CANONICAL_HEADERS` table and land in the parser's `unmapped_headers` bucket. That is acceptable —
nothing currently consumes either field programmatically — but they are still required, since
`## Code Conformance` is D-03's contract (every ADR MUST carry a `conforms` / `must change` verdict)
and `## Downstream Consumers` names who reads the decision next.

## Supersession mechanism

Exactly one live ADR answers each question at any time. When a later ADR supersedes an earlier one:

- The **superseded ADR keeps its file** — it is never deleted or renamed.
- Its `## Status` body becomes the bare word `Superseded`, followed by a prose line naming the
  superseding ADR's number and the reason it no longer holds.
- The **superseding ADR** carries a `## Supersedes` line naming the ADR number it replaces.
- `adr-parser.cjs` recognises `superseded` as a status word (see `STATUS_REJECT_SET` /
  `parseStatusFromSections`), so a downstream consumer can mechanically tell a live ADR from a
  retired one without reading prose.

## Promotion procedure for existing ADR candidates

**Phase 1 promotes none of the eleven existing ADR candidates.** Each candidate stays with its
owning phase, listed in the inventory below — Phase 1 builds the mechanism (this file, and the
worked example at `.planning/decisions/0005-herald-trait.md`) but does not use it on any of the
eleven itself.

### Part A — the procedure

An owning phase promotes one of its candidates into `.planning/decisions/` by:

1. Taking the next free number from the **Numbering index** line above and decrementing nothing —
   numbers are never reused, even if a candidate is later rejected instead of accepted.
2. Authoring the candidate's substance into the standard heading set (`## Status` · `## Context` ·
   `## Decision` · `## Considered Options` · `## Code Locations` · `## Code Conformance` ·
   `## Downstream Consumers`), following `0005-herald-trait.md`'s shape.
3. Setting `## Code Conformance` to `conforms` or `must change` per D-03 — naming the executing
   requirement (e.g. a `GAP-*`, `ARCH-*`, or phase-specific ID) where the verdict is `must change`.
4. Citing the source document's path in `## Code Locations` alongside the shipped-code citations,
   so a reader can trace the promoted decision back to the corpus document it came from.
5. Updating the `Next free ADR number` line in this file.
6. Adding a row to `.planning/PROJECT.md`'s `## Key Decisions` table, linking to the new ADR file.

**Why this is viable now, where it previously was not.** Before this phase, promoting a candidate
required re-tagging its source document via `--manifest` and re-running the ingest classifier —
and the ingest is closed (STATE.md: "there is no run 6"). That path no longer exists. It is not
needed either: ADRs now live in `.planning/decisions/` as their own document class, independent of
the ingest manifest, and top the precedence order (D-01, D-02). Promotion is now an ordinary write
to a directory plus a table row — the same six steps any of Phase 1's six ADRs already followed.

### Part B — the inventory

One entry per candidate. Each carries the source document path, the ingest run that surfaced it,
what it decides in one line, and an explicit **Owner phase**.

1. **`Milestone_5/Epic_1/decisions/battalion-result-upward-dependency-decision.md`** (run 3) —
   settles where `PaladinResult`, `StopReason`, `TokenUsage`, `RegistryError` and `HandoffError`
   live (`paladin-core`); shipped code implements it, but a later PRD outranks it on paper.
   **Owner phase: Phase 7. Closed 2026-08-06 by ADR-0016** (`0016-port-value-type-ownership.md`).
2. **`Epic_17.5/epic17-5.md`** (run 2) — the CLI belongs in `src/application/cli` as an input
   adapter, not infrastructure; already applied in code, also outranked by a PRD that says
   otherwise. **Owner phase: Phase 7. Closed 2026-08-06 by ADR-0021**
   (`0021-cli-application-layer-placement.md`).
3. **`Milestone_7/Epic_4/rustsec-remediation-plan.md`** (run 4) — formal risk acceptance of two
   RustSec advisories, owner Platform Security, **review/expiry target 2026-09-30 — the only dated
   item in the entire 263-document corpus**. **Owner phase: Phase 9. Closed 2026-08-08 by ADR-0024**
   (`0024-rustsec-exception-governance.md`) — renewed to per-advisory `2026-12-31` review dates,
   owner reassigned to `DF3NDR`.
4. **`Milestone_7/Epic_1/cost-benefit-assessment.md`** (run 4) — go/defer scoring for four
   candidate crate extractions, with a named approver and a Self-Approval block. **Owner phase:
   Phase 10.**
5. **`Milestone_7/Epic_4/license-compatibility-decision-checklist.md`** (run 4) — licensing policy
   accepting MPL-2.0 with a 551-package inventory, approver `DF3NDR`. **Owner phase: Phase 10.**
   **Promoted early, 2026-08-08, by Phase 9 rather than Phase 10 — Closed by ADR-0025**
   (`0025-licence-posture.md`) — SEC-02, sequenced ahead of Phase 10 in the actual execution order,
   confirmed the checklist's `MIT OR Apache-2.0` over the PRD's single-licence claim. The original
   "Owner phase: Phase 10" assignment is retained above rather than rewritten; this note records
   that the promotion happened two phases earlier than planned, not that the assignment was wrong.
6. **`Milestone_8/facade-cleanup-RECONCILIATION-2026-06-04.md`** (run 4) — supersession notice that
   corrected two prior documents and resolved six open decisions in execution. **Owner phase:
   Phase 10.**
7. **`Milestone_10/Epic_2/prd-dependency-security-license-compliance.md` FR-1 + §8** (run 5) — the
   audit-suppression single-source invariant (exceptions live only in `audit.toml` and
   `deny.toml`), currently violated by the tree. **Owner phase: Phase 12. Closed 2026-08-09 by ADR-0036**
   (`0036-audit-suppression-single-source-topology.md`) — promoted with a `conforms` verdict
   because the tree already satisfies the invariant, and a regression guard
   (`scripts/check-workflow-suppressions.sh`) now enforces it.
8. **`Milestone_12/Epic_1/prd-agent-registry-execution-api.md` §7 + OQ-2** (run 5) — the
   `AgentProvisioner` placement, currently recorded as a default rather than a decision.
   **Owner phase: Phase 13. Closed 2026-08-10 by ADR-0038**
   (`0038-agent-provisioner-placement.md`) — `AgentProvisioner` stays in `crates/paladin-web`,
   ratified at plan 13-09's blocking checkpoint by a human operator (D-00i, `13-09-SUMMARY.md`
   §Checkpoint Status), verdict `conforms`.
9. **`Milestone_9/Epic_4/prd-agent-orchestrator-bridge.md` §6.1** (run 5) — the bidirectional
   content/agent bridge decision; the cleanest ADR-shaped section anywhere in the corpus (a
   four-criterion comparison table with a `(CHOSEN)` column). No open forward requirement currently
   points at it, so this owner assignment is Claude's Discretion rather than a CONTEXT.md-recorded
   answer: grouped with candidate 8 under the same Milestone 9-12 close-out phase, since both are
   run-5 Milestone 9/12 subjects. **Owner phase: Phase 13. NOT promoted this phase, dated 2026-08-10
   (plan 13-13).** D-20's locked three-ADR allocation for this phase (0037, 0038, 0039) stays intact,
   and no ORCH requirement's `Derives` list reaches this PRD section, so there is no requirement-level
   mandate to promote it here. **This "Owner phase" assignment is redirected to Phase 14**, per
   `13-RESEARCH.md`'s own recommendation: Phase 14's WEB-01 and WEB-02 (the opaque-token mechanism and
   the multi-replica store) already sit in the same Milestone 9 Epic 4/5 neighbourhood as candidate 10
   below (the opaque-bearer-token decision, also owned by Phase 14), so grouping this candidate with
   candidate 10 under one owner phase is the natural fit. Disposition obtained interactively from a
   human operator at plan 13-09's blocking checkpoint, dated 2026-08-10 (D-00i, `13-09-SUMMARY.md`
   §Checkpoint Status) — this row is not left silent, per T-13-27's mitigation.
10. **`Milestone_9/Epic_5/prd-user-admin-system-completion.md` §6.1** (run 5) — the
    opaque-bearer-token decision; the only decision in the corpus a later milestone contradicts in
    prose while silently preserving in code. **Owner phase: Phase 14.**
11. **`Deferred-QA-CICD-Completion/DEFERRED_COVERAGE.md`** (run 5) — the coverage deferral record,
    with a named sign-off and an unreached "Next Review" trigger; weaker than the others, since its
    two module paths are stale and its baselines predate Milestone 9. **Owner phase: Phase 15.**
