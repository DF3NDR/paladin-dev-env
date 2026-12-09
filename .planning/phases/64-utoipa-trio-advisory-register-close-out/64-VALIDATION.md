---
phase: 64
slug: utoipa-trio-advisory-register-close-out
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
# audit-milestone §5.5 distinguishes NOT-VALIDATED (draft) from PARTIAL (validated + nyquist_compliant: false) (#2117)
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-12-08
---

# Phase 64 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.
> Seeded from `64-RESEARCH.md` § Validation Architecture.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust libtest via `cargo test` (tokio `#[tokio::test]`), plus bash and python guards under `tests/scripts/*_test.sh` and `scripts/check-*.sh` |
| **Config file** | none per crate; coverage floor 82% workspace lines (`cargo llvm-cov --fail-under-lines`, ADR-0006); `deny.toml`, `.cargo/audit.toml` |
| **Quick run command** | `cargo test -p paladin-web --lib openapi && cargo test -p paladin-web --test openapi_golden_v0_9 && ./scripts/check-advisory-register.sh` |
| **Full suite command** | `cargo test`, `cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `make api-surface`, `make security`, `bash tests/scripts/check-advisory-register_test.sh`, `make check-workflow-suppressions` |
| **Estimated runtime** | quick run: under 120 seconds warm; `cargo check --locked --workspace --all-targets` measured at ~1m26s warm on the trial lock |

---

## Sampling Rate

- **After every task commit:** Run the quick run command plus `cargo check -p paladin-web -p paladin-storage --all-targets`
- **After every plan wave:** Run `cargo test -p paladin-web`, `cargo test -p paladin-storage --lib` (confirm the feature set in the plan), `./scripts/check-advisory-register.sh`, `bash tests/scripts/check-advisory-register_test.sh`, `make check-workflow-suppressions`, `cargo deny check bans`
- **Before `/gsd-verify-work`:** `cargo check --locked --workspace --all-targets`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo fmt --check`, `make api-surface`, `make security` must be green, then the close-out evidence is taken on the final lock
- **Max feedback latency:** 120 seconds

---

## Per-Task Verification Map

