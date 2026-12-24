---
phase: 70-ci-evidence-documentation-currency
plan: 01
subsystem: infra
tags: [codeql, governance-register, ci-guard, bash, python-tomllib]

requires:
  - phase: 58-crate-release
    provides: the 45-row CodeQL dismissal register and its offline guard, and todo 2026-11-05-stale-codeql-dismissal-line-anchors
provides:
  - "CLAUSE_ANCHOR (clause 6): CI fails when line N of a row's path no longer holds the row's anchor, and prints the lines that hold it now"
  - "anchor as a required register field (twelve fields per row)"
  - "All 45 rows anchored; 19 moved rows repointed; row 28 re-reviewed, review_date 2027-06-30"
affects: [70-08, 70-09, any change that edits a file named by a CodeQL dismissal row]

tech-stack:
  added: []
  patterns: ["A register pointer is path:N plus the dismissed line's own text, checked offline"]

key-files:
  created: []
  modified:
    - scripts/check-codeql-dismissals.sh
    - tests/scripts/check-codeql-dismissals_test.sh
    - CODEQL-DISMISSALS.md
    - .planning/todos/completed/2026-11-05-stale-codeql-dismissal-line-anchors.md

key-decisions:
  - "Row 28 re-reviewed against its source on 2026-12-24; the dismissal stands and its review_date moved to 2027-06-30"
  - "Prose line numbers in why_present and the other text fields are not parsed by the guard; path plus anchor is the one checked pointer"
  - "Rows 95 and 96 keep the anchor \"{line}\", which 16 lines hold, because their source line has nothing else on it"

patterns-established:
  - "An edit above a dismissed statement moves that row's line number in the same change"

requirements-completed: [DOCS-14]

coverage:
  - id: D1
    description: "Guard reports a dismissal whose line moved, with the lines that hold the anchor now"
    requirement: DOCS-14
    verification:
      - kind: unit
        ref: "./tests/scripts/check-codeql-dismissals_test.sh (19 assertions)"
        status: pass
    human_judgment: false
  - id: D2
    description: "All 45 rows carry an anchor and a current line, and anchor is required"
    requirement: DOCS-14
    verification:
      - kind: other
        ref: "make check-codeql-dismissals"
        status: pass
    human_judgment: false
  - id: D3
    description: "Row 28 re-review: the dismissed statement is still test-only data"
    requirement: DOCS-14
    verification: []
    human_judgment: true
    rationale: "That a dismissed alert is still a false positive is a review judgment; the guard only proves the text match"
  - id: D4
    description: "Row 28's new date reaches main before 2027-01-01"
    requirement: DOCS-14
    verification: []
    human_judgment: true
    rationale: "Only a merge made by the maintainer puts it there"

duration: 9min
completed: 2026-12-24
status: complete
---

# Phase 70 Plan 01: CodeQL Dismissal Anchors Summary

**CI now fails when a CodeQL dismissal row points at the wrong line; all 45 rows are anchored, 19 moved rows are repointed, and row 28 is re-reviewed to 2027-06-30.**

## Maintainer action before 2027-01-01

Measured 2026-12-24T19:32Z: `origin/main` is `d7b3bcbb`, an ancestor of this branch, which is 417 commits ahead of it. The register on `main` has 1 row dated 2026-12-31 (row 28), 5 dated 2027-03-31 and 39 dated 2027-06-30. Line 1582 of `src/core/platform/manager/user_service.rs` is the same on `main` and on this branch.

