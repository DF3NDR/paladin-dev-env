---
phase: 61-durable-runtime-correctness
verified: 2026-12-07T00:00:00Z
status: human_needed
score: 6/7 must-haves verified
behavior_unverified: 0
overrides_applied: 1
overrides:
  - must_have: "Fault injection at every write in the sequence shows at most one execution and one Treasurer settlement"
    reason: "D-18: read as no partial terminal row, no re-execution or second settlement after a landed terminal commit, and a refused terminal write re-executes once under a bumped attempt (documented at-least-once window, MIGRATION M-B-56). Agent-kind routes can spend twice in that case; graph routes with a durable Waypoint cannot."
    accepted_by: "owner (61-CONTEXT D-18, 61-07 tracer gate; confirmed in UAT test 1)"
    accepted_at: "2026-12-07"
re_verification: false
gaps: []
deferred: []
human_verification:
  - test: "Owner confirms that the D-18 reading satisfies ROADMAP criterion 1 and FIXES-07 (at most one execution and one Treasurer settlement)"
    expected: "Either accept D-18 as the delivered guarantee (then add the override entry suggested under Observable Truths, row 1b) or reopen FIXES-07 for the agent-kind routes"
    why_human: "The literal wording is not what the fault matrix proves for agent-kind runs. A terminal write that changes nothing leaves the row Running, and redelivery re-executes under the next attempt: two LLM calls and two settlements for that run. The owner decided this in D-18 and accepted it at the 61-07 gate, but no overrides entry exists, so the verifier cannot mark it passed itself."
  - test: "CI: Build & Test (cli) in feature-flags.yml, and the 20-run bar for treasury_spend_prints_one_row_per_currency there"
    expected: "Job green; the treasury test passes in the job where F-58-03 originally failed"
    why_human: "The original flake was never reproduced and its cause was not established (D-19). The fix removes a plausible exposure (the window upper bound read before the last settle) but 20 clean local runs on one 4-CPU sandbox cannot prove absence. The plan's literal feature set was not run green (see Behavioral Spot-Checks)."
  - test: "CI: Semver Checks, Postgres Storage Contract Suites (live server) on the final commit, coverage floor 82%"
    expected: "Semver Checks reports only the two registered breaks (RunRepositoryPort::transition_with_outcome, RunStatusValue::Cancelled) and whether the paladin-ai facade is also flagged; the Postgres suite passes including the six transition_with_outcome clauses; coverage at or above 82%"
    why_human: "None of these ran locally. The only live Postgres proof is 61-01's own commit."
---

# Phase 61: Durable-Runtime Correctness Verification Report

**Phase Goal:** A run's outcome and spend are settled exactly once even when a write fails part-way or an admission is dropped, and the durable-runtime tests that guard this stop flaking.
**Verified:** 2026-12-07
**Status:** human_needed
**Re-verification:** No, initial verification

Nothing below rests on a SUMMARY. I read the adapters, the worker, the submission service, the config deserializer, the cancel tests and the ADR, and I ran the named tests myself (fault matrix 17/17, drop loops, contract clauses on in-memory and SQLite, config roundtrip, eval suite, cancel tests, allowlist gate). I did not re-run the 20-run loops, as instructed.

## Goal Achievement

### Observable Truths