Task IDs are assigned by the planner; the requirement-level map below is the contract each task row must trace to. Where this table and a PLAN.md differ, the PLAN.md command is the one to run.

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 64-02-T3 | 64-02 | 1 | SEC-13 | T-64-05 | Regenerated spec equals the committed baseline | unit | `cargo test -p paladin-web --lib openapi_matches_committed_baseline` | ✅ | ⬜ pending |
| 64-02-T3 | 64-02 | 1 | SEC-13 | T-64-06 | Frozen v0.9 golden unchanged and passing | integration + git | `cargo test -p paladin-web --test openapi_golden_v0_9` and `git diff --exit-code BASE_SHA D05_SHA -- crates/paladin-web/tests/fixtures/openapi-v0.9.0.json` | ✅ | ⬜ pending |
| 64-02-T1 | 64-02 | 1 | SEC-13 (D-04) | T-64-05 | Every hunk is reorder-only by proof, or a wire-visible hunk stops the plan (D-02, 64-02-T2) | one-off script | `python3 -I .planning/phases/64-utoipa-trio-advisory-register-close-out/64-compare-spec.py <before> crates/paladin-web/openapi.json` prints `equal ignoring oneOf/anyOf order: True` | ❌ W0 (64-02-T1 creates) | ⬜ pending |
| 64-02-T1 | 64-02 | 1 | SEC-13 (D-03) | T-64-05 | `64-SPEC-DIFF.md` has one row per hunk with class, reason and before/after hashes | doc check | `grep -cE '^\| [0-9]+ \|' 64-SPEC-DIFF.md` equals the recorded `@@` count | ❌ W0 (64-02-T1 creates) | ⬜ pending |
| 64-02-T1 | 64-02 | 1 | SEC-13 | T-64-04 | Trio on the expected versions; clippy clean | command | `cargo tree --locked -i utoipa` (and `utoipa-axum`, `utoipa-swagger-ui`); `cargo clippy -p paladin-web --all-targets -- -D warnings` | ✅ | ⬜ pending |
| 64-02-T3 | 64-02 | 1 | SEC-14 | — | Locked `zip` >= 9.0.5, one version | command | `grep -A1 '^name = "zip"$' Cargo.lock` | ✅ | ⬜ pending |
| 64-02-T3 | 64-02 | 1 | SEC-14 (D-05) | T-64-07 | Six `zip` rows gone from all three mirrored files in the lock-moving commit; guard green | script | `./scripts/check-advisory-register.sh`; zero matches for the six ids in each file | ✅ | ⬜ pending |
| 64-02-T3 | 64-02 | 1 | SEC-14 | T-64-07 | Guard red on the left-behind rows | negative run | `./scripts/check-advisory-register.sh` before deletion yields six `CLAUSE4_PATCHED` (64-NEGATIVE-RUNS.md Run (b)) | ✅ | ⬜ pending |
| 64-07-T1 | 64-07 | 5 | SEC-15 | — | `chrono` row carries three triggers and a dated review, mirrored in `deny.toml` | script + grep | guard green; `RUSTSEC-2026-0543` present in the `deny.toml` ignore list; quoted in 64-CLOSEOUT.md | ✅ | ⬜ pending |
| 64-01-T1, 64-01-T2 | 64-01 | 1 | SEC-16 (D-07) | T-64-01 | DST behaviour pinned on `croner` 2.2 before any dependency moves; existing 11 tests unchanged | unit | `cargo test -p paladin-storage --lib cron::` | ❌ W0 (64-01 creates) | ⬜ pending |
| 64-05-T1 | 64-05 | 3 | SEC-16 (D-09) | T-64-19 | Spike verdict recorded: newest `croner`, issue #70 state, open-issue scan | evidence | `grep -cE '^D-09 verdict: (PASS\|FAIL)' 64-SPIKE.md` | ❌ W0 (64-05-T1 creates) | ⬜ pending |
| 64-05-T2 | 64-05 | 3 | SEC-16 (D-11, fallback) | T-64-17 | RUSTSEC-2026-0555 row is a long-term governed exception with a stale-tzdata note, mirrored | script | guard green; the row contains `tzdata`, `5.0.2` and `review_date = "2027-06-30"` | ❌ W0 | ⬜ pending |
| 64-05-T2/T4 | 64-05 | 3 | SEC-16 (spike taken) | T-64-16 | `chrono-tz` not in the lock; bans pass | command | `grep -c '^name = "chrono-tz"$' Cargo.lock` = 0; `cargo deny check bans` | n/a | ⬜ pending |
| 64-04-T1 | 64-04 | 2 | SEC-17 (D-12) | T-64-12 | No unsound warning remains | command | `cargo audit -n` shows no unsound warning | ✅ | ⬜ pending |
| 64-04-T2 | 64-04 | 2 | SEC-17 (D-13) | T-64-13 | Unsound gate red on the pre-bump lock, then green | negative run | 64-NEGATIVE-RUNS.md Runs (c), (d), (e) | ❌ W0 (64-04-T2 creates) | ⬜ pending |
| 64-04-T2 | 64-04 | 2 | SEC-17 | T-64-14 | Workflow suppression guard still green | script | `make check-workflow-suppressions` | ✅ | ⬜ pending |
| 64-03-T1..T3, 64-04-T3 | 64-03, 64-04 | 1, 2 | SEC-17 (D-14, D-16) | T-64-09, T-64-15 | Each OSV alert 23-25 mapped with a source, then fixed or governed | evidence + script | 64-OSV-ALERTS.md verdict and Disposition column; guard and `make security` green | ❌ W0 (64-03 creates) | ⬜ pending |
| 64-06-T1, 64-06-T3 | 64-06 | 4 | SEC-19 (D-17) | T-64-20 | Four known cases each have a `MIGRATION.md` line; fresh multi-line sweep found no other | doc check | D-17 table in 64-CLOSEOUT.md; `make check-migration-allowlist` | partly | ⬜ pending |
| 64-07-T1 | 64-07 | 5 | SEC-20 (D-18) | T-64-23, T-64-25 | `make security` and the guard green on FINAL_SHA; per-row disposition of the seven ids with commits; no red intermediate commit | command + doc | `make security`; `./scripts/check-advisory-register.sh`; D-18 and intermediate-commit tables | ✅ (commands) | ⬜ pending |
| 64-07-T2, T3 | 64-07 | 5 | SEC-17 (D-15) | T-64-24 | Owner confirms alerts 23-25 closed or dismissed | human-verify | owner reply recorded in 64-CLOSEOUT.md | manual | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] DST pin tests in `crates/paladin-storage/src/cron.rs` asserting today's behaviour, quirks included (instants in `64-RESEARCH.md` § Validation Architecture)
- [ ] `64-SPEC-DIFF.md` and a copy of the D-04 comparison script in the phase directory (not under `scripts/`)
- [ ] `64-NEGATIVE-RUNS.md` for the unsound-gate red run (pattern: `63-NEGATIVE-RUNS.md`)
- [ ] A D-17 completeness table and a D-18 per-row disposition table in a close-out evidence file (pattern: `63-CI-EVIDENCE.md`)
- [ ] Framework install: none

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| OSV alerts 23-25 confirmed closed or dismissed | SEC-17 (D-15) | The agent token cannot read code-scanning alerts (HTTP 403) | Owner works the checklist of alert numbers in the GitHub UI; confirmation is recorded in the phase evidence |
| Crate behind alert 23 (GHSA-7gcf-g7xr-8hxj) identified | SEC-17 (D-14) | `osv-scanner` is not installed and `api.osv.dev` is refused by the sandbox proxy; the id is not in the RustSec database | Run `osv-scanner --lockfile Cargo.lock` on a networked machine, or read the package off alert 23 in the GitHub UI |
| CI Python client generation accepts the regenerated spec | SEC-13 | Docker was not exercised in research | Watch the `openapi-generator-cli` CI job on the D-05 commit |
| Unsound gate red on a planted case | SEC-17 (D-13) | Scratch-tree evidence, restored afterwards | Run the gate against a copy of the pre-bump lock; expect three denied unsound warnings |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 120s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
