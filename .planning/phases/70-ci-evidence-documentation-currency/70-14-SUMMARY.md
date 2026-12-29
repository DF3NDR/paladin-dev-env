---
phase: 70-ci-evidence-documentation-currency
plan: 14
subsystem: docs
tags: [codebase-map, check-doc-env, coverage, phase-gate, gap-closure]

requires:
  - phase: 70-ci-evidence-documentation-currency
    provides: "the stricter environment-name guard (plan 70-12) and the lcov.info handling (plan 70-13)"
provides:
  - "CONCERNS.md records the bare-host walk of 2026-12-26 and names the open todo"
  - "CONCERNS.md, TESTING.md, the ci.yml comment and the CI guide state the environment-name guard's rule as the script applies it"
  - "A green ten-command local gate on ffbd0201, the tree that holds all three gap-closure plans"
affects: [phase-70-verification, 71-crate-release]

tech-stack:
  added: []
  patterns: []

key-files:
  created: []
  modified:
    - .planning/codebase/CONCERNS.md
    - .planning/codebase/TESTING.md
    - .github/workflows/ci.yml
    - docs/src/deployment/cicd.md

key-decisions:
  - "The unread Redis names in k8s/deployment.yaml, found by plan 70-12, are recorded in CONCERNS.md and not fixed"
  - "The tracer gate did not stop execution: workflow.human_verify_mode is unset (default end-of-phase) and Task 1's verify is fully automated"

requirements-completed: [DOCS-14, DOCS-11]

coverage:
  - id: D1
    description: "The codebase maps record the bare-host walk and repeat no claim found false among the entries that name a changed file"
    requirement: DOCS-14
    verification:
      - kind: other
        ref: "70-14-PLAN.md Task 1 verify (greps, map paths exist, check-key-shapes.sh, three make guards)"
        status: pass
    human_judgment: true
    rationale: "The command shows that the entries exist and name real paths; whether each sentence is true is a reading, listed below as verdicts"
  - id: D2
    description: "The ci.yml comment, the CI guide row and TESTING.md describe the environment-name guard's rule"
    requirement: DOCS-11
    verification:
      - kind: other
        ref: "make check-doc-env; scripts/check-doc-env.sh header"
        status: pass
    human_judgment: true
    rationale: "No test compares the prose with the script"
  - id: D3
    description: "The local gate passes on the tree that holds plans 70-12 to 70-14"
    verification:
      - kind: other
        ref: "the ten commands under Phase gate, each exit 0"
        status: pass
    human_judgment: false

duration: 16min
completed: 2026-12-27
status: complete
---

# Phase 70 Plan 14: Maps that match the finished tree Summary

**The codebase map now says the bare-host path was walked and gave no coverage figure, the environment-name
guard is described as it behaves, and all ten gate commands exit 0.**

## Performance

- **Duration:** about 16 min
- **Started:** 2026-12-27T21:20:47Z
- **Completed:** 2026-12-27
- **Tasks:** 2
- **Files modified:** 4, plus this summary

## Task Commits

1. **Task 1 (tracer): maps and CI descriptions** - `ffbd0201` (docs)
2. **Task 2: phase gate** - changes no product file; its record is this summary

## Verdicts on the map entries

Entries of the two maps that name a file, or a directory holding a file, changed between `948302af` and the
finished tree. Line numbers are those of the finished tree.

### CONCERNS.md

| Lines | Entry | Verdict |
|-------|-------|---------|
| 11-12 | Header: testing guide and `ci.yml` hold the coverage upload | Still true |
| 32-33 | Frequent `.clone()` in the facade crate | Still true (748 calls in non-test code by a text count) |
| 56-57 | Stale planning bookkeeping | Still true: the five example todos are in `pending/` and SHIP-11 is unchecked. No product code for them changed since `948302af`, so it was not re-derived |
| 77 | The CI Redis integration step selects no test | Still true (filter, `--ignored` and module name read again) |
| 106-107 | API deployment passes the Redis password under an unread name | Added (see Deviations) |
| 114 | CLI surface and examples disagree | Still true: the list is still in `deferred-items.md` |
| 178-190 | Documentation guards have bounded reach | Corrected: `.devcontainer/` pages added to what is unchecked, and the three limits of the guard after plan 70-12 added |
| 225-228 | Bare-host coverage path not walked | Removed, because plan 70-11 recorded the walk. Replaced by "No bare-host coverage run has completed" |
| 232 | Release not yet cut | Still true: SHIP-13 to SHIP-15 unchecked, version 0.11.1 |
| 244 | Ignored tests | Still true: the guide section exists. The ten passing Herald tests were not re-run; their file has not changed |