| #  | Truth (ROADMAP criterion) | Status | Evidence |
| -- | ------------------------- | ------ | -------- |
| 1a | A run whose outcome write fails after its terminal status write keeps its outcome after redelivery | VERIFIED | The situation no longer exists. `transition_with_outcome` is one `UPDATE ... WHERE run_id = ? AND status = ?` in SQLite (`sqlite.rs:553`) and Postgres (`postgres.rs:584`), and one write-lock critical section in memory (`in_memory.rs:152`). The worker has no `record_outcome` call left; its only `update_status` calls are the two claim flips (`worker.rs:1290`, `1301`) and one in test code. Every terminal route (graph transition `worker.rs:1638`, agent completion, `persist_failure`, `persist_agent_halt`) goes through the atomic method. `agent_completion_whose_terminal_write_commits_but_errors_keeps_its_outcome_after_redelivery` passes. |
| 1b | Fault injection at every write in the sequence shows at most one execution and one Treasurer settlement | UNCERTAIN (WARNING, owner decision needed) | **Delivered guarantee is the D-18 reading, not the literal text.** See the next section. |
| 2a | Dropping an in-flight admission cannot refund a run that then commits, shown by a drop at each await point | VERIFIED | `admit_and_persist` hands insert, enqueue and settle to one spawned task (`submission.rs:515-532`); `AdmissionSettlement::drop` reads no row and only gives back when the task never ran (`submission.rs:224-239`). `dropping_a_submit_at_every_poll_never_gives_back_a_committed_runs_admission`, the fork twin and the no-Treasurer twin all pass, and each asserts it dropped at least once after the spawn (not vacuous). The one uncovered window, a drop inside `admit` before it returns, is stated in the Treasurer residual list. |
| 2b | The fence-marker TTL cap is accepted in an ADR-0058 note, or changed | VERIFIED | `.planning/decisions/0058-rate-pacing-cadence.md` gains an "Amended 2026-12-07 (Phase 61 ...)" paragraph. It states the bound exactly (marker lives `clamp(2 x TTL, 5, 30 min)`; marker outlives the entry up to a 30 minute TTL and expires before it only above that), names the reach (Paladin and Function nodes through a library-wired `RedisNodeCache`; `paladin-server` builds none), and corrects the old "deterministic result" premise. The old Phase 57 sentence and the `Local`-token sentence were amended in place. No code change, per D-10. |
| 3  | The two cancel tests and `treasury_spend_prints_one_row_per_currency` each pass 20 consecutive full-binary runs | VERIFIED as evidenced, with stated limits | Cancel tests: both now wait on a `RunGate` the gated node holds until `cancel()` returns (`cancel_tests.rs:114-180`, `283`, `422`), with no wall-clock bound. Evidence: 20/20 full-binary runs plus 800 CPU-pinned invocations (1,600 executions) with 0 failures, against 1 failure in 96 before the fix. I re-ran the cancel tests once: pass. Treasury: `until_after_settlements` is taken once after the last settle, both settles assert `SettleOutcome::Settled`, and the table is printed on failure (`treasury.rs:367`, `613-660`); a lagging-clock test pins the exposure. Evidence: 20/20, but on the four-provider-feature set, and the cause was never established. See the spot-check notes. |
| 4  | An unquoted Treasurer price with 19 significant digits loads without losing digits, or is refused at load | VERIFIED, with a documented residual | `money_string` (`treasurer.rs:747`) refuses an unquoted `f64` whose shortest decimal has more than 15 digits, tells the operator to quote it, and never echoes the value. It covers all seven money fields (price axes plus allowance `amount` and `lifetime`). `unquoted_nineteen_digit_price_is_refused_at_load` and `..._allowance_amount_...` pass through the real `Settings` loader; the quoted path and credible values (`2.50`, `10.00`, `0.075`, `15`) still load. Residual (accepted in D-12, documented in the rustdoc): a typed value of 18 or more digits whose `f64` collapses to 15 digits or fewer, such as `0.1000000000000000055`, loads as `0.1`. That is a 19-digit price that does lose digits silently, at a relative error near 1e-17. A 19-digit integer loads exactly. |
| 5  | `RunStatusValue::Cancelled` exists, a scenario can assert `run_status: cancelled`, and the break has its MIGRATION 12.2 row and allowlist entry | VERIFIED | Variant at `scenario.rs:585`, matcher arm at `assertion.rs:428`, schema golden carries `"const": "cancelled"`, YAML test and matcher test pass, `paladin-eval` 58 + 12 + 1 + 4 pass. MIGRATION 12.2 has the `paladin-eval | RunStatusValue` row (Y) and the allowlist has the matching `[[entry]]` plus the crate-wide allow. `scripts/check-migration-allowlist.sh` exits 0: set-equal in both directions. |

**Score:** 6/7 truths verified (1b is the open item).

### Where the delivered guarantee is the D-18 reading, not the literal wording (truth 1b)

Criterion 1 says fault injection at every write "shows at most one execution and one Treasurer settlement". The matrix (`worker_tests.rs`, `mod fault_matrix`, 17 tests, all pass) proves this narrower set:

- No reader ever sees a partial terminal row (violations list empty in every cell).
- No `(run_id, attempt)` executes twice, and no `SettlementKey` settles twice; settlements equal executions.
- A terminal commit that landed, including one that then reported an error, is never re-executed, never re-settled, and the redelivery is acked as stale without bumping the attempt (`AfterApply`, every route).
- A terminal write that changed nothing (`BeforeApply` at the terminal write) leaves the row `Running`; redelivery bumps the attempt and re-executes.

