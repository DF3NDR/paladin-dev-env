---
phase: 61-durable-runtime-correctness
reviewed: 2026-12-07T00:00:00Z
depth: standard
files_reviewed: 32
files_reviewed_list:
  - .cargo/semver-checks-allowlist.toml
  - CHANGELOG.md
  - MIGRATION.md
  - config.example.yml
  - crates/paladin-eval/CHANGELOG.md
  - crates/paladin-eval/Cargo.toml
  - crates/paladin-eval/src/assertion.rs
  - crates/paladin-eval/src/scenario.rs
  - crates/paladin-ports/CHANGELOG.md
  - crates/paladin-ports/Cargo.toml
  - crates/paladin-ports/src/output/run_repository_port.rs
  - crates/paladin-storage/CHANGELOG.md
  - crates/paladin-storage/src/node_cache/redis.rs
  - crates/paladin-storage/src/redis_fence.rs
  - crates/paladin-storage/src/run/contract_tests.rs
  - crates/paladin-storage/src/run/in_memory.rs
  - crates/paladin-storage/src/run/postgres.rs
  - crates/paladin-storage/src/run/sqlite.rs
  - crates/paladin-web/src/run_controller.rs
  - crates/paladin-web/src/thread_controller.rs
  - docs/schemas/eval-scenario.schema.json
  - docs/src/user-guides/eval-harness.md
  - src/application/cli/commands/treasury.rs
  - src/application/services/run/cancel.rs
  - src/application/services/run/cancel_tests.rs
  - src/application/services/run/submission.rs
  - src/application/services/run/webhook/tests.rs
  - src/application/services/run/worker.rs
  - src/application/services/run/worker_tests.rs
  - src/application/services/treasurer/mod.rs
  - src/config/treasurer.rs
  - tests/config_example_roundtrip.rs
findings:
  critical: 0
  warning: 2
  info: 5
  total: 7
status: issues_found
---

# Phase 61: Code Review Report

**Reviewed:** 2026-12-07
**Depth:** standard
**Files Reviewed:** 32
**Status:** issues_found

## Summary

I reviewed the phase 61 hunks (`git diff 08d7e97..HEAD`) and read enough of the surrounding code to
judge them. I did not run the test suite. This was a reading review.

The three atomic adapters hold up. In-memory, SQLite and Postgres all apply status, timestamps and
all four outcome fields in one critical section or one `UPDATE ... WHERE run_id = ? AND status = ?`.
Every value goes through `push_bind`, and only column names are literal. Legality is checked before
the CAS, outcome encoding happens before the statement is built, and a zero-rows result maps to
`NotFound` or `IllegalTransition` the same way `update_status` does. The worker's terminal writes
all route through the one method, and `parked_outcome` and `answers_still_outstanding` are correct
for the cases they target. The `money_string` rule is sound: 15 digits is `f64::DIGITS`, the error
text never echoes the value, and the documented residual (an 18-digit value that collapses to 15 or
fewer) matches the code. `RunStatusValue::Cancelled` is wired through the matcher, the schema golden,
MIGRATION 12.2 and the allowlist. The `AdmissionSettlement` Drop logs only the run id and reads no
row.

No security or credential-handling defect was found. D-18, D-20, D-21 and D-22 are implemented as
written, and I did not report them as defects.

Two defects remain. One is a hole in the D-21 gate: a double fault can park a run on another run's
Waypoint. The other is a doc/code mismatch in the new submission text.

## Warnings

### WR-01: The D-21 `first_dispatch` gate does not survive a faulted first dispatch, so a redelivery can park run B on run A's park

**File:** `src/application/services/run/worker.rs:1280, 1507-1523, 1546-1549`
**Issue:** `first_dispatch` is `run.status == Queued` as read at dequeue. It is not durable. The
claim arm flips the row to `Running`, so any fault after that flip makes the redelivery read
`Running` and take `first_dispatch == false`. The restate arms then trust that the thread's latest
Waypoint is this run's own park. Nothing checks that, and a `Waypoint` carries no run id.

A thread can hold more than one run. `submit` accepts a caller-chosen thread with no active-run
check, and `first_dispatch_on_a_thread_already_parked_is_still_refused` pins exactly this setup.

Sequence:
1. Run A is parked on thread T.
2. Run B is submitted on T. Its first dispatch is refused by the engine, and `persist_failure` tries
   to write `Failed`.
3. That write faults before it applies (D-18 case (c)), or the claim write applies and reports an
   error.
4. B is redelivered as `Running`. `decide` gives `Resume`, because a Waypoint exists and B has no
   pending answers. `first_dispatch` is `false`, so `parked_outcome(latest)` returns A's park.
5. B is written `AwaitingInput` with A's park Waypoint id and A's parleys, and an `awaiting_input`
   webhook for B carries A's parley ids.
6. An answer submitted against B then resumes A's thread under B's run id.

D-21 says a brand-new `Queued` run on a parked thread is "still refused and recorded `Failed`". After
one write fault it is not. The fault matrix cannot catch this because it uses one run per thread.

