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
| **Full suite command** | `cargo test --workspace` plus `make check-gates` and `make test-shell-guards` |
| **Estimated runtime** | quick: seconds once built (about 2m14s cold for `paladin-llm --lib`); full suite: several minutes |

---

## Sampling Rate

- **After every task commit:** the task's own quick command, plus `cargo fmt --check` and `cargo clippy -p <crate> -- -D warnings`
- **After every plan wave:** `cargo test --workspace`, `make check-gates`, `make test-shell-guards`, `make api-surface`
- **Before `/gsd-verify-work`:** full suite green, `scripts/check-semver.sh` clean for each crate gaining public items, `make security`
- **Max feedback latency:** about 150 seconds (cold `paladin-llm --lib` build)

---

## Per-Task Verification Map

Task IDs are `<plan>-T<n>` and match the PLAN.md files (written 2026-12-13).

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 67-01-T1 | 01 | 1 | REASON-08 | T-67-01, T-67-02 | explicit `max_tokens` never raised without opt-in; raise logged and recorded; refuse before HTTP | unit (pure fn) + adapter | `cargo test -p paladin-llm --all-features --lib reasoning_budget::` and `--lib openai::adapter` | ❌ W0 (new module) | ⬜ pending |
| 67-01-T2 | 01 | 1 | REASON-08 | — | warn/ignore bodies unchanged; refuse sends nothing; raise sends the floor | conformance + golden | `cargo test -p paladin-llm --all-features --lib conformance` | ❌ W0 (policy hook) | ⬜ pending |
| 67-02-T1 | 02 | 1 | MODEL-04 | T-67-05 | no spend on an unpriced workflow node for a capped principal | unit | `cargo test -p paladin-ai --lib run::submission::` and `cargo test -p paladin-battalion --lib node_models` | ❌ W0 (enumerator) | ⬜ pending |
| 67-02-T2 | 02 | 1 | MODEL-04, MODEL-01 | T-67-05, T-67-06 | fork and schedule held to the same rule; uncapped principals unaffected | unit + semver | `cargo test -p paladin-ai --lib treasurer::`; `scripts/check-semver.sh --package paladin-ports` | ✅ extend | ⬜ pending |
| 67-03-T1 | 03 | 1 | MODEL-03 | T-67-08 | a planted retired id turns the gate red; zero seeded ids is a named failure | shell regression | script runs on the `unseeded_openai`, `zero_seeded`, `seeded_members` fixtures | ❌ W0 (fixtures) | ⬜ pending |
| 67-03-T2/T3 | 03 | 1 | MODEL-02, MODEL-03 | T-67-09 | copyable material carries only seeded ids | gate | `bash tests/scripts/check-doc-models_test.sh` and `make check-doc-models` | ✅ | ⬜ pending |
| 67-04-T1..T3 | 04 | 1 | MODEL-01, MODEL-03 | T-67-11 | shipped defaults name a served id | unit + workspace | `cargo test --workspace --all-targets` | ✅ | ⬜ pending |
| 67-05-T1..T3 | 05 | 2 | REASON-08, MODEL-01 | T-67-14 | invalid policy, zero floor or unsatisfiable per-model floor refused at load | unit | `cargo test -p paladin-llm --all-features --lib config::` | ✅ extend | ⬜ pending |
| 67-06-T1 | 06 | 2 | MODEL-05, MODEL-04 | T-67-16, T-67-17 | one warning per model across boot and settle; boot lists workflow node models | unit | `cargo test -p paladin-llm --all-features --lib pricing::` and `cargo test -p paladin-ai --features web-server --lib run_api_wiring::` | ✅ extend | ⬜ pending |
| 67-06-T2 | 06 | 2 | MODEL-04, MODEL-05 | T-67-18 | unpriced code graph stops boot under the Treasurer | unit + semver + api-surface | `cargo test -p paladin-ai --features web-server --lib run_api_wiring::`; `scripts/check-semver.sh --package paladin-llm`; `make api-surface` | ✅ extend | ⬜ pending |
| 67-07..67-11 | 07-11 | 2 | MODEL-01, MODEL-03 | T-67-20..T-67-25 | N/A (sweep) | sweep verification | per-plan `rg -c -P 'gpt-4(?![A-Za-z0-9._-])' <owned files>` prints nothing, then the owning crates' tests | ✅ | ⬜ pending |
| 67-09-T2 | 09 | 2 | MODEL-01 | T-67-23 | OpenAPI contract matches | golden | `cargo test -p paladin-web openapi_matches_committed_baseline` | ✅ regenerate | ⬜ pending |
| 67-12-T1/T2 | 12 | 3 | REASON-08 | T-67-26 | no cap invented on the Responses wire; same verdicts on every direct wire | conformance + golden | `cargo test -p paladin-llm --all-features --lib` | ✅ | ⬜ pending |
| 67-13-T1/T2 | 13 | 3 | REASON-08 | T-67-28 | per-model values survive the move into the registry | conformance + golden | `cargo test -p paladin-llm --all-features --lib` | ✅ | ⬜ pending |
| 67-14-T1/T2 | 14 | 3 | MODEL-04, MODEL-01 | T-67-29 | create/publish returns 422 `model_unpriced`, nothing persisted | unit + HTTP + golden | `cargo test -p paladin-ai --lib assistant::`; `cargo test -p paladin-web` | ✅ extend | ⬜ pending |
| 67-15-T1/T2 | 15 | 4 | REASON-09, REASON-08 | T-67-32, T-67-33 | detail names effort, reasoning tokens and cap; "not reported" when absent | unit per adapter family | `cargo test -p paladin-llm --all-features --lib response_guards::` then full lib | ✅ extend | ⬜ pending |
| 67-16-T1/T2 | 16 | 4 | MODEL-04, MODEL-05, MODEL-01 | T-67-34, T-67-35 | contract text matches shipped behaviour | gates | `./scripts/check-migration-allowlist.sh && make check-changelogs && make check-gates` | ✅ | ⬜ pending |
| 67-17-T1/T2 | 17 | 4 | MODEL-03, MODEL-01 | T-67-36 | retired/unseeded id cannot return to non-test Rust | shell regression + scan | `bash tests/scripts/check-doc-models_test.sh`; MODEL-01 scan lists only documented exceptions | ❌ W0 (Rust fixtures) | ⬜ pending |
| 67-18-T1 | 18 | 5 | REASON-10 | T-67-39, T-67-40 | measured facts only, dated | gates | `make check-doc-config && cargo test -p paladin-ai --test config_example_roundtrip` | ✅ | ⬜ pending |
| 67-18-T2 | 18 | 5 | REASON-10 | T-67-38 | no vendor figure written from memory | manual (checkpoint) | human confirms each quote, URL and date read | n/a | ⬜ pending |
| 67-18-T3 | 18 | 5 | REASON-10, REASON-08, REASON-09, MODEL-03 | — | all phase gates on the final tree | full suite | `cargo test --workspace && make check-gates && make security && scripts/check-semver.sh && make api-surface` | ✅ | ⬜ pending |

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
