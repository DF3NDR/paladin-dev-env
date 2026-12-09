---
phase: 61-durable-runtime-correctness
plan: 09
subsystem: run-worker
tags: [fault-matrix, redelivery, waypoint, hitl, gap-closure, d-18]

requires:
  - phase: 61-durable-runtime-correctness
    provides: plan 61-07 fault matrix that found the two defects (WINDOWS 109 and 110)
provides:
  - "A graph run whose AwaitingInput park write fails or errors stays parked on its own Waypoint and can still be answered"
  - "A resumed run whose answers the engine already consumed is completed (or re-parked) from its durable Waypoint instead of recorded Failed"
  - "A fault matrix with no pinned defect: every graph route is held to assert_route_invariants"
affects: [61-08, MIGRATION 12.1, CHANGELOG]

tech-stack:
  added: []
  patterns:
    - "Restate the durable Waypoint's outcome on redelivery instead of making an engine call the engine is certain to refuse"
    - "Gate every such restatement on first_dispatch == false (D-21)"

key-files:
  created: []
  modified:
    - src/application/services/run/worker.rs
    - src/application/services/run/worker_tests.rs
    - .planning/WINDOWS.md

key-decisions:
  - "D-20: a park is notified at least once; a message delivered twice for a parked run enqueues a second awaiting_input delivery (accepted, pinned by test)"
  - "D-21: the fix applies to redeliveries only; a brand-new Queued run on an already parked thread is still refused and recorded Failed (pinned by test)"
  - "D-22: the AwaitingInput claim arm is unchanged; a parked run reads running between the claim flip and the restated park"
  - "The consumed-answers test compares parley ids, not Waypoint status alone: the second-park route proves status alone would hand a second park the first park's answers"

patterns-established:
  - "One plain-resume path (resume_from_waypoint) shared by the Resume arm and a consumed-answers ResumeWith, so the two cannot drift"

requirements-completed: [FIXES-07]

duration: not recorded (two sessions, split at the tracer checkpoint)
completed: 2026-12-07
status: complete
---

# Phase 61 Plan 09: Gap closure for the two fault-matrix defects Summary

**A redelivered run now restates what its durable Waypoint says (a parked run stays parked and answerable; a completed run stays completed) instead of making an engine call the engine must refuse and being recorded Failed; no public API changed.**

## Performance

- **Tasks:** 3 of 3 (Task 1 tracer, Task 2 TDD, Task 3 ledger)
- **Files modified:** 3 (worker.rs, worker_tests.rs, WINDOWS.md)
- **PLAN_START:** f1d5b74a45e205665fdd657aac01154e0e224bea
- **Commits:** 1137ee0 (Task 1), 9503206 (tracer evidence notes), a85d2d0 (Task 2), c892e13 (Task 3)

## Accomplishments

- Defect 1 (WINDOWS 109, plan 61-07 finding 1): a park write that fails, or applies and reports an error, no longer costs the parked run. The redelivery rebuilds the `RunOutcome::AwaitingInput` from the latest Waypoint (`parked_outcome`) with no engine call, and the existing atomic `transition_with_outcome` writes it. Both fault modes, with an answer accepted afterwards completing the run.
- Defect 2 (WINDOWS 110, plan 61-07 finding 2): a `clear_pending_responses` write that changed nothing, after `resume_with` already completed the thread, no longer fails the run. The redelivery sees (`answers_still_outstanding`) that no pending answer is still wanted by the latest Waypoint and takes the plain-resume path, which returns the Completed thread's stored outcome without running a node.
- Same class, proven: a resume that consumes its answers and parks on a second gate holds the D-18 invariants at all three counted writes in both modes.
- The matrix is whole (D-04): the pinned-defect type, assertion, single-cell helper and defect-aware sweep are gone; `assert_route_invariants` has a byte-identical body to the one plan 61-07 left.

## Task Commits

1. **Task 1 (tracer)** - `1137ee0` fix(61-09): restate a parked run on redelivery instead of failing it
2. **Tracer evidence notes** - `9503206` (partial SUMMARY, replaced by this file)
3. **Task 2** - `a85d2d0` fix(61-09): resume from the durable Waypoint when pending answers were already consumed
4. **Task 3** - `c892e13` docs(61-09): close the two fault-matrix defects in the windows ledger

