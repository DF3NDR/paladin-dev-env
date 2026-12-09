---
phase: 61-durable-runtime-correctness
fixed_at: 2026-12-07T00:00:00Z
review_path: /home/user/paladin-dev-env/.planning/phases/61-durable-runtime-correctness/61-REVIEW.md
iteration: 1
findings_in_scope: 2
fixed: 2
skipped: 0
status: all_fixed
---

# Phase 61: Code Review Fix Report

**Fixed at:** 2026-12-07
**Source review:** /home/user/paladin-dev-env/.planning/phases/61-durable-runtime-correctness/61-REVIEW.md
**Iteration:** 1

**Summary:**
- Findings in scope: 2 (WR-01, WR-02; the owner narrowed scope to the two warnings)
- Fixed: 2
- Skipped: 0 in scope (IN-01 to IN-05 are listed below as out of scope)

## Fixed Issues

### WR-01: The D-21 `first_dispatch` gate does not survive a faulted first dispatch, so a redelivery can park run B on run A's park

**Status:** fixed: requires human verification (a logic fix; the reproducing test passes, but the time-bound choice below is a judgement call)
**Files modified:** `src/application/services/run/worker.rs`, `src/application/services/run/worker_tests.rs`
**Commit:** 6450f4f
**Reproduced:** yes, by execution, before any production change. The new test failed with run B in `AwaitingInput`, attempt 2, with `final_waypoint_id` equal to run A's park Waypoint id and no error (case `fail_nth=2, BeforeApply`).
**Applied fix:**
- New private helper `waypoint_postdates_run(latest, run)` is `latest.created_at >= run.submitted_at` (both `DateTime<Utc>`).
- Both restate paths use it, as an extra match guard on the existing `(&latest, first_dispatch)` tuple: the `Resume` path (`resume_from_waypoint`, `parked_outcome`) and the `ResumeWith` arm (`answers_still_outstanding`). When the latest Waypoint is older than the run, the first falls through to `run_engine.resume` (the engine refuses a plain resume of a parked thread and `record_engine_failure` writes `Failed`, as on a first dispatch) and the second to `outstanding = true`, as for a first dispatch.
- Comment in `run_once` extended to say the D-21 refusal now also holds after a fault.
- Bound: `>=`, as the review suggested. A park written by the run's own dispatch is created after the run was submitted, so it is strictly newer in practice. A park left by an earlier run on the thread was written before this run could be inserted, so it is strictly older (the run cannot be inserted while the earlier run is `AwaitingInput`, per `idx_runs_thread_active`). Equality only matters under a clock that cannot tell the two apart, and `>=` errs toward the existing 61-09 behaviour (restate) there. Residual: if two instances have clock skew larger than the gap between A's park and B's submission, the guard can misjudge; the review's stronger alternative (sole non-terminal run via `active_run_for_thread`) was not used because it adds a repository read on every redelivery.
- Test: `fault_matrix::graph_second_run_on_a_parked_thread_is_not_parked_on_the_first_runs_waypoint`. Run A parks and is cancelled (`AwaitingInput -> Cancelled`); run B, subscribed to `awaiting_input`, is submitted on the same thread. It drives B under three fault cells: `(2, BeforeApply)` (the `Failed` write refused, the verifier's path), `(1, AfterApply)` (the claim write applied but reports an error, the review's other variant) and `(1, BeforeApply)` (a control: claim refused, row still `Queued`). Asserts: B ends `Failed` with the engine's refusal as its error and no `final_waypoint_id`; A's park Waypoint is unchanged; A stays `Cancelled`; only A's `n0` ever executed; B has no `awaiting_input` delivery.
- Not touched, per the owner's constraints: `WorkerDispatch` and `decide`, the claim match, `record_engine_failure`, `persist_failure`, the Transition arm, `assert_route_invariants`. No retry added. `make api-surface` reports no change.
- Existing 61-09 behaviour holds: all 307 prior tests in `application::services::run::` still pass (308 with the new one), including the park-write fault matrix, the twice-delivered `awaiting_input` test (two deliveries, same Waypoint) and `first_dispatch_on_a_thread_already_parked_is_still_refused`.

**Verification run:**
- `cargo test --offline -p paladin-ai --lib --features web-server -- application::services::run::`: 308 passed (307 before).
- `cargo clippy --offline -p paladin-ai --all-targets --features web-server -- -D warnings`: clean.
- `cargo fmt --all --check`: clean (after one `cargo fmt` of the new test).
- `make api-surface`: unchanged (4331 items).

