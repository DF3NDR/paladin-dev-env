# Phase 61: Durable-Runtime Correctness - Context

**Gathered:** 2026-12-04
**Status:** Ready for planning

<domain>
## Phase Boundary

Phase 61 makes a run's outcome and spend settle exactly once, even when a write fails part-way or
an admission is dropped, and stops the durable-runtime tests that guard this from flaking.

It delivers (FIXES-04, FIXES-07, FIXES-08, FIXES-09, FIXES-10, FIXES-11, FIXES-12):

- A run whose terminal write fails part-way keeps its outcome after redelivery, with fault
  injection at every write showing at most one execution and one Treasurer settlement.
- Dropping an in-flight admission cannot refund a run that then commits, shown by a test that
  drops the admission at each await point.
- The fence-marker TTL cap disposed of (decided here: accepted, in an ADR-0058 note).
- `local_cancel_signals_token`, `cross_instance_cancel_probe` and
  `treasury_spend_prints_one_row_per_currency` each passing 20 consecutive full-binary runs.
- An unquoted Treasurer price with 19 significant digits refused at load.
- `paladin-eval`'s `RunStatusValue::Cancelled`, with its MIGRATION 12.2 row and allowlist entry.

The phase must land before Phase 63 (`sqlx` 0.9), because it changes the run repositories that
phase migrates. It may run in parallel with Phases 60 and 62; Phases 61 and 62 both touch
`paladin-storage`, so their merges are ordered.

Not in this phase: any new run-API capability, webhook delivery guarantees beyond what the
terminal write already implies, lock renewal for the Redis fence, and every other pending todo.

</domain>

<decisions>
## Implementation Decisions

### Outcome-loss fix mechanism (FIXES-07)

- **D-01:** The fix is an **atomic status-plus-outcome operation on `RunRepositoryPort`**: one
  transaction in the SQLite and Postgres adapters, one compare-and-set in the in-memory adapter,
  so no intermediate state exists for a redelivery to land in. The outcome-first reorder is
  **not** the fix, alone or with a "finish the flip on redelivery" step. Reason found in the code
  scout: Treasurer settlement is keyed on `(run_id, attempt)` and a redelivered `Running` run goes
  through `bump_attempt` and re-executes (`worker.rs` `run_once`, the `RunStatus::Running` arm),
  so a failed status write after an outcome-first reorder is a second LLM spend and a second
  settlement. — **Reversibility:** costly — a new port operation reaches three in-tree adapters,
  `paladin-web`'s two fake repositories, the contract suite and `MIGRATION.md`; removing it later
  is another port change against a published crate.