1. **What is due.** Row 28's new review date has to be on `main` before 2027-01-01. The 70-01 commits are `185c7444` and `999da4fc`. When this was written they were not yet on `origin` (the branch there was at `df15a4d7`; the orchestrator pushes), and no pull request was open for the branch (#69, #70 and #71 are closed).
2. **Route 1.** Merge this branch, up to at least `999da4fc`, through a pull request. It does not have to wait for the rest of Phase 70 or for the checkpoints in 70-10 and 70-11.
3. **Route 2, if the branch is not ready to merge by then.** Make a pull request from `main` that changes only `review_date` and `scope` of row 28:
   - `review_date = "2027-06-30"`
   - `scope = "test-only code path -- the #[cfg(test)] mod tests block in the facade file src/core/platform/manager/user_service.rs; never compiled into a release binary"`

   The row 28 reading below covers it while line 1582 is the same on both. With the date changed on a copy of `main`, `main`'s own guard passes and the earliest date is 2027-03-31. The 70-01 commits follow with the branch, and the row may need a one-line conflict resolution.
4. **Not a route:** the 70-01 commits alone on `main`. Run against `main`'s source, 16 rows would fail `CLAUSE_ANCHOR` (alerts 49, 54, 65 to 69, 80, 81, 94 to 100).
5. **If the date passes,** the `Check CodeQL dismissal register` step fails on `main` and on every pull request that does not carry the new date. A pull request that carries it stays green.

Opening and merging the pull request are the maintainer's actions. This plan did neither.

## Performance

- **Duration:** 9 min wall clock, including the wait at the tracer checkpoint
- **Started:** 2026-12-24T19:24:35Z
- **Completed:** 2026-12-24T19:34Z
- **Tasks:** 2 of 2
- **Files modified:** 4

## Accomplishments

- Added clause 6 (`CLAUSE_ANCHOR`) to the guard. It fires for an anchor that moved or is gone, a line number that is zero or past the end of the file, a path with no line number, and an anchor under 8 characters. The existing required CI step runs it unchanged.
- Made `anchor` a required field and added it to all 45 rows.
- Repointed the 19 rows that named an unrelated line, including the line numbers quoted in their prose.
- Re-reviewed row 28, so the register's earliest review date is now 2027-03-31.
- Closed todo `2026-11-05-stale-codeql-dismissal-line-anchors`.

## Task Commits

1. **Task 1: anchor clause, row 28 re-reviewed** - `185c7444` (docs)
2. **Task 2: all rows anchored, `anchor` required** - `999da4fc` (docs)

## Tracer checkpoint

The first executor stopped at the tracer feedback gate after Task 1. The repository owner approved on 2026-12-24 (UTC), relayed by the orchestrator: "Approve, and later tracer gates". A fresh executor ran Task 2.

## Row 28 re-review

Read 2026-12-24T19:24:57Z (by the Task 1 executor): `src/core/platform/manager/user_service.rs:1582`. The line is inside `mod tests` (line 492) under `#[cfg(test)]` (line 491), which runs to the end of the file (line 1652). `verify_password` (line 107) only parses the hash, so the call returns `HashError`. The literal pair appears in no other `.rs` file outside `target/`. Conclusion: test-only data, the dismissal stands.

## TDD record

Each task's RED and GREEN are in one commit, as the plan specifies.

**Task 1 RED** (re-run from the committed harness against the pre-change guard):

```
FAIL: expected non-zero exit for: an anchor that moved to another line (got 0)
FAIL: expected non-zero exit for: an anchor that no line of the file holds (got 0)
FAIL: expected non-zero exit for: a line number past the end of the file (got 0)
FAIL: expected non-zero exit for: a line number of zero (got 0)
FAIL: expected non-zero exit for: a path with no line number while an anchor is given (got 0)
FAIL: expected non-zero exit for: an anchor shorter than 8 characters after trimming (got 0)
❌ 6/18 assertion(s) failed.
```

**Task 2 RED** (2026-12-24T19:31:08Z):

```
FAIL: expected non-zero exit for: an entry with no anchor field (got 0)
❌ 1/19 assertion(s) failed.
```

**GREEN:** all 19 assertions pass, `make check-codeql-dismissals` passes, and `shellcheck -S warning` is clean on both scripts.

## Moved rows

