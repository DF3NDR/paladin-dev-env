---
phase: 70-ci-evidence-documentation-currency
plan: 13
subsystem: infra
tags: [coverage, codecov, ci, github-actions, shell-harness, gap-closure]

requires:
  - phase: 70-ci-evidence-documentation-currency
    provides: "the authenticated Codecov upload that fails the job on error (plan 70-10)"
provides:
  - "lcov.info is untracked, removed by scripts/coverage.sh before anything else, and uploaded only when the run wrote it"
  - "tests/scripts/coverage_test.sh pins the removal, the untracked state and the upload condition's truth table"
  - "Testing guide and CI guide describe lcov.info as the last run's own file; the todo is closed"
affects: [70-14, ci-coverage-job, codecov, testing-guide]

tech-stack:
  added: []
  patterns:
    - "A CI step that publishes a file runs only when the producing step of the same run wrote it (remove first, then hashFiles)"
    - "A step's `if:` is parsed from the workflow and evaluated over a table of runs; an unknown token fails the check"

key-files:
  created:
    - tests/scripts/coverage_test.sh
    - .planning/todos/completed/2026-12-26-tracked-lcov-info-survives-a-failed-coverage-run.md
  modified:
    - scripts/coverage.sh
    - .github/workflows/ci.yml
    - docs/src/contributing/testing-guide.md
    - docs/src/deployment/cicd.md
    - .planning/phases/70-ci-evidence-documentation-currency/70-CI-EVIDENCE.md
    - .planning/phases/70-ci-evidence-documentation-currency/deferred-items.md
  deleted:
    - lcov.info

key-decisions:
  - "The Codecov upload runs on !cancelled() and hashFiles('lcov.info') != '', so a floor failure still uploads its own report and a run that wrote none skips the step"
  - "scripts/coverage.sh removes lcov.info before the service probes; lcov.info is untracked and history is not rewritten"

requirements-completed: [CIREL-11]

coverage:
  - id: D1
    description: "A failed or unstarted coverage run leaves no lcov.info, and a checkout does not arrive with one"
    requirement: CIREL-11
    verification:
      - kind: other
        ref: "./tests/scripts/coverage_test.sh (stubbed cargo, redis-cli and curl; 12 assertions)"
        status: pass
    human_judgment: false
  - id: D2
    description: "The upload condition runs or skips correctly over the table of runs, as parsed from ci.yml and evaluated by the harness"
    requirement: CIREL-11
    verification:
      - kind: other
        ref: "./tests/scripts/coverage_test.sh#ci.yml uploads only this run's own report"
        status: pass
    human_judgment: false
  - id: D3
    description: "On a CI run that wrote a report, the step Upload coverage to Codecov runs and succeeds under the new condition"
    requirement: CIREL-11
    verification: []
    human_judgment: true
    rationale: "Not observed. It needs a pushed commit and a finished CI run; GitHub Actions cannot be run from this session"
  - id: D4
    description: "The testing guide and the CI guide describe the file and the skip as they now behave, and both workarounds are gone"
    requirement: CIREL-11
    verification:
      - kind: other
        ref: "70-13-PLAN.md Task 2 verify (greps on the two guides, todo moved, make check-gates)"
        status: pass
    human_judgment: false

duration: 10min
completed: 2026-12-27
status: complete
---

# Phase 70 Plan 13: This Run's Coverage Report or Nothing Summary

**The committed August 2026 `lcov.info` is gone, `scripts/coverage.sh` deletes any earlier report before it
starts, and the Codecov upload runs only when the same run wrote the file.**

## Performance

- **Duration:** about 10 min
- **Started:** 2026-12-27T21:06:42Z
- **Completed:** 2026-12-27T21:16:00Z
- **Tasks:** 2
- **Files:** 9 (2 created or moved in, 6 modified, 1 deleted)

## Accomplishments

- `lcov.info` is no longer tracked (the deleted copy read 68.29% and predated the current tree).
- `scripts/coverage.sh` runs `rm -f lcov.info` before the service probes.
- `Upload coverage to Codecov` needs `!cancelled()` and `hashFiles('lcov.info') != ''`; the fork and
  Dependabot clauses and every `with:` input are unchanged.
- `tests/scripts/coverage_test.sh` pins all three. It runs in CI through `make test-shell-guards` in the
  `cargo-deny` job.
- The testing guide's two workarounds are replaced, the `coverage` row of the CI guide names the two new skip
  cases, and the todo is in `completed/`.

## Task Commits

1. **Task 1 (tracer): a failed coverage run leaves nothing to upload** - `62c6a1c9` (fix)
2. **Task 2: the guide and the records** - `36716328` (docs)

## TDD record

RED, the harness against the unchanged tree (exit 1, `5 of 12 assertion(s) failed`):