- **D-02:** **Every terminal transition moves onto the atomic operation**: the agent completion
  block, `persist_failure`, the graph path's non-halting branch, and also the paths that write
  outcome-first today (the graph path's `Halted` / `Cancelled` branch and `persist_agent_halt`).
  One mechanism everywhere. This closes the accepted Phase 42 window (review IN-8) in which a
  still-`Running` row can report a `halt_reason` and `final_waypoint_id`; the comment recording
  that window is rewritten, not left stale. The G14 / PLAT-09 guarantee (no reader sees `halted`
  or `cancelled` without its reason) must still hold, now by atomicity instead of write order.
- **D-03:** The contract-suite clause comes first: add the clause to
  `crates/paladin-storage/src/run/contract_tests.rs`, red on all three adapters, then the method.
- **D-04:** Proof is a fault-injecting repository that fails the Nth write for every N across each
  terminal path, asserting at most one agent or graph execution, at most one Treasurer
  settlement, and the outcome present on the terminal row. A redelivered run found already
  terminal is acked without re-execution (today's stale-message arm), and that stays true.
- **D-05:** Rows written by v0.11.x that are already `Completed` or `Failed` with no outcome are
  **read as-is**. No repair path, no schema change, no new "outcome unavailable" marker on the
  wire. `MIGRATION.md` and the port rustdoc say such rows predate the fix and their outcome is
  unrecoverable. No reader may crash on one.

### Dropped submission behaviour (FIXES-08)

- **D-06:** A caller that disconnects after admission still gets its run: **persist-and-enqueue
  runs in a spawned task that cannot be cancelled by dropping the caller's future, and that task
  settles the admission itself** (confirm when the row is persisted, abandon when it is not). The
  admission and the run row therefore always agree. The run executes and spends even though the
  caller left; the caller finds it by run id or an idempotent resubmit. Rolling the submission
  back on disconnect was considered and rejected.
- **D-07:** `AdmissionSettlement::drop` no longer reads the run row. It covers only the case where
  the task never started (or there is no runtime); there it **gives the admission back and logs at
  error level**, keeping the existing stated preference for a possible second allowance notice
  over a lost one.
- **D-08:** The residual list in `src/application/services/treasurer/mod.rs` and the
  `AdmissionSettlement` doc are updated to match: the read-then-abandon race is gone, the process
  crash residual stays.
- **D-09:** Proof is the roadmap's test: drop the admission at each await point of the submission
  and show no refund for a run that commits.

### Fence-marker TTL cap (FIXES-09)

- **D-10:** **Accepted, recorded as a note in ADR-0058 (g). No code change** to
  `crates/paladin-storage/src/redis_fence.rs`. The clamp is not removed or raised.
- **D-11:** The note states the bound plainly (the fencing guarantee holds for 30 minutes after the
  last write; for an entry TTL above 15 minutes the marker can expire before the entry) and does
  **not** rest only on "the result is deterministic". It says what happens for a node whose result
  is not deterministic: a stale holder may replace a newer entry with a different result for the
  same inputs, never a result for different inputs. The researcher confirms which node kinds can
  reach the Redis node cache so the note names them accurately; that finding shapes the wording,
  it does not reopen D-10.

### Unquoted price loading (FIXES-12)

- **D-12:** **Refuse only lossy values at load.** An unquoted number whose decimal value survives
  still loads (`2.50`, `10.00`, `0.075`, `15`), exactly as
  `unquoted_credible_prices_keep_their_decimal_value` pins today. An unquoted number whose value
  would change, such as `1234567890.123456789`, fails at load with an error that tells the
  operator to quote the value. Refusing every unquoted number and reworking the loader to keep the
  digits were both rejected. Known constraint for the planner: the `config` crate has already
  turned the number into an `f64` by the time the field sees it, so "would change" has to be
  decided from the number itself (for example by a significant-digit bound), not by comparing
  against the original text.
- **D-13:** The rule covers **every decimal-string money field**: all Treasurer price axes plus the
  allowance `amount` and `lifetime`, through one shared deserializer.
- **D-14:** The quoted path stays byte-identical (`quoted_money_strings_arrive_byte_identical`
  keeps passing), and a new test pins the 19-digit refusal.

### Carried forward, not re-asked

- **D-15:** FIXES-04 follows Phase 55 D-05: add `RunStatusValue::Cancelled`, refresh the schema
  golden with `UPDATE_EVAL_SCHEMA=1 cargo test -p paladin-eval --test schema_golden`, and ship the
  deliberate break with its `MIGRATION.md` 12.2 row and mirrored allowlist entry in the same
  change. The rustdoc on the enum that explains the gap is rewritten. — **Reversibility:** one-way
  — a variant added to an exhaustive public enum of a published crate cannot be removed without
  another major-class break.
- **D-16:** FIXES-10 and FIXES-11 close with the flake fixed, never retried, ignored, slept past or
  given a wider timeout (Phase 55 D-09: no fixed sleeps). For the cancel tests the fix is the
  todo's: a gate the test engine factory holds until `cancel()` has returned, and the cross-instance
  probe loses its wall-clock bound in favour of the same gate. The 20-consecutive-full-binary-run
  bar is its own verification step because it is wall-clock heavy.
- **D-17:** Every deliberate break is registered in `MIGRATION.md` 12.2 and
  `.cargo/semver-checks-allowlist.toml` before or with the change, so
  `scripts/check-migration-allowlist.sh` reconciles (Phase 59).

### Decided at plan time (2026-12-04, after research)

- **D-18:** FIXES-07's "at most one execution and one Treasurer settlement" is read as the
  **narrower invariant**, because settlement happens during execution, before the terminal write
  (61-RESEARCH.md Open Question 1, Pitfall 1). The plan proves: (a) no reader ever sees a partial
  terminal row; (b) a terminal commit that landed, even if it reported an error, is never followed
  by a re-execution or a second settlement, and the outcome is on the row; (c) a terminal commit
  that changed nothing leaves the row `Running`, and redelivery re-executes under a bumped attempt.
  Case (c) is the existing at-least-once window, documented as such in the plan's must-haves and a
  `MIGRATION.md` 12.1 row. No in-place retry loop is added to the terminal write. The fault matrix
  runs in both modes (fail-before-apply and fail-after-apply).
- **D-19:** FIXES-11 ships the **cause-independent fix**, since research could not establish the
  root cause (0 failures in about 2,600 local runs): an explicit `until` taken after the last
  settle, an assertion that every `settle` returned `Settled`, and the rendered table printed on
  assertion failure, applied to `treasury_spend_prints_one_row_per_currency` and its sibling tracer
  test. The 20-run bar still applies. The evidence file records that the exposure was eliminated,
  not that the cause was proven. No CI-side reproduction loop is planned. This supersedes the
  earlier "find the race before a fix is planned" note below.

### Decided during execution (2026-12-06, gap-closure plan 61-09)

Owner decisions on the fix for the two defects the plan 61-07 fault matrix found (a parked run and
a completed run each recorded `Failed` after one write fault), taken after plan-checker iteration 1.

- **D-20:** A second `awaiting_input` webhook delivery for one park is **accepted**: a park is
  notified at least once. Deliveries are not de-duplicated, so a message delivered twice for a
  parked run is a real second POST. A test pins it and `MIGRATION.md` 12.1 documents it.
- **D-21:** The fix applies to **redeliveries only**. The restatement of a park in the worker's
  `Resume` arm is gated on the dispatch not being the run's first (`first_dispatch` in
  `worker.rs` `run_once`: the row read `Queued` at dequeue). A brand-new `Queued` run dispatched
  on a thread already parked at `AwaitingInput` is still refused by the engine and recorded
  `Failed`, as today, and a test pins that.
- **D-22:** A parked run can read `running` briefly during a redelivery, because the existing
  `AwaitingInput` claim arm flips the row before the park is restated; an answer submitted in that
  instant gets `record_resume`'s typed refusal and must be retried. **Accepted and documented.**
  The claim arm is not changed.

### Claude's Discretion

- **Required versus default port method for D-01** (the owner said "you decide"). Guidance for the
  planner: a required method makes every implementor atomic but is a second deliberate break
  needing its own 12.2 row and allowlist entry; a default method follows the `insert_with_latest`
  precedent (X-10.4) and is non-breaking, but its fallback is the two-write gap, so a third-party
  repository keeps the defect unless it overrides. Either is acceptable provided all three in-tree
  adapters are atomic, the contract clause exercises atomicity, and the choice is judged against
  the re-pinned semver baseline and recorded in `MIGRATION.md` (12.2 if breaking, 12.1 if not).
- The operation's name and signature, and whether the old `update_status` / `record_outcome` pair
  stays for non-terminal use.
- Root cause and fix for `treasury_spend_prints_one_row_per_currency` (one CI failure, 0/30
  locally; the researcher has to find the race before a fix is planned).
- How and where the 20-run evidence is recorded, following the v0.11.1 evidence shape.
- Error wording for the refused price and the matching comment in `config.example.yml`.
- Plan and wave breakdown.

### Folded Todos

These seven todos carry `resolves_phase: 61` and are this phase's requirements; each closes with
its requirement.

- `2026-11-05-worker-nack-redeliver-loses-run-outcome.md` — 57-REVIEW CR-01, the outcome lost when
  only the second terminal write fails. FIXES-07, D-01 to D-05.
- `2026-11-05-admission-settlement-drop-refunds-committed-run.md` — 57-REVIEW IN-03. FIXES-08,
  D-06 to D-09.
- `2026-11-05-fence-marker-ttl-cap-reopens-stale-writer-overwrite.md` — 57-REVIEW IN-05.
  FIXES-09, D-10 and D-11.
- `2026-11-06-cancel-tests-timing-races.md` — the two timing-racy cancel tests. FIXES-10, D-16.
- `2026-11-05-treasury-spend-one-row-per-currency-flake.md` — F-58-03. FIXES-11, D-16.
- `2026-11-02-unquoted-treasurer-price-loses-digits-on-load.md` — FIXES-12, D-12 to D-14.
- `2026-11-05-eval-run-status-value-lacks-cancelled.md` — FIXES-04, D-15.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Phase definition

- `.planning/ROADMAP.md` § "Phase 61: Durable-Runtime Correctness" — goal, five success criteria,
  scope notes, and the FIXES-07 discuss-phase flag this context resolves
- `.planning/REQUIREMENTS.md` § "Durable-Runtime Correctness (FIXES)" — FIXES-04 and FIXES-07 to
  FIXES-12

### The defects as found

- `.planning/milestones/v0.11.1-phases/57-register-hygiene-close-out/57-REVIEW.md` — CR-01
  (outcome loss), IN-03 (admission drop), IN-05 (fence cap)
- `.planning/research/PITFALLS.md` § "Pitfall 11" — why the reorder is a trap, the atomic
  operation, idempotent redelivery, legacy rows, and the wrong fixes for the flakes
- `.planning/research/ARCHITECTURE.md` § WS5 table — locations and line ranges for every defect
  (its "prefer the reorder" recommendation is overruled by D-01)
- `.planning/research/SUMMARY.md` § "Disagreements Between Research Files" item 1 — the synthesis
  D-01 follows
- The seven todos under `.planning/todos/pending/` listed in "Folded Todos" above

### Decisions this phase must respect

- `.planning/decisions/0058-rate-pacing-cadence.md` group (g) and its 2026-11-04 amendment — the
  fence, the clamp and the accepted residuals; D-10's note is added here
- `.planning/decisions/0015-core-ports-dependency-allowlist.md` — why `paladin-eval` mirrors the
  run-status vocabulary instead of deriving it from `paladin-core`
- `.planning/phases/59-owner-decisions-gate-repair/59-CONTEXT.md` — the 12.2 register, the
  allowlist gate and the re-pinned semver baseline
- `MIGRATION.md` § 12 (12.1 behavioural rows, 12.2 deliberate-break register)
- `.cargo/semver-checks-allowlist.toml` and `scripts/check-migration-allowlist.sh` — the mirror
  and its gate
- `.github/instructions/security.instructions.md` — manual credential-handling review still
  applies to touched code

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets

- `crates/paladin-ports/src/output/run_repository_port.rs`: `RunRepositoryPort` (`update_status`
  with an expected-from guard, `record_outcome`, `bump_attempt`), `RunOutcomeRecord`, and
  `insert_with_latest` as the precedent for a default method that in-tree adapters override
  atomically.
- `crates/paladin-storage/src/run/{in_memory,sqlite,postgres}.rs` and `contract_tests.rs`: the
  three adapters and the shared contract suite the new clause joins. The suite already has
  `record_outcome_before_status_flip_is_accepted`.
- `src/application/services/run/worker_tests.rs`:
  `agent_completion_whose_outcome_write_fails_emits_no_terminal_event_and_nacks` asserts only "no
  terminal event, one nack" and never checks the row; it is the gap CR-01 names and the place the
  fault-injection tests extend.
- `tests/config_example_roundtrip.rs`: `quoted_money_strings_arrive_byte_identical` and
  `unquoted_credible_prices_keep_their_decimal_value` pin the two paths D-12 must preserve.

### Established Patterns

- The worker re-reads the run from the repository on every dequeue and treats the row as the
  single source of truth (D-07); a message for an already-terminal run is acked and dropped.
- Settlement is keyed on the persisted `(run_id, attempt)`; the engine never invents an attempt
  counter. A `Running` redelivery bumps the attempt.
- A webhook delivery is enqueued strictly after the run's own write and ack; a delivery failure is
  logged and never rolls the run back.
- Tests use gates, never fixed sleeps (Phase 55 D-09). `#[serial]` does not protect concurrent env
  readers under edition 2024.

### Integration Points

- `src/application/services/run/worker.rs`: the agent completion block, `persist_failure`,
  `persist_agent_halt`, the graph path's `OutcomeAction::Transition` arm, and `run_once`'s claim
  match.
- `src/application/services/run/submission.rs`: `AdmissionSettlement` (`settle`, `Drop`) and the
  persist-and-enqueue step it wraps; `src/application/services/treasurer/mod.rs` for the residual
  list.
- `crates/paladin-storage/src/redis_fence.rs` (doc only, per D-10) and
  `crates/paladin-storage/src/node_cache/redis.rs`.
- `crates/paladin-eval/src/scenario.rs`: `RunStatusValue` and its schema golden.
- `src/application/services/run/cancel_tests.rs` and
  `src/application/cli/commands/treasury.rs`: the three flaking tests.
- `paladin-web`'s two fake run repositories, which must implement or inherit the new operation.

</code_context>

<specifics>
## Specific Ideas

- Money is the bar: a re-executed run is a second LLM spend and a second Treasurer settlement, so
  "at most one execution and one settlement" is tested at every write, not argued.
- The ADR-0058 note should be honest about non-deterministic nodes instead of repeating the
  "deterministic result" wording.
- The price refusal must not break any operator config that loads correctly today.

</specifics>

<deferred>
## Deferred Ideas

- Marking `RunStatusValue` `#[non_exhaustive]` in the same break, so later variants are not
  breaks. Offered, not taken up; a candidate for the backlog.
- An explicit "outcome unavailable" reading for terminal rows with no outcome (rejected for this
  phase by D-05; it reaches the read path and the wire shape).
- Exactly-one-webhook guarantees across a crash between ack and enqueue. Not in the success
  criteria.
- Lock renewal or a counter-linked fence marker, which is what fully closing the fence residual
  would need (ADR-0058 leaves both unbuilt).

### Reviewed Todos (not folded)

`todo.match-phase` returned 41 matches. The other 34 matched on shared keywords only (`paladin`,
`phase`, `plan`) and belong to the phases the roadmap already assigns them to (60, 62 and 64 to
70); none was folded. Two sit close to this phase's code and are named so nobody assumes they were
missed:

- `2026-11-05-empty-treasurer-webhook-secret-env-wipes-yaml-secret.md` and
  `2026-11-05-refuse-placeholder-in-treasurer-webhook-secret.md` — Treasurer config loading, but
  credential hygiene: Phase 69.
- `2026-11-05-serial-does-not-protect-env-readers.md` — relevant as a constraint on new tests
  here; its fix is Phase 69.

</deferred>

---

*Phase: 61-durable-runtime-correctness*
*Context gathered: 2026-12-04*
