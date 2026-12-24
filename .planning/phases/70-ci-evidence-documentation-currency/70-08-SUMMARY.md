---
phase: 70-ci-evidence-documentation-currency
plan: 08
subsystem: infra
tags: [ci, github-actions, makefile, docs-gate, shell-guard, DOCS-09, DOCS-10, DOCS-11]

requires:
  - phase: 70-ci-evidence-documentation-currency
    provides: "70-01 CodeQL anchor clause; 70-04 Cargo feature classes; 70-05 check-ignore-inventory.sh; 70-06 check-cli-name.sh; 70-07 check-doc-env.sh"
provides:
  - "Three steps in the required CI job License & Dependency Policy: ignored-test inventory, CLI name, documented environment variables"
  - "Make targets check-ignore-inventory, check-cli-name and check-doc-env, wired into check-gates"
  - "CI guide row and changelog entries describing the new and extended gates"
affects: [70-10, ci, release-gates]

tech-stack:
  added: []
  patterns:
    - "Each offline guard gets its own unconditional step in the cargo-deny job and a make target in check-gates"

key-files:
  created: []
  modified:
    - Makefile
    - .github/workflows/ci.yml
    - docs/src/deployment/cicd.md
    - CHANGELOG.md

key-decisions:
  - "The CI guide's policy-job row now lists every policy script the job runs, not only the four guards the plan named"
  - "The guide's security table names the workflow file and job id; no line numbers to go stale"

requirements-completed: [DOCS-09, DOCS-10, DOCS-11]

coverage:
  - id: D1
    description: "A wrong command name, an unread variable or an unlisted ignored test fails its own step in the required job"
    requirement: "DOCS-11"
    verification:
      - kind: other
        ref: "one planted violation of each kind in a fresh export of the tree: check-ignore-inventory.sh, check-cli-name.sh and check-doc-env.sh each exit 1; unplanted, each exits 0"
        status: pass
      - kind: other
        ref: "PyYAML assertion on ci.yml job cargo-deny: three run steps present, no job-level if, no continue-on-error"
        status: pass
    human_judgment: true
    rationale: "The steps have not run in GitHub Actions yet, and actionlint runs only in CI's Workflow Lint job (FA-70-08-a)"
  - id: D2
    description: "make check-gates runs the three guards and every harness passes"
    requirement: "DOCS-09"
    verification:
      - kind: integration
        ref: "make check-gates && make test-shell-guards on the committed tree (29 harnesses, exit 0)"
        status: pass
    human_judgment: false
  - id: D3
    description: "The CI guide and the changelog say what the policy job checks"
    requirement: "DOCS-10"
    verification:
      - kind: other
        ref: "make check-gates, scripts/check-changelogs.sh, no ci.yml:<line> reference left in cicd.md"
        status: pass
    human_judgment: true
    rationale: "No guard checks that the prose describes the gates correctly"

duration: 11min
completed: 2026-12-24
status: complete
---

# Phase 70 Plan 08: Documentation guards wired into CI Summary

**The ignored-test, CLI-name and environment-name guards now run unconditionally in the required job
`License & Dependency Policy` and in `make check-gates`.**

## Performance

- **Duration:** about 11 min
- **Started:** 2026-12-24T22:33:42Z
- **Completed:** 2026-12-24T22:44Z
- **Tasks:** 2 of 2
- **Files modified:** 4

## Accomplishments

- Three CI steps directly after the DF-18 docs-models step, none with `if:` or `continue-on-error`.
- Three make targets, appended to the `check-gates` prerequisites.
- The version-string and CodeQL dismissal steps and help texts say what they now also check.
- The CI guide and `[Unreleased]` describe the gates and the documentation corrections.

## Task Commits

1. **Task 1 (tracer): the three guards in Make and CI** - `d9b5917a` (ci)
2. **Task 2: CI guide and changelog** - `eccc26dc` (docs)

## Tracer Gate

Tracer gate pre-approved by the owner 2026-12-24. Task 1's verify was green on the committed tree, so
execution continued without a stop.

## Evidence

- Guard times on this machine: ignored-test 4.3s, CLI name 0.2s, environment names 1.5s; 5.7s together
  (limit 30s).
- Acceptance counts: `check-gates` line match 1, `run:` lines 3, `make help` lines 3.
- `make test-shell-guards` names `check-ignore-inventory_test.sh`, `check-cli-name_test.sh` and
  `check-doc-env_test.sh`.
- Fresh export of the index into an empty directory: the three guards exit 0 there, and
  `check-version-strings.sh` exits 0 with an empty `CARGO_HOME`, so its `cargo metadata` call needs no
  registry on a new runner. The job installs the toolchain in an earlier step.
- Planted in that export: a bare `paladin agent run`, an export of an unread variable and an unlisted
  ignored test. Each made its guard exit 1.
- `check-workflow-triggers.sh` and `check-workflow-suppressions.sh` pass.
- The `Upload coverage to Codecov` step is untouched. `d9b5917a` is the last commit touching `ci.yml`
  (70-10, D-05).

No full `cargo test`, `cargo clippy` or `make api-surface`: no Rust source or manifest changed.

## Files Created/Modified

- `Makefile` - three targets, `check-gates` prerequisites, help texts; wrong snapshot count dropped
- `.github/workflows/ci.yml` - three steps and two comment additions in `cargo-deny`
- `docs/src/deployment/cicd.md` - policy-job row, job ids instead of line numbers, `make check-gates`
- `CHANGELOG.md` - one Added bullet, one Fixed bullet

## Decisions Made

See `key-decisions` in the frontmatter.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] The policy-job row omitted five other scripts**
- **Found during:** Task 2
- **Issue:** The row claims to list the job's policy scripts but had no publish-order, core/ports
  dependency allowlist, stub-panic, process-environment or worker-secret guard.
- **Fix:** Added them with the four the plan names. The second table points to this row.
- **Files modified:** `docs/src/deployment/cicd.md`
- **Committed in:** `eccc26dc`

**Total deviations:** 1 auto-fixed (documentation accuracy).
**Impact on plan:** None on scope; no file outside the plan's list changed.

## Issues Encountered

`make test-shell-guards` cannot pass with an uncommitted `ci.yml`: the suppression and trigger
harnesses assert that `git status` is clean for `.github/workflows/`. Before the Task 1 commit every
harness was run on its own and only those two failed, only on that assertion. The plan's full verify was
then run on the committed tree and passed.

## Known Stubs

None.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- `actionlint` is not installed here (FA-70-08-a). The new steps are first linted and first run by CI
  when the branch is pushed.
- 70-10 can edit the Codecov step; nothing in this plan touched it.

---
*Phase: 70-ci-evidence-documentation-currency*
*Completed: 2026-12-24*

## Self-Check: PASSED

The four modified files and this summary exist, and commits `d9b5917a` and `eccc26dc` are in the log.
