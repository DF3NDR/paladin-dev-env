---
phase: 70-ci-evidence-documentation-currency
plan: 10
subsystem: infra
tags: [codecov, coverage, github-actions, ci, secrets, CIREL-11]

requires:
  - phase: 70-ci-evidence-documentation-currency
    provides: "70-08 guard wiring in ci.yml (d9b5917a); 70-03 and 70-05 sections of the evidence file and testing guide"
provides:
  - "Authenticated, fork-guarded, single-file Codecov upload that fails the Coverage job on error"
  - "One recorded green upload: run 51990232074, job 160746723226, commit 189830c1"
affects: [70-11, 71, ci, releases]

tech-stack:
  added: []
  patterns:
    - "A CI step that needs a secret skips on fork and Dependabot runs and leaves the gate to a step that needs none"

key-files:
  created: []
  modified:
    - .github/workflows/ci.yml
    - .codecov.yml
    - docs/src/contributing/testing-guide.md
    - docs/src/deployment/cicd.md
    - .planning/phases/70-ci-evidence-documentation-currency/70-CI-EVIDENCE.md
    - .planning/phases/70-ci-evidence-documentation-currency/deferred-items.md
    - .planning/todos/completed/2026-11-05-codecov-upload-fails-silently.md

key-decisions:
  - "The Codecov upload stays, authenticated with CODECOV_TOKEN and failing the required Coverage job on error; Codecov's statuses stay informational and the 82% floor is the only coverage figure that gates"
  - "The step skips fork pull requests and Dependabot runs, which receive no Actions secrets, and sends only lcov.info with the file search off"
  - "An upload is recorded as proven only from the uploader's log, not from the step's green conclusion"

patterns-established: []

requirements-completed: [CIREL-11]

coverage:
  - id: D1
    description: "A push run uploaded lcov.info, alone and with a token, and the service queued it"
    requirement: "CIREL-11"
    verification:
      - kind: e2e
        ref: "ci.yml run 51990232074, job 160746723226 log: 'Found 1 coverage files to report', 'Upload queued for processing complete'"
        status: pass
    human_judgment: true
    rationale: "Whether codecov.io shows a report for 189830c1 needs the maintainer's login"
  - id: D2
    description: "The step's inputs and condition: token, fail_ci_if_error, disable_search, plugins noop, fork and Dependabot skip; statuses unchanged"
    requirement: "CIREL-11"
    verification:
      - kind: other
        ref: "Parsed assertions of 70-10-PLAN.md Task 2 verify, make check-gates, make test-shell-guards"
        status: pass
    human_judgment: false
  - id: D3
    description: "A fork pull request skips the upload and is still held by the floor"
    requirement: "CIREL-11"
    verification: []
    human_judgment: true
    rationale: "No fork pull request exists; the condition was read, not exercised"
  - id: D4
    description: "Push and pull-request runs of one commit upload without turning each other red (FA-70-10-b)"
    requirement: "CIREL-11"
    verification: []
    human_judgment: true
    rationale: "The branch had no open pull request, so only a push run exists for the commit"
  - id: D5
    description: "The testing guide and the CI/CD page describe the upload as it now behaves"
    requirement: "CIREL-11"
    verification: []
    human_judgment: true
    rationale: "The checks prove a banned word is gone, not that the prose is right; the red-upload-after-failed-tests sentence has not been observed in a run"

duration: 36min
completed: 2026-12-26
status: complete
---

# Phase 70 Plan 10: Authenticated Codecov Upload Summary

**The Codecov step now sends only `lcov.info` with `CODECOV_TOKEN` and fails the `Coverage` job on error; push run 51990232074 uploaded one file with a token and the service queued it.**

## Performance

- **Duration:** 36 min of wall clock, from plan start to this summary, including the push and the wait for CI
- **Started:** 2026-12-26T18:14:28Z
- **Completed:** 2026-12-26T18:50:51Z
- **Tasks:** 3 of 3
- **Files modified:** 7, plus this summary

## Accomplishments

- The upload authenticates. The CLI logged `Token set from input` and `Token length: 36`, where Phase 47 saw
  `Token length: 0` and a rejected upload behind a green step.
- It sends one file: `Found 1 coverage files to report`, naming `lcov.info`. No `coverage-summary.txt`, no
  JSON fixture.