**Fix:** Restate only when the park provably belongs to this run. A park written by this run's own
earlier dispatch is necessarily newer than the run's submission, so one cheap guard is:

```rust
let restated = match (&latest, first_dispatch) {
    (Some(latest), false) if latest.created_at >= run.submitted_at => parked_outcome(latest),
    _ => None,
};
```

Apply the same guard in the `ResumeWith` arm's `answers_still_outstanding` call. A stronger
alternative is to refuse the restate unless this run is the thread's sole non-terminal run
(`active_run_for_thread`). Add a fault-matrix case with a second run on a parked thread and a fault
on the `Failed` write.

### WR-02: New text says the row and its queue entry "always agree", but an enqueue failure after a committed insert leaves an orphan `Queued` row

**File:** `src/application/services/run/submission.rs:193-197, 270-275, 291-316` (and MIGRATION.md M-B-57)
**Issue:** The doc comments on `AdmissionSettlement` and `persist_enqueue_and_settle` claim "the row
write, the enqueue and the settlement all complete, the row and its queue entry always agree".
`persist_and_enqueue` inserts the row and then enqueues, with no compensation. If `enqueue` returns
`Err` after the insert committed, the caller gets an error and the admission is `abandon`ed. A
`Queued` row stays behind with no queue message, so it never executes. It is visible in listings and
may count as the thread's active run. The detached task makes the claim look stronger than it is.
That window predates this phase, but the new comments and the M-B-57 migration text now assert
agreement.

**Fix:** Either correct the wording to "agree unless the enqueue itself fails", or compensate on the
enqueue-error path, for example:

```rust
if let Err(e) = queue.enqueue(...).await {
    // best effort: do not leave a Queued row nothing will ever dequeue
    let _ = repository
        .transition_with_outcome(&run.run_id, RunStatus::Queued, RunStatus::Failed, Utc::now(),
            RunOutcomeRecord { error: Some("enqueue failed".into()), ..Default::default() })
        .await;
    return Err(map_queue_error(e));
}
```

If compensation is out of scope, record the residual in M-B-57.

## Info

### IN-01: A task panic or cancellation is reported to the caller as "ended abnormally" with no cause, even if the run already exists

**File:** `src/application/services/run/submission.rs:523-532`
**Issue:** `.map_err(|_| ...)` drops the `JoinError`, so a panic and a runtime-shutdown cancel are indistinguishable. Nothing is logged except what the panic hook prints. If the panic happens after `insert` and `enqueue` succeeded (for example inside `confirm`), the caller is told the submit failed while the run is queued and will execute. The Drop guard's error line only covers the "never settled" case.
**Fix:** Log `join_error.is_panic()` at error level with the run id only, and mention in the error text that the run may exist.

### IN-02: M-B-57's mitigation tells clients to "resubmit idempotently", but no idempotency mechanism exists

**File:** `MIGRATION.md` (row M-B-57)
**Issue:** `SubmitRun` has no idempotency key, and a disconnected client never received the run id. Resubmitting creates a second run, a second execution and second spend. The new behaviour is that the first run still executes.
**Fix:** Say "list recent runs for the thread, or accept that a dropped request may still have run". Drop the "idempotently" wording.

### IN-03: The cancel tests turn a pre-gate failure into a silent hang

**File:** `src/application/services/run/cancel_tests.rs` (`cross_instance_cancel_probe`, `local_cancel_signals_token`)
**Issue:** `gate.wait_entered().await` waits on a semaphore only the gated node releases. If `run_once` errors or returns before the node runs (store setup, resolver or engine error), the test hangs until the CI job timeout instead of reporting the error. D-16 accepted removing the wall-clock bound, and this suggestion does not reintroduce one.
**Fix:** Select on the spawned run task, which fails fast without a timer:

```rust
tokio::select! {
    _ = gate.wait_entered() => {}
    r = &mut run_task => panic!("run ended before reaching the gate: {r:?}"),
}
```

### IN-04: The semver allowlist header is stale

**File:** `.cargo/semver-checks-allowlist.toml:17-26`
**Issue:** The file still says "EMPTY AS OF PHASE 52" directly above the new entries. The added line "and, in plan 61-06, FIXES-04" is future tense for an entry that is already present.
**Fix:** Reword the header to "Phase 61 adds two entries (FIXES-07, FIXES-04)", and drop the plan reference.

### IN-05: The eval-harness `run_status` row now uses a different example form from its neighbours

**File:** `docs/src/user-guides/eval-harness.md:77`
**Issue:** The edited row shows `run_status: cancelled`, which is the externally tagged form the schema and the new `run_status_cancelled_deserialises_from_yaml` test use. Every other row in the table still shows the `{ kind: ..., ... }` form, which the schema does not accept. The table is internally inconsistent, and the unedited rows look wrong.
**Fix:** Convert the other rows to the schema's form in a follow-up. Phase 61 only touched this row.

---

_Reviewed: 2026-12-07_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