### TESTING.md

| Lines | Entry | Verdict |
|-------|-------|---------|
| 46, 48 | Where cross-crate and guard-script tests live | Still true |
| 119 | `mockito` is used, `wiremock` is imported nowhere | Still true |
| 192 | The 82% floor in the CI `coverage` job | Still true |
| 200-202 | `scripts/coverage.sh` is the single source | Still true; added that it deletes an earlier report first and that `tests/scripts/coverage_test.sh` pins this |
| 204 | What the CI job does with `lcov.info` | Still true (summary, tripwire, artifact, Codecov step) |
| 230 | Ignored-test inventory is in the testing guide | Still true (the guard reports 105 tests in 19 files) |
| 288 | `check-ignore-inventory` row | Still true |
| 290 | `check-doc-env` row | Corrected to the rule of plan 70-12 |
| 294-295 | `make check-gates`, and CI running each gate as its own step | Still true |
| 296 | "Each guard has a test in `tests/scripts/`" | Corrected: `check-changelogs` and `check-crate-names` have none |
| 310 | CI runs on a push to any branch; the job table | Still true |
| 320 | The Redis filter step, citing `CONCERNS.md` | Still true |

The verifier's note that `lcov.info` being tracked was not listed is settled by plan 70-13's fix, so no entry
about the file was added. `last_mapped_commit` and the Analysis Date are unchanged in both maps (D-19).

## Phase gate

Run on `ffbd0201` with a clean tree, `CARGO_INCREMENTAL=0`, 11 GB free at the start and 10 GB at the end.

| Command | Exit | Result line |
|---------|------|-------------|
| `cargo fmt --all --check` | 0 | no output |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | 0 | `Finished dev profile`; no warning line |
| `cargo test --workspace` | 0 | 68 result lines: 8549 passed, 0 failed, 235 ignored |
| `cargo test -p paladin-ai --features cli --lib` | 0 | 1788 passed, 0 failed, 6 ignored |
| `make test-cli` | 0 | 145 passed, 0 failed |
| `make check-gates` | 0 | every guard reports OK; 45 dismissals, 105 ignored tests, 99 docs files |
| `make test-shell-guards` | 0 | no `FAILED` line (last: `88 assertion(s) passed`) |
| `make doc-check` | 0 | `doc-check passed (ADR-0033)`; 738 doctests passed, 0 failed, 213 ignored |
| `make api-surface` | 0 | `API surface unchanged` (4471 items) |
| `make security` | 0 | `advisories ok, bans ok, licenses ok, sources ok`; `cargo audit` 9 allowed warnings |

During `cargo test --workspace` the session proxy refused three connections to `api.openai.com`; no test
failed. The yanked `pin-project-lite` and the six unmatched `deny.toml` entries are already in
`deferred-items.md`.

`git diff --name-only a061bc50 -- Cargo.toml Cargo.lock 'crates/*/Cargo.toml'` prints nothing: the gap
closure changed no dependency.

## Credential review

Manual review of `git diff a061bc50..HEAD` per `.github/instructions/security.instructions.md`.
**No Rust SAST gates a merge**; this review is the primary control.

| Change | Finding |
|--------|---------|
| `src/application/cli/templates/env.rs` | Adds commented lines with placeholder values (`localhost`, `minioadmin`) and two tests. The code that writes provider keys is unchanged. No log statement or `Debug` output was added |
| `docs/src/appendix/cli-onboarding.md` | Same placeholders; no real or key-shaped value |
| `k8s/deployment.yaml`, `k8s/secret.yaml.example` | Two container variable names gain `APP_`; values still come from `secretKeyRef` and the Secret keys did not move. The example file changes comments only |
| `.github/workflows/ci.yml` | The upload condition changes from `always()` to `!cancelled() && hashFiles('lcov.info') != ''`. The fork and Dependabot clauses are unchanged, so the token reaches no run it did not reach before. `CODECOV_TOKEN` is still passed only as the action's `token` input |
| `scripts/coverage.sh` | Adds `rm -f lcov.info`; probing and credentials unchanged |

