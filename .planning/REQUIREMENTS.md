# Requirements: Paladin

**Defined:** 2026-12-02
**Milestone:** v0.12.0 "Hardening, Provider Completion and Local Embeddings"
**Core Value:** A Rust developer can compose and run multi-agent workflows against any supported
LLM provider through stable port abstractions — without their own domain code depending on a
provider, transport, or storage implementation.

**Inputs:** the 47 pending todos in `.planning/todos/pending/` (33 addressed to `v0.12.0 Phase 1` by
the Phase 58 re-home register, 12 to the maintainer, 2 filed 2026-11-18), PR #68
(`feature/local-embeddings`), and `.planning/research/SUMMARY.md` (2026-12-02).

**Owner decisions taken at scoping (2026-12-02):** MSRV rises from 1.88 to 1.94; the base layer is
partially retired (Option C of `55-BASE-LAYER-REVIEW.md`); PR #68 lands with the researched gaps
closed, Linux-only; vision, `response_format`, reasoning summaries, local `token_count` and a
timeboxed `chrono-tz` replacement spike are in scope.

IDs continue the existing series where a category exists (SEC, FIXES, ENTITY, REASON, CIREL, DOCS,
SHIP); PROV-05 and DOCS-09 keep the IDs they were deferred under in v0.11.1.

## v1 Requirements

### Gate Repair (GATE)

The project's own gates cannot see, or cannot fail on, most of this milestone's deliberate breaks.
These land before any of them.

- [x] **GATE-01**: `MIGRATION.md` has a section 12 for 0.12.0 with a 12.2 deliberate-break register, and `scripts/check-migration-allowlist.sh` (with its test) reads section 12.2
- [x] **GATE-02**: `check-migration-allowlist.sh` fails when its target heading is missing or renamed, proven red on a planted defect (52 WR-02)
- [x] **GATE-03**: `check-findings-log.sh` fails on a malformed `### DF-` heading and on vacuous final dispositions, each proven red on a planted defect (56 WR-01, WR-02)
- [x] **GATE-04**: The crate-wide-allow mirror detects `warn`, workspace-metadata and non-double-quoted forms (52 WR-03)
- [x] **GATE-05**: Write failures inside the release-body size-fit functions fail the release run instead of being swallowed (52 WR-01)
- [x] **GATE-06**: `scripts/check-advisory-register.sh` fails when a locked crate version is already inside the patched range of its exception row, and when a row's `review_date` has passed
- [x] **GATE-07**: The semver baseline is re-pinned to the published `0.11.1` (`SEMVER_BASELINE_VERSION`, the `ci.yml` job name), with the required-check context rename sequenced with the maintainer so no PR is blocked
- [x] **GATE-08**: `check-gates` runs a tracked-tree key-shape scan and a first-log-line credential probe (v0.11.1 retrospective)
- [x] **GATE-09**: The MSRV literal is covered by a version-string check, so a manifest, CI, Dockerfile or docs literal that disagrees fails CI

### Security Upgrade (SEC)