### WR-02: New text says the row and its queue entry "always agree", but an enqueue failure after a committed insert leaves an orphan `Queued` row

**Status:** fixed (wording only, no behaviour change)
**Files modified:** `src/application/services/run/submission.rs`, `src/application/services/treasurer/mod.rs`, `MIGRATION.md`
**Commit:** f2f16fd
**Applied fix:**
- `submission.rs`: the `AdmissionSettlement` doc and the `persist_enqueue_and_settle` doc no longer say the row and the queue entry "always agree". They now say a dropped caller can no longer stop the sequence part-way, that the task settles from the outcome of its two writes (`confirm` when both succeeded, `abandon` otherwise), and that an enqueue error after a committed insert still returns the error, gives the admission back and leaves a `Queued` row with no queue message, a window that predates this phase and is not compensated.
- `treasurer/mod.rs`: the module doc carried the same "the admission and the run row always agree" claim (not cited in the review; same defect, same wording fix).
- `MIGRATION.md` M-B-57: dropped "A disconnect can no longer leave a queued run that never executes", added the residual, and replaced "resubmit idempotently" (there is no idempotency key on `SubmitRun`) with advice to list recent runs (filterable by thread or assistant) and not to resubmit blindly, because a second submit creates a second run. The phrases 61-08 greps for (`redeliveries only`, `must be retried`, `can still be answered`, `already consumed`, `parked`, `at-least-once`) are in the M-B-56 row and section 12.1, which were not touched, and still match.
- `CHANGELOG.md` was not edited: its M-B-57 line says only that the run row is written, enqueued and settled in a task the disconnect does not cancel, which is accurate.
- `make check-changelogs`, `./scripts/check-migration-allowlist.sh`, `cargo fmt --all --check`, clippy `-D warnings`, the `application::services::run::` and `application::services::treasurer` tests (393 passed) and `make api-surface` (unchanged) all pass.

## Skipped Issues

These are out of scope for this iteration (the owner limited it to WR-01 and WR-02). None was attempted.

### IN-01: A task panic or cancellation is reported to the caller as "ended abnormally" with no cause

**File:** `src/application/services/run/submission.rs:523-532`
**Reason:** skipped: out of scope (info finding, owner limited this iteration to the two warnings)
**Original issue:** `.map_err(|_| ...)` drops the `JoinError`, so a panic and a runtime-shutdown cancel look the same, and a panic after the insert and enqueue succeeded tells the caller the submit failed while the run will execute.

### IN-02: M-B-57's mitigation tells clients to "resubmit idempotently", but no idempotency mechanism exists

**File:** `MIGRATION.md` (row M-B-57)
**Reason:** skipped as a separate item: out of scope as an info finding, but its wording was corrected as part of WR-02 (the M-B-57 row no longer says "resubmit idempotently"; see WR-02 above). The CHANGELOG line cited by the verifier does not contain that advice.
**Original issue:** `SubmitRun` has no idempotency key, so resubmitting creates a second run.

### IN-03: The cancel tests turn a pre-gate failure into a silent hang

**File:** `src/application/services/run/cancel_tests.rs` (`cross_instance_cancel_probe`, `local_cancel_signals_token`)
**Reason:** skipped: out of scope (info finding, owner limited this iteration to the two warnings)
**Original issue:** `gate.wait_entered().await` waits on a semaphore only the gated node releases, so an early `run_once` error hangs until the CI timeout.

### IN-04: The semver allowlist header is stale

**File:** `.cargo/semver-checks-allowlist.toml:17-26`
**Reason:** skipped: out of scope (info finding, owner limited this iteration to the two warnings)
**Original issue:** The header still says "EMPTY AS OF PHASE 52" above the new entries, and "in plan 61-06, FIXES-04" is future tense for a present entry.

### IN-05: The eval-harness `run_status` row now uses a different example form from its neighbours

**File:** `docs/src/user-guides/eval-harness.md:77`
**Reason:** skipped: out of scope (info finding, owner limited this iteration to the two warnings)
**Original issue:** The edited row shows `run_status: cancelled` while the other rows still show the `{ kind: ... }` form the schema does not accept.

---

_Fixed: 2026-12-07_
_Fixer: Claude (gsd-code-fixer)_
_Iteration: 1_