## What changed in worker.rs (private; no public symbol)

- `fn parked_outcome(&Waypoint) -> Option<RunOutcome>`: the engine's own AwaitingInput outcome rebuilt from the Waypoint (its unanswered parleys, its id), `None` for any other status.
- `fn answers_still_outstanding(&Waypoint, &[ParleyResponse]) -> bool`: true only when the Waypoint awaits input and at least one pending answer names one of its parleys that has no accepted response. Only parley ids are compared; no answer value is read.
- `run_once` builds one local `resume_from_waypoint` async block (restated park on a redelivery of an awaiting Waypoint, else `engine.resume`). The `Resume` arm awaits it. The `ResumeWith` arm calls `resume_with` exactly as before on a first dispatch or while answers are outstanding, else awaits the same block; the existing single `clear_pending_responses` follows an Ok result, propagated with `?` (no loop, no in-place retry).
- Untouched against PLAN_START (diffed): `WorkerDispatch` (four variants), `decide`, the claim match, `record_engine_failure`, `persist_failure`, the Transition arm, the body of `assert_route_invariants`. Standing production counts: 0 `record_outcome`, 2 `update_status`, 4 `transition_with_outcome`, 1 `clear_pending_responses`. `make api-surface` unchanged (4331 items). No file under src, crates or tests changed except worker.rs and worker_tests.rs.

## Red evidence

### Task 1 step 1: both defects pinned on the pre-fix tree

```
test ...fault_matrix::known_defect_graph_resume_clear_write_fault_before_apply_fails_a_completed_run ... ok
test ...fault_matrix::known_defect_graph_awaiting_input_park_write_fault_fails_the_parked_run ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1561 filtered out
```

### Task 1 step 2: red before any worker.rs edit

```
test ...worker_tests::first_dispatch_on_a_thread_already_parked_is_still_refused ... ok
test ...fault_matrix::graph_awaiting_input_message_delivered_twice_restates_the_park_and_notifies_again ... FAILED
test ...fault_matrix::graph_awaiting_input_park_write_fault_keeps_the_run_parked_and_answerable ... FAILED
test ...fault_matrix::graph_awaiting_input_fault_matrix_holds_the_d18_invariants ... FAILED
test result: FAILED. 1 passed; 3 failed
```

All three failed on a `Failed` row whose error was the engine's refusal (`thread ... is awaiting input and cannot be resumed with plain resume`): the matrix at `n=2 of k=2, mode=BeforeApply`, the regression test at "no read showed Failed", the delivered-twice test at row status `Failed` instead of `AwaitingInput`. The D-21 test passed before the change, as the plan requires.

### Task 2 step 1: red before the production change (after Task 1's restatement was already in)

```
test ...fault_matrix::graph_resume_clear_write_fault_before_apply_completes_the_run ... FAILED   ("no read showed Failed")
test ...fault_matrix::graph_resume_with_answers_fault_matrix_holds_the_d18_invariants ... FAILED
test ...fault_matrix::graph_resume_into_a_second_park_fault_matrix_holds_the_d18_invariants ... FAILED
test result: FAILED. 0 passed; 3 failed
```

- Resume matrix: first failing cell `n=2 of k=3 (terminal write at 3), mode=BeforeApply` (the `clear_pending_responses` write failing before it applies); row `Failed`, attempt 3, error `thread thread-... is not awaiting input (status: Completed)`, pending answers still on the row.
- Second-park matrix: first failing cell is exactly the plan's prediction: `n=2 of k=3, mode=BeforeApply`, the `clear_pending_responses` write failing before it applies; row `Failed`, attempt 3, error `unknown parley id: 01a24de7-...` (`EngineError::UnknownParleyId`: the redelivery handed the second park the first park's answers). All other cells of that route (n=1 both modes, and the earlier cells) were already green, held by Task 1's restatement. The plan's stop condition (green, or red at another cell) did not trigger.

## Mutation checks (four; code restored and diffed identical after each)

