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

*Task IDs are filled in by the planner; the rows below are the requirement-level map from research.*

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| TBD | TBD | TBD | FIXES-07 | — | Atomic terminal write: no partial terminal row on any adapter | contract | `cargo test --offline -p paladin-storage --lib run::` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | FIXES-07 | — | Fault matrix over every terminal route and write | unit | `cargo test --offline -p paladin-ai --lib --features web-server -- application::services::run::worker_tests` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | FIXES-07 | — | Legacy terminal row with no outcome reads without a crash | unit | `cargo test --offline -p paladin-storage --lib run::` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | FIXES-08 | — | Drop at every poll never abandons an admission whose row exists | unit | `cargo test --offline -p paladin-ai --lib --features web-server -- application::services::run::submission::tests` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | FIXES-09 | — | ADR-0058 (g) note present; Rust files change by comments only | review gate | `git diff` comment-only check plus `cargo doc -p paladin-storage --features redis-cache --no-deps` | n/a | ⬜ pending |
| TBD | TBD | TBD | FIXES-10 | — | Cancel tests gated, no wall-clock bound | flake proof | 20-run full-binary loop plus stress variant | ✅ (edit) | ⬜ pending |
| TBD | TBD | TBD | FIXES-11 | — | Treasury spend test deterministic | flake proof | 20-run full-binary loop | ✅ (edit) | ⬜ pending |
| TBD | TBD | TBD | FIXES-12 | — | Lossy unquoted money value refused at load; quoted path byte-identical | integration + unit | `cargo test --offline -p paladin-ai --test config_example_roundtrip` | ✅ (extend) | ⬜ pending |
| TBD | TBD | TBD | FIXES-04 | — | `run_status: cancelled` deserializes and evaluates; golden refreshed | unit + golden | `cargo test --offline -p paladin-eval` | ✅ (edit) | ⬜ pending |
| TBD | TBD | TBD | FIXES-04, FIXES-07 | — | 12.2 rows and allowlist entries reconcile | gate | `./scripts/check-migration-allowlist.sh` | ✅ (edit) | ⬜ pending |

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