- [x] **SEC-06**: ADRs record the MSRV raise to 1.94, the `chrono` / `chrono-tz` disposition and the `rmcp` version-pin policy before the migrations they govern
- [x] **SEC-07**: `rmcp` is at 3.12.x (floor 3.12.0, caret `"3.12"` per ADR-0066) with the Arsenal MCP client compiling under `clippy -D warnings`, and the RUSTSEC-2026-0457 and -0462 exception rows are deleted from all three mirrored files
- [x] **SEC-08**: An MCP server that returns an endless response body is cut off at a bounded size, proven by a test; no custom Streamable HTTP client or `auth` feature bypasses rmcp's cap
- [x] **SEC-09**: An MCP client carrying a credential header does not forward it across a redirect, proven by a test, and rmcp error text is redacted before it is bounded
- [x] **SEC-10**: The workspace MSRV is 1.94 in the manifest, the `msrv` CI job, all three Dockerfiles, the devcontainers and every docs literal, with a MIGRATION note for consumers
- [x] **SEC-11**: `sqlx` is at 0.9.x with `runtime-tokio` + `tls-rustls-ring-webpki`, `mysql-rsa` off, and the locked `libsqlite3-sys` is >= 0.39.0 with a floor that stops it regressing; the RUSTSEC-2026-0459 row (and the `rsa` row if it leaves the lockfile) is deleted
- [x] **SEC-12**: A SQLite database created by Paladin on sqlx 0.8.6 opens and migrates cleanly under 0.9 for every migrator, proven by a test
- [x] **SEC-13**: `utoipa` 6, `utoipa-axum` 0.3 and `utoipa-swagger-ui` 10 land together; the `openapi.json` diff is measured, classified hunk by hunk and committed reviewed; the frozen v0.9 golden is untouched
- [x] **SEC-14**: The locked `zip` is >= 9.0.5 and all six `zip` exception rows are deleted
- [x] **SEC-15**: `chrono` is carried under a governed unmaintained-crate exception (owner, review trigger, compensating control) mirrored in `deny.toml`
- [x] **SEC-16**: `chrono-tz` is either replaced in `crates/paladin-storage/src/cron.rs` (timeboxed `croner` 5 + `jiff` spike) or, if the spike does not compile cleanly, carried under a governed exception with a stale-tzdata note
- [x] **SEC-17**: The unsound-crate warnings (`event-listener`, `rustix`, `scc`) are cleared by lockfile bumps or governed, and OSV-Scanner alerts 23-25 each have a fix or a governing exception
- [x] **SEC-18**: Each of the twelve exception rows lapsing on 2026-12-31 is retired or re-dated with a written reason
- [x] **SEC-19**: Dependency major versions that appear in public signatures (`from_pool` pools, `OpenApiRouter`, `utoipa::openapi::OpenApi`, the rmcp types on `MCPClient`) each have a manual `MIGRATION.md` row
- [x] **SEC-20**: `make security` and `scripts/check-advisory-register.sh` pass with none of the seven interim exceptions added 2026-11-20 remaining

### Durable-Runtime Correctness (FIXES)

- [x] **FIXES-04**: `paladin-eval` `RunStatusValue` has a `Cancelled` value, with its deliberate-break row in MIGRATION 12.2 (re-homed from v0.11.1)
- [x] **FIXES-07**: A run whose outcome write fails after its terminal status write keeps its outcome after redelivery, with fault injection at every write proving at most one execution and one Treasurer settlement (57 CR-01)
- [x] **FIXES-08**: Dropping an in-flight admission cannot refund a run that then commits (57 IN-03)
- [x] **FIXES-09**: The fence-marker TTL cap is either changed so a stale writer cannot overwrite a long-lived node-cache entry or recorded as accepted in an ADR-0058 note (57 IN-05)
- [x] **FIXES-10**: `local_cancel_signals_token` and `cross_instance_cancel_probe` pass 20 consecutive full-binary runs
- [x] **FIXES-11**: `treasury_spend_prints_one_row_per_currency` passes 20 consecutive full-binary runs (F-58-03)
- [x] **FIXES-12**: An unquoted Treasurer price with 19 significant digits loads without losing digits, or is refused at load

### Credential and Config Hygiene (HYG)

- [x] **HYG-01**: The News API key is sent in a header, not the URL, and no error text can echo it (D-52-03-01)
- [x] **HYG-02**: A `${...}` placeholder left in the Treasurer webhook secret is refused at boot (54 WR-04)
- [x] **HYG-03**: An empty `APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET` does not wipe a YAML-configured secret (57 WR-01)
- [x] **HYG-04**: Worker pods mount only the configuration they use, without admin API keys (54 IN-02)
- [x] **HYG-05**: `s3_error_code` sanitises server-controlled text before embedding it (57 IN-04)
- [x] **HYG-06**: Onboarding does not report "All API keys validated successfully!" after a failed validation (56 WR-05)
- [x] **HYG-07**: Tests that mutate the environment cannot race concurrent env readers (56 WR-06), and the config round-trip test no longer claims an `APP_*` independence it does not have (56 WR-07)
- [x] **HYG-08**: `.devcontainer/Dockerfile.dev` pins the same `cargo-release` version the release process uses
- [x] **HYG-09**: The feature-stub TODOs in `trigger.rs` and `service_runner.rs` are each implemented, refused with a typed error, or removed

