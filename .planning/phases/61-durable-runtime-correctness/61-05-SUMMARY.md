---
phase: 61-durable-runtime-correctness
plan: 05
subsystem: run-submission
tags: [admission-settlement, drop-safety, detached-task, in-03, FIXES-08, drop-at-every-poll]

requires:
  - phase: 61
    provides: "plan 61-01 test-module forwarding on ParkingRepository"
  - phase: 57
    provides: "AdmissionSettlement guard and the 57-REVIEW IN-03 finding"
provides:
  - "persist_enqueue_and_settle: row write, enqueue and admission settlement in one task spawned on the current runtime (inline with no runtime)"
  - "AdmissionSettlement reduced to a last-resort give-back that never reads the run row"
  - "Drop-at-every-poll harness (YieldingRepository, YieldingQueue, YieldingWaypoints, DropRig, drop_at_every_poll) and its use over submit, fork and Treasurer-less submit"
  - "Treasurer residual paragraph (D-08) describing the detached-task guarantee"
affects: [61-06, 61-08 (CHANGELOG / MIGRATION notes)]

tech-stack:
  added: []
  patterns:
    - "Spawn-and-await-the-JoinHandle so a caller's drop detaches the task instead of cancelling it"
    - "Level-triggered semaphore signals (settled, enqueued) instead of sleeps in drop tests"
    - "Drop the future after n polls for n = 0.. until it completes, deciding task existence from completed-call counters"

key-files:
  created: []
  modified:
    - src/application/services/run/submission.rs
    - src/application/services/treasurer/mod.rs

key-decisions:
  - "Spawn unconditionally (with or without a Treasurer): the Queued-row-without-queue-entry hole exists without one"
  - "No runtime: persist-and-enqueue runs inline and the guard logs that the admission could not be given back; nothing blocks inside Drop"
  - "A JoinError maps to RunSubmissionError::Backend naming only the run id"
  - "The guard's error lines carry the run id only (no admission contents, tenant or key identifiers)"

patterns-established:
  - "DropRig::task_exists decides from counters of calls that completed (Treasurer admits == 1, else the owner read), because there is no await between that point and the spawn"

requirements-completed: [FIXES-08]

duration: two sessions (tracer 0ccd9c1, then this continuation)
completed: 2026-12-04
status: complete
---

# Phase 61 Plan 05: Dropped submissions settle exactly once Summary

**A caller that disconnects after admission still gets its run: the row write, the enqueue and the admission confirm/abandon run in one spawned task, and the drop guard no longer reads the row.**

## Performance

- **Tasks:** 2 of 2 (Task 1 was the tracer, approved at the feedback gate)
- **Commits:** 0ccd9c1 (Task 1), 0177f74 (Task 2)
- **Files modified:** 2

## Accomplishments

- `persist_enqueue_and_settle` owns a `Run` and the two `Arc`s, writes the row (insert or `insert_with_latest`), enqueues, settles the admission from the result, and hands the resolved run back through the JoinHandle. `admit_and_persist` spawns it on `Handle::try_current()` and awaits the handle, so dropping the caller detaches rather than cancels. With no runtime it awaits the same future inline.
- `AdmissionSettlement` lost its repository field. Armed at drop (the task never ran or panicked) it logs at error level with the run id only and spawns `abandon`; with no runtime it logs that the admission could not be given back and does not panic. No row read remains in `Drop`.
- The AdmissionSettlement and `admit_and_persist` rustdoc and the "A notice observes, never gates" paragraph in `treasurer/mod.rs` now say the read-then-abandon race is gone and that only a process crash or a drop inside `admit` itself remains.
- Drop-at-every-poll tests cover submit with a Treasurer, fork with a Treasurer, and submit with no Treasurer.

## Drop-loop coverage (poll points exercised)

| Test | Poll points (n) | Drops after admission / spawn |
| ---- | --------------- | ----------------------------- |
| submit with a Treasurer | 7 (n = 0..6) | 3 |
| fork with a Treasurer | 9 (n = 0..8) | 3 |
| submit without a Treasurer | 6 (n = 0..5) | 3 |

Each loop asserts the run is non-vacuous (at least one drop after the task exists). Per n: when the task exists, (admits, confirms, abandons) is (1, 1, 0), one new row, one new queue entry; otherwise (0, 0, 0), no row, no entry. The no-Treasurer loop asserts row exists iff queue entry exists.

## Task Commits

1. **Task 1 (tracer): detached persist, enqueue and settle; guard slimmed; submit drop loop** - `0ccd9c1` (fix)
2. **Task 2: fork and Treasurer-less drop loops; Treasurer residual doc** - `0177f74` (test)

## Tests

Added (plan list): `dropping_a_submit_at_every_poll_never_gives_back_a_committed_runs_admission`, `dropping_a_fork_at_every_poll_never_gives_back_a_committed_runs_admission`, `dropping_a_submit_without_a_treasurer_never_strands_a_queued_row`, `an_armed_settlement_dropped_in_a_runtime_gives_the_admission_back`, `an_armed_settlement_dropped_without_a_runtime_does_not_panic`, `a_submission_dropped_while_its_row_is_written_still_persists_and_confirms`, `a_submission_dropped_while_it_is_enqueued_still_enqueues_and_confirms`. The two old inverted tests (`..._before_its_row_is_written_gives_the_notice_back`, `..._after_its_row_is_written_confirms_the_notice`) were rewritten, not kept.

Added beyond the plan: `a_settled_guard_dropping_does_nothing` and `the_guard_error_lines_name_only_the_run_id` (the latter closes the log-privacy prohibition with a test).

Verification at Task 2: `application::services::run::` plus `application::services::treasurer` 369 passed, 0 failed; `cargo clippy -p paladin-ai --all-targets --features web-server -- -D warnings` clean; `cargo fmt --all --check` clean; `make api-surface` reports the surface unchanged.

Mutation checks: with the spawn forced inline, the submit drop loop failed at poll 3 and both rewritten park tests failed (Task 1). Repeated in Task 2 across the three `dropping_a_*` loops with the spawn forced inline: the run hung rather than failing an assertion (a loop waits on an `enqueued` / `settled` signal that never arrives once the dropped future cancels the write). It was killed and the mutation reverted without isolating which loop hung, so a regression of this kind shows up as a hang, not necessarily a red assertion.

## Deviations from Plan

None - plan executed as written. `DropRig::for_fork` was added in Task 2 rather than Task 1 (it was left out of the tracer to keep clippy free of dead code), and the fork loop records its fork point in a shared cell written by the build closure because `drop_at_every_poll` builds the rig and the request separately.

## Known Stubs

None.

## Threat Flags

None. No new endpoint, auth path, file access or schema change; the spawn is internal to `RunSubmissionService`.

## Issues Encountered

- Mutation run for Task 2 took the full 10-minute foreground limit because the mutated test hung; the process was killed and `submission.rs` restored from a copy before committing. The committed file contains no mutation or temporary instrumentation (grep for the markers returns 0).

## Self-Check: PASSED

Verified: `0ccd9c1` and `0177f74` exist in git log; `submission.rs` and `treasurer/mod.rs` modified; the three drop-loop tests pass; no deleted files in the Task 2 commit.
