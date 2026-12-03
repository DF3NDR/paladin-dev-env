---
phase: 59-owner-decisions-gate-repair
plan: 12
subsystem: ci
tags: [github-rulesets, ci, semver, cargo-semver-checks, gate, GATE-07, adr-0044]
requires:
  - phase: 59-owner-decisions-gate-repair
    provides: "59-07 (version-free `Semver Checks` job added beside the old one) and 59-11 (maintainer swap and post-swap ruleset read-back in 59-CI-EVIDENCE.md)"
provides:
  - "ci.yml with a single semver job, `semver-checks`, display name `Semver Checks`"
  - "protect-main-branch.json naming `Semver Checks`, 46 contexts, matching the live ruleset 20868126"
  - "Four docs, the Makefile comment and the check-semver.sh header naming the version-free context"
  - "ADR-0044 amendment: a baseline re-pin (SHIP-14 included) is a one-line SEMVER_BASELINE_VERSION edit with no ruleset change (D-17)"
affects: [SHIP-14]
tech-stack:
  added: []
  patterns:
    - "Add-beside, maintainer swap, delete-old bridge for a required status-check rename, closed by one commit that deletes the job and updates the committed ruleset record"
key-files:
  created: []
  modified:
    - .github/workflows/ci.yml
    - .github/rulesets/protect-main-branch.json
    - Makefile
    - scripts/check-semver.sh
    - docs/src/appendix/branch-protection.md
    - docs/src/appendix/release-checklist.md
    - docs/src/appendix/release-automation.md
    - docs/src/deployment/cicd.md
    - .planning/decisions/0044-branch-protection-posture.md
    - .planning/REQUIREMENTS.md
key-decisions:
  - "The job deletion and the ruleset record update shipped in one commit (57e0679), so check-workflow-triggers.sh clause 3 stayed green at every commit"
  - "The explanatory comment block moved above `semver-checks` with its version references generalised to SEMVER_BASELINE_VERSION; the history note avoids the literal old name so the plan's zero-occurrence grep holds"
  - "Branch-protection note and ADR amendment are dated 2026-12-03 (the swap read-back date), not the 2026-12-02 the plan text gave"
requirements-completed: [GATE-07]
status: complete
duration: 20min
completed: 2026-12-03
---

# Phase 59 Plan 12: Close the GATE-07 semver bridge (PR 2) Summary

**The old-named semver job is gone, `Semver Checks` is the only semver job and the only recorded required context (46, matching live ruleset 20868126), and ADR-0044 records that a baseline re-pin is a one-line script edit with no ruleset change.**

## Tasks

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | Delete the old job and update the committed ruleset record in one commit | 57e0679 |
| 2 | Docs, comments and the ADR-0044 amendment name the version-free context | ecea938 |

Precondition for Task 1 verified before any change: 59-CI-EVIDENCE.md `## Post-swap read-back` shows `Semver Checks` required, the old context absent, 46 contexts; `git merge-base --is-ancestor 6d5d5dc HEAD` exits 0. The prohibition on deleting the job before the swap is therefore satisfied (T-59-33).

Tracer feedback gate (auto-verify, as chosen by the caller): the tracer's `<verify>` was run after the commit and passed (`check-workflow-triggers.sh` clean, harness 11/11 assertions, zero old-name occurrences in both files, 46 contexts with `Semver Checks`), so expansion to Task 2 went ahead.

## Verification

| Check | Result |
|-------|--------|
| `./scripts/check-workflow-triggers.sh` | pass (7 workflow files, all four clauses) |
| `bash tests/scripts/check-workflow-triggers_test.sh` | 11/11 assertions pass (on the committed tree; the harness's no-mutation assertion needs a clean `.github/workflows/`) |
| ruleset JSON | 46 required contexts, `Semver Checks` present, old name absent |
| `ci.yml` | exactly one job named `Semver Checks` (`semver-checks`); YAML parses |
| `make check-gates` (includes check-version-strings and check-doc-models) | exit 0 |
| `make test-shell-guards` | exit 0, 88 assertions pass |
| `make build` | exit 0 |
| `make test` (`cargo test --workspace --lib --bins`) | exit 0, all result lines ok |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --workspace -- -D warnings` | exit 0 |
| shellcheck `--severity=warning` on `scripts/check-semver.sh` | exit 0 |
| Trailing whitespace in changed files | none |
| Old context name in the four docs, Makefile, check-semver.sh, ci.yml, ruleset JSON | none |
| MIGRATION.md in the plan's diff | not touched |
| `actionlint`, `cargo-semver-checks` | not installed; not run (noted, not blocking) |

Remaining occurrences of the old name live only in historical records: MIGRATION.md section 11, `.planning/milestones/`, older phase files, ROADMAP/STATE/PROJECT history and research notes. These stay unchanged by the plan's own rule.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Stale baseline wording beside renamed context**
- **Found during:** Task 2
- **Issue:** Lines adjacent to the renamed context still said "0.11.0 baseline" (cicd.md row, release-checklist.md, Makefile comment and `check-semver` help text), which contradicts the 0.11.1 baseline in `SEMVER_BASELINE_VERSION`.
- **Fix:** cicd.md row now cites `SEMVER_BASELINE_VERSION` (0.11.1) as the plan specified; release-checklist.md and the Makefile text now say "published baseline" so they no longer carry a version that a re-pin would invalidate.
- **Files modified:** docs/src/appendix/release-checklist.md, Makefile
- **Commit:** ecea938

**2. [Rule 3 - Blocking] Phase 52 dated note in branch-protection.md carried the old name**
- **Issue:** The 2026-10-28 note and cicd.md's Phase 52 sentence named the old context, which the plan's acceptance criterion forbids in these files.
- **Fix:** Reworded to "the semver check" / `Semver Checks`, with the new dated note and a cicd.md pointer to Phase 59 recording the rename.
- **Commit:** ecea938

**3. Date of the dated note.** The plan text says "Updated 2026-12-02"; the swap and read-back happened on 2026-12-03, so the note and the ADR amendment are dated 2026-12-03.

The `ci.yml` history note says "renamed from a version-suffixed display name" rather than quoting the old name, to satisfy the tracer's zero-occurrence grep.

## Authentication Gates

None. All GitHub API use in this phase was done in 59-11 and was read-only.

## Known Stubs

None.

## Threat Flags

None. No new network, auth, or file-access surface.

## Notes for the maintainer

- PR 2 still needs to be pushed and merged by the maintainer; this session made no push, branch change or ruleset call.
- The committed ruleset JSON now agrees with the live ruleset, so applying it by `PUT` no longer reinstates the old context (T-59-34).
- Open PR #68 must update from `main` to receive a `Semver Checks` run (recorded in 59-CI-EVIDENCE.md).

## Self-Check: PASSED

- Truth 1: old job deleted and ruleset JSON updated in the same commit 57e0679 (`git show --stat` lists both); check-workflow-triggers.sh green. Verified.
- Truth 2: ruleset JSON has 46 contexts including `Semver Checks`, matching the 59-CI-EVIDENCE.md read-back. Verified.
- Truth 3: branch-protection.md, release-checklist.md, release-automation.md, cicd.md, the Makefile comment and the check-semver.sh header carry no old name and name `Semver Checks`; MIGRATION.md untouched. Verified by grep and `git diff --name-only`.
- Truth 4: ADR-0044 contains `Amended`, `Phase 59` and `SEMVER_BASELINE_VERSION`, and states the one-line re-pin with no ruleset change. Verified.
- Commits 57e0679 and ecea938 exist on `claude/inspiring-rubin-pf3kvg`.