- A failed upload should now turn the job red (`--fail-on-error` reached the CLI). No failing upload has been
  observed.
- The run's line coverage was `188599/201775 = 93.47%`, above the 82% floor.

## Task Commits

1. **Task 1: The maintainer adds the CODECOV_TOKEN repository secret** - no commit (human action). The owner
   answered **"Secret added"**, meaning "CODECOV_TOKEN exists as an Actions repository secret", on
   **2026-12-24 (UTC)**. Before the edit, `git log -1 --format=%H -- .github/workflows/ci.yml` still gave
   `d9b5917a8310d46eadd264d4575feb33fc488567` (70-08's commit).
2. **Task 2: The upload authenticates, sends one file, fails loudly and skips forks, and the docs say so** -
   `189830c1` (ci)
3. **Task 3: One green, authenticated, single-file upload is on record** - `91643cfb` (docs)

## Files Created/Modified

- `.github/workflows/ci.yml` - upload step: fork and Dependabot condition, `disable_search`, `plugins: noop`,
  `fail_ci_if_error: true`, new comment
- `.codecov.yml` - comments only
- `docs/src/contributing/testing-guide.md` - "Codecov behaviour" and the troubleshooting entry
- `docs/src/deployment/cicd.md` - the `coverage` row
- `.planning/phases/70-ci-evidence-documentation-currency/70-CI-EVIDENCE.md` - "Codecov upload (CIREL-11)"
- `.planning/phases/70-ci-evidence-documentation-currency/deferred-items.md` - the red `pre-commit` workflow
- `.planning/todos/completed/2026-11-05-codecov-upload-fails-silently.md` - moved from `pending/` and resolved

## Decisions Made

None beyond D-01 to D-06, which were followed as written.

## Deviations from Plan

No auto-fixes. Two differences from the plan's wording:

- Task 3 read the job log with `gh api .../actions/jobs/160746723226/logs`, which worked from this session,
  instead of the GitHub MCP `get_job_logs` tool the plan names. It is the same job log.
- The testing guide also says that a red upload step after failed tests (no `lcov.info`) is a consequence, so
  the first red step is the one to fix. This rests on the action's `handle_no_reports_found: false` default,
  echoed in the run's log, and has not been observed in a failing run.

## Issues Encountered

- The `pre-commit` workflow concluded `failure` on `189830c1` (run 51990232032). The cause is not this plan's:
  `fix end of files` rewrites `.planning/todos/completed/2026-11-05-stale-codeql-dismissal-line-anchors.md`,
  left with an extra blank line by plan 70-01. Logged in `deferred-items.md`, not fixed. It will need fixing
  before the branch can merge with that workflow green.
- `ci.yml` run 51990232074 was still `in_progress` at 2026-12-26T18:47:59Z (Integration Tests, Docker
  Integration Tests, Docker Build, Semver Checks, Publish Dry Run, Benchmark Compile Check). `Coverage`,
  `Workflow Lint` and `License & Dependency Policy` had concluded `success`.

## Checks Run

- Task 2 verify: parsed workflow and `.codecov.yml` assertions passed; `make check-gates` and
  `make test-shell-guards` exited 0, run again after Task 3.
- Task 3 verify: exit 0; `check-key-shapes.sh` reported 0 credential key shapes.
- Acceptance: `.codecov.yml` changed comments only; 0 occurrences of "silently" in the testing guide's Codecov
  section; no `uses:` line changed.

## Human checks left

- Confirm on codecov.io that a report exists for commit `189830c1f79e66889cb1f3963c666b0861ad0d40` (Task 3
  `<human-check>`; needs the maintainer's login).
- FA-70-10-b (concurrent push and pull-request uploads): stays open, no pull-request run exists.

## User Setup Required

None further. `CODECOV_TOKEN` is set, per the maintainer and the run.

## Next Phase Readiness

- 70-11 can write its own section of `70-CI-EVIDENCE.md` and the testing guide.
- `Coverage` is a required check, so a Codecov outage now blocks merges until the job is re-run (D-02).

---
*Phase: 70-ci-evidence-documentation-currency*
*Completed: 2026-12-26*

## Self-Check: PASSED

The eight files named above exist, and commits `189830c1` and `91643cfb` are in the history.
