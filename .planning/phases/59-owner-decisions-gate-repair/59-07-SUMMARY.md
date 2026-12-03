---
phase: 59-owner-decisions-gate-repair
plan: 07
subsystem: ci
tags: [bash, ci, semver, cargo-semver-checks, gate, GATE-07]
requires: []
provides:
  - "SEMVER_BASELINE_VERSION=\"0.11.1\" in scripts/check-semver.sh, read by check-semver_test.sh through the CHECK_SEMVER_LIB_ONLY seam (one source of the baseline)"
  - "ci.yml job id semver-checks with display name exactly `Semver Checks`, running ./scripts/check-semver.sh beside the unchanged `Semver Checks (vs v0.11.0)` job"
  - "Test error token BASELINE_UNREAD when the script's baseline is empty"
affects: [plan-59-11-maintainer-ruleset-swap, plan-59-12-cleanup-pr, SHIP-14]
tech-stack:
  added: []
  patterns:
    - "Single-source constant read by its test through a LIB_ONLY sourcing seam"
    - "Add-beside-then-swap for a required status-check rename (ruleset JSON untouched until the maintainer swap)"
key-files:
  created: []
  modified:
    - scripts/check-semver.sh
    - tests/scripts/check-semver_test.sh
    - .github/workflows/ci.yml
key-decisions:
  - "The test reads SEMVER_BASELINE_VERSION in a subshell with CHECK_SEMVER_LIB_ONLY=1 exported, so the sourcing leaves no state in the harness and an empty read exits 1 with BASELINE_UNREAD before any case runs"
  - "The new job copies the old job's steps verbatim (checkout fetch-depth 0, stable toolchain, rust-cache key semver-checks, cargo-semver-checks@0.50.0) and differs only in id, display name and final step name, so both names run one script at one baseline with no override path"
  - "The old job's comment block and the header line naming its display name are left for plan 59-12, per the plan; only the two header lines of check-semver.sh that stated the 0.11.0 baseline were updated to 0.11.1"
requirements-completed: [GATE-07]
status: complete
duration: 15min
completed: 2026-12-02
---

# Phase 59 Plan 07: Semver baseline re-pin and version-free job Summary

**The semver baseline is now 0.11.1 with a single source in `scripts/check-semver.sh`, and CI carries a version-free `Semver Checks` job beside the still-required `Semver Checks (vs v0.11.0)` job, so the one remaining maintainer ruleset swap (plan 59-11) is the last one any re-pin needs.**

## Tasks

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | Re-pin to 0.11.1 with the test reading the baseline from the script | c8e2444 |
| 2 | Add the version-free `Semver Checks` job beside the old one | 9753a95 |

### Task 1: Re-pin (tracer)

- Red first: with the test's expectation temporarily set to `0.11.1` and the script still at `0.11.0`, `check-semver_test.sh` failed 4 of 70 assertions (closing verdict line, the recorded argv diff, the one-failure closing line, and the exact argv for `paladin-eval`, which showed `--baseline-version 0.11.0` against the expected `0.11.1`).
- Green: `SEMVER_BASELINE_VERSION="0.11.1"` is the only baseline literal that drives behaviour. The test's hard-coded `BASELINE=` is replaced by a read through `CHECK_SEMVER_LIB_ONLY=1`; every assertion that embeds the baseline already used `${BASELINE}`, so all 70 pass.
- Empty case: pointing the harness at a copy of the script with `SEMVER_BASELINE_VERSION=""` printed `ERROR: BASELINE_UNREAD: SEMVER_BASELINE_VERSION is empty in scripts/check-semver.sh` and exited 1.
- Tracer gate (auto mode): the task's `<verify>` command was re-run after the commit and passed, so expansion proceeded.

### Task 2: New job

- `semver-checks:` / `name: Semver Checks` added directly after the `semver` job. It is the exact ASCII string with no suffix or trailing whitespace (one match for `^    name: Semver Checks$`; PyYAML reads `Semver Checks` for the new job and `Semver Checks (vs v0.11.0)` for the old one).
- `git diff` of `ci.yml` is 33 added lines and no removals; the old job and `.github/rulesets/protect-main-branch.json` are unchanged.
- `./scripts/check-workflow-triggers.sh` (7 workflows, all four clauses), `tests/scripts/check-workflow-triggers_test.sh` (11 assertions) and `make test-shell-guards` (88 assertions in the final tail) pass. The trigger harness's no-mutation assertion fails while `ci.yml` is uncommitted; that is expected for any uncommitted edit under `.github/workflows/` and it passes on the committed tree.

## Deviations from Plan

None - plan executed as written. One small addition: the two header comment lines of `scripts/check-semver.sh` that stated the `0.11.0` baseline (`--baseline-version 0.11.0` and "against the 0.11.0 baseline") now say `0.11.1`, because leaving them would have documented a baseline the script no longer uses. The header line naming the old job's display name was left unchanged as instructed.

## Not measured here

- `cargo-semver-checks` is not installed in this container and this plan installs nothing, so neither semver job was run against crates.io `0.11.1`. The CI runs of both jobs on the PR 1 head are the measurement (RESEARCH assumption A4), checked in plan 59-11.
- `actionlint` is not installed; CI's `Workflow Lint` job is authoritative for the new job's YAML. The file parses with PyYAML.

## Known Stubs

None.

## Threat Flags

None. Mitigations T-59-17 (old job and ruleset JSON untouched; `check-workflow-triggers.sh` clause 3 passes) and T-59-18 (baseline read from the script; `BASELINE_UNREAD` on empty) are in place.

## Self-Check: PASSED

- scripts/check-semver.sh, tests/scripts/check-semver_test.sh, .github/workflows/ci.yml modified and committed
- Commits c8e2444 and 9753a95 present in `git log`
