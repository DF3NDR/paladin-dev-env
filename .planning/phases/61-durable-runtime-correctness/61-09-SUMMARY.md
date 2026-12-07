---
phase: 61-durable-runtime-correctness
plan: 09
status: in_progress
note: "Partial evidence notes written at the tracer gate (Task 1 committed). The continuation agent replaces this file with the full SUMMARY after Tasks 2 and 3."
---

# Phase 61 Plan 09: Gap closure for the two fault-matrix defects (IN PROGRESS)

## Evidence recorded so far

PLAN_START: f1d5b74a45e205665fdd657aac01154e0e224bea

Task 1 commit: 1137ee0 `fix(61-09): restate a parked run on redelivery instead of failing it`

### Task 1 step 1: both defects pinned on the pre-fix tree

```
test ...fault_matrix::known_defect_graph_resume_clear_write_fault_before_apply_fails_a_completed_run ... ok
test ...fault_matrix::known_defect_graph_awaiting_input_park_write_fault_fails_the_parked_run ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1561 filtered out
```

### Task 1 step 2: red step (before any worker.rs edit)

```
test ...worker_tests::first_dispatch_on_a_thread_already_parked_is_still_refused ... ok
test ...fault_matrix::graph_awaiting_input_message_delivered_twice_restates_the_park_and_notifies_again ... FAILED
test ...fault_matrix::graph_awaiting_input_park_write_fault_keeps_the_run_parked_and_answerable ... FAILED
test ...fault_matrix::graph_awaiting_input_fault_matrix_holds_the_d18_invariants ... FAILED
test result: FAILED. 1 passed; 3 failed
```

All three red tests failed on a `Failed` row whose error was the engine's refusal (`thread ... is awaiting input and cannot be resumed with plain `resume``): the matrix at `n=2 of k=2, mode=BeforeApply` (D-18 (a)), the regression test at "no read showed Failed" (BeforeApply), the delivered-twice test at row status `Failed` instead of `AwaitingInput`. The D-21 test passed before the change, as the plan requires.

### Task 1 green and mutation checks

- After the change: `fault_matrix::graph_awaiting_input` 3 passed, `first_dispatch_on_a_thread_already_parked_is_still_refused` 1 passed, `worker::tests::parked_outcome` 3 passed; `application::services::run::` 302 passed with `--features web-server` and 302 passed with default features; clippy `-D warnings`, `cargo fmt --all --check`, `make api-surface` (unchanged, 4331 items) all clean.
- Mutation 1 (`parked_outcome` returns None unconditionally): `graph_awaiting_input_fault_matrix_holds_the_d18_invariants` FAILED at `n=2 of k=2 (terminal write at 2), mode=BeforeApply`, row `Failed`. Code restored (diff against the good copy empty).
- Mutation 2 (the `first_dispatch` condition dropped from the Resume arm): `first_dispatch_on_a_thread_already_parked_is_still_refused` FAILED (row `AwaitingInput`, not `Failed`). Code restored.

### Deviations so far

- Acceptance grep `grep -c 'fn parked_outcome' worker.rs` prints 4, not 1, because the three plan-mandated unit tests are named `parked_outcome_*`. Nearest correct form `grep -c 'fn parked_outcome(' ` prints 1.
- The Resume arm calls `parked_outcome(latest)` directly through a `match (&latest, first_dispatch)` instead of `.and_then(parked_outcome)`, so the plan's `parked_outcome(` pattern counts 2 (definition and use).
- `graph_cell` gained a sibling `graph_cell_with(spec, fail_nth, mode, webhook)` (the plan allowed a spec flag or setup variant); `graph_cell` delegates with `webhook = false`, so no existing `GraphSpec` constant changed. `Cell` has a new `deliveries` field.
- The assertion message inside `assert_route_invariants` still says "the stale-message arm acked the redelivery"; the body must stay byte-identical, so only its doc comment bullet (b) was corrected, as the plan says.
