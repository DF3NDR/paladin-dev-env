---
phase: 61-durable-runtime-correctness
plan: 07
subsystem: run-worker
tags: [fault-injection, fault-matrix, worker, treasurer, D-04, D-18, FIXES-07, known-defects]

requires:
  - phase: 61
    provides: "plan 61-04 atomic transition_with_outcome and the FaultInjectingRepository / ZeroDelayRequeueQueue / drive_to_quiescence harness"
provides:
  - "The D-04 fault matrix over every terminal route of the run worker, K measured per route by a fault-free dry run"
  - "Route, Measured, GraphSpec/Setup, KnownDefect and assert_route_invariants in the fault_matrix module"
  - "Two production defects found by the matrix, pinned as named known_defect_* tests"
affects: [61-08, FIXES-07 sign-off, the next phase that touches worker.rs run_once]

tech-stack:
  added: []
  patterns:
    - "Measured-K matrix: every route is dry-run fault-free, then every counted write is failed in both modes; nothing is hard-coded"
    - "A measured production defect is pinned by assert_known_defect inside the sweep (no cell skipped or loosened) plus a named known_defect_* test with durable-state evidence"

key-files:
  created: []
  modified:
    - src/application/services/run/worker_tests.rs

key-decisions:
  - "Graph-route reading of D-18 (c), approved at the tracer gate: with a durable Waypoint a fail-before-apply terminal write is followed by 0 extra executions and 0 extra settlements, attempt bumped to 2; exactly one extra execution under the bumped attempt is an agent-route-only truth. Both are exact-equality assertions."
  - "worker.rs was not touched. Two measured defects are asserted as observed and recorded, not fixed (findings policy)."

patterns-established:
  - "Per-route Route constants (expected status, outcome predicate, fault-free executions, before-apply extra executions, LLM calls per execution)"

requirements-completed: [FIXES-07]

duration: two sessions (tracer e919988, then this continuation)
completed: 2026-12-04
status: complete
---

# Phase 61 Plan 07: Fault matrix over every terminal route Summary

**Every terminal route of the run worker now sits under a measured, two-mode fault sweep. No route re-spends or re-settles after a landed commit, and the sweep found two production defects in the graph path (a parked run and a completed run are each recorded `Failed` after one specific write fault); they are pinned, not fixed.**

## Findings (read first)

Two production defects in `run_once` were found. Neither loses or doubles money (no node re-executes in any affected cell); both record a wrong terminal status. Both are test-pinned as `known_defect_*` tests and logged in `.planning/WINDOWS.md` as open `unmet-truth` entries, so `/gsd-ship` will block until they are fixed or waived.

### Defect 1: a failed or errored AwaitingInput park write fails the parked run (both fault modes)

- **Cells:** graph AwaitingInput route, write 2 (the park `transition_with_outcome`), BeforeApply and AfterApply.
- **What happens:** the redelivered dispatch finds a Waypoint and no answers, so `WorkerDispatch::decide` returns `Resume`. The engine refuses a plain `resume` of an `AwaitingInput` Waypoint (`ThreadAwaitingInput`, `crates/paladin-battalion/src/engine/mod.rs` ~2555), and `record_engine_failure` writes the run `Failed` with that refusal as its error. BeforeApply: row still `Running`, redelivery bumps the attempt, then fails the run. AfterApply: the row had landed `AwaitingInput`, the redelivery's claim arm flips it to `Running`, then the same refusal fails it.
- **Why it matters:** the thread's latest Waypoint is still `AwaitingInput` with its Parley unanswered, but the run row is terminal, so the caller's later answer finds a finished run. The parked run is lost.
- **Money impact:** none. `n0` ran once; no node re-executes; no settlement.
- **Where:** worker.rs claim arms ~1217-1251 and the dispatch at ~1265 (`decide` returns `Resume` for an `AwaitingInput` latest Waypoint with no pending answers).
- **Pinned by:** `known_defect_graph_awaiting_input_park_write_fault_fails_the_parked_run`.

### Defect 2: a clear_pending_responses write that changes nothing fails a completed run

