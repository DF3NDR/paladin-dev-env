---
phase: 61-durable-runtime-correctness
plan: 04
subsystem: run-worker
tags: [atomic-terminal-write, cr-01, fault-injection, g14, in-8, FIXES-07]

requires:
  - phase: 61
    provides: "RunRepositoryPort::transition_with_outcome and its contract clauses (plan 61-01)"
  - phase: 57
    provides: "agent-kind run path and the WR-04 terminal-event-after-commit ordering"
provides:
  - "All five worker terminal write sites (agent completion, persist_failure, persist_agent_halt, both graph OutcomeAction::Transition arms) on one transition_with_outcome call"
  - "fault_matrix test harness: FaultMode, FaultInjectingRepository, ZeroDelayRequeueQueue, RecordingAgentPort, DriveReport, drive_to_quiescence, assert_agent_invariants"
  - "CR-01 regression test and the full N-by-mode agent completion matrix"
  - "G14/PLAT-09 proven by atomicity (one Terminal write event), IN-8 window comment rewritten as closed"
affects: [61-07 (reuses fault_matrix over the other terminal routes), 61-08 (MIGRATION 12.1 at-least-once note, CHANGELOG)]

tech-stack:
  added: []
  patterns:
    - "Two-mode fault injection: fail the Nth counted write before or after applying it, swept over N in 1..=K measured by a fault-free dry run"
    - "Zero-delay requeue queue double instead of sleeps (Phase 55 D-09)"

key-files:
  created: []
  modified:
    - src/application/services/run/worker.rs
    - src/application/services/run/worker_tests.rs

key-decisions:
  - "No in-place retry of the terminal write anywhere (D-18): a write that changed nothing leaves the row Running and is redelivered under a bumped attempt"
  - "The graph Transition arm uses one call for every transition target (Completed, Failed, Halted, Cancelled and AwaitingInput), since the in-memory contract accepts any legal edge"
  - "FailAt reduced to a single Terminal(RunStatus) variant once StatusTo and Outcome had no remaining user"

patterns-established:
  - "Terminal-path write log is an enum (WriteEvent::StatusFlip | Outcome | Terminal) so a test can assert the absence of bare record_outcome and bare terminal update_status"

requirements-completed: []

duration: 2 sessions (tracer, checkpoint, continuation)
completed: 2026-12-04
status: complete
---

# Phase 61 Plan 04: Atomic Terminal Writes in the Run Worker Summary

**Every terminal transition in the run worker now writes status and outcome in one atomic `transition_with_outcome` call; CR-01 (a landed commit that reported an error losing the outcome) is closed and proven by a fault matrix over every counted write in both fail-before and fail-after modes. No in-place retry was added.**

Plan-start SHA: `b9b093e`

## Performance

- **Tasks:** 2 of 2 (Task 1 tracer, Task 2 auto/tdd)
- **Commits:** 3de08df (Task 1), 3c9ecc2 (Task 2)
- **Files:** `src/application/services/run/worker.rs`, `src/application/services/run/worker_tests.rs`

## Accomplishments

- Task 1 (tracer, human-verified at the checkpoint): agent completion block makes one `transition_with_outcome(Running -> Completed, ..)` call with the output; the `fault_matrix` module and the CR-01 regression test were added. With the old worker.rs restored, both new tests failed with a lost outcome (mutation check).
- Task 2: `persist_failure`, `persist_agent_halt` and both arms of the graph `OutcomeAction::Transition` branch collapsed to one `transition_with_outcome` each. `bounded_run_error` (redact, then bound) still sits above the write in `persist_failure`. The nack(1 s) on a `persist_failure` error, the no-nack `?` propagation in `persist_agent_halt`, and the event/ack/webhook ordering after success are unchanged.
- The G14/PLAT-09 comment at the graph Transition arm, the D-14 comment sentence ("reason is on the row BEFORE its status flips"), and the `persist_agent_halt`/`persist_failure` doc comments were rewritten: status and reason land together and the Phase 42 IN-8 window is closed.
- `halting_transition_records_the_outcome_before_the_status_flip` became `halting_transition_writes_status_and_reason_in_one_operation`: `OrderRecordingRepository` now logs a `WriteEvent` enum; the halting run shows exactly one `Terminal { to: Halted, reason_present: true, waypoint_present: true }` after the claim flip, with no `Outcome` event and no terminal `StatusFlip`, and the Completed fixture shows the same single write.
- `agent_failure_whose_persist_fails_...` and `agent_kind_halt_whose_terminal_write_fails_emits_no_terminal_event` (renamed) now inject through `FailAt::Terminal`; `FailAt::StatusTo` and `FailAt::Outcome` had no other user and were removed.

