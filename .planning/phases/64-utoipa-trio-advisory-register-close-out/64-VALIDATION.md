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
| TBD | TBD | TBD | SEC-13 | — | Regenerated spec equals the committed baseline | unit | `cargo test -p paladin-web --lib openapi_matches_committed_baseline` | ✅ | ⬜ pending |
| TBD | TBD | TBD | SEC-13 | — | Frozen v0.9 golden unchanged and passing | integration + git | `cargo test -p paladin-web --test openapi_golden_v0_9` and `git diff --exit-code <base> -- crates/paladin-web/tests/fixtures/openapi-v0.9.0.json` | ✅ | ⬜ pending |
| TBD | TBD | TBD | SEC-13 (D-04) | — | Every hunk is reorder-only by proof, or a wire-visible hunk stops the plan (D-02) | one-off script | order-insensitive comparison script in the phase directory prints `equal ignoring oneOf/anyOf order: True` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | SEC-13 (D-03) | — | `64-SPEC-DIFF.md` has one row per hunk with class, reason and before/after hashes | doc check | row count equals the hunk count of the measured diff | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | SEC-13 | — | Trio on the expected versions; no Rust edits; clippy clean | command | `cargo tree --locked -i utoipa@6.0.0` (and `utoipa-axum`, `utoipa-swagger-ui`); `cargo clippy -p paladin-web --all-targets -- -D warnings` | ✅ | ⬜ pending |
| TBD | TBD | TBD | SEC-14 | — | Locked `zip` >= 9.0.5 | command | `cargo tree --locked --workspace --all-features -e normal,build,dev -i zip` | ✅ | ⬜ pending |
| TBD | TBD | TBD | SEC-14 (D-05) | — | Six `zip` rows gone from all three mirrored files in the lock-moving commit; guard green | script | `./scripts/check-advisory-register.sh`; zero matches for the six ids in each file | ✅ | ⬜ pending |
| TBD | TBD | TBD | SEC-14 | — | Guard still red on a planted stale row | negative run | scratch copy or `ADVISORY_REGISTER_ROOT` seam yields `CLAUSE4_PATCHED` | ✅ | ⬜ pending |
| TBD | TBD | TBD | SEC-15 | — | `chrono` row carries three triggers and a dated review, mirrored in `deny.toml` | script + grep | guard green; `RUSTSEC-2026-0543` present in the `deny.toml` ignore list | ✅ | ⬜ pending |
| TBD | TBD | TBD | SEC-16 (D-07) | — | DST behaviour pinned on `croner` 2.2 before any dependency moves; existing 11 tests unchanged | unit | `cargo test -p paladin-storage --lib cron::` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | SEC-16 (D-09) | — | Spike verdict recorded: locked `croner` version and open-issue check | evidence | plan summary names the issue state and `croner` latest version with date | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | SEC-16 (D-11, fallback) | — | RUSTSEC-2026-0555 row is a long-term governed exception with a stale-tzdata note, mirrored | script | guard green; grep the row for the tzdata note | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | SEC-16 (spike taken) | — | `chrono-tz` not in the lock; bans pass | command | `cargo tree -i chrono-tz` does not match; `cargo deny check bans` | n/a | ⬜ pending |
| TBD | TBD | TBD | SEC-17 (D-12) | — | No unsound warning remains | command | `cargo audit -n` shows no `Warning: unsound` | ✅ | ⬜ pending |
| TBD | TBD | TBD | SEC-17 (D-13) | — | Unsound gate red on a planted case, then green | negative run | recorded in `64-NEGATIVE-RUNS.md` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | SEC-17 | — | Workflow suppression guard still green | script | `make check-workflow-suppressions` | ✅ | ⬜ pending |
| TBD | TBD | TBD | SEC-19 (D-17) | — | Four known cases each have a `MIGRATION.md` line; fresh sweep found no other | doc check | D-17 table; grep `MIGRATION.md` for each case; `make check-migration-allowlist` | partly | ⬜ pending |
| TBD | TBD | TBD | SEC-20 (D-18) | — | `make security` and the guard green; per-row disposition of the seven ids with commits | command + doc | `make security`; `./scripts/check-advisory-register.sh`; D-18 table | ✅ (commands) | ⬜ pending |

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
