---
phase: 67
slug: model-registry-pricing-reasoning-budget
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
# audit-milestone §5.5 distinguishes NOT-VALIDATED (draft) from PARTIAL (validated + nyquist_compliant: false) (#2117)
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-12-13
---

# Phase 67 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.
> Source: `67-RESEARCH.md` "## Validation Architecture".

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | `cargo test` (unit, integration, doc tests), `tokio::test`, `mockito`, `insta` snapshots, committed golden JSON, bash harnesses under `tests/scripts/` |
| **Config file** | per-crate `Cargo.toml`; no extra runner config |
| **Quick run command** | `cargo test -p paladin-llm --lib reasoning_budget::` / `cargo test -p paladin-llm --lib pricing::` / `bash tests/scripts/check-doc-models_test.sh` |
| **Full suite command** | `cargo test --workspace --features paladin-ai/web-server,paladin-ai/cli,paladin-ai/content-processing,paladin-ai/llm-all,paladin-ai/vision` plus `make check-gates` and `make test-shell-guards` (the five facade features gate Phase 67 code: `web-server` for `src/infrastructure/web`, `cli` for `src/application/cli` and the `cli` target, `content-processing` for `tests/content_ingestion_pipeline.rs`, `llm-all` for the seven non-default adapters, `vision` for `openai/vision.rs`; checked with `cargo tree` against the root `Cargo.toml`. `--all-features` is not used: it adds `live-api-tests`, `integration-tests` and `vendored-openssl`) |
| **Estimated runtime** | quick: seconds once built (about 2m14s cold for `paladin-llm --lib`); full suite: several minutes |

---

## Sampling Rate

- **After every task commit:** the task's own quick command, plus `cargo fmt --check` and `cargo clippy -p <crate> -- -D warnings`
- **After every plan wave:** the full suite command above (workspace tests with the five facade features), `make check-gates`, `make test-shell-guards`, `make api-surface`
- **Before `/gsd-verify-work`:** full suite green, `scripts/check-semver.sh` clean for each crate gaining public items, `make security`
- **Max feedback latency:** about 150 seconds (cold `paladin-llm --lib` build)

---

## Per-Task Verification Map

