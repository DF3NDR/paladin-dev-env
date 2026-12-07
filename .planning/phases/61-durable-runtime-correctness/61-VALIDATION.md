---
phase: 61
slug: durable-runtime-correctness
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
# audit-milestone §5.5 distinguishes NOT-VALIDATED (draft) from PARTIAL (validated + nyquist_compliant: false) (#2117)
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-12-04
---

# Phase 61 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.
> Seeded from `61-RESEARCH.md` § "Validation Architecture".

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust `cargo test` (libtest), `tokio::test`, `libtest-mimic` for evals, `insta` snapshots; coverage via `cargo llvm-cov` (floor 82%) |
| **Config file** | workspace `Cargo.toml`; `crates/paladin-eval/tests/schema_golden.rs` for the eval schema golden |
| **Quick run command** | `cargo test --offline -p paladin-ai --lib --features web-server -- application::services::run::` |
| **Full suite command** | `cargo test --offline -p paladin-ai --lib --features web-server -- --skip build_run_api_persists`, plus `cargo test --offline --workspace` before the phase gate |
| **Estimated runtime** | ~5 seconds quick (276 tests), ~22 seconds full facade binary (1,536 tests) on a built binary |

---

## Sampling Rate

- **After every task commit:** Run the crate-scoped quick command for the touched crate
- **After every plan wave:** Run the facade full-binary command, `cargo test --offline -p paladin-storage --lib`, `cargo test --offline -p paladin-eval`, `./scripts/check-migration-allowlist.sh`, `make api-surface`, `cargo clippy -- -D warnings`, `cargo fmt --check`
- **Before `/gsd-verify-work`:** Full suite green, then the 20-run loop and the stress variant on the final tree, `make security`, and the Postgres contract clauses on a live server (CI or a local cluster)
- **Max feedback latency:** 30 seconds

---

## Per-Task Verification Map

*Filled in by the planner (2026-12-04). Task IDs are `<plan>-T<n>`. Note: `paladin-storage` has no
default features, so every storage command passes `--features sqlite,postgres`; the treasury CLI
tests exist only in the `cli`-feature lib binary, not the `web-server` one.*