## Fault matrix measurement

- **K = 2** counted writes on the agent completion route (the claim `update_status` and the terminal `transition_with_outcome`; `bump_attempt` and `clear_pending_responses` do not occur on a first-attempt agent run).
- **Matrix size: 2 x 2 = 4 cells** (n in 1..=2, FailBeforeApply and FailAfterApply), every cell asserting: no reader-visible partial terminal row, final row Completed with output, no `(run_id, attempt)` executed twice; for n = K AfterApply exactly one execution and the redelivery acked by the stale-message arm; for n = K BeforeApply exactly two executions under attempts 1 and 2; for n = 1 exactly one execution.

## Production write-site counts (worker.rs, before `mod tests {`)

| Call | Count |
| ---- | ----- |
| `.record_outcome(` | 0 |
| `.update_status(` | 2 (the Queued->Running and AwaitingInput->Running claim arms) |
| `.transition_with_outcome(` | 4 (agent completion, `persist_agent_halt`, `persist_failure`, graph Transition) |

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] `RunScope` has no `attempt` field**
- **Found during:** Task 1 (harness)
- **Issue:** The plan told `RecordingAgentPort` to record `(scope.run_id, scope.attempt)`, but `RunScope` carries no attempt.
- **Fix:** `RecordingAgentPort` records `(scope.run_id, attempt)` by reading the run row's persisted `attempt` at execution time, which is the same value the worker bumped on claim.
- **Files modified:** `src/application/services/run/worker_tests.rs`
- **Commit:** 3de08df

No other deviations; Task 2 executed as written. The plan's `<action>` step 3 conditional ("remove `FailAt::StatusTo` and `FailAt::Outcome` if no test uses them") was taken in full.

## Verification

- `cargo test --offline -p paladin-ai --lib --features web-server -- application::services::run::` 277 passed, 0 failed; same filter without `web-server` 277 passed.
- `cargo clippy --offline -p paladin-ai --all-targets --features web-server -- -D warnings` and `cargo fmt --all --check` clean.
- `make api-surface` unchanged (4331 items); no production symbol was added.
- Acceptance greps: `record_outcome(` 0, `update_status(` 2, `transition_with_outcome(` 4; `bounded_run_error(` precedes the write inside `persist_failure`; `IN-8` present once, `Accepted window` absent; the two new test names present, the old order-pinning test name absent.
- Not run here: the security gate `make security` (no dependency changes in this plan) and `cargo llvm-cov` (disk).

## Notes for later plans

- FIXES-07 stays ticked as 61-01 left it; it is fully delivered only after 61-04 and 61-07 (the other terminal routes run the same harness) and the 61-08 MIGRATION 12.1 note on the at-least-once window. `requirements-completed` is therefore empty here.
- ADR-0057 (`.planning/decisions/0057-mid-run-halt-contract.md`, G14 "The reason is written before the status flips") still describes the old order; updating it belongs with the 61-08 documentation work.
- The `record_outcome_before_status_flip_is_accepted` contract clause remains valid (the port still permits the order); the worker simply no longer relies on it.

## Known Stubs

None.

## Threat Flags

None. No new endpoint, auth path, file access or schema change; T-61-13 through T-61-16 are mitigated as planned (one atomic write per site, redaction before bounding above the write, events and webhook only after a committed write, no retry loop).

## Self-Check: PASSED

- `src/application/services/run/worker.rs` and `worker_tests.rs` modified and committed.
- Commits 3de08df and 3c9ecc2 present in `git log`.