| Alert | File | Old line | New line |
|-------|------|----------|----------|
| 40 | `crates/paladin-memory/src/services/rag_retrieval_service.rs` | 106 | 360 |
| 43 | `src/application/services/paladin/paladin_builder.rs` | 1518 | 1522 |
| 44 | `src/application/services/paladin/paladin_builder.rs` | 1591 | 1595 |
| 49 | `src/bin/paladin-server.rs` | 387 | 581 |
| 65 | `src/config/treasurer.rs` | 1555 | 2022 |
| 66 | `src/config/treasurer.rs` | 1556 | 2023 |
| 67 | `src/config/treasurer.rs` | 1566 | 2033 |
| 68 | `src/config/treasurer.rs` | 1567 | 2034 |
| 69 | `src/config/treasurer.rs` | 1583 | 2050 |
| 79 | `src/application/services/paladin/paladin_builder.rs` | 1558 | 1562 |
| 80 | `crates/paladin-llm/src/config/layers.rs` | 700 | 836 |
| 81 | `crates/paladin-llm/src/config/layers.rs` | 750 | 886 |
| 94 | `src/infrastructure/web/run_api_wiring.rs` | 2934 | 3642 |
| 95 | `src/infrastructure/web/run_api_wiring.rs` | 2937 | 3645 |
| 96 | `src/infrastructure/web/run_api_wiring.rs` | 2941 | 3649 |
| 97 | `src/infrastructure/web/run_api_wiring.rs` | 2943 | 3651 |
| 98 | `src/infrastructure/web/run_api_wiring.rs` | 2944 | 3652 |
| 99 | `src/infrastructure/web/run_api_wiring.rs` | 2945 | 3653 |
| 100 | `src/infrastructure/web/run_api_wiring.rs` | 1377 | 1696 |

Every statement was at the line in the plan's table. The line numbers quoted in the prose of the other rows were checked too and still hold.

**Anchor that occurs more than once:** `"{line}"` (rows 95 and 96) is held by 16 lines of `run_api_wiring.rs` (804, 805, 1074, 1169, 1696, 3089, 3090, 3102, 3154, 3260, 3645, 3649, 3651, 3652, 3653, 3697). Each of those two source lines is only `"{line}"`, so the anchor cannot be lengthened. A shift of exactly 4 lines could leave one of these two rows silently matching its neighbour's line; rows 94 and 97 to 99, in the same test function, have unique anchors, so a shift of the function still fails CI. The other 43 anchors each match one line.

## Decisions Made

- Row 63's anchor is `let key = [0u8; 16];` without the trailing comment, so a comment edit does not fail CI.
- Row 79's anchor is the start of the format string, `"auto-selected temperature {} is not accepted by model`, without the line continuation.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing critical] Added a line-zero case**
- **Found during:** Task 1
- **Issue:** `path:0` could wrap to the last line of the file and pass.
- **Fix:** The clause rejects any line outside 1 to the file length, and the harness has a sixth firing anchor case for line 0.
- **Files modified:** `scripts/check-codeql-dismissals.sh`, `tests/scripts/check-codeql-dismissals_test.sh`
- **Committed in:** `185c7444`

**Total deviations:** 1 auto-fixed (Rule 2). No scope change.

## Issues Encountered

None. After Task 1 the first executor reported the harness, clippy, the tests and `make api-surface` green. Task 2 changed no Rust source or Cargo file, so those three were not run again; `cargo fmt --check` passed.

## Known Stubs

None.

## User Setup Required

None - no external service configuration required. The merge above is the one maintainer action.

## Next Phase Readiness

- DOCS-14 is only half done here: the codebase map half is in 70-09 (70-08 also declares the requirement), so it stays unchecked in `REQUIREMENTS.md` until those plans have summaries.
- Any later edit that shifts a dismissed statement now fails its own pull request until the row's line number is moved.

---
*Phase: 70-ci-evidence-documentation-currency*
*Completed: 2026-12-24*

## Self-Check: PASSED

The four modified files exist and commits 185c7444 and 999da4fc are in the history.