### Model Registry and Pricing (MODEL)

- [x] **MODEL-01**: No deprecated `gpt-4` model id remains as a default or fixture in `crates/*/src`, `src/`, `crates/doc-examples` or `tests/`
- [x] **MODEL-02**: The thirteen illustrative `gpt-4` tokens in docs and examples, including the pricing-table key, are replaced or flagged
- [x] **MODEL-03**: A registry-membership check covers the remaining OpenAI model ids, so a retired id is caught
- [x] **MODEL-04**: A graph whose node models lack a price row is reported at graph registration, and the boot warning enumerates workflow assistants' node models
- [x] **MODEL-05**: The warn-once set is shared between boot and settle time through an additive `pub fn` in `paladin-llm`

### Base-Layer Retirement (ENTITY)

- [x] **ENTITY-06**: `Battlefield`'s `FieldName` / `FieldSpec` are confirmed in writing as the replacement for the base-layer `Field` and `element` before anything is removed
- [x] **ENTITY-07**: `Field` and `element` are removed (Option C), `CollectionType` / `Item` and the two versioning services are kept, and the fenced `ContentListRepository` impls and `ingest_content` are deleted in the same break, each with a MIGRATION 12.2 row and allowlist entry
- [x] **ENTITY-08**: The entity-sense identifier renames are done on what remains (`node_id` fields, `get_node_field_versions`), and a repository-scan guard rule stops the retired names returning

### z.ai Full Provider (ZAI)