The route table pins which routes pay for that last case. Three agent-kind routes carry `before_apply_extra_executions: 1`: agent completion, agent failure and agent budget halt after a call (`worker_tests.rs:4243`, `4955`, `4978`). For those, one injected terminal-write fault produces **two** executions, two LLM calls and two settlements under attempts N and N+1. Graph routes carry `0` extra: the engine resumes from the durable Waypoint and returns the stored outcome without running a node (the owner accepted this at the 61-07 tracer gate). So the literal criterion is met for graph routes and for every landed commit, and is not met for agent-kind runs when the terminal write is refused before it applies. This is the existing at-least-once window. It is documented in MIGRATION M-B-56 in plain words ("such a run can make a second LLM call and a second Treasurer settlement") and in D-18, and the matrix asserts the exact count so a drift in either direction goes red.

This is a deliberate, recorded owner decision, not an oversight, and it does not breach the money-safety concern D-01 was built around: a failed status write after an outcome-first reorder would have re-executed on a landed commit, and that case is closed. I classify it WARNING because the roadmap text and the delivered behaviour differ and only the owner can say the text is satisfied. If accepted, record it:

```yaml
overrides:
  - must_have: "Fault injection at every write in the sequence shows at most one execution and one Treasurer settlement"
    reason: "D-18: read as no partial terminal row, no re-execution or second settlement after a landed terminal commit, and a refused terminal write re-executes once under a bumped attempt (documented at-least-once window, MIGRATION M-B-56). Agent-kind routes can spend twice in that case; graph routes with a durable Waypoint cannot."
    accepted_by: "owner (61-CONTEXT D-18, 61-07 tracer gate)"
    accepted_at: "2026-12-04"
```

### Required Artifacts

| Artifact | Expected | Status | Details |
| -------- | -------- | ------ | ------- |
| `crates/paladin-ports/src/output/run_repository_port.rs` | Required `transition_with_outcome`, legacy-row doc | VERIFIED | Required method, no default body, implementor contract and legacy-row paragraph present; `record_outcome` kept and documented. |
| `crates/paladin-storage/src/run/{in_memory,sqlite,postgres}.rs` | Three atomic adapters | VERIFIED | All three read: legality first, outcome encoded before the statement, one CAS, zero rows mapped to `NotFound` or `IllegalTransition`. In-memory and SQLite contract clauses pass here; Postgres clauses are wired but not run live on the final commit (CI item). |
| `crates/paladin-storage/src/run/contract_tests.rs` | Clauses first (D-03) | VERIFIED | Six `transition_with_outcome_*` clauses including the concurrent-race one, wired in all three adapters. |
| `paladin-web` fakes, `webhook/tests.rs` | Implement the method | VERIFIED | `run_controller.rs:1680`, `thread_controller.rs:2512`, `webhook/tests.rs:157`; workspace builds. |
| `src/application/services/run/worker.rs` | Every terminal write atomic | VERIFIED | See truth 1a. |
| `src/application/services/run/submission.rs` | Detached persist-enqueue-settle, slim guard | VERIFIED | See truth 2a. |
| `src/config/treasurer.rs` | One shared lossless-or-refuse rule | VERIFIED | See truth 4. |
| `cancel_tests.rs`, `cli/commands/treasury.rs` | Gated, explicit window | VERIFIED | See truth 3. |
| `crates/paladin-eval/src/{scenario,assertion}.rs`, schema, docs | `Cancelled` | VERIFIED | See truth 5. |
| ADR-0058, MIGRATION.md, CHANGELOGs, allowlist | Records | VERIFIED | M-B-56, M-B-57, two 12.2 rows, two allowlist entries; gate script exits 0. |

### Key Link Verification

| From | To | Via | Status | Details |
| ---- | -- | --- | ------ | ------- |
| worker terminal arms | `RunRepositoryPort::transition_with_outcome` | direct call | WIRED | Sites at `worker.rs:1638`, `1939`, `2111`, `2213`. |
| `admit_and_persist` | `persist_enqueue_and_settle` | `Handle::try_current()` then `spawn(..).await`, inline fallback | WIRED | `submission.rs:513-532`. |
| `persist_enqueue_and_settle` | Treasurer `confirm` / `abandon` | `AdmissionSettlement::settle(result.is_ok())` | WIRED | `submission.rs:276`. |
| `RunStatusValue::Cancelled` | `RunFinishStatus::Cancelled` matcher | `assertion.rs:428` | WIRED | Matcher test passes. |
| `money_string` | every Treasurer money field | `deserialize_with` | WIRED | `treasurer.rs:421-425`, `781-793`. |
| MIGRATION 12.2 | allowlist | `check-migration-allowlist.sh` | WIRED | Exits 0. |

### Data-Flow Trace (Level 4)