No HTTP client, response body or redaction code changed. `check-key-shapes.sh` reports 0 key shapes.

## Gaps of 70-VERIFICATION.md

| Gap | Closed by | Command that shows it |
|-----|-----------|-----------------------|
| 1. Docs and the generated `.env` name three variables the product ignores, and the guard cannot see it | `48ef2f75`, `f67ea332`, `a0e389a0` | `./scripts/check-doc-env.sh` and `cargo test -p paladin-ai --features cli --lib templates::env` |
| 2. A failed coverage run would upload an August report | `62c6a1c9`, guide in `36716328` | `./tests/scripts/coverage_test.sh` |
| 3. A map says the bare-host path was never walked | `ffbd0201` | `grep -ciE 'path not walked\|has no recorded run' .planning/codebase/CONCERNS.md` prints 0 |

The three commands were run on `ffbd0201` and pass.

## Still open for the maintainer

None of these was done by this plan.

1. **Urgent: row 28 of `CODEQL-DISMISSALS.md` on `main` before 2027-01-01.** The local `origin/main` ref
   (`d7b3bcbb`, not fetched in this run) still holds the date `2026-12-31`.
2. **The first push run that contains `62c6a1c9`** (plan 70-13): in job `Coverage`, the step
   `Upload coverage to Codecov` must be green, not skipped, and list one file, `lcov.info`.
3. Accept or reject CIREL-12 as met by the recorded walk (no coverage figure, pre-runbook commit).
4. Decide the 70-11 truth that the guide and messages name the sequence that worked on the host.
5. Open codecov.io for commit `189830c1` and confirm the report.
6. FA-70-10-b: two uploads of one commit, or a cancel and re-run.
7. A fork pull request skips the upload (or accept the condition as read).
8. The 25 judgment-tier prohibitions listed in `70-VERIFICATION.md`.

## Decisions Made

Listed under `key-decisions` in the frontmatter.

## Deviations from Plan

**1. [Addition] A new concern for the API deployment's Redis names**
- **Found during:** Task 1
- **Issue:** Plan 70-12 found, and did not fix, that `k8s/deployment.yaml` passes `REDIS_PASSWORD` and no
  `APP_REDIS_HOST`. No todo records it. The orchestrator allowed recording it here.
- **Fix:** One entry under Known Bugs, after reading the manifest and `src/config/queue.rs`. The manifest is
  unchanged. The unprefixed `MINIO_*` names on three `.devcontainer/` pages were added to the guard entry.
- **Files modified:** `.planning/codebase/CONCERNS.md`
- **Committed in:** `ffbd0201`

**2. Tracer gate not returned as a checkpoint.** `workflow._auto_chain_active` is `false`, but
`workflow.human_verify_mode` is unset, so its default `end-of-phase` (no mid-flight halts) was applied. The
plan is `autonomous: true` and Task 1's verify was green before Task 2 started.

**Total deviations:** 1 content addition, 1 process note. No product code changed in this plan.

## Issues Encountered

None.

## Not verified

- No GitHub Actions run was observed. `actionlint` is not installed; the `ci.yml` change is comment lines only.
- `mdbook` is not installed; the `cicd.md` change is one table cell with no new link.
- No coverage measurement was run.

## Known Stubs

None.

## User Setup Required

None.

## Next Phase Readiness

Phase 70 can be verified again on one tree. What is left needs the maintainer, the first item within days.
Two things a later phase may want: the onboarding merge-mode todo
(`2026-12-27-onboarding-merge-drops-other-provider-keys.md`, severity major) and the Redis names above.

---
*Phase: 70-ci-evidence-documentation-currency*
*Completed: 2026-12-27*

## Self-Check: PASSED

The four modified files and this summary exist. Commits `ffbd0201`, `48ef2f75`, `f67ea332`, `a0e389a0`,
`62c6a1c9` and `36716328` are in the history. Task 2's verify command exits 0, and `check-key-shapes.sh`
passes with this file in place.