```
FAIL: a run that fails before its report leaves no lcov.info
  | wanted exit 101, lcov.info '<none>', cargo ran: yes
  | got    exit 101, lcov.info 'SF:old/report.rs', cargo ran: yes
FAIL: unreachable services leave no lcov.info and cargo never runs
  | wanted exit 1, lcov.info '<none>', cargo ran: no
  | got    exit 1, lcov.info 'SF:old/report.rs', cargo ran: no
FAIL: lcov.info is not tracked
  | git ls-files exit 0: lcov.info
FAIL: lcov.info is ignored by git
  | git check-ignore printed:
FAIL: ci.yml uploads only this run's own report (Upload coverage to Codecov)
  | WRONG_ROW: push that wrote no report: runs, wanted skips
  | WRONG_ROW: cancelled push with a report: runs, wanted skips
```

GREEN: `OK: all 12 assertions passed`. The plan asks for one commit for Task 1, so there is no separate
`test(70-13)` commit.

## Verification

| Command | Result |
|---------|--------|
| Task 1 verify (harness, `shellcheck -S warning`, `git ls-files`, the YAML assertions, `make check-workflow-suppressions check-workflow-triggers`) | exit 0 |
| Task 2 verify (greps, todo moved, `make check-gates`) | exit 0 |
| `make test-shell-guards` on the committed tree | exit 0, runs `tests/scripts/coverage_test.sh` |
| `git check-ignore lcov.info` | prints `lcov.info` |

The claim that a run below the floor still writes its report was not measured here. It was read from the
source of `cargo-llvm-cov` 0.8.7, the version CI pins: `report::generate` writes the report before it applies
`--fail-under-lines`, and a failing test run returns before `report::generate`. The harness's stubs model the
same order.

Not run:

- A real `cargo llvm-cov` measurement.
- `actionlint` (not installed). CI's Workflow Lint job reads the new condition.
- `cargo test`, `cargo fmt --check`, `cargo clippy`, `make api-surface`: no Rust file changed.

## Not observed

- **The backstop truth.** Nobody has seen `Upload coverage to Codecov` run under the new condition. On the
  first push run that contains `62c6a1c9`, open job `Coverage`: the step must be green, not skipped, and its
  log must list one file, `lcov.info`.
- **The skip after a failed CI run.** It is shown by the harness and by reading `ci.yml` only. No failing run
  was made on purpose (FA-70-13-a).
- A report cut short by a cancellation while it is written could remain in a local checkout (FA-70-13-b).

## Tracer Gate

The executor did not stop after Task 1, although `workflow._auto_chain_active` is `false`. The grounds: the
plan is `autonomous: true`; Task 1's human check needs a pushed commit, which happens after the phase; and
70-01-SUMMARY records the owner's approval of 2026-12-24, "Approve, and later tracer gates", relayed by an
orchestrator. This executor did not receive that approval itself. Task 1's verify was green before Task 2
started.

## Decisions Made

- The harness has checks beyond the plan's behaviour list: `lcov.info` is ignored by git; the condition check
  also fires on a condition with no status function, an unknown token and a missing step; and the run leaves
  `coverage.sh`, `ci.yml` and any real `lcov.info` unchanged.
- In `70-CI-EVIDENCE.md` one sentence was appended under "What was corrected" and one under "Findings carried
  forward". The walk's own tables and trap list are unchanged.

## Deviations from Plan

No code or content deviation. The tracer gate handling is recorded above.

## Issues Encountered

- `make test-shell-guards` failed once before the Task 1 commit: `check-workflow-suppressions_test.sh`
  asserts that `.github/workflows/` has no uncommitted change. It passed on the committed tree.

## For plan 70-14 and the orchestrator

- `.planning/codebase/TESTING.md` (lines 199 to 201) and `CONCERNS.md` (line 216) mention the coverage script
  and report. Neither was edited.
- `.planning/WINDOWS.md` was not appended to. It is outside this plan's files, and the unobserved CI step is
  recorded here as `human_judgment` (D3).
- `requirements mark-complete` ticked the CIREL-11 checkbox in `REQUIREMENTS.md` but did not apply the
  traceability row, which still reads `Gaps Found`. It was not edited by hand; phase re-verification can set it.
- A checkout where `make coverage` left the tracked `lcov.info` modified may refuse to pull this deletion;
  `git restore lcov.info` first.

## Known Stubs

None.

## User Setup Required

None.

## Next Phase Readiness

Ready for 70-14. Its precondition on this plan holds: `git ls-files lcov.info` prints nothing.

---
*Phase: 70-ci-evidence-documentation-currency*
*Completed: 2026-12-27*

## Self-Check: PASSED

- `tests/scripts/coverage_test.sh` and the completed todo exist; `lcov.info` does not.
- Commits `62c6a1c9` and `36716328` are in the history.