*Revised 2026-12-07 after plan-checker iteration 1: rows 61-09-T1 to 61-09-T3 added for
gap-closure plan 61-09 (wave 4), the 61-08 rows moved to wave 5, and Loop B's feature set changed
to `cli,llm-deepseek` because the `cli`-only lib test binary does not compile under
`-p paladin-ai` (61-03-SUMMARY deviation 1).*

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 61-01-T1 | 01 | 1 | FIXES-07 | T-61-01, T-61-02, T-61-04 | Atomic terminal write on all three adapters (seven clauses, red first); every value bound with `push_bind`; 12.2 row, allowlist entry and crate-wide allow in the same commit | contract + gate | `cargo test --offline -p paladin-storage --features sqlite,postgres --lib run:: && ./scripts/check-migration-allowlist.sh` | ❌ W0 (clauses written first in this task) | ⬜ pending |
| 61-01-T2 | 01 | 1 | FIXES-07 | T-61-05 | Legacy terminal row with no outcome reads and serialises without a crash; Postgres clauses on a live server (or handed to CI) | unit + contract | `cargo test --offline -p paladin-web --lib run_response_for_a_legacy_terminal_row_without_an_outcome_serialises` | ❌ W0 | ⬜ pending |
| 61-02-T1 | 02 | 1 | FIXES-12 | T-61-06 | 19-digit unquoted price refused at load with a quote-it message | integration | `cargo test --offline -p paladin-ai --test config_example_roundtrip` | ✅ (extend) | ⬜ pending |
| 61-02-T2 | 02 | 1 | FIXES-12 | T-61-06, T-61-07 | All seven money fields; 15/16-digit boundary; quoted path byte-identical; credible values unchanged | unit + integration | `cargo test --offline -p paladin-ai --lib config::treasurer && cargo test --offline -p paladin-ai --test config_example_roundtrip` | ✅ (extend) | ⬜ pending |
| 61-03-T1 | 03 | 1 | FIXES-10 | T-61-10 | `local_cancel_signals_token` gated, no polling sleep, no wall-clock bound | unit | `cargo test --offline -p paladin-ai --lib --features web-server -- application::services::run::cancel_tests` | ✅ (edit) | ⬜ pending |
| 61-03-T2 | 03 | 1 | FIXES-10 | T-61-10 | `cross_instance_cancel_probe` gated at superstep 2, debounce invariant kept, no wall-clock bound | unit | `cargo test --offline -p paladin-ai --lib --features web-server -- application::services::run::cancel_tests` | ✅ (edit) | ⬜ pending |
| 61-03-T3 | 03 | 1 | FIXES-11 | T-61-10, T-61-11 | Explicit window after the last settlement; `Settled` asserted; table printed on failure; lagging-clock test | unit | `cargo test --offline -p paladin-ai --lib --no-default-features --features cli -- application::cli::commands::treasury` | ✅ (edit) | ⬜ pending |
| 61-04-T1 | 04 | 2 | FIXES-07 | T-61-13, T-61-15 | CR-01 regression and the agent completion N-by-mode matrix (D-18 a/b/c) | unit | `cargo test --offline -p paladin-ai --lib --features web-server -- application::services::run::` | ❌ W0 (fault harness) | ⬜ pending |
| 61-04-T2 | 04 | 2 | FIXES-07 | T-61-13, T-61-14 | Every terminal site atomic; G14/PLAT-09 by atomicity; redaction before the write | unit | `cargo test --offline -p paladin-ai --lib --features web-server -- application::services::run::` | ✅ (rewrite) | ⬜ pending |
| 61-05-T1 | 05 | 2 | FIXES-08 | T-61-17, T-61-19, T-61-20 | Drop at every poll of submit never gives back a committed run's admission; guard gives back and logs | unit | `cargo test --offline -p paladin-ai --lib --features web-server -- application::services::run::submission` | ❌ W0 (yield shims, settle semaphore) | ⬜ pending |
| 61-05-T2 | 05 | 2 | FIXES-08 | T-61-18, T-61-21 | fork and no-Treasurer drop loops; row exists iff enqueued; residual docs | unit | `cargo test --offline -p paladin-ai --lib --features web-server -- application::services::run::submission` | ❌ W0 | ⬜ pending |
| 61-06-T1 | 06 | 2 | FIXES-04 | T-61-22, T-61-23 | `run_status: cancelled` deserialises and evaluates; golden refreshed; 12.2 row, allowlist and allow in one commit | unit + golden + gate | `cargo test --offline -p paladin-eval && ./scripts/check-migration-allowlist.sh` | ✅ (edit) | ⬜ pending |
| 61-06-T2 | 06 | 2 | FIXES-04 | — | Guide and CHANGELOG describe `cancelled` | doc grep | `grep -c 'cancelled' docs/src/user-guides/eval-harness.md` | ✅ (edit) | ⬜ pending |
| 61-07-T1 | 07 | 3 | FIXES-07 | T-61-24, T-61-25 | Graph completion matrix; no SettlementKey settled twice | unit | `cargo test --offline -p paladin-ai --lib --features web-server -- fault_matrix` | ❌ W0 | ⬜ pending |
| 61-07-T2 | 07 | 3 | FIXES-07 | T-61-24 | Every graph route incl. the resume clear write | unit | `cargo test --offline -p paladin-ai --lib --features web-server -- fault_matrix` | ❌ W0 | ⬜ pending |
| 61-07-T3 | 07 | 3 | FIXES-07 | T-61-24 | Every agent route incl. a failed ack | unit | `cargo test --offline -p paladin-ai --lib --features web-server -- application::services::run::` | ❌ W0 | ⬜ pending |
| 61-09-T1 | 09 | 4 | FIXES-07 | T-61-31, T-61-32, T-61-33, T-61-34, T-61-37, T-61-38 | A redelivered parked run restates its park in both fault modes and can still be answered; one `awaiting_input` delivery per fault cell and two for a twice-delivered message (D-20); a first dispatch on an already parked thread is still refused (D-21); the claim match is unchanged (D-22) | unit | `cargo test --offline -p paladin-ai --lib --features web-server -- fault_matrix::graph_awaiting_input`, then the same command with the filter `first_dispatch_on_a_thread_already_parked_is_still_refused` | ✅ (extend) | ⬜ pending |
| 61-09-T2 | 09 | 4 | FIXES-07 | T-61-31, T-61-32, T-61-33, T-61-35, T-61-36 | Answers the latest Waypoint shows were consumed are not delivered again: the clear-write cell completes, a resume into a second park holds every cell, no defect is pinned; no retry loop; no answer value logged | unit | `cargo test --offline -p paladin-ai --lib --features web-server -- fault_matrix` | ✅ (extend) | ⬜ pending |
| 61-09-T3 | 09 | 4 | FIXES-07 | T-61-33 | WINDOWS entries 109 and 110 closed through the ledger tool, with the closing evidence in the SUMMARY | gate | `node .claude/gsd-core/bin/gsd-tools.cjs windows status` (entries 109 and 110 read `fixed`) and `grep -c '^open_count: 0$' .planning/WINDOWS.md` | ✅ (edit) | ⬜ pending |
| 61-08-T1 | 08 | 5 | FIXES-09 | T-61-26, T-61-27 | ADR-0058 (g) note with the bound and the non-deterministic case; Rust files change by comments only | review gate | comment-only diff (per file style) plus `cargo doc --offline -p paladin-storage --features redis-cache --no-deps` | n/a | ⬜ pending |
| 61-08-T2 | 08 | 5 | FIXES-07, FIXES-08, FIXES-12 | T-61-26 | MIGRATION 12.1/12.5/12.8 and root CHANGELOG entries, plus the paladin-ports and paladin-storage CHANGELOG entries for `transition_with_outcome` (moved from 61-01); register gate still green | gate | `./scripts/check-migration-allowlist.sh && grep -c 'transition_with_outcome' crates/paladin-ports/CHANGELOG.md crates/paladin-storage/CHANGELOG.md && make check-changelogs` | ✅ (edit) | ⬜ pending |
| 61-08-T3 | 08 | 5 | FIXES-10, FIXES-11 | T-61-28, T-61-29 | 20 + 20 full-binary runs on the final tree; 800-run cancel stress; phase gate incl. `make security`; explicit "CI-only items" list (Semver Checks, Postgres Storage unless proven locally, coverage, Build & Test (cli)) | flake proof + gate | Loop A (`--features web-server`), Loop B (`--no-default-features --features cli,llm-deepseek`), stress, `make security` | n/a | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] New contract clauses and three wrappers in `crates/paladin-storage/src/run/contract_tests.rs` plus the `in_memory.rs`, `sqlite.rs`, `postgres.rs` test modules — FIXES-07
- [ ] Two-mode (fail-before-apply, fail-after-apply) fault repository and a zero-delay requeue queue double in `src/application/services/run/worker_tests.rs` — FIXES-07
- [ ] Yield-shim doubles and a settle notification on the recording Treasurer in the `submission.rs` tests — FIXES-08
- [ ] Gated node with entered/release signals in `src/application/services/run/cancel_tests.rs` — FIXES-10
- [ ] Refusal tests in `tests/config_example_roundtrip.rs` using a non-panicking load — FIXES-12

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| ADR-0058 (g) note states the bound and the non-deterministic-node consequence honestly | FIXES-09 | Wording judgement, no code change (D-10, D-11) | Read the note against D-11 and research R1 |
| Semver gate accepts the deliberate breaks | FIXES-04, FIXES-07 | `cargo-semver-checks` is not installed locally | Check the CI `Semver Checks` job on the pushed branch |
| Postgres contract clauses actually ran | FIXES-07 | They skip silently without a live server | Run against a local PostgreSQL 16 cluster or confirm the CI `Postgres Storage` job |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 30s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