Not applicable: no component renders dynamic data. The outcome fields flow from `map_outcome` into the atomic write and back out through `get`, which the matrix reads on every cell (`outcome_present` per route).

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
| -------- | ------- | ------ | ------ |
| Fault matrix, both modes, every route | `cargo test --offline -p paladin-ai --lib --features web-server -- fault_matrix` | 17 passed | PASS |
| Drop loops for submit, fork, no Treasurer | `... -- dropping_` | 4 passed | PASS |
| Cancel tests | `... -- cancel_tests` | 5 passed | PASS |
| Atomic clauses on in-memory and SQLite | `cargo test --offline -p paladin-storage --features sqlite --lib -- transition_with_outcome` | 10 passed | PASS |
| Price refusal and quoted path | `cargo test --offline --test config_example_roundtrip` and `-- money_string` | 16 + 3 passed | PASS |
| Eval harness | `cargo test --offline -p paladin-eval` | all suites ok | PASS |
| MIGRATION and allowlist reconcile | `./scripts/check-migration-allowlist.sh` | set-equal, exit 0 | PASS |
| The orchestrator's `make test` on the final tree | `cargo test --workspace --lib --bins` | 5,668 passed, 0 failed (reported, not re-run) | PASS (reported) |

**Criterion 3, treasury, decided:** met as evidenced, not proven. The plan's literal `--no-default-features --features cli,llm-deepseek` set failed 20 of 20 runs on seven unrelated `config::agent_runtime` tests that need `llm-openai` and `llm-anthropic`. The named treasury test passed in all 20 of those runs and in all 20 counted runs of the four-feature set, where the whole binary was green. The roadmap text does not name a feature set, and the failing seven tests are not affected by this phase, so I do not hold the criterion against the phase. Two honest limits: the raw loop output lives in an executor scratchpad, not the repository, so the evidence file is a transcription I cannot independently re-check; and with the cause unproven (D-19), a clean sandbox run is evidence of absence only at the rate a 20-run loop can show. The CI `Build & Test (cli)` job is the discriminating check and has not run. The literal-set failure is also a latent defect of that feature combination, worth a todo, outside this phase's scope.

### Probe Execution

SKIPPED: the phase declares no `probe-*.sh` scripts.

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
| ----------- | ----------- | ----------- | ------ | -------- |
| FIXES-04 | 61-06 | `RunStatusValue::Cancelled` with 12.2 row | SATISFIED | Truth 5. |
| FIXES-07 | 61-01, 61-04, 61-07, 61-09, 61-08 | Outcome kept across redelivery; at most one execution and settlement under fault injection | SATISFIED under D-18; owner confirmation requested | Truths 1a, 1b. |
| FIXES-08 | 61-05, 61-08 | Dropped admission cannot refund a committed run | SATISFIED | Truth 2a. |
| FIXES-09 | 61-08 | Fence cap changed or accepted in ADR-0058 | SATISFIED | Truth 2b. |
| FIXES-10 | 61-03, 61-08 | Two cancel tests pass 20 runs | SATISFIED | Truth 3. |
| FIXES-11 | 61-03, 61-08 | Treasury test passes 20 runs | SATISFIED as evidenced, cause unproven | Truth 3, CI item. |
| FIXES-12 | 61-02, 61-08 | Unquoted 19-digit price loads intact or is refused | SATISFIED with documented residual | Truth 4. |

All seven IDs appear in at least one plan's `requirements` field and in REQUIREMENTS.md's traceability table for Phase 61. No orphaned requirement.

### Anti-Patterns Found

No `TBD`, `FIXME`, `XXX`, `TODO`, `HACK`, `todo!` or `unimplemented!` on any line added between `08d7e97` and HEAD in `src`, `crates`, `tests`, `config.example.yml`, `MIGRATION.md` or `CHANGELOG.md`.

| File | Line | Pattern | Severity | Impact |
| ---- | ---- | ------- | -------- | ------ |
| `src/application/services/run/worker.rs` | 1510-1513, 1546-1549 | D-21 gate trusts any parked Waypoint on a non-first dispatch (code review WR-01) | WARNING | Real, but narrower than the review's narrative. See below. |
| `src/application/services/run/submission.rs`, `MIGRATION.md` M-B-57 | 193-197, 270-275 | "the row and its queue entry always agree" overstated (WR-02) | WARNING | Doc claim only. |
| `.planning/decisions/0057-mid-run-halt-contract.md` | 162-165 | G14 still says the worker calls `record_outcome` before `update_status` | WARNING | Stale decision text, contradicts the code and the rewritten worker comment. |
| `src/application/services/run/cancel_tests.rs` | gate waits | A failure before the gated node runs hangs the test instead of failing | INFO | Review IN-03; D-16 forbids a timer, a `select!` on the run task fixes it. |
| `MIGRATION.md` M-B-57 | row text | "resubmit idempotently" though `SubmitRun` has no idempotency key | INFO | Review IN-02; a resubmit makes a second run. |
| `.cargo/semver-checks-allowlist.toml`, `docs/src/user-guides/eval-harness.md` | header, line 77 | Stale header ("EMPTY AS OF PHASE 52", future tense); mixed example forms | INFO | Review IN-04, IN-05. |