- **Cell:** graph resume-with-answers route, write 2 (`clear_pending_responses`), BeforeApply.
- **What happens:** `resume_with` already completed the thread and saved a `Completed` Waypoint; the clear fails, `run_once` returns the error, and the row stays `Running` with the answers still pending. The redelivery bumps the attempt, `decide` returns `ResumeWith(pending)`, the engine refuses `resume_with` on a `Completed` thread (`ThreadNotAwaitingInput`, ~2742), and the run is recorded `Failed` although its work completed.
- **Plan prediction not borne out:** the plan expected "the resume executes once more under the bumped attempt" for this cell (D-18 (c)). Measured: zero extra executions and a wrong terminal status instead.
- **Money impact:** none (`n1` ran once, under attempt 2).
- **Where:** worker.rs ~1431-1441 (`clear_pending_responses` after a successful `resume_with`, propagated with `?`).
- **Pinned by:** `known_defect_graph_resume_clear_write_fault_before_apply_fails_a_completed_run` (asserts the thread's latest Waypoint is `Completed` while the row says `Failed`).

When either defect is fixed its test fails; delete the `KnownDefect` entry and the cell falls under `assert_route_invariants`.

## Performance

- **Tasks:** 3 of 3 (Task 1 was the tracer, approved at the feedback gate)
- **Commits:** e919988 (Task 1), 608bd39 (Task 2), 7e00f74 (Task 3)
- **Files modified:** 1 (`src/application/services/run/worker_tests.rs`, test code only)

## Per-route matrix

K is the number of counted repository writes measured by a fault-free dry run; the terminal write index is the position of the dry run's `transition_with_outcome`. "Exec" is the asserted number of executions (agent and graph node runs); attempts are the persisted attempt each ran under. BA = fail before apply, AA = fail after apply. Counts are per (write, mode); a final row status is the route's own unless noted.

| Route | K | Terminal index | Fault-free exec | w1 claim BA / AA | terminal BA / AA |
|-------|---|----------------|-----------------|------------------|------------------|
| agent completion | 2 | 2 | 1 | 1 [1] / 1 [2] | 2 [1,2] / 1 [1] |
| agent failure | 2 | 2 | 1 | 1 [1] / 1 [2] | 2 [1,2] / 1 [1] |
| agent budget halt at dispatch | 2 | 2 | 0 (0 LLM calls) | 0 / 0 | 0 / 0 |
| agent budget halt after a call | 2 | 2 | 1 (2 LLM calls) | 1 [1] / 1 [2] | 2 [1,2] = 4 LLM calls / 1 [1] = 2 LLM calls |
| graph completion (priced Paladin node, recording ledger) | 2 | 2 | 1 | 1 [1] / 1 [2] | 1 [1] / 1 [1] |
| graph AwaitingInput park | 2 | 2 | 1 | 1 [1] / 1 [2] | 1 [1], row Failed (DEFECT 1) / 1 [1], row Failed (DEFECT 1) |
| graph resume-with-answers | 3 | 3 | 1 | 1 [2] / 1 [3] | 1 [2] / 1 [2] |
| graph cancelled | 2 | 2 | 0 | 0 / 0 | 0 / 0 |
| graph spend halt | 2 | 2 | 0 | 0 / 0 | 0 / 0 |
| graph engine failure | 2 | 2 | 0 | 0 / 0 | 0 / 0 |
| corrupt fork | 2 | 2 | 0 | 0 / 0 | 0 / 0 |

Resume-with-answers write 2 (`clear_pending_responses`): BA = 1 execution [2], row `Failed` (DEFECT 2); AA = 1 execution [2], row `Completed`, attempt 3 (see below).

Notes on the table:

- The "terminal BA" extra execution under the bumped attempt (`[1,2]`) is the agent-route D-18 (c) truth: an agent run has no Waypoint, so a redelivery re-runs it. For the after-a-call halt route that is two more LLM calls (4 in total), asserted exactly, never more.
- Graph routes with a durable Waypoint: 0 extra executions and 0 extra settlements after a terminal BA (the redelivery resumes the stored outcome), attempt bumped to 2. Graph completion settlements were `[1]` in every terminal row and `[2]` in the claim-AA row: one settlement per execution, each under the attempt of the execution that made it, no key twice.
- A claim-AA write (write 1 applied but reported an error) re-runs the run once under the bumped attempt because no Waypoint exists yet; total executions stay at the fault-free count.
- Routes that never execute (graph cancelled, spend halt, engine failure, corrupt fork, agent halt at dispatch) show zero executions, zero settlements and zero LLM calls in every row; `assert_route_invariants` asserts this on every cell.

### Graph completion (tracer, Task 1)

K = 2; claim `update_status` index 1, terminal `transition_with_outcome` index 2. Observed rows: n=1 BA executions [1] settlements [1] Completed attempt 1; n=1 AA [2]/[2] Completed attempt 2; n=2 BA [1]/[1] Completed attempt 2; n=2 AA [1]/[1] Completed attempt 1 (redelivery acked by the stale-message arm).

### Observed AfterApply clear-write outcome on the resume route

Write 2 (`clear_pending_responses`) applied then reported an error: the run ends `Completed` with its Waypoint id, `pending_responses` empty, the tail node `n1` executed exactly once (attempt 2), the redelivery bumped the attempt to 3 and resumed the stored `Completed` Waypoint without running a node, and the message was acked. Asserted in `graph_resume_with_answers_fault_matrix_holds_the_d18_invariants`. This is the engine's existing resume behaviour, outside FIXES-07.

## Accomplishments

- Task 1 (tracer): generalised harness (`Route`, `Measured`, `run_matrix`, `assert_route_invariants`), the priced graph completion route with a recording `TreasuryLedgerPort`, no `SettlementKey` settled twice.
- Task 2: six graph routes (`GraphSpec`/`Setup` builders over a recording node, a gate chain, a spend-halting engine, a durable cancel flag, a corrupt fork and an unreachable-node graph). The resume route parks the run fault-free, records answers, then arms the fault, so setup is never counted.
- Task 3: three agent routes plus the ack-fails case. The budget routes mirror the real `PaladinExecutionService`, Treasurer and scripted LLM, with a recording port delegating to the shared agent port so the derived budget still cuts the loop; the scripted LLM's call count is asserted equal to executions times calls per execution (the money measure).
- `agent_completion_whose_ack_fails_is_not_re_executed`: terminal write committed, ack fails once, `run_once` returns the queue error with no nack, the harness nacks the leftover lease, the redelivery is stale-acked: one execution, `Completed`, output kept, attempt 1, two acks, one nack.

## Verification

- `cargo test --offline -p paladin-ai --lib --features web-server -- application::services::run::` 297 passed, 0 failed (15 `fault_matrix` tests).
- `cargo clippy --offline -p paladin-ai --all-targets --features web-server -- -D warnings` and `cargo fmt --all --check` clean.
- `git diff --stat -- src/application/services/run/worker.rs` over the plan's commits prints nothing (test-only).
- Mutation checks: removing a defect entry from the awaiting-input sweep fails the matrix at the park write; setting the after-a-call halt route's `before_apply_extra_executions` to 0 fails the matrix at the terminal BA cell; (tracer) setting the graph route's value to 1 failed at n=2 BA.
- No `sleep(` in the `fault_matrix` module.

## Deviations from Plan

### Findings against the plan's predictions (not auto-fixed; findings policy)

**1. [Plan assumption not borne out] Graph AwaitingInput park write**
- **Found during:** Task 2.
- **Issue:** the plan expected AwaitingInput to hold the D-18 invariants at every write; the park write is Defect 1 above.
- **Fix:** none to production code. The two cells are held to the measured shape by `assert_known_defect` inside the sweep and by a named `known_defect_*` test.
- **Commit:** 608bd39

**2. [Plan assumption not borne out] Resume route, clear write BeforeApply**
- **Found during:** Task 2.
- **Issue:** the plan said to assert "the resume executes once more under the bumped attempt"; measured is Defect 2.
- **Fix:** as above.
- **Commit:** 608bd39

**3. [Rule 3 - blocking] Graph engine failure fixture**
- **Found during:** Task 2.
- **Issue:** an empty `WarGraph` completes rather than failing, so it does not reach `record_engine_failure`.
- **Fix:** a graph with an unreachable node, which `WarEngine::start` rejects before writing any Waypoint.
- **Commit:** 608bd39

### Harness additions beyond the plan text

`Route.llm_calls_per_execution`, `Cell.llm`/`Cell.waypoints`, `DriveReport.llm_calls`, `ZeroDelayRequeueQueue::{reset_counters, fail_next_ack}`, and `RecordingAgentPort::failing`; all test-only support for the routes above.

## Auth gates

None.

## Known Stubs

None. No placeholder data, empty-value UI flows or TODOs in the changed file.

## Threat Flags

None. Test code only; no new network endpoint, auth path, file access or schema change.

## FIXES-07 proof status

The tick in REQUIREMENTS.md was left as 61-01 set it. Evidence for the requirement's execution-and-settlement claim is now complete across every terminal route: no landed commit is followed by a re-execution, no `SettlementKey` is settled twice, and the one extra execution after a write that changed nothing is asserted exactly (agent routes) or is zero (graph routes with a durable Waypoint). The wording "at most one execution" is, by the approved D-18 (c) reading, true for graph routes and "exactly one more under the bumped attempt" for agent routes. The two defects above do not breach the money claim but are correctness gaps in the same terminal-write area and are open in `.planning/WINDOWS.md`.

## Self-Check: PASSED

- FOUND: src/application/services/run/worker_tests.rs
- FOUND commits: e919988, 608bd39, 7e00f74
- worker.rs unchanged by this plan