Task IDs are `<plan>-T<n>` and match the PLAN.md files (written 2026-12-13; revised 2026-12-13,
revision 1: plan 67-19 added, 67-03 moved to Wave 2, 67-09/67-10/67-11 split into three tasks).

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 67-01-T1 | 01 | 1 | REASON-08 | T-67-01, T-67-02, T-67-03 | explicit `max_tokens` never raised without opt-in; every raise logged (warn lines deduplicated only) and recorded; refuse before HTTP | unit (pure fn) + adapter | `cargo test -p paladin-llm --all-features --lib reasoning_budget::` and `--lib openai::adapter` | ❌ W0 (new module) | ⬜ pending |
| 67-01-T2 | 01 | 1 | REASON-08 | — | warn/ignore bodies unchanged; refuse sends nothing; raise sends the floor; suite case count 25 to 28 | conformance + golden | `cargo test -p paladin-llm --all-features --lib conformance` | ❌ W0 (policy hook) | ⬜ pending |
| 67-02-T1 | 02 | 1 | MODEL-04 | T-67-05 | no spend on an unpriced workflow node for a capped principal | unit | `cargo test -p paladin-ai --lib run::submission::` and `cargo test -p paladin-battalion --lib node_models` | ❌ W0 (enumerator) | ⬜ pending |
| 67-02-T2 | 02 | 1 | MODEL-04, MODEL-01 | T-67-05, T-67-06 | fork and schedule held to the same rule; uncapped principals unaffected; facade baseline refreshed for `Treasurer::admit_for_models` | unit + semver + api-surface | `cargo test -p paladin-ai --lib treasurer::`; `scripts/check-semver.sh --package paladin-ports`; `make api-surface` after `make api-surface-update` | ✅ extend | ⬜ pending |
| 67-19-T1/T2 | 19 | 1 | MODEL-02, MODEL-03 | T-67-41, T-67-42 | examples/ carries only seeded ids, read from `registry/seeded.rs` | scan + YAML parse + compile | seeded-list scan over examples/ prints nothing; PyYAML parses every config; `cargo check --all-features --examples` | ✅ | ⬜ pending |
| 67-03-T1 | 03 | 2 | MODEL-03 | T-67-08 | a planted retired id turns the gate red; zero seeded ids is a named failure | shell regression | script runs on the `unseeded_openai`, `zero_seeded`, `seeded_members` fixtures | ❌ W0 (fixtures) | ⬜ pending |
| 67-03-T2/T3 | 03 | 2 | MODEL-02, MODEL-03 | T-67-09 | docs/src (appendix in T2, guides and configuration in T3) carries only seeded ids; whole copyable set passes | gate | `./scripts/check-doc-models.sh` per path; then `bash tests/scripts/check-doc-models_test.sh` and `make check-doc-models` | ✅ | ⬜ pending |
| 67-04-T1..T3 | 04 | 1 | MODEL-01, MODEL-03 | T-67-11 | shipped defaults (and the `build_agent` doc-example) name a served id | unit + workspace | `cargo test --workspace --all-targets --features paladin-ai/web-server,paladin-ai/cli,paladin-ai/content-processing,paladin-ai/llm-all,paladin-ai/vision` | ✅ | ⬜ pending |
| 67-05-T1..T3 | 05 | 2 | REASON-08, MODEL-01 | T-67-14 | invalid policy, zero floor or unsatisfiable per-model floor refused at load | unit | `cargo test -p paladin-llm --all-features --lib config::` | ✅ extend | ⬜ pending |
| 67-06-T1 | 06 | 2 | MODEL-05, MODEL-04 | T-67-16, T-67-17 | one warning per model across boot and settle; boot lists workflow node models | unit | `cargo test -p paladin-llm --all-features --lib pricing::` and `cargo test -p paladin-ai --features web-server --lib run_api_wiring::` | ✅ extend | ⬜ pending |
| 67-06-T2 | 06 | 2 | MODEL-04, MODEL-05 | T-67-18 | unpriced code graph stops boot under the Treasurer; with no Treasurer, stored and code-graph workflow node models are reported (empty price table included, D-13) | unit + semver + api-surface | `cargo test -p paladin-ai --features web-server --lib run_api_wiring::`; `cargo test -p paladin-ai --lib treasurer::coverage`; `scripts/check-semver.sh --package paladin-llm`; `make api-surface` | ✅ extend | ⬜ pending |
| 67-07-T1/T2 | 07 | 2 | MODEL-01, MODEL-03 | T-67-20 | N/A (sweep) | sweep verification | `cargo test -p paladin-ai --features cli --lib cli::`, `--features cli --test cli`, `--features cli --test lib cli_integration` (each with a non-zero `-- --list` count), `--test cli_isolation` without the feature; `rg` over owned files prints nothing | ✅ | ⬜ pending |
| 67-08..67-11 | 08-11 | 2 | MODEL-01, MODEL-03 | T-67-21..T-67-25 | N/A (sweep); no test deleted (per-crate `-- --list` counts equal before and after in 67-08, 67-09, 67-10) | sweep verification | per-task `rg -c -P 'gpt-4(?![A-Za-z0-9._-])' <owned files>` prints nothing, then the owning crates' tests (67-11 Task 3 with `--features web-server,cli,content-processing`) | ✅ | ⬜ pending |
| 67-09-T3 | 09 | 2 | MODEL-01 | T-67-23 | OpenAPI contract matches; `test_is_vision_model` keeps one `gpt-3.5-turbo` assertion | golden + unit | `cargo test -p paladin-web openapi_matches_committed_baseline`; `cargo test -p paladin-llm --all-features --lib openai::vision` | ✅ regenerate | ⬜ pending |
| 67-12-T1/T2 | 12 | 3 | REASON-08 | T-67-26 | no cap invented on the Responses wire; same verdicts on every direct wire | conformance + golden | `cargo test -p paladin-llm --all-features --lib` | ✅ | ⬜ pending |
| 67-13-T1/T2 | 13 | 3 | REASON-08 | T-67-28 | per-model values survive the move into the registry; at least 7 raise cases pass (chat plus six presets) | conformance + golden | `cargo test -p paladin-llm --all-features --lib` | ✅ | ⬜ pending |
| 67-14-T1/T2 | 14 | 3 | MODEL-04, MODEL-01 | T-67-29 | create/publish returns 422 `model_unpriced`, nothing persisted; report mode with an empty table too | unit + HTTP + golden | `cargo test -p paladin-ai --lib assistant::`; `cargo test -p paladin-web` | ✅ extend | ⬜ pending |
| 67-15-T1/T2 | 15 | 4 | REASON-09, REASON-08 | T-67-32, T-67-33 | detail names effort, reasoning tokens and cap at all 12 production call sites; "not reported" when absent; hook required on all 12 implementors (`TrivialFixture` returns `None`); 11 raise goldens and 11 passing raise cases | unit per adapter family + conformance | `cargo test -p paladin-llm --all-features --lib response_guards::` then full lib | ✅ extend | ⬜ pending |
| 67-16-T1/T2 | 16 | 4 | MODEL-04, MODEL-05, MODEL-01 | T-67-34, T-67-35 | contract text matches shipped behaviour; WINDOWS row 67 consistent in JSON, table and counts | gates | `./scripts/check-migration-allowlist.sh && make check-changelogs && make check-gates && node .claude/gsd-core/bin/gsd-tools.cjs windows status` | ✅ | ⬜ pending |
| 67-17-T1/T2 | 17 | 4 | MODEL-03, MODEL-01 | T-67-36 | retired/unseeded id cannot return to non-test Rust; whole `tests/` (Rust and non-Rust) shows only documented exceptions | shell regression + scan | `bash tests/scripts/check-doc-models_test.sh`; Rust and non-Rust MODEL-01 scans list only documented exceptions | ❌ W0 (Rust fixtures) | ⬜ pending |
| 67-18-T1 | 18 | 5 | REASON-10 | T-67-39, T-67-40 | measured facts only, dated; switching-providers.md states the D-07 outcome | gates + drift | `make check-doc-config && cargo test -p paladin-ai --test config_example_roundtrip && cargo test -p paladin-llm --all-features --lib registry::switching_page_tests` | ✅ | ⬜ pending |
| 67-18-T2 | 18 | 5 | REASON-10 | T-67-38 | no vendor figure written from memory | manual (checkpoint) | human confirms each quote, URL and date read | n/a | ⬜ pending |
| 67-18-T3 | 18 | 5 | REASON-10, REASON-08, REASON-09, MODEL-03 | — | all phase gates on the final tree, feature-gated code included | full suite | `cargo test --workspace --features paladin-ai/web-server,paladin-ai/cli,paladin-ai/content-processing,paladin-ai/llm-all,paladin-ai/vision && make check-gates && make security && scripts/check-semver.sh && make api-surface` | ✅ | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `tests/scripts/fixtures/check-doc-models/<case>/` — cases for unseeded id red, seeded green, embedding and snapshot green, zero-seeded failure, and a fixture seeded-source flag (MODEL-03) — plan 67-03 Task 1; Rust cases plan 67-17 Task 1
- [ ] `crates/paladin-llm/src/reasoning_budget.rs` — module with its verdict-table tests, before any adapter edit (REASON-08) — plan 67-01 Task 1
- [ ] Conformance hook so each of the 11 fixtures can build its adapter with a policy and floor, plus goldens for the `raise` body (REASON-08) — plan 67-01 Task 2 (hook), plans 67-12/67-13 (fixtures), plan 67-15 (required method)
- [ ] `WarGraph` / `WarGraphDoc` node-model enumerator tests in `paladin-battalion` (MODEL-04) — plans 67-02 Task 1 and 67-06 Task 1
- [ ] Framework install: none

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Each vendor quote in the budgeting docs matches its source | REASON-10 (D-08) | Vendor documentation hosts are unreachable from the agent environment, and D-08 requires a human to confirm each quote | Open the cited URL, compare the quoted figure, confirm the source and the date read are printed beside it |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 150s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