**WR-01, checked against the code.** The mechanism is real: `first_dispatch` is `run.status == Queued` at dequeue (`worker.rs:1280`), the claim flips the row to `Running`, so a redelivery after any later fault reads `Running`, `first_dispatch` is false, and `parked_outcome(latest)` restates whatever Waypoint the thread holds. Nothing ties that Waypoint to this run; a `Waypoint` carries no run id.

Two corrections to the review's reproduction. First, its step 2 (run B submitted while run A is parked) cannot happen: the repository keeps one active run per thread (`idx_runs_thread_active`, contract clause `insert_rejects_second_active_run_then_succeeds_after_terminal` lists `AwaitingInput` as active), so B's insert returns `ThreadBusy`. The path needs A to be terminal while the thread still holds A's park Waypoint, which the legal edges `AwaitingInput -> Cancelled` and `AwaitingInput -> Failed` allow. Second, such a thread is already unusable before this phase (every new run on it is refused and recorded `Failed` on first dispatch), so the new behaviour turns a Failed run into a wrongly parked one only after a write fault on B's failure record.

Does it bear on the goal? Not on execution or settlement counts: the restatement runs no node and settles nothing, so criterion 1's one-execution, one-settlement figures hold. It does bear on D-21's stated invariant and on correctness of the row: B ends `AwaitingInput` with A's Waypoint id and parleys, and an answer to B would resume A's thread under B's run id (one execution, settled under B's `(run_id, attempt)`, so still no double settlement). The fault matrix uses one run per thread and cannot see it. WARNING, not BLOCKER. The review's suggested guard (restate only when the park Waypoint is newer than `run.submitted_at`) and a fault-matrix cell with a second run on a cancelled-parked thread would close it. I did not reproduce it by execution because that needs a new test and I may not change source.

**WR-02, checked.** True: `persist_and_enqueue` inserts, then enqueues with no compensation, so an `enqueue` error after a committed insert leaves a `Queued` row nothing will dequeue, and the admission is abandoned. This predates the phase and the row never executes, so it does not contradict FIXES-08's text (no committed, executing run is refunded) or the plan-05 must-have, which is scoped to a drop ("never strands a Queued row without its queue entry" at a drop point; the no-Treasurer drop loop proves that). It does contradict the new doc sentence and M-B-57's "can no longer leave a queued run that never executes", which should read "a disconnect can no longer ...". Fix the wording or add compensation.

### Human Verification Required

1. **Owner decision on D-18 versus criterion 1.** Test: read the section above and the three `before_apply_extra_executions: 1` routes. Expected: accept (add the override) or reopen FIXES-07 for agent-kind routes. Why human: the delivered guarantee differs from the literal criterion by owner decision, and only the owner can sign that off.
2. **CI `Build & Test (cli)`** and a repeat of the 20-run bar for `treasury_spend_prints_one_row_per_currency` there. Why human: original failure site, never reproduced locally, cause unproven.
3. **CI `Semver Checks`, `Postgres Storage Contract Suites (live server)` on the final commit, and the `coverage` job (82% floor).** Why human: not run locally.

### Gaps Summary

No blocking gap. Every roadmap criterion has working code behind it and passing tests that I ran, and the requirement IDs all reconcile. The phase is `human_needed` rather than `passed` for one reason that matters and two that are routine:

- The one that matters: criterion 1's "at most one execution and one Treasurer settlement" is delivered as the D-18 narrower invariant. A refused terminal write on an agent-kind run still costs a second LLM call and a second settlement. It is documented, pinned by an exact-count assertion, and was accepted by the owner, but there is no override record, so I cannot call it passed.
- Routine: three CI-only checks and the unproven cause of the treasury flake.

Follow-ups worth a todo, none blocking: WR-01 (guard the restate on run ownership and add the second-run fault-matrix cell), WR-02 and IN-02 (wording in submission.rs and M-B-57), the ADR-0057 G14 paragraph, IN-03 (fail-fast cancel-test gate), the three sibling cancel tests left unhardened, and the seven failures under the plan's literal `cli,llm-deepseek` feature set.

---

_Verified: 2026-12-07_
_Verifier: Claude (gsd-verifier)_
