---
phase: 59
slug: owner-decisions-gate-repair
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
# audit-milestone §5.5 distinguishes NOT-VALIDATED (draft) from PARTIAL (validated + nyquist_compliant: false) (#2117)
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-12-02
---

# Phase 59 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.
> Seeded from `59-RESEARCH.md` § Validation Architecture.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | bash regression harnesses (`tests/scripts/*_test.sh`), glob-discovered by `make test-shell-guards` |
| **Config file** | none — each harness is self-contained (scratch `mktemp -d`, trap cleanup, ASSERTIONS/FAILED counters, closing no-mutation checksum) |
| **Quick run command** | `bash tests/scripts/<guard>_test.sh` |
| **Full suite command** | `make test-shell-guards && make check-gates` |
| **Estimated runtime** | ~60 seconds (`make test-shell-guards` measured at about 52 s on 2026-12-02) |

---

## Sampling Rate

- **After every task commit:** Run the touched guard's `bash tests/scripts/<guard>_test.sh` plus `make check-gates`
- **After every plan wave:** Run `make test-shell-guards && make check-gates`
- **Before `/gsd-verify-work`:** Full suite must be green; `make api-surface` unchanged; `make clean-code`
- **Max feedback latency:** 60 seconds

---

## Per-Task Verification Map

Task IDs are assigned by the planner; this table is keyed by requirement until plans exist.

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| TBD | TBD | TBD | GATE-01 | — | Guard reads §12.2 and enforces set equality with the allowlist | harness | `bash tests/scripts/check-migration-allowlist_test.sh` | ✅ (needs 11→12 rework) | ⬜ pending |
| TBD | TBD | TBD | GATE-02 | — | Missing, renamed or duplicate heading is a named failure, never an empty pass | harness | `bash tests/scripts/check-migration-allowlist_test.sh` | ✅ (add cases) | ⬜ pending |
| TBD | TBD | TBD | GATE-03 | — | Malformed `### DF-` heading and vacuous disposition fail; real log stays green | harness | `bash tests/scripts/check-findings-log_test.sh && make check-findings-log` | ✅ (add cases) | ⬜ pending |
| TBD | TBD | TBD | GATE-04 | — | `warn`, single-quoted, workspace-metadata, dotted and inline forms detected | harness | `bash tests/scripts/check-migration-allowlist_test.sh` | ✅ (add cases) | ⬜ pending |
| TBD | TBD | TBD | GATE-05 | — | Unwritable output fails the release run (use a nonexistent directory; the sandbox is uid 0) | harness | `bash tests/scripts/release-body-fit_test.sh && bash tests/scripts/finalize-release-body_test.sh && bash tests/scripts/create-or-reuse-release_test.sh` | ✅ (add cases) | ⬜ pending |
| TBD | TBD | TBD | GATE-06 | — | Patched-range and past / free-text / invalid `review_date` fail; two-version crate stays green | harness | `bash tests/scripts/check-advisory-register_test.sh` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | GATE-07 | — | Baseline read from the script; both job names run it; every ruleset context resolves to a job | harness + CI | `bash tests/scripts/check-semver_test.sh && bash tests/scripts/check-workflow-triggers_test.sh` | ✅ (rework baseline read) | ⬜ pending |
| TBD | TBD | TBD | GATE-08 | — | Planted key shape and planted whole-config log line fail; fixtures and placeholders pass; output never echoes the match | harness | `bash tests/scripts/check-key-shapes_test.sh && bash tests/scripts/check-first-log-line_test.sh` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | GATE-09 | — | Each literal class red on a planted disagreement; green at 1.88; Docker floor check | harness | `bash tests/scripts/check-version-strings_test.sh` | ✅ (add class cases) | ⬜ pending |
| TBD | TBD | TBD | SEC-06 | — | ADR-0064..0066 exist and are indexed in `PROMOTION.md` | file check | `ls .planning/decisions/006[456]-*.md && grep -c '^| 006[456]' .planning/decisions/PROMOTION.md` | ❌ (created by this phase) | ⬜ pending |
| TBD | TBD | TBD | SEC-18 | — | Every row has a plain ISO `review_date` not in the past; 23 rows mirrored across the three files | guard | `make check-advisory-register` | ✅ (after GATE-06) | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `tests/scripts/check-advisory-register_test.sh` (plus path and clock seams in `scripts/check-advisory-register.sh`) — covers GATE-06, SEC-18
- [ ] `tests/scripts/check-key-shapes_test.sh` and `tests/scripts/check-first-log-line_test.sh` (plus the guard scripts and allowlist) — cover GATE-08
- [ ] `tests/scripts/check-semver_test.sh` reads `SEMVER_BASELINE_VERSION` from the script instead of hard-coding `BASELINE="0.11.0"` — covers GATE-07
- Framework install: none.

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Required context swapped from `Semver Checks (vs v0.11.0)` to `Semver Checks` in the live ruleset | GATE-07 | Only the maintainer can edit the ruleset (D-18 step 2) | After PR 1 merges and the `Semver Checks` job is green on the merge commit, the maintainer edits the ruleset; read back with `gh api repos/<owner>/<repo>/rulesets/20868126` and confirm the new context is present and the old one is gone |
| First `Semver Checks` run against published `0.11.1` is green | GATE-07 | `cargo-semver-checks` is not installed locally; CI is the measurement | Inspect the `Semver Checks` job on the PR 1 head and on its merge commit |
| `make security` (`cargo audit`, `cargo deny`) green after the register edits | SEC-18 | Tools not installed in the planning sandbox | Run `make security` where the tools exist, or read the CI `Security Audit` and `License & Dependency Policy` jobs |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 60s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