1. Task 1, `parked_outcome` returns None unconditionally: `graph_awaiting_input_fault_matrix_holds_the_d18_invariants` FAILED at `n=2 of k=2 (terminal write at 2), mode=BeforeApply`, row `Failed`.
2. Task 1, `first_dispatch` condition dropped from the Resume arm: `first_dispatch_on_a_thread_already_parked_is_still_refused` FAILED (row `AwaitingInput`, not `Failed`).
3. Task 2, `answers_still_outstanding` returns true unconditionally: all three of `graph_resume_with_answers_fault_matrix_holds_the_d18_invariants` (at `n=2 of k=3, BeforeApply`), `graph_resume_clear_write_fault_before_apply_completes_the_run` and `graph_resume_into_a_second_park_fault_matrix_holds_the_d18_invariants` (at `n=2 of k=3, BeforeApply`) FAILED.
4. Task 2, `answers_still_outstanding` made status-only (true whenever the Waypoint awaits input, ignoring parley ids): `graph_resume_with_answers_fault_matrix_holds_the_d18_invariants` and `graph_resume_clear_write_fault_before_apply_completes_the_run` still PASSED; `graph_resume_into_a_second_park_fault_matrix_holds_the_d18_invariants` FAILED at `n=2 of k=3, BeforeApply`. This is the proof that the parley-id comparison, not the status, holds the second-park cell.

## Second-park route measurements

K = 3. Write log: `update_status` (claim), `clear_pending_responses`, `transition_with_outcome` (the second park). Attempts executed: `[2]`. One execution fault-free (`n1`), none extra after a fail-before-apply terminal write. With the clear write failing before it applies, the row ends `AwaitingInput` on the second park's Waypoint (one unanswered parley), `pending_responses` empty, exactly one execution.

## Verification (final state)

- `application::services::run::` 307 passed, with `--features web-server` and with default features.
- `fault_matrix`: 17 `#[tokio::test]`, 0 failed. The four new tests are present; the first-dispatch test (D-21) passes. Unit tests `answers_are` 4 passed, `parked_outcome` 3 passed.
- `cargo clippy -p paladin-ai --all-targets --features web-server -- -D warnings`, `cargo fmt --all --check`, `make api-surface` (unchanged, 4331 items): clean.
- No pinned defect outside comments (0 matches for `KnownDefect`, `known_defect`, `RESUME_CLEAR_BEFORE_APPLY`, `run_matrix_with_defects`); no `sleep` in `fault_matrix`; no intra-doc link to a private function.
- Not run here (per plan): `make security`, the rustdoc zero-warning bar, `cargo llvm-cov`; they run in plan 61-08's phase gate and CI.

## Credential-handling review (T-61-35)

Manual review of `git diff PLAN_START -- src/application/services/run/worker.rs` against `.github/instructions/security.instructions.md`: the change adds no log line, no `format!`, no error text reaching the run row and no `Debug` formatting; `answers_still_outstanding` compares parley ids only and never reads an answer value; no API key, secret, external response body, HTTP client or redirect behaviour is touched. Result: nothing to flag. (This diff adds no webhook delivery code; the existing delivery path is reused unchanged, so the SSRF guard and signature items are not in scope.)

## Closing evidence for the WINDOWS ledger

Closed through `gsd-tools windows fixed`, commit `c892e13`; `open_count: 0`.

- **Entry 109** (park write fault): fixed by `1137ee0`. Held by `graph_awaiting_input_fault_matrix_holds_the_d18_invariants` and `graph_awaiting_input_park_write_fault_keeps_the_run_parked_and_answerable` (plus `graph_awaiting_input_message_delivered_twice_restates_the_park_and_notifies_again` for D-20 and D-22, and `first_dispatch_on_a_thread_already_parked_is_still_refused` for D-21).
- **Entry 110** (clear write fault): fixed by `a85d2d0`. Held by `graph_resume_with_answers_fault_matrix_holds_the_d18_invariants`, `graph_resume_clear_write_fault_before_apply_completes_the_run` and `graph_resume_into_a_second_park_fault_matrix_holds_the_d18_invariants`.

## Deviations from Plan

### Auto-fixed / adapted