- [x] **ZAI-01**: An operator can configure z.ai through an `llm.zai` YAML block (`${ZAI_API_KEY}` placeholder, env fallback); `LlmConfig.zai` ships registered in MIGRATION 12.2 for both `paladin-llm` (row and allowlist entry) and the facade (manual `N` row, no allowlist entry, because the facade's semver run reports no lint; owner decision 2026-12-09, plan 65-04)
- [x] **ZAI-02**: z.ai appears in `tests/provider_swap_matrix.rs` and the `config_example_roundtrip` fixtures, and the three `provider_factory` tests pass under `--no-default-features --features zai`
- [x] **ZAI-03**: z.ai finish reasons map explicitly: `sensitive` to a content-filter result, and `model_context_window_exceeded` to something other than `Length`
- [x] **ZAI-04**: z.ai 429 responses distinguish transient rate limits from balance and plan limits, so Cadence does not pace on a quota failure
- [x] **ZAI-05**: A dated live probe with a real `ZAI_API_KEY` is recorded (stop-sequence cap, quota-body shapes, the right default model), and the z.ai model table and effort profile are seeded from it (operator-gated, ADR-0061)
- [x] **ZAI-06**: Docs, rustdoc, `config.example.yml` and the switching-providers and reasoning-effort tables describe z.ai as a full provider, and the test pinning the block as unread is removed

### OpenAI Responses API (PROV, RESP)

- [x] **PROV-05**: A developer can call an OpenAI pro-tier model through the existing OpenAI adapter with `generate`, over the Responses wire
- [x] **RESP-01**: The wire is chosen per model by an operator override and a built-in list of Responses-only ids; requests for every existing chat model are byte-identical to before
- [x] **RESP-02**: A developer can stream a pro-tier response with `generate_stream`; a stream that ends without a terminal event is an error
- [x] **RESP-03**: Requests send `store:false` by default and never use `previous_response_id`
- [x] **RESP-04**: Usage is settled once on `completed`, `incomplete` and `failed`, with reasoning tokens not double-counted, so the Treasurer charges a pro call exactly once
- [x] **RESP-05**: A pro-tier call has a longer per-model timeout and is never automatically retried after a timeout
- [x] **RESP-06**: Calling a Responses-only model on the chat wire returns a typed error that names the fix
- [x] **RESP-07**: A developer can send vision inputs and a structured `response_format` over the Responses wire
- [x] **RESP-08**: A developer can opt in to reasoning summaries on the Responses wire
- [x] **RESP-09**: A dated live probe with a spend ceiling is recorded first, and pro-tier model rows and price rows are seeded from it; until then the pro ids fail closed on pricing (operator-gated, ADR-0061)
- [x] **RESP-10**: The switching-providers and reasoning-effort docs cover the Responses wire, its `store` default and its timeout behaviour

### Reasoning Budget (REASON)

- [x] **REASON-08**: An operator can set a reasoning-budget policy (`ignore`, `warn`, `refuse`, opt-in `raise`) whose default changes no existing request; an explicit `max_tokens` is never silently raised
- [x] **REASON-09**: An empty completion caused by reasoning spending the budget reports the effort and `reasoning_tokens` in its error
- [x] **REASON-10**: The docs explain the OpenAI compiled 4096 default and how to budget for reasoning models

### Local Embeddings (EMBED)

- [x] **EMBED-01**: `LocalEmbeddingAdapter` from PR #68 is on `main` (merged 2026-12-03, merge commit `b5e7eb8`), with `Cargo.lock` consistent with the manifests (`cargo metadata --locked` clean; resolved by cargo, not hand-merged) and every path-dependency version equal to the workspace version
- [x] **EMBED-02**: A developer can embed text offline behind the off-by-default `local-embeddings` feature, which is not part of `full`
- [x] **EMBED-03**: Each setup failure (missing runtime library, missing model file, size or sha256 mismatch, telemetry guard) returns a distinct typed error that reads as permanent, not transient
- [x] **EMBED-04**: An operator can place the model files and ONNX Runtime library by following a documented setup recipe, and the Linux-only platform scope is stated
- [x] **EMBED-05**: The embedder reports `token_count` and signals when an input was truncated at 512 tokens
- [x] **EMBED-06**: The telemetry guard is kept with a cited source or relaxed where ONNX Runtime has no telemetry
- [x] **EMBED-07**: The claim that a Sanctum snapshot is refused across embedders is verified against the code, and the code or the docs are corrected to match
- [x] **EMBED-08**: The new dependency set passes `make security`, with the `paste` row kept with `tokenizers` provenance and the `fastembed` / `ort` pin comment stating the real reason
- [x] **EMBED-09**: The feature passes the `--all-features` clippy and `cargo doc -D warnings` bars, and `feature-flags.md`, `installation.md` and the `paladin-llm` feature table list it
- [x] **EMBED-10**: A human-run real-weights embedding run is recorded as evidence, and the coverage treatment of code that cannot run in CI is stated

### CI and Docs (CIREL, DOCS)

- [x] **CIREL-11**: The Codecov upload either authenticates and fails the job on error or is removed, and no longer sweeps non-coverage JSON files (R-72)
- [x] **CIREL-12**: The bare-host coverage path (`make services-up`, password-protected Redis) is walked and recorded
- [ ] **DOCS-09**: The testing guide has an `#[ignore]` inventory
- [ ] **DOCS-10**: Copy-paste Cargo snippets name only features that exist (54 WR-01)
- [x] **DOCS-11**: Docs name no environment variable that no code reads, and the `paladin-cli` rename is complete, including the CLI's own messages (56 WR-08)
- [ ] **DOCS-12**: `paladin-cli setup-check` prints sections in a stable order and shows no bare headings on a keyless run
- [ ] **DOCS-13**: Rustdoc and wording defects are fixed: the `EmbeddingPort` literal backslash-n, the split doc comment in `worker.rs`, the stale "latest run" wording
- [x] **DOCS-14**: `CODEQL-DISMISSALS.md` line anchors are current, and `.planning/codebase/CONCERNS.md` and `TESTING.md` are refreshed
- [ ] **DOCS-15**: The OpenAI 429 header-name evidence rests on a fetched quote, or is recorded as attestation-only

### Pre-Release Gap Closure (HYG, DOCS, CIREL; Phase 70.1, inserted 2026-12-31)

- [x] **HYG-10**: Onboarding "Merge" keeps every line of an existing `.env` in place, changes only the keys the operator entered, adds the optional lines the file lacks, is the preselected answer, and never overwrites a file it cannot read
- [x] **HYG-11**: The onboarding wizard's closing screen says the environment is ready only when at least one key was validated and none failed, and says what happened to `.env`
- [x] **HYG-12**: Every `paladin-cli` build loads `./.env` at start; the process environment wins, no parent directory is searched, `setup-check` shows where each key came from, and a malformed line is reported by number without its text (70 WR-07)
- [x] **HYG-13**: The global flags `--quiet` and `--verbose` take effect on every `paladin-cli` command: quiet leaves the requested result on stdout and errors and warnings on stderr, and the default output does not change
- [x] **HYG-14**: The image `Dockerfile.server` builds and `k8s/server/worker-deployment.yaml` boot together as shipped: the image has every backend the manifest selects, and the manifest satisfies the boot rules
- [x] **HYG-15**: `k8s/deployment.yaml` passes its Redis and object-store settings under names the application reads, no documented command removes a Secret key it does not name, and worker pods hold no admin API key (70 WR-05, 70 WR-06, R-30)
- [x] **DOCS-16**: Every Paladin configuration shown on the CLI pages or shipped in `examples/cli_configs/` loads through the loader `paladin-cli` uses, with no key the loader ignores, and a CI test holds it
- [x] **DOCS-17**: The onboarding page describes only what the wizard does (70 WR-08)
- [x] **DOCS-18**: Every battalion configuration that is shipped, shown in the documentation, or written by `battalion new`, `muster` or the onboarding wizard loads through the loader `paladin-cli battalion run` uses; the usage page says which types the command runs; and a CI test holds both
- [x] **CIREL-13**: A bare-host `make coverage` run has a recorded `Lines:` figure, or the cause of `database is locked` is established and the owner's decision is recorded

### Release (SHIP)

- [ ] **SHIP-11**: Every pending todo is closed or re-homed with an owner, and the stale `.planning/HANDOFF.json` is removed
- [ ] **SHIP-12**: The seven section-11 sign-off boxes and the `v0.10.0` tag box are ticked by the maintainer or noted as superseded (R-73)
- [ ] **SHIP-13**: The release is rehearsed on a `v0.12.0-rc.N` tag with all 12 crates publishing before the real tag
- [ ] **SHIP-14**: `v0.12.0` is on crates.io for all 12 crates through Trusted Publishing, confirmed by registry read-back, with coverage at or above the 82 % floor and the crate-wide semver allows retired at the post-tag baseline re-pin
- [ ] **SHIP-15**: The workspace and all twelve crates are bumped in lockstep to `0.12.0`, and `MIGRATION.md` section 12 carries a consumer upgrade statement covering every registered break and the MSRV raise

## v2 Requirements

Deferred to a future release. Tracked but not in this roadmap.

### Providers

- **PROV-06**: Anthropic `Budget(n)` refusal message names the config key an operator must set
- **PROV-07**: Ollama and OpenAI-compatible probed and seeded; quota-body mapping verified
- **PROV-08**: Grok vendor `cost_in_usd_ticks` / `num_sources_used` parsed and compared
- **RESP-11**: Background mode for pro-tier calls
- **RESP-12**: Wire-level tool calling on the Responses wire
- **REASON-11**: Numeric per-model reasoning floors and an effort-to-share advisory (needs captured `finish_reason=length` bodies)
- **REASON-12**: Opt-in retry with a larger budget
- **ZAI-07**: z.ai Coding Plan recipe

### Embeddings

- **EMBED-11**: Per-platform ONNX Runtime pins (arm64, macOS, Windows)
- **EMBED-12**: A second local model spec
- **EMBED-13**: `EmbeddingPort` query / document asymmetry

### Carried

- **TENANT-11**: Backfill or `PATCH` re-assignment route for pre-Phase-41 unattributed schedules
- **PACE-06**: A guard that warns when a `FallbackLlmAdapter` chain is built without Cadence
- **PACE-07**: A node cache wired into the server composition root
- **CIREL-10**: `cargo test --workspace --all-features` job in CI

## Out of Scope

| Feature | Reason |
|---------|--------|
| Finishing the content / general-data system (base-layer Option A) | A feature milestone needing a PRD; Option C was chosen |
| Replacing `chrono` | In 168 public fields and persisted rows; 12 third-party crates pull it in regardless, so replacement would not clear the advisory |
| A second OpenAI adapter for the Responses API | Would add another `LlmConfig` break, feature flag and a split Cadence budget; the wire lives inside `OpenAIAdapter` |
| `async-openai` or any provider SDK | Brings a second `reqwest` major and bypasses the shared redaction and pacing plumbing |
| `previous_response_id` chaining and hosted tools | Paladin keeps state in Garrison / Citadel; fallback chains cannot resume vendor-side state |
| Routing existing chat models through the Responses wire | Would change the bytes of existing requests |
| Silently raising a caller's `max_tokens` | Changes cost without telling anyone |
| Seeding model rows from vendor docs without a probe | ADR-0061 evidence rule |
| Run-time model download for local embeddings | The offline guarantee is the feature |
| Adding `local-embeddings` to `full` | `ort` is a release candidate with no security-patch commitment |
| `mysql-rsa`, rmcp `auth`, a custom Streamable HTTP client | Each re-opens an advisory this milestone closes |
| Semgrep evaluation | Not requested; remains a recorded contingency |

## Traceability

Which phases cover which requirements. Updated during roadmap creation.

| Requirement | Phase | Status |
|-------------|-------|--------|
| GATE-01 | Phase 59 | Complete |
| GATE-02 | Phase 59 | Complete |
| GATE-03 | Phase 59 | Complete |
| GATE-04 | Phase 59 | Complete |
| GATE-05 | Phase 59 | Complete |
| GATE-06 | Phase 59 | Complete |
| GATE-07 | Phase 59 | Complete |
| GATE-08 | Phase 59 | Complete |
| GATE-09 | Phase 59 | Complete |
| SEC-06 | Phase 59 | Complete |
| SEC-07 | Phase 60 | Complete |
| SEC-08 | Phase 60 | Complete |
| SEC-09 | Phase 60 | Complete |
| SEC-10 | Phase 63 | Complete |
| SEC-11 | Phase 63 | Complete |
| SEC-12 | Phase 63 | Complete |
| SEC-13 | Phase 64 | Complete |
| SEC-14 | Phase 64 | Complete |
| SEC-15 | Phase 64 | Complete |
| SEC-16 | Phase 64 | Complete |
| SEC-17 | Phase 64 | Complete |
| SEC-18 | Phase 59 | Complete |
| SEC-19 | Phase 64 | Complete |
| SEC-20 | Phase 64 | Complete |
| FIXES-04 | Phase 61 | Complete |
| FIXES-07 | Phase 61 | Complete |
| FIXES-08 | Phase 61 | Complete |
| FIXES-09 | Phase 61 | Complete |
| FIXES-10 | Phase 61 | Complete |
| FIXES-11 | Phase 61 | Complete |
| FIXES-12 | Phase 61 | Complete |
| HYG-01 | Phase 69 | Complete |
| HYG-02 | Phase 69 | Complete |
| HYG-03 | Phase 69 | Complete |
| HYG-04 | Phase 69 | Complete |
| HYG-05 | Phase 69 | Complete |
| HYG-06 | Phase 69 | Complete |
| HYG-07 | Phase 69 | Complete |
| HYG-08 | Phase 69 | Complete |
| HYG-09 | Phase 69 | Complete |
| MODEL-01 | Phase 67 | Complete |
| MODEL-02 | Phase 67 | Complete |
| MODEL-03 | Phase 67 | Complete |
| MODEL-04 | Phase 67 | Complete |
| MODEL-05 | Phase 67 | Complete |
| ENTITY-06 | Phase 62 | Complete |
| ENTITY-07 | Phase 62 | Complete |
| ENTITY-08 | Phase 62 | Complete |
| ZAI-01 | Phase 65 | Complete |
| ZAI-02 | Phase 65 | Complete |
| ZAI-03 | Phase 65 | Complete |
| ZAI-04 | Phase 65 | Complete |
| ZAI-05 | Phase 65 | Complete |
| ZAI-06 | Phase 65 | Complete |
| PROV-05 | Phase 66 | Gaps Found |
| RESP-01 | Phase 66 | Gaps Found |
| RESP-02 | Phase 66 | Gaps Found |
| RESP-03 | Phase 66 | Gaps Found |
| RESP-04 | Phase 66 | Gaps Found |
| RESP-05 | Phase 66 | Gaps Found |
| RESP-06 | Phase 66 | Gaps Found |
| RESP-07 | Phase 66 | Gaps Found |
| RESP-08 | Phase 66 | Gaps Found |
| RESP-09 | Phase 66 | Complete (owner override D-22, 2026-12-12: fail-closed, no price rows seeded) |
| RESP-10 | Phase 66 | Gaps Found |
| REASON-08 | Phase 67 | Complete |
| REASON-09 | Phase 67 | Complete |
| REASON-10 | Phase 67 | Complete |
| EMBED-01 | Phase 68 | Complete |
| EMBED-02 | Phase 68 | Complete |
| EMBED-03 | Phase 68 | Complete |
| EMBED-04 | Phase 68 | Complete |
| EMBED-05 | Phase 68 | Complete |
| EMBED-06 | Phase 68 | Complete |
| EMBED-07 | Phase 68 | Complete |
| EMBED-08 | Phase 68 | Complete |
| EMBED-09 | Phase 68 | Complete |
| EMBED-10 | Phase 68 | Complete |
| CIREL-11 | Phase 70 | Gaps Found |
| CIREL-12 | Phase 70 | Gaps Found |
| DOCS-09 | Phase 70 | Gaps Found |
| DOCS-10 | Phase 70 | Gaps Found |
| DOCS-11 | Phase 70 | Gaps Found |
| DOCS-12 | Phase 70 | Gaps Found |
| DOCS-13 | Phase 70 | Gaps Found |
| DOCS-14 | Phase 70 | Gaps Found |
| DOCS-15 | Phase 70 | Gaps Found |
| HYG-10 | Phase 70.1 | Complete |
| HYG-11 | Phase 70.1 | Complete |
| HYG-12 | Phase 70.1 | Complete |
| HYG-13 | Phase 70.1 | Complete |
| HYG-14 | Phase 70.1 | Complete |
| HYG-15 | Phase 70.1 | Complete |
| DOCS-16 | Phase 70.1 | Complete |
| DOCS-17 | Phase 70.1 | Complete |
| DOCS-18 | Phase 70.1 | Complete |
| CIREL-13 | Phase 70.1 | Complete |
| SHIP-11 | Phase 71 | Pending |
| SHIP-12 | Phase 71 | Pending |
| SHIP-13 | Phase 71 | Pending |
| SHIP-14 | Phase 71 | Pending |
| SHIP-15 | Phase 71 | Pending |

**Coverage:**

- v1 requirements: 102 total (92 at roadmap creation, 10 added with Phase 70.1)
- Mapped to phases: 102
- Unmapped: 0

| Phase | Requirements | Count |
|-------|--------------|-------|
| 59. Owner Decisions & Gate Repair | SEC-06, SEC-18, GATE-01, GATE-02, GATE-03, GATE-04, GATE-05, GATE-06, GATE-07, GATE-08, GATE-09 | 11 |
| 60. rmcp 3 Migration | SEC-07, SEC-08, SEC-09 | 3 |
| 61. Durable-Runtime Correctness | FIXES-04, FIXES-07, FIXES-08, FIXES-09, FIXES-10, FIXES-11, FIXES-12 | 7 |
| 62. Base-Layer Retirement | ENTITY-06, ENTITY-07, ENTITY-08 | 3 |
| 63. sqlx 0.9 & MSRV 1.94 | SEC-10, SEC-11, SEC-12 | 3 |
| 64. utoipa Trio & Advisory Register Close-Out | SEC-13, SEC-14, SEC-15, SEC-16, SEC-17, SEC-19, SEC-20 | 7 |
| 65. z.ai Full Provider | ZAI-01, ZAI-02, ZAI-03, ZAI-04, ZAI-05, ZAI-06 | 6 |
| 66. OpenAI Responses Wire | PROV-05, RESP-01, RESP-02, RESP-03, RESP-04, RESP-05, RESP-06, RESP-07, RESP-08, RESP-09, RESP-10 | 11 |
| 67. Model Registry, Pricing & Reasoning Budget | MODEL-01, MODEL-02, MODEL-03, MODEL-04, MODEL-05, REASON-08, REASON-09, REASON-10 | 8 |
| 68. Local Embeddings (PR #68) | EMBED-01, EMBED-02, EMBED-03, EMBED-04, EMBED-05, EMBED-06, EMBED-07, EMBED-08, EMBED-09, EMBED-10 | 10 |
| 69. Credential & Config Hygiene | HYG-01, HYG-02, HYG-03, HYG-04, HYG-05, HYG-06, HYG-07, HYG-08, HYG-09 | 9 |
| 70. CI Evidence & Documentation Currency | CIREL-11, CIREL-12, DOCS-09, DOCS-10, DOCS-11, DOCS-12, DOCS-13, DOCS-14, DOCS-15 | 9 |
| 70.1. Pre-release gap closure (INSERTED) | HYG-10, HYG-11, HYG-12, HYG-13, HYG-14, HYG-15, DOCS-16, DOCS-17, DOCS-18, CIREL-13 | 10 |
| 71. Crate Release | SHIP-11, SHIP-12, SHIP-13, SHIP-14, SHIP-15 | 5 |

Mapping notes:

- SEC-18 (the twelve exception rows lapsing 2026-12-31) sits in Phase 59 beside the register guard
  (GATE-06), not with the other SEC migrations: the lapse date falls inside this milestone's window,
  so leaving it to a late phase would turn the guard red for every pull request on 2027-01-01.

- SEC-19 (manual `MIGRATION.md` rows for dependency majors in public signatures) closes in Phase 64
  as a completeness check; the `MCPClient` row is written by Phase 60 and the `from_pool` row by
  Phase 63, each with the change that needs it.

- MODEL-01..05 and REASON-08..10 share Phase 67: both are about what the framework knows about a model
  before it spends money on it, and the registry checks read the rows Phases 65 and 66 seed or fail
  closed.

- Operator-gated and human-gated requirements stay inside their phases as separate tail plans, never
  as phases of their own: ZAI-05 (Phase 65) and RESP-09 (Phase 66) need live-probe keys (ADR-0061);
  EMBED-10 (Phase 68), CIREL-11 and CIREL-12 (Phase 70) and SHIP-12 (Phase 71) need a human; GATE-07
  (Phase 59) needs the maintainer's ruleset edit.

- FIXES-07 (Phase 61) is mechanism-neutral by design: reorder versus an atomic port operation is a
  discuss-phase decision, and either must pass fault injection at every write.

- SHIP-15 was added at roadmap approval (2026-12-02) to name the lockstep bump to `0.12.0` and the
  `MIGRATION.md` section 12 consumer upgrade statement; MODEL-01..05 were renamed from REG-07..11 at
  the same time, because v0.11.1 used `REG` for Register Hygiene.

- HYG-10..15, DOCS-16, DOCS-17 and CIREL-13 were added on 2026-12-31 for the inserted Phase 70.1, from its scope
  list (70.1-RESEARCH.md groups G1 to G8). HYG-12 (the `.env` trust ruling) and CIREL-13 (the bare-host walk)
  need a human. CIREL-13 asks for a result where CIREL-12 asks for a recorded walk. DOCS-18 was added the same day
  by the owner's decision to fix battalion configurations in this phase; DOCS-16 stays limited to Paladin ones.

---
*Requirements defined: 2026-12-02*
*Last updated: 2026-12-31 after planning the inserted Phase 70.1 (Phases 59-71 with 70.1; 102/102 requirements mapped)*