1. **[Plan wording] `grep -c 'fn parked_outcome' worker.rs` prints 4, not 1.** The three plan-mandated unit tests are named `parked_outcome_*`. The nearest correct form `grep -c 'fn parked_outcome('` prints 1. Likewise `grep -c 'fn answers_still_outstanding'` prints 1 (the unit tests are named `answers_are_*`).
2. **[Code shape] The Resume arm calls `parked_outcome(latest)` through `match (&latest, first_dispatch)`** rather than `.and_then(parked_outcome)`, so the plan's `parked_outcome(` pattern counts 2 (definition and use).
3. **[Plan allowed a choice] `graph_cell` gained a sibling `graph_cell_with(spec, fail_nth, mode, webhook)`;** `graph_cell` delegates with `webhook = false`, so no existing `GraphSpec` constant changed. `Cell` has a new `deliveries` field (None in the other constructors).
4. **[Helper] `answer_parked_run`** factors the answer-recording lines of `Setup::ParkThenAnswer`, shared with the park regression test, as the plan required.
5. **[Placement] The D-21 test `first_dispatch_on_a_thread_already_parked_is_still_refused`** lives in the top-level `worker_tests` module, not in `fault_matrix`, which the plan allowed and which keeps the `fault_matrix` `#[tokio::test]` count at the 17 the Task 2 acceptance expects.
6. **[Unavoidable] The assertion message inside `assert_route_invariants`** still says "the stale-message arm acked the redelivery" on the park cells, because the body must stay byte-identical; only the doc comment bullet (b) was corrected (the redelivery is claimed, the park restated, then acked).
7. **[Code shape, Task 2] One shared path as a local async block.** The plan let the choice between a local async block and a private method be free; a local `resume_from_waypoint` async block, defined before the dispatch match, is awaited by both arms. The long Task 1 explanatory comment moved from the Resume arm to that block (with the D-20/D-21/D-22 statements), and the `ResumeWith` arm carries its own comment. In `answers_are_not_outstanding_once_the_waypoint_is_past_awaiting_input`, the plan's "Halted or Failed" statuses are built as `WaypointStatus::Halted` (a unit variant) and `WaypointStatus::Failed { error, failed_node, node_error: None }`.

None needed Rule 1-4 handling; the plan's red-step prediction for the second-park route held exactly.

## Known Stubs

None.

## Threat Flags

None. No new endpoint, auth path, file access or schema change; the change is two private pure functions and two dispatch arms.

## For plan 61-08

Plain words for MIGRATION 12.1 and the CHANGELOG (no public API changed, so no MIGRATION 12.2 row or allowlist entry):

- **Behaviour change 1.** A graph run parked on a Parley whose park write fails, or applies and reports an error, stays parked and can still be answered. Before this plan it was recorded `failed` with the engine's refusal (`... is awaiting input and cannot be resumed with plain resume`) as the error.
- **Behaviour change 2.** A resumed run whose answers the engine had already consumed (its clearing write lost) is completed from its durable Waypoint, or restated at its next park if it parked again. Before this plan it was recorded `failed` (`... is not awaiting input (status: Completed)`, or `unknown parley id` for a second park). No node runs again and nothing settles twice; neither defect doubled or lost money.
- **D-21 (scope).** The fix applies to redeliveries only. A new run dispatched for the first time on a thread that is already parked is still refused by the engine and recorded `failed`, as before.
- **D-20 (webhooks).** One park can produce a second `awaiting_input` webhook delivery when its queue message is delivered again; deliveries are not de-duplicated, so the receiver gets a second POST carrying the same parley. A receiver must tolerate a repeat. A park write that failed produces exactly one delivery (the restated park's), not none and not two.
- **D-22 (polling clients).** A parked run can read `running` for a moment during a redelivery (between the claim flip and the restated park write). An answer submitted in that moment gets `record_resume`'s existing typed refusal (thread not awaiting input) and must be retried. The same redelivery restates the park without emitting a new stream event, so an SSE subscriber attached during that instant sees its stream end with no terminal event (T-61-37, accepted); the run row reads `awaiting_input` afterwards.

## Self-Check: PASSED

- worker.rs and worker_tests.rs exist with the changes above; `.planning/WINDOWS.md` shows `open_count: 0` and entries 109 and 110 `fixed`.
- Commits 1137ee0, 9503206, a85d2d0 and c892e13 exist in `git log`.
