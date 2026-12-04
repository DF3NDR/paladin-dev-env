# Phase 61: Durable-Runtime Correctness - Research

**Researched:** 2026-12-04
**Domain:** Rust hexagonal run runtime (repository port, worker, submission, SQLite/Postgres adapters), config deserialization, test-flake hygiene, semver/MIGRATION register
**Confidence:** HIGH on code facts (every claim below was read in the live tree at head `7401dd2`); MEDIUM on the treasury flake (cause NOT established); MEDIUM on the one semver-tool claim that cannot be run locally

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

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

### Deferred Ideas (OUT OF SCOPE)

- Marking `RunStatusValue` `#[non_exhaustive]` in the same break, so later variants are not
  breaks. Offered, not taken up; a candidate for the backlog.
- An explicit "outcome unavailable" reading for terminal rows with no outcome (rejected for this
  phase by D-05; it reaches the read path and the wire shape).
- Exactly-one-webhook guarantees across a crash between ack and enqueue. Not in the success
  criteria.
- Lock renewal or a counter-linked fence marker, which is what fully closing the fence residual
  would need (ADR-0058 leaves both unbuilt).
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| FIXES-04 | `paladin-eval` `RunStatusValue` has a `Cancelled` value, with its deliberate-break row in MIGRATION 12.2 | R1/R6 below: exact edit sites, the three-artifact break procedure, and the finding that the eval runner has no cancel seam so the criterion is met at assertion level |
| FIXES-07 | Outcome write failing after terminal status keeps its outcome after redelivery; fault injection at every write proves at most one execution and one settlement | R3, R4: implementor census, exact write enumeration, required-vs-default facts. **Open Question 1: the "at most one execution" wording cannot hold literally for a failed commit write** |
| FIXES-08 | Dropping an in-flight admission cannot refund a run that then commits | R4: await-point enumeration, spawn design, drop-at-every-poll test technique |
| FIXES-09 | Fence-marker TTL cap changed or recorded as accepted in an ADR-0058 note | R1: which node kinds reach the Redis cache, wording for the ADR-0058 (g) note, three code-doc sites that repeat the "deterministic" claim |
| FIXES-10 | `local_cancel_signals_token` and `cross_instance_cancel_probe` pass 20 consecutive full-binary runs | R6: reproduced the `local_cancel_signals_token` failure (1 in 96 under CPU starvation), debounce trap in the gate design, evidence shape |
| FIXES-11 | `treasury_spend_prints_one_row_per_currency` passes 20 consecutive full-binary runs | R2: cause NOT established (0 failures in about 2,600 runs); candidates, discriminating experiments, cause-independent fix |
| FIXES-12 | Unquoted Treasurer price with 19 significant digits loads without losing digits or is refused | R5: how the number reaches the field, the `deserialize_any` visitor seam, the 15-digit rule and its proof, the seven money fields |
</phase_requirements>

## Project Constraints (from CLAUDE.md)

Extracted from `./CLAUDE.md` and the imported `.github/` instruction files. Treat as locked.

- **TDD (Red-Green-Refactor):** failing test first. Coverage floor is **82% workspace line coverage** (ADR-0006, `cargo llvm-cov --fail-under-lines`); no separate unit or integration target. All public APIs need doc tests.
- **Dependencies flow inward only:** core -> nothing; ports -> core; adapters -> core + ports. `paladin-eval` must not import infrastructure.
- **Ubiquitous language:** Medieval Military terms (Paladin, Battalion, Garrison, Arsenal, Citadel, Herald, Quest, Treasurer, Cadence...). `Entity<T>` is deliberately generic; "node" means only a WarGraph/Campaign vertex (ADR-0060).
- **No `unwrap()` / `expect()` / `panic!` in library code**; return `Result`. A `JoinError` from the new spawned submission task must be mapped, never unwrapped. Prefer borrowing over cloning; keep iterators lazy.
- **Before committing a parent task:** `cargo test` -> `cargo fmt --check` -> `cargo clippy` (CI uses `-D warnings`) -> `make api-surface` (refresh with `make api-surface-update` plus a CHANGELOG entry if the public surface changed), then a conventional-commit message. Stop after each major task and wait for go-ahead.
- **Security:** `make security` (cargo-audit + cargo-deny) and `cargo clippy -- -D warnings`, plus the manual credential-handling review in `.github/instructions/security.instructions.md`. No Snyk. CodeQL is advisory-only.
- **Security review relevant here:** response/err text is redacted **before** truncation (`bounded_run_error`); the new atomic write must receive the already-redacted, already-bounded error text (do not move redaction below the repository call).
- **Error pattern:** layer-specific `thiserror` enums, convert at boundaries with `From`.
- **Commit / push only when the user asks.** (This research was not committed.)
- Rustdoc for all public items; examples use `?`, not `unwrap()`.

## Summary

The phase is almost entirely a known-shape code change, and every site is located below with file and line. Three findings change how the plan should be shaped.

**First, the success criterion for FIXES-07 cannot hold literally for the commit write itself.** With D-01 the terminal sequence is `claim -> execute -> ATOMIC terminal write -> ack -> webhook`. Settlement happens *inside* execution (the engine or `PaladinPort::execute_scoped`), before the terminal write. If the atomic write fails and changes nothing, the row is still `Running`; redelivery goes through `bump_attempt` (attempt 2) and re-executes, and the ledger accepts a second settlement under `(run_id, 2)`. That is two executions and two settlements, and no repository design removes it without making execution itself idempotent. What D-01 *does* eliminate is the partial-terminal state (status flipped, outcome missing) and every re-execution after a commit that did land. The proof must therefore fail each write in **two modes** (fail-before-apply and fail-after-apply) and assert the invariants that are true, and the criterion's wording needs an owner-visible reading (Open Question 1).

**Second, `treasury_spend_prints_one_row_per_currency` has no established cause.** Roughly 2,600 runs here (single, 8-way CPU contention, 4-way and 12-way single-CPU starvation) produced zero failures. The code does contain a real, time-resolution-sensitive path that fits the failure pattern (the last settlement missing, the earlier one present): the store clock has millisecond resolution and the window end is exclusive. It is a candidate, not a proven cause. The research below gives the candidates, the experiment that would confirm each, one cheap diagnostic that makes the next failure self-explaining (the assertion has no message, so the CI failure lost the rendered table), and a fix that does not depend on knowing which candidate it was.

**Third, the cancel-test race was reproduced.** `local_cancel_signals_token` failed 1 in 96 runs under 8-way single-CPU starvation with the exact CI symptom (`was_local must be true`, `cancel_tests.rs:366`). The todo's gate fix is correct, but a naive gate on `cross_instance_cancel_probe` introduces a *new* race through the probe's 50 ms debounce cache (details in R6). A failure rate near 1% also means the 20-clean-runs bar alone proves little (a 1% flake survives 20 runs 82% of the time); the verification step should add a stress variant.

**Primary recommendation:** Add a **required** `RunRepositoryPort` method (single-statement `UPDATE ... WHERE status = from` on the SQL adapters, one write-lock critical section in memory), drive every terminal path through it, prove it with a two-mode, data-driven fault matrix, and register the break (12.2 `Y` row + allowlist entry + crate-wide `trait_method_added` allow). Run the other six requirements as independent, parallel plans.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Atomic status+outcome write | Database / Storage (adapter) | Application port (`paladin-ports`) | Atomicity is an adapter property (one SQL statement or one lock); the port only names it and the contract suite pins it |
| Terminal-transition orchestration, redelivery arm | API / Backend (facade `RunWorkerPool`) | Queue adapter | The worker owns which write happens when and the stale-message ack; the repository owns atomicity |
| Admission settlement for a dropped submission | API / Backend (facade `RunSubmissionService`) | Treasurer (admission port) | The submission service owns the lifecycle; the Treasurer only confirms/abandons |
| Fence-marker TTL | Database / Storage (`paladin-storage` Redis adapter) | Engine (`paladin-battalion` stampede lock) | Doc/ADR only this phase; the engine decides which node results are written fenced |
| Price/allowance load-time validation | Frontend-equivalent "config boundary" (facade `src/config`) | Treasurer resolution (`price_table`, `allowance_policy`) | Rejection belongs where the number first becomes a string, before the Treasurer parses nanos |
| Eval status vocabulary | `paladin-eval` (mirrors core, ADR-0015) | `paladin-core` `RunFinishStatus` | Mirror, not derive: core carries no `schemars` |
| Flake gates | Test code only | — | No production seam is added; the gate lives in the test node/factory |

## Standard Stack

No new dependencies are needed. This is the first thing the planner should rely on: every tool below is already in `Cargo.lock` / `Cargo.toml`.

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `tokio` | 1.53.3 [VERIFIED: Cargo registry source] | Spawned settlement task, `JoinHandle`, `Notify`/`Semaphore`/`watch` gates | Already the runtime; `JoinHandle` drop detaches the task (tokio-1.53.3 `runtime/task/join.rs:18`); `tokio::spawn` panics outside a runtime (`task/spawn.rs:101-103`) |
| `async-trait` | workspace | New port method | Same as every other `RunRepositoryPort` method |
| `sqlx` | workspace (0.8 line; Phase 63 moves it to 0.9) | Single-statement `UPDATE` via `QueryBuilder` with `push_bind` | House pattern in `sqlite.rs`/`postgres.rs`; keep the query-builder shape so Phase 63's migration is mechanical |
| `config` | 0.15.23 [VERIFIED: Cargo.lock:889-890] | YAML load; custom `Deserialize` sees `visit_f64` / `visit_i64` / `visit_string` | `src/de.rs:40-57` of the crate |
| `serde` | workspace | `deserialize_with` helper for money strings | Keeps field types `String` (no public-type change) |
| `tokio-test` 0.4, `futures` 0.3 | dev-deps [VERIFIED: Cargo.toml:231, 32] | Poll-N-then-drop harness | Already present |

### Supporting
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `libtest-mimic` | existing | n/a | not needed |
| `insta` | 1.34 [VERIFIED: Cargo.toml:235] | Snapshot for `run_status` failure rendering | Only if a `Cancelled` failure snapshot is wanted |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Required port method | Default method (the `insert_with_latest` precedent) | A default's fallback is the two-write gap, and a black-box contract clause cannot distinguish it from an atomic adapter, so D-03's "red on all three adapters" is only achievable as a compile-level red with a required method (see R3) |
| Explicit transaction in SQL adapters | Single `UPDATE ... SET status, finished_at, error, output, final_waypoint_id, halt_reason WHERE run_id = ? AND status = ?` | A single statement is atomic by itself, matches the existing `update_status` shape (CAS in the `WHERE`, zero rows -> `NotFound` / `IllegalTransition` disambiguation), and is simpler; D-01's "one transaction" is satisfied in effect |
| New `Money(String)` newtype for price fields | `deserialize_with` functions that return `String` | A newtype changes the published public type `PriceRowConfig`/`AllowanceEntryConfig`; `deserialize_with` changes nothing public |

**Installation:** none.

**Version verification:** `config` 0.15.23 and `tokio` 1.53.3 were read from the local registry source that the build uses. No registry lookup was needed because nothing is added.

## Package Legitimacy Audit

No external packages are installed by this phase, so the `package-legitimacy` gate was not run and no row is emitted.

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none

## Architecture Patterns

### System Architecture Diagram

```
 caller (HTTP / CLI / schedule)
        |
        v
 RunSubmissionService::submit / fork          [submission.rs:504 / :655]
   check_url -> resolve -> authorize -> ensure_thread_visible      (no admission yet: nothing to settle)
        |
        v
   treasurer.admit[_for_model]  --(drop here: documented residual, no guard exists)
        |  Admission
        v
   NEW (D-06): tokio::spawn( persist_and_enqueue + settle )  <-- caller future may be dropped here;
        |                                                        JoinHandle drop DETACHES, task keeps going
        |   insert[_with_latest] -> queue.enqueue -> confirm | abandon
        v
   RunAccepted { run_id, thread_id }

 queue (RunQueuePort) ----> RunWorkerPool::run_once                [worker.rs:1193]
        |  dequeue, then get(run) from the repository (single source of truth)
        |
        +-- status Queued / AwaitingInput -> update_status(..->Running)   W1  claim
        +-- status Running (redelivery)   -> bump_attempt                 W1  claim (attempt+1, RE-EXECUTES)
        +-- status terminal               -> ack and drop                 (stale arm, stays as is)
        |
        v
   execute ----------------------------------------------> Treasurer settlement (key run_id, attempt)
        |   graph: engine.start/resume/resume_with/fork     (inside execution, BEFORE the terminal write)
        |   agent: paladin_port.execute_scoped
        |   ResumeWith only: clear_pending_responses        W2  (after execution, `?`-propagated)
        v
   NEW: repository.transition_with_outcome(run, Running, to, at, outcome)   W3  ONE atomic write
        |   replaces: update_status+record_outcome (5 sites) and record_outcome+update_status (2 sites)
        v
   queue.ack                                                  W4
        v
   enqueue_webhook_delivery (best-effort, logged, never fails the run)    W5
```

### Recommended Project Structure

No new files are required in production code. Where each change lands:

```
crates/paladin-ports/src/output/run_repository_port.rs   # new required method + rustdoc + doctest impl
crates/paladin-storage/src/run/{in_memory,sqlite,postgres}.rs   # three atomic implementations
crates/paladin-storage/src/run/contract_tests.rs         # new clauses FIRST (D-03), one #[tokio::test] per adapter
src/application/services/run/worker.rs                   # 5 call-site groups -> one method; rewrite IN-8 comment
src/application/services/run/worker_tests.rs             # rewrite order-pinning tests; add fault matrix
src/application/services/run/submission.rs               # spawned persist task; slim AdmissionSettlement
src/application/services/treasurer/mod.rs                # residual paragraph lines 20-28
src/config/treasurer.rs                                  # one shared money deserializer, 7 fields
config.example.yml                                       # comment at :287-289 and :317
crates/paladin-eval/src/{scenario,assertion}.rs          # variant + match arm + rustdoc
crates/paladin-eval/CHANGELOG.md, docs/src/user-guides/eval-harness.md:77, docs/schemas/eval-scenario.schema.json (golden)
.planning/decisions/0058-rate-pacing-cadence.md          # note in group (g)
crates/paladin-storage/src/{redis_fence.rs:63-67, node_cache/redis.rs:28-36}   # DOC COMMENTS ONLY
MIGRATION.md (12.1 behavioural rows, 12.2 rows), .cargo/semver-checks-allowlist.toml,
crates/paladin-ports/Cargo.toml, crates/paladin-eval/Cargo.toml   # crate-wide lint allows
src/application/services/run/cancel_tests.rs, src/application/cli/commands/treasury.rs   # test-only fixes
```

### Pattern 1: One atomic terminal operation, retained pair for non-terminal use

**What:** A required `RunRepositoryPort` method that applies `status`, its timestamp and every `RunOutcomeRecord` field in one step, guarded by the same CAS as `update_status`.
**When to use:** every transition that is accompanied by an outcome: Completed, Failed, Halted, Cancelled, and `AwaitingInput` (which records `final_waypoint_id`).
**Example (sketch, not compiled):**
```rust
// Source: shape derived from RunRepositoryPort::update_status + record_outcome
// (crates/paladin-ports/src/output/run_repository_port.rs:257-275 and the two SQL impls)
async fn transition_with_outcome(
    &self,
    run_id: &RunId,
    from: RunStatus,
    to: RunStatus,
    at: DateTime<Utc>,
    outcome: RunOutcomeRecord,
) -> Result<(), RunRepositoryError>;

// SQLite adapter body, same builder idiom as update_status (sqlite.rs:~480-516):
// RunStatus::try_transition(from, to)?   // legality first, as update_status does
// UPDATE runs SET status = ?, [started_at = ?,] [finished_at = ?,]
//        error = ?, output = ?, final_waypoint_id = ?, halt_reason = ?
//  WHERE run_id = ? AND status = ?
// rows_affected == 0 -> current_status(): None -> NotFound, Some(_) -> IllegalTransition
```

### Pattern 2: Spawned, cancellation-safe persist-and-enqueue (D-06)

**What:** `admit_and_persist` hands an owned `Run`, cloned `Arc` ports and the armed `AdmissionSettlement` to `tokio::spawn`, then awaits the `JoinHandle`. Dropping the caller drops the handle, which **detaches** (does not abort) the task. The task runs insert, enqueue, then `confirm` or `abandon`.
**Details the planner needs:**
- Spawn **unconditionally**, not only when a Treasurer is wired. Today `persist_and_enqueue` is two sequential awaits (`insert` at `submission.rs:418/423`, `enqueue` at `:428`) with no compensation, so a drop between them strands a `Queued` row that is never enqueued and (one active run per thread) blocks its thread. That hole exists with no Treasurer at all.
- `tokio::spawn` panics outside a runtime. Use `tokio::runtime::Handle::try_current()` and fall back to running inline when there is none (the same check `Drop` already makes at `submission.rs:242`).
- Map `JoinError` to `RunSubmissionError::Backend`; never unwrap.
- `AdmissionSettlement` no longer needs its `repository` field once `Drop` stops reading the row.
- Panic inside the task: the guard's `Drop` gives the admission back (D-07). Runtime shutdown while the task is mid-flight is the same process-exit residual class already documented.

### Pattern 3: Drop-at-every-poll harness (D-09)

**What:** Wrap the repository, queue and treasurer doubles so each call does `tokio::task::yield_now().await` first, making every await a real `Pending`. Then for `n in 0..` poll the submission future `n` times (tokio-test `task::spawn` or `futures::poll!`), drop it, let the spawned task drain, and assert. Stop when the future completes within `n` polls. This enumerates await points mechanically instead of by hand, and survives a refactor that adds an await.
**Assert per `n`:** `abandon == 0` whenever a run row exists; `confirm == 1` iff the row exists; row exists iff queue depth is 1 (this is the new orphan-row guarantee); `admit` count is 1 for `n` past the admission and 0 before it.
**Completion signal:** give `RecordingTreasurer` a `Notify` fired on `confirm`/`abandon` so the test awaits settlement. Do not copy `counts_settle_to` (`submission.rs:1893`), which polls with 10 ms sleeps, because Phase 55 D-09 forbids fixed sleeps in new flake-class tests.
**Awaits to cover:** (a) before admission: `check_url`, `resolve`, `ensure_thread_visible`/`owner_run_for_thread` (and for `fork`: `active_run_for_thread`, `waypoints.get`, `list`, `resolve`), expecting counts `(0,0,0)`; (b) inside `admit`/`admit_for_model` (no guard exists, documented residual, assert nothing); (c) `insert`/`insert_with_latest`; (d) `enqueue`; (e) `confirm`/`abandon` (the Treasurer already detaches these).

### Pattern 4: Data-driven fault matrix (D-04)

**What:** One repository wrapper that counts every mutating call (`update_status`, `record_outcome`, the new method, `bump_attempt`, `clear_pending_responses`) and fails the Nth in a chosen mode. Run the scenario once with no fault to learn K (the number of mutating calls on that path), then loop `N in 1..=K` for **both** modes. K is measured, never hard-coded, so adding a write later widens the matrix by itself.
**Modes:** `BeforeApply` (error, no state change) and `AfterApply` (state change lands, caller sees an error; the realistic network case at COMMIT). The existing double (`FailingWriteRepository`, `worker_tests.rs:1419`) only does `BeforeApply`, which is why it never exposed an ambiguous commit.
**Wrapper hazard:** `OrderRecordingRepository` and `FailingWriteRepository` delegate every method to `InMemoryRunRepository`. With a **default** trait method they would silently inherit the two-write fallback and test the wrong code. With a **required** method the compiler forces both to forward (and to count) the new method. This is a concrete argument for required.
**Redelivery driver:** `InMemoryRunQueue` uses `std::time::Instant` (`run_queue/in_memory.rs:22`), so tokio's paused time does not advance it, and the agent path nacks with a 1 s delay. Use a queue double that requeues with zero delay (the `AckNackQueue` wrapper at `worker_tests.rs:1511` already wraps the in-memory queue; give it a zero-delay requeue), and have the harness `nack` the lease itself after a graph-path `run_once` returns `Err` (that path propagates with `?` and neither acks nor nacks).
**What to assert after the fault, driving `run_once` to quiescence:**
1. The row is terminal **with its outcome** (never terminal without it).
2. No re-execution after a committed terminal write: for `AfterApply` at the commit write, and for a failed `ack`, executions == 1.
3. Each execution settles under its own `(run_id, attempt)` key; no key settles twice.
4. Fault at the claim write: executions == 1 in total (nothing ran before the fault).
5. The `BeforeApply` fault on the commit write yields exactly one extra execution and one extra settlement under the bumped attempt (see Open Question 1).

### Anti-Patterns to Avoid

- **Outcome-first reorder, alone or with "finish the flip on redelivery".** Ruled out by D-01: a failed status write leaves a `Running` row, and the `Running` arm re-executes.
- **Retrying the commit write in a loop.** Masks a persistent failure and holds the lease past its heartbeat (Pitfall 11).
- **Putting the redaction below the repository call.** `bounded_run_error` must run before the atomic write; `persist_failure` already does this at `worker.rs:2097`.
- **Reading the run row from `Drop`.** Cannot be made correct on a networked store (the whole defect).
- **A newtype for price fields.** Changes public types.
- **Gating only the first node in the cross-instance test and removing its delay** (see R6).

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Atomic two-field update | A BEGIN/COMMIT around two statements | One `UPDATE` statement with `WHERE status = from` | Already atomic, gives the CAS for free, matches `update_status` |
| Distinguishing quoted from unquoted numbers | Re-reading the YAML text or a pre-parse | A `Visitor` through `deserializer.deserialize_any(...)` | `config`'s `Value` deserializer dispatches `visit_f64` / `visit_i64` / `visit_string` by kind (`config-0.15.23/src/de.rs:40-57`); no loader change, which D-12 rejected |
| Counting significant digits | Manual string scanning of the original text | `format!("{:e}", f)` of the `f64` | Rust's `LowerExp` prints the shortest round-trip mantissa; count its digits |
| Waiting for "the run is in flight" | Polling `is_registered` / waypoint history with sleeps | A gate the node signals (entered) and the test releases | Level-triggered (`Semaphore`/`watch`), no lost wakeup, no sleep |
| Drop-at-each-await enumeration | A hand-written list of park points | Yield-shim doubles + poll-N-then-drop loop | Finds awaits that a later refactor adds |
| Fault points "for every N" | Hard-coded N list | Dry-run to measure K, loop to K | Stays correct when writes are added |

**Key insight:** every piece of machinery this phase needs already exists in the tree (the CAS builder idiom, `ParkingRepository`/`ParkingQueue`/`RecordingTreasurer`, `AckNackQueue`, the `config` visitor seam, the schema golden). The risk is not missing tools; it is asserting a property that is not true (Open Question 1) and gating a test in a way that opens a different race (R6).

## Answers to the Research Questions CONTEXT.md Hands Over

### R1. D-11: which node kinds can reach the Redis node cache, and which can be non-deterministic

**Which kinds can carry a cache policy.** The node-kind matrix is `WarGraph::validate_aegis_node_kind_matrix` (`crates/paladin-battalion/src/engine/graph.rs:1216-1262`): `NodeSpec::Paladin` and `NodeSpec::Function` accept the full `Aegis` including `cache` (`:1240`); `NodeSpec::Battalion` rejects `retry` and `cache` (`:1241-1255`); `NodeSpec::Gate` rejects any `Aegis` (`:1256+`). The dispatcher mirrors it: `compose_node_cache_key` (`superstep.rs:348-384`) builds a key for `NodeDispatch::Function` and `NodeDispatch::Paladin` and returns `None` for `Battalion`. Mustered worker-template tasks are Paladin or Function dispatches carrying a `MusterContext`, which is part of the key (`cache_key.rs` module doc, "muster context"). So **exactly two kinds can be cached: Paladin nodes and Function nodes** (including their mustered worker forms). [VERIFIED: graph.rs, superstep.rs]

**Which of them reach the *Redis* adapter and how.** The cache binding exists only when `WarEngine::with_node_cache` is called (`superstep.rs:3015-3027`). Nothing under `src/` constructs `RedisNodeCache` (no hit for `RedisNodeCache` outside `paladin-storage`; only `examples/node_result_cache.rs:55` and `examples/README.md`), so the Redis cache is reachable by **library consumers and the `node_result_cache` example**, not by the shipped server. [VERIFIED: grep]

**When a write is fenced at all.** `put_fenced` is used only when the dispatch holds a stampede-lock token (`superstep.rs:3256-3267`, `held_lock` token), i.e. the engine has a Cadence lock (`WarEngine::with_cadence`). Even then `RedisNodeCache::put_fenced` takes the Lua path only for `FencingToken::Distributed` (`redis.rs:303-306`); a process-local token falls through to a plain `put`. A write is also skipped for a failed attempt, a handler-compensated failure, any non-`NextStep::Edges` directive, and any delta touching a `CacheMarker` field that is not `Allow` (`superstep.rs:441-465`). So the fence marker only matters for **Distributed-token, `Edges`-routed Paladin or Function results**.

**Which can be non-deterministic.**
- **Paladin nodes: always, in the sense that matters.** The key covers graph fingerprint, node id, rendered input, and the Paladin's model, system prompt, temperature, max loops, stop words and (when set) reasoning effort. It does not and cannot cover the sampled completion, so two executions of the same key legitimately return different text. For a Paladin node the "same result either way" premise in ADR-0058 line 266 and `redis_fence.rs:63-67` is **false in the normal case**, not an edge case.
- **Function nodes: only if the author's code is impure.** Under `CacheKeySpec::Default` the key hashes the full Battlefield snapshot, so a pure `StateNode` is deterministic for its key; code that reads a clock, RNG, network or file is not. Note the graph fingerprint covers node ids, output fields, edges, schema and entry points (`graph.rs:2386-2420`) but not the closure body of a `Function` node, so redeploying changed closure code under an unchanged fingerprint reuses old entries. That is a pre-existing property of the cache key, worth one sentence in the note only if the owner wants it recorded; it is not part of D-10/D-11.

**What the key guarantees (the sentence D-11 needs).** Same key means same graph fingerprint, node id, input component, muster context and Paladin configuration fingerprint. A stale holder can therefore only replace an entry with **a different result for the same inputs**, never **a result for different inputs**. For a Paladin node that is two valid completions of one prompt, which is cache-correct (a cache stores *an* answer, not *the* answer); the observable cost is that a later run can read the older of two equally valid answers.

**Wording for the ADR-0058 (g) note** (format follows the existing amendment at line 266, "Amended <date> (Phase <n>, <finding>)"): state (1) the fencing guarantee holds for 30 minutes after the last write, and for an entry TTL above 15 minutes the marker can expire before the entry; (2) a late holder's write is then accepted if its token is no higher than the one the marker held; (3) the cached kinds are Paladin and Function nodes, reachable only through a library-wired `RedisNodeCache` with a Distributed fencing token; (4) for a Paladin node, and for a Function node with impure code, the replacement is a different result for the same inputs, never a result for different inputs; (5) accepted, no code change, full closure needs lock renewal or a counter-linked marker (deferred). Also correct the three places that repeat the deterministic premise, **as comment-only edits** (D-10 forbids code change, not doc edits): `redis_fence.rs:63-67`, `node_cache/redis.rs:28-36` (line 32), and ADR-0058 lines 266 and 285. Verify the code diff for those two Rust files contains only comment lines.

### R2. `treasury_spend_prints_one_row_per_currency`: root cause

**Status: NOT ESTABLISHED.** Stated plainly so it is not mistaken for a finding.

**Facts that constrain the cause.**
- CI evidence: one failure, `feature-flags.yml` run `41946243320` job `126979605660` `Build & Test (cli)`, `treasury.rs:496:9 assertion failed: rendered.contains("EUR")`; one pass on the next head with no change to `treasury.rs` (`58-CI-EVIDENCE.md:1146-1166`). [CITED: 58-CI-EVIDENCE.md]
- Line 495 (`contains("USD")`) passed and line 496 (`contains("EUR")`) failed. If neither row existed the output would be the "No settled spend between" line, which contains neither word, so line 495 would have failed first. So **the USD settlement (first) was in the report and the EUR settlement (second, later) was not.** Rows sort `(group, currency)` ascending (`sqlite.rs` fold), irrelevant to presence. The assertion at `:496` carries no message, so the rendered table was not captured.
- The window: `render_treasury_spend` defaults `until` to `ledger.store_now()` and `since` to `until - 24h` (`treasury.rs:124-133`). `spend()` filters `attributed_at >= since AND attributed_at < until` (`sqlite.rs:591-596`). The upper bound is **exclusive**, pinned deliberately by the contract clause `spend_window_is_half_open`. `settle()` without a reservation stamps `attributed_at` from `STORE_NOW` inside its transaction (`sqlite.rs:543-545`). `STORE_NOW` is `strftime('%Y-%m-%dT%H:%M:%fZ','now')` (`sqlite.rs:101`), which has **millisecond** resolution.
- Reproduction attempts here (debug build of the facade lib test binary): 0/300 single runs; 0/800 at 8-way concurrency; 0/300 pinned to one CPU at 4-way; 0/1,200 pinned to one CPU at 12-way. Total about 0 failures in 2,600 runs, plus the earlier 0/30 and 0/10. CPU starvation is therefore not what exposes it. (The same starvation harness did reproduce the cancel-test flake, so the harness does perturb timing.)

**Candidate causes, with what confirms or rules each out.**

| # | Candidate | Fits the pattern? | Confirm / rule out |
|---|-----------|-------------------|--------------------|
| C1 | **Same-millisecond tie.** The EUR row's `attributed_at` equals the `until` that `store_now()` returns, and the strict `<` excludes it. Both come from the same ms-resolution clock; only the *last* settle can be adjacent to `until`. | Yes: exactly the last row is lost | Deterministic proof that the mechanism is real: a ledger wrapper whose `store_now()` returns the second settle's `attributed_at`; the test fails every time. That proves the path, not that CI hit it. Local evidence is against it being common here: 0 failures in 2,600 runs even though a stripped-down Python replay of the same SQL sequence on this machine ties on the millisecond in roughly 78% of iterations (commits are fast on this VM), which means the Rust path spends more than a millisecond between the two clock reads for a reason not yet measured (pool re-acquire, `sqlx` connection return is spawned, `synchronous=FULL` fsync). The slower CI disk would widen that gap, which argues *against* C1 on CI. |
| C2 | **Wall-clock step or skew** between the settle's clock read and `store_now()` (VM time sync; `'now'` is the OS wall clock). A backward step of a few ms makes `until` precede the last `attributed_at`. | Yes: only the last row | Capture both timestamps on failure (needs the diagnostic below). Cannot be reproduced without altering the clock. |
| C3 | WAL visibility between pooled connections (settle on one connection, `spend` on another) | Partly (a lagging read) | Unlikely: `settle` awaits `commit`, and WAL readers see committed pages. Rule out by repeating the sequence with `max_connections = 1`; if it still fails the cause is not visibility. |
| C4 | Table rendering dropped or truncated the EUR cell (`ContentArrangement::Dynamic`, `table.rs`) | No: USD has the same width and survived | Ruled out by symmetry; no experiment needed. |
| C5 | Second `settle` returned `AlreadySettled` (conflict arbiter `(run_id, superstep, attempt)`, `sqlite.rs:66`) | No: keys differ in `superstep` (1 vs 2) | Ruled out by reading the keys; the test `.unwrap()`s `Ok(AlreadySettled)` silently, so adding `assert_eq!(outcome, SettleOutcome::Settled)` removes this class for free. |
| C6 | CI-only feature set (`--no-default-features --features cli`, `CARGO_INCREMENTAL=0`) changes timing | Unknown | Run the exact CI invocation in a loop; the local runs here used `--features web-server`. |

**Cause-independent fix (recommended, test-only, per the todo's "a test fix under `src/application/cli/`").** Do not rely on `store_now()` as the window end in a test that has just written. After the last settlement, read `store_now()` once and pass `args.until = Some(store_now + Duration::seconds(1))` (explicit `until`), so no settlement can sit on or after the bound however the clock behaves. This is not a retry, sleep or wider timeout. The sibling `treasury_spend_tracer_reads_settlements_from_sqlite_ledger` has the identical shape (two settles then a default-window render, `treasury.rs:~340-395`) and the same exposure, so fix both with one helper. Do not change the ledger's half-open `<`: it is contract-pinned and correct.

**Diagnostics to add in the same change (cheap, makes the next failure self-explaining).** Give both assertions a `{rendered}` message; assert each `settle` returns `SettleOutcome::Settled`; on the default-window test, also assert the two timestamps' ordering is visible in the failure message. If the 20-run bar and any later CI run stay green, C1/C2 remain unproven but the exposure is closed.

**What the planner should do with this.** CONTEXT says the race must be found before a fix is planned. It could not be. Plan a small first task: apply the diagnostics and the deterministic C1 reproduction (clock-injection wrapper) so the mechanism is demonstrated, then apply the explicit-`until` fix, then include the test in the 20-run bar. If the owner needs a proven CI cause rather than an eliminated exposure, that is a CI-only experiment (loop the exact `feature-flags.yml` invocation) and should be a decision, not an assumption.

### R3. D-01 port method: implementors, declaration style, and what the gates require

**Every `RunRepositoryPort` implementor in the workspace** [VERIFIED: `grep -rn "impl RunRepositoryPort for"`, 14 impl blocks plus one doctest]:

| # | Implementor | File:line | Kind | Overrides `insert_with_latest` / `owner_run_for_thread`? |
|---|-------------|-----------|------|------|
| 1 | `InMemoryRunRepository` | `crates/paladin-storage/src/run/in_memory.rs:70` | production adapter | both (`:316`, `:215`) |
| 2 | `SqliteRunRepository` | `crates/paladin-storage/src/run/sqlite.rs:393` | production adapter | both (`:776`, `:636`) |
| 3 | `PostgresRunRepository` | `crates/paladin-storage/src/run/postgres.rs:420` | production adapter | both (`:773`, `:632`) |
| 4 | `FailingRunRepository` | `src/application/services/run/webhook/tests.rs:128` | test double, fixed returns | neither |
| 5 | `MissingRunRepository` | `.../webhook/tests.rs:208` | test double | neither |
| 6 | `NoLookupRunRepository` | `.../webhook/tests.rs:286` | test double | neither |
| 7 | `OrderRecordingRepository` | `.../run/worker_tests.rs:411` | **delegating** wrapper over in-memory | neither |
| 8 | `FailingWriteRepository` | `.../run/worker_tests.rs:1440` | **delegating** wrapper, fault injector | neither |
| 9 | `ParkingRepository` | `.../run/submission.rs:1767` (test mod) | **delegating** wrapper | neither |
| 10 | `CountingRepo` | `.../run/cancel.rs:246` (test mod) | test double, `unreachable!` stubs | neither |
| 11 | `MockRepository` | `crates/paladin-web/src/run_controller.rs:1646` (test mod) | paladin-web fake | neither |
| 12 | `MockRunRepository` | `crates/paladin-web/src/thread_controller.rs:2471` (test mod) | paladin-web fake | overrides `owner_run_for_thread` (`:2551`) only |
| 13 | `MockRepository` | `crates/paladin-ports/src/output/run_repository_port.rs:536` (test mod) | ports test | neither |
| 14 | `PagedRepository` | `.../run_repository_port.rs:679` (test mod) | ports test | neither |
| — | `InMemoryRuns` | `.../run_repository_port.rs:215` | **rustdoc example** (a compiled doctest) | neither |

All 11 non-adapter implementors are `#[cfg(test)]` or doctest; none is in a published public API. Only 3 and the doctest are in the published crates' non-test code paths. `paladin-web`'s two fakes are items 11 and 12.

**How the two existing default methods are declared.** `owner_run_for_thread` (`run_repository_port.rs:424`, default pages `list`) and `insert_with_latest` (`:503`, default `insert`) both have default bodies, both documented "adding this method does not break any pre-existing implementor of this trait (X-10.4)", and all three real adapters override both. [VERIFIED]

**What the gates require for each choice.**
- Baseline: `SEMVER_BASELINE_VERSION="0.11.1"`, `SEMVER_RELEASE_TYPE="patch"`, `--default-features`, one run per package in `scripts/publish-crates.sh`'s `CRATES` (`check-semver.sh:94-95`, `:126-136`). [VERIFIED]
- **Required method:** `cargo-semver-checks` lint `trait_method_added` ("A non-sealed public trait added a new method without a default implementation", required update **major**; methods with a body are excluded) [CITED: github.com/obi1kenobi/cargo-semver-checks `src/lints/trait_method_added.ron`]. At `--release-type patch` it fails the `paladin-ports` check. The deliberate-break procedure has **three artifacts in one commit**: (1) a `MIGRATION.md` 12.2 row with `Y` in the "Deliberate-breaking?" column and the crate cell `paladin-ports` (published package name); (2) a `[[entry]]` in `.cargo/semver-checks-allowlist.toml` with `crate = "paladin-ports"`, `lint = "trait_method_added"`, `migration_row = "paladin-ports | \`RunRepositoryPort\`"`, `requirement_id = "FIXES-07"`, `justification`; (3) `[package.metadata.cargo-semver-checks.lints] trait_method_added = "allow"` in `crates/paladin-ports/Cargo.toml`, which is the only thing that actually silences the tool [CITED: cargo-semver-checks README "Lint-level configuration"; precedent text in `MIGRATION.md:995`, "suppressed via `[package.metadata.cargo-semver-checks.lints] enum_marked_non_exhaustive = \"allow\"` in `crates/paladin-core/Cargo.toml`, mirrored in `.cargo/semver-checks-allowlist.toml`"]. `scripts/check-migration-allowlist.sh` then checks set-equality of `crate | type` pairs in both directions and that every crate-wide allowed lint has an allowlist entry for that crate (`check-migration-allowlist.sh:~40-60, 207-250`). The script reads **only** §12.2 and fails with a named error if the `## 12.2 ` / `## 12.3 ` headings or the exact table header row are missing, duplicated or out of order. The register header row is `| Crate | Type / Trait | Change | Mitigation | Deliberate-breaking? | Req |`; the `Y` marker is found by scanning fields 6..NF for `Y` or `Y —`/`Y -` (so a `|` inside backticks in a cell is tolerated).
- **Cost of the required path that the planner must weigh:** the crate-wide `trait_method_added = "allow"` in `paladin-ports/Cargo.toml` silences that lint for **every future trait in that crate** (the crate that holds all port traits) until the table is retired. The gate's mirror only forces an allowlist entry per *lint*, not per item. Mitigation: state this in the allowlist `justification`, and retire the entry at the release phase when the baseline re-pins to 0.12.0 (the same retirement Phase 52 plan 52-05 performed for the 85 former entries).
- **Default method:** no `Y` row, no allowlist entry, no Cargo.toml allow. Record as a 12.1 behavioural row (outcome atomicity, legacy rows) and, if wanted, a 12.2 row with `N`. Precedent: `owner_run_for_thread` recorded as `M-B-24`/`M-B-25` in 11.1 and in `crates/paladin-ports/CHANGELOG.md`, with an empty 11.2 table.
- **Facade re-exports:** whether `cargo-semver-checks` also flags the facade `paladin-ai` for a re-exported trait cannot be verified here (the tool is not installed; `cargo semver-checks` is absent from `~/.cargo/bin`). Prior history put entries only on the crate that *defines* the item. Treat as an assumption (A2); CI's `Semver Checks` job is the check.
- **`make api-surface` is unaffected:** `.project/current-exports.txt` is the facade `paladin` crate only and carries no `RunRepositoryPort` method lines (grep for `insert_with_latest` and `owner_run_for_thread` finds nothing). Run it anyway per the commit protocol.

**Why the contract clause forces the decision.** A black-box clause over `&dyn RunRepositoryPort` cannot observe the difference between an adapter that overrides atomically and the two-write default, because the default is status-first: a CAS mismatch fails before the outcome write, and success writes both. So with a default method every clause that can be written is **green on the fallback**, and D-03's "red on all three adapters" cannot be produced by behaviour. With a required method the red is a compile error across the workspace, which is the honest red. The behavioural clause content (below) is still worth having, because it pins what atomic must mean.

**Recommendation (prescriptive, within the owner's "you decide"): required method.** Reasons: (1) it is the only way D-03's red-first and "every implementor atomic" are both literally true; (2) it removes the silent third-party defect on a money path; (3) the milestone is already a minor with a working break register and the same phase adds a second `Y` row (FIXES-04); (4) the in-tree cost is 12 test-double edits plus the doctest, all mechanical, and the delegating wrappers (7, 8, 9) are forced to forward and count the new method. The cost is the crate-wide lint allow described above. If the planner prefers the default, the red must be manufactured (a default body returning `Err(Backend)` until the adapters override) and wrappers 7, 8, 9 must be overridden by hand.

**Contract clauses to write first (one `pub async fn` each, three `#[tokio::test]` wrappers per clause: in-memory, SQLite, Postgres):**
1. Success sets status, `started_at`/`finished_at` per `to`, and all four outcome fields, visible in one `get`; covers `Completed`, `Failed`, `Halted` (with `halt_reason`), `Cancelled`, and `AwaitingInput` (with `final_waypoint_id`).
2. CAS mismatch returns `IllegalTransition` and leaves **every** outcome field and the status untouched (this is what makes it different from outcome-first).
3. Illegal edge (`from -> to` not in `try_transition`) returns `IllegalTransition`, no write.
4. Unknown run returns `NotFound`.
5. Terminal absorbs: a second call from the terminal status returns `IllegalTransition` and does not overwrite the first outcome.
6. `record_outcome_before_status_flip_is_accepted` keeps passing (`record_outcome` stays; see below).

**`update_status` / `record_outcome` after the change.** After migration no production caller uses `record_outcome`, and `update_status` is used only for the claim transitions (`Queued/AwaitingInput -> Running`). Keep both (removing either is another break). Recommend a rustdoc note on `record_outcome` that terminal transitions go through the atomic method, not `#[deprecated]` (a deprecation would be a 12.7 row and a downstream warning for no gain).

### R4. D-04 / D-09: exact write and await enumeration

**Terminal paths in `src/application/services/run/worker.rs` (before the change).**

| Path | Site | Writes in order |
|------|------|-----------------|
| Claim (all paths) | `run_once` `:1217-1251` | `update_status(Queued->Running)` `:1220`; `update_status(AwaitingInput->Running)` `:1231`; or `bump_attempt` `:1243` (Running redelivery, then **re-executes**); terminal status -> ack and drop `:1245-1250` |
| Graph, resume with answers | `:1437-1439` | `clear_pending_responses` **after** the engine returned `Ok`, `?`-propagated (error -> `run_once` returns `Err`, row stays `Running`, `pending_responses` still set, redelivery re-executes) |
| Graph, non-halting transition (Completed, Failed, AwaitingInput) | `:1524-1527` | `update_status(Running->to)` then `record_outcome` |
| Graph, Halted / Cancelled | `:1518-1522` | `record_outcome` then `update_status(Running->to)` (the IN-8 window; comment `:1506-1516` must be rewritten) |
| Graph, leave running and requeue (drain) | `:1543-1545` | `queue.nack` only; no repository write; stays as is |
| Agent completion | `:1814-1836` | `update_status(Running->Completed)` `:1816`, `record_outcome` `:1824`; on error `nack(1s)` `:1862`, no terminal event |
| `persist_failure` (agent failure `:1896`; `record_engine_failure` from `:1461` corrupt fork and `:1483` engine error) | `:2099-2116` | `update_status(Running->Failed)` `:2101`, `record_outcome` `:2104`; on error `nack(1s)` `:2131` |
| `persist_agent_halt` (budget halt `:1712`; post-call allowance halt `:1801`) | `:1986-2018` | `record_outcome` `:1995`, `update_status(Running->Halted)` `:2006`, then `ack` and **returns the error with `?`** (no nack, unlike completion and failure) |
| After every terminal write | | `queue.ack` (`:1529`, `:1839`, `:2013`, `:2120`); webhook enqueue (best-effort, logged) |

So there are **five write-pair sites** (graph non-halting, graph halting, agent completion, `persist_failure`, `persist_agent_halt`) feeding **seven** call routes. After D-02 each becomes one call. Per path the repository-write sequence becomes: graph = `[claim, (clear_pending_responses), terminal]`, agent = `[claim, terminal]`; before it was one write longer at the terminal.

**Per-N outcomes with the atomic method** (what the fault matrix will see):

| Fault at | Mode | Result |
|----------|------|--------|
| claim write | BeforeApply | no execution yet; redelivery executes once; total 1 execution, 1 settlement |
| execute | n/a | not a repository write; out of the matrix |
| `clear_pending_responses` (ResumeWith graph only) | BeforeApply | execution already happened and settled; row `Running`, answers still pending; redelivery re-executes (2 executions, 2 settlements). Same class as the commit write; see Open Question 3 |
| terminal atomic write | BeforeApply | row stays `Running`, **re-executes** on redelivery (2 executions, 2 settlements under attempts 1 and 2) |
| terminal atomic write | AfterApply | row terminal with outcome; redelivery hits the stale arm and acks; **1 execution, 1 settlement** |
| `ack` | fail | terminal committed; redelivery acked by the stale arm; 1 execution (the agent path returns the queue error for completion; assert no nack after a failed ack, existing `agent_completion_whose_ack_fails_...`) |
| webhook enqueue | fail | swallowed; run unaffected |

**Existing tests that pin the old shape and must be rewritten, not just extended:** `halting_transition_records_the_outcome_before_the_status_flip` and `OrderRecordingRepository` (`worker_tests.rs:392-580`; they assert the order `record_outcome` then `update_status` and log `reason_present` at the status flip); the four `agent_*_write_fails_*` tests at `worker_tests.rs:1616-1700` (`FailAt::StatusTo` / `FailAt::Outcome` have no meaning once one call writes both); `agent_kind_halt_whose_outcome_write_fails_emits_no_terminal_event` (`:3481`). The G14/PLAT-09 property they protect (`reason_present` when a reader sees `halted`) must be re-expressed as "the same single `get` shows status and reason" against the atomic method. `agent_completion_whose_outcome_write_fails_...` never asserts the row, which is exactly the CR-01 gap.

**Submission path awaits** (`submission.rs`, before the change):

| # | Await | Line | Guard armed? | Today's drop consequence |
|---|-------|------|--------------|--------------------------|
| 1 | `check_url`, `resolve`, role check, `ensure_thread_visible` (`owner_run_for_thread`); `fork`: `active_run_for_thread`, `waypoints.get`, `list`, `resolve` | `:509-541`, `:658-729` | no | nothing admitted, nothing to settle |
| 2 | `treasurer.admit_for_model` / `admit` | `:476`, `:480` | **no** (guard built after it returns, `:483`) | documented residual; unchanged |
| 3 | `insert_with_latest` / `insert` | `persist_and_enqueue` `:418`, `:423` | yes | `Drop` reads the row: may race the in-flight insert and `abandon` a run that then commits (the IN-03 defect) |
| 4 | `queue.enqueue` | `:428` | yes | row exists, never enqueued (stranded `Queued` run), yet `Drop` sees the row and **confirms** |
| 5 | `settle` -> `confirm` / `abandon` | `:496`, `:226-234` | disarmed by `take()` | the Treasurer detaches these (`treasurer/mod.rs:23`), so cancel-safe |

`AdmissionSettlement` is `submission.rs:191-266`; its `Drop` spawns at `:252-264`. The residual paragraph to rewrite is `treasurer/mod.rs:20-28`. The existing tests `a_submission_dropped_before_its_row_is_written_gives_the_notice_back` and `..._after_its_row_is_written_confirms_the_notice` (`submission.rs:~1925-1990`) assert the *old* behaviour for the first case (abandon on a dropped insert) and will invert under D-06: with the spawned task the insert still completes, so the row exists, and the admission is confirmed. They must be rewritten, not left. Note that "admission" here is a **won allowance notice**, not a spend hold (admission is a check only, `treasurer/mod.rs:3-4`); "refund" means giving the notice back (`abandon`), so the cost of the bug is a duplicate notice, not free spend.

### R5. D-12 / D-13: how money is deserialized and the number-only rule

**Path today.** `Settings::load_from_file` calls `config::Config::builder().add_source(File::new(..)).build()?.try_deserialize()` (`settings.rs:175-178`; the env path `:139-148` is the same). YAML scalars become: a string -> `ValueKind::String`; an integer that fits `i64` -> `ValueKind::I64` (exact); anything else numeric -> `yaml_rust2::Yaml::Real(text)` -> `value.parse::<f64>()` -> `ValueKind::Float(f64)` (`config-0.15.23/src/file/format/yaml.rs:36-47`; `yaml-rust2-0.11.0/src/yaml.rs:701-706`: `i64` parse first, then any float-shaped string becomes `Real`). A `String` field is filled through `deserialize_string`, which calls `Value::into_string()`; for a float that is `f64::to_string()` (`config .../value.rs:564-573`). That is the loss: `1234567890.123456789` -> `f64` -> `"1234567890.1234567"`. A plain `i64`-range integer such as `1234567890123456789` survives exactly; an integer above `i64::MAX` becomes a `Real` and is lossy.

**The seam that decides "would change".** `config`'s `Value` deserializer implements `deserialize_any` by kind: `I64`/`U64`/`I128`/`U128` -> `visit_i64` etc., `Float` -> `visit_f64`, `String` -> `visit_string` (`config-0.15.23/src/de.rs:40-57`). A `deserialize_with` function that calls `deserializer.deserialize_any(visitor)` therefore **can tell a quoted string from an unquoted number** without touching the loader. This is the only path that distinguishes them; `deserialize_string` cannot.

**The rule.**
- `visit_str` / `visit_string`: return unchanged. This is the quoted path and stays byte-identical (D-14).
- `visit_i64` / `visit_u64` / `visit_i128` / `visit_u128`: return `n.to_string()` (exact).
- `visit_f64(f)`: take the shortest round-trip mantissa with `format!("{:e}", f)` (for example `1.2345678901234567e9`), count its digits ignoring `.`, `-` and the exponent. **Refuse if more than 15; otherwise return `f.to_string()`** (the same string the loader produces today, so `2.50 -> "2.5"`, `10.00 -> "10"`, `0.075`, `15` are unchanged and `unquoted_credible_prices_keep_their_decimal_value` keeps passing).
- Anything else (bool, map, ...): a type error naming "a decimal string or number".

**Why 15, and what the rule does and does not guarantee.** 15 is `f64::DIGITS` (`DBL_DIG`): every decimal with at most 15 significant digits survives decimal -> `f64` -> shortest decimal unchanged (up to trailing zeros). Two distinct decimals of at most 15 digits differ by more than the spacing of doubles, so the shortest representation of the stored `f64` equals the typed value. Hence the rule **never refuses a value of at most 15 significant digits**, and **refuses every value whose `f64` needs 16 or 17 digits**. Checked in Python: `1234567890.123456789 -> 1234567890.1234567` (17 digits, refused); `1234567890.123456 -> 1234567890.123456` (16 digits, refused although it would have survived, an accepted over-refusal that the error text resolves by saying "quote it"). The residual hole, which no post-`f64` rule can close: a value of 18 or more typed digits that collapses to a shortest form of 15 or fewer (`0.1000000000000000055` becomes `0.1`) is accepted and changed by less than the `f64` resolution. It needs an operator to type 18 digits for a price. Document it in the deserializer rustdoc as accepted; closing it needs the loader change D-12 rejected. Prices are limited to 9 decimal places downstream anyway (`parse_decimal_nanos`, `TooManyDecimalPlaces`), so a price with a 7-digit integer part and 9 decimals is already past the bound.

**The error.** A `de::Error::custom(...)` becomes `ConfigError::Message`, and the `config` crate wraps it as `At { key }` so the **full key path is prepended automatically** (`config-0.15.23/src/error.rs:164-198`, `de.rs:261`). The message needs no path: for example "an unquoted number cannot hold more than 15 significant digits without losing precision; write the value as a quoted string, for example \"1234567890.123456789\"". Do not echo the original text (only the `f64` is known), and prices are not secrets.

**The money fields (D-13): seven, in two structs** [VERIFIED: `src/config/treasurer.rs`]:
- `PriceRowConfig` (`:664-679`): `prompt: String`, `completion: String`, `cache_read: Option<String>`, `cache_write: Option<String>`, `reasoning: Option<String>`.
- `AllowanceEntryConfig` (`:415-432`): `amount: String`, `lifetime: Option<String>`. Used for both `tenants` and `api_keys` maps (`AllowanceConfig`, `:482-492`).
No other decimal-string money field exists in `src/config/` (grep for "decimal" outside `treasurer.rs` is empty). `warn_at: Option<u8>` is an integer percent, not money. For the `Option` fields use `#[serde(default, deserialize_with = "...")]` with a helper that deserializes an `Option` through a small wrapper type implementing `Deserialize` via the same visitor (the `config` crate's `deserialize_option` routes `Nil -> None` and everything else to `visit_some`, then `deserialize_any` on the inner value, `de.rs:133-146`). Keep the field types `String`/`Option<String>`: no public type changes.

**Other deserialization routes.** `serde_json` (no `arbitrary_precision`, grep of all manifests is empty) delivers `visit_u64/i64/f64/str` and the same visitor works; `serde_yaml` likewise. `Serialize` is unchanged.

**Files:** rule + visitor + unit tests in `src/config/treasurer.rs`; new refusal test in `tests/config_example_roundtrip.rs` beside `unquoted_credible_prices_keep_their_decimal_value` (`:719`) using the existing `probe_config`/`load_probe_row` helpers (note `load_probe_row` panics via `load_to_json`; the refusal test needs a non-panicking load, so call `Settings::load_from_file` directly and assert the `Err` text); comment updates at `config.example.yml:287-289` (price format paragraph) and `:317` (allowance `amount`/`lifetime`).

### R6. D-16: the two cancel tests' race, the gate fix, and the evidence shape

**The race, reproduced.** Nodes are `SlowNode` with a 200 ms sleep, six in a chain (`cancel_tests.rs:78-104`, `:97`). `local_cancel_signals_token` (`:312-398`) polls `tokens.is_registered(&run_id)` every 5 ms (`:361`), then calls `service.cancel()`, which first does a durable `request_cancel` write and only then `cancel_if_local` (`submission.rs:633-639`). The run unregisters its token the moment its dispatch ends (`worker.rs:1476-1478`). If the test task is starved for about the run's whole 1.2 s, or the durable write is slow, the run is already terminal and `was_local` is `false`. Reproduced here: **1 failure in 96 runs** of the two cancel tests at 8-way concurrency pinned to one CPU (`taskset -c 0`), with the CI panic text (`was_local must be true`, `cancel_tests.rs:366`). `cross_instance_cancel_probe` (`:178-306`) has the same exposure: it polls waypoint history every 10 ms (`:252-255`), then `service_b.cancel(...).unwrap()` (a terminal run makes `request_cancel` return `AlreadyTerminal`), and wraps everything in a 30 s `timeout` (`:179`), which exceeded 30 s on a disk-pressured full parallel run. The todo's line numbers (`:308`, `:366`) have drifted; the tests are now at `:178` and `:312`.

**The gate fix.** Replace the fixed-delay-only node with a gated node: on dispatch it signals `entered`, then awaits `release`. The test awaits `entered` (replaces both polling loops, so no sleep), calls `cancel()`, then releases. Because the run cannot finish until the test releases, it cannot be terminal when `cancel()` runs. Use a level-triggered primitive for `release` (`tokio::sync::Semaphore` with `add_permits`, or `watch`); a bare `Notify::notify_waiters` loses a release that arrives before the node waits. The todo says "gate the test engine factory"; the factory is a synchronous `Fn(CancellationToken) -> WarEngine` closure, so the practical place for the gate is the node it builds (the graph is registered once, shared across runs).

**The trap in the cross-instance gate.** `DbCancellationProbe` caches **each answer, including `false`**, per thread for `min_interval` (`cancel.rs:65-92`; the test uses 50 ms). The engine consults the probe at the top of each superstep, so it reads `false` at the top of superstep 1, before the gated node runs. If the gate is released quickly and the remaining nodes are instant, supersteps 2..6 can all run inside that 50 ms cache window, the probe keeps answering `false`, and the run completes `Completed` (the assertion `history.len() < 6` fails). So keep a **per-node delay larger than the debounce after the gate opens**: the existing 200 ms `SlowNode` delay already does this, and `tokio::time::sleep` never returns early, so the cache has always expired by the next boundary and the delay adds no flake. State this invariant in a comment; do not make later nodes instant. The local-token test has no such issue (`PerRunCancelProbe` checks the token first, `cancel.rs:171-176`).

**Dropping the wall-clock bound (D-16).** With the gate the 30 s `timeout` on the cross-instance probe is no longer the correctness mechanism. If it is removed, a genuine hang is bounded only by the CI job timeout, since `cargo test` has no per-test timeout. That is a deliberate consequence of D-16; the planner should know it and decide whether the other four wrapped cancel tests (`:526`, `:540`, and the two above) keep theirs. `same_instance_cancel_streams_done_cancelled` and `cross_instance_cancel_streams_done_cancelled` (`:517-548`) have the same shape (cancel on first `Superstep` event, 100 ms nodes, 10 ms polling at `:514`, 30 s timeouts) and the same class of exposure, but they are outside FIXES-10's two named tests; flag, do not silently widen scope.

**Evidence shape in v0.11.1** [VERIFIED: `55-CORRECTNESS-EVIDENCE.md:116-137`, `55-03-SUMMARY.md:82-91`, `55-03-PLAN.md:130-133`]: plan-start SHA recorded; `touch src/lib.rs` once and build once with `--no-run`; then
`for i in $(seq 1 20); do cargo test -p paladin-ai --features web-server --lib --offline -- --skip build_run_api_persists 2>&1 | grep -E '^test result:|<test name>'; done`
with the 20 `test result:` lines and the named test's 20 `ok` lines recorded in the SUMMARY (`## Flake proof`) and the phase evidence file, raw output kept in the scratchpad, plus an honesty note that the proof ran in one 4-CPU sandbox and CI is the wider proof (`55-CORRECTNESS-EVIDENCE.md:333`). One full-binary run here takes **21.5 s** for 1,536 tests (the skipped `build_run_api_persists` pair excluded), so 20 runs is about 7 to 8 minutes locally. `treasury_spend_prints_one_row_per_currency` lives in the same facade lib binary, so one loop can record all three tests.

**Two cautions for the verification step.**
1. Phase 55 recorded `local_cancel_signals_token` as 20/20 clean and it still failed in CI. At about 1% per run under load a 20-run loop passes 82% of the time even with the flake present. The 20-run bar is necessary (it is the success criterion) but weak evidence; add a stress variant as the discriminating check: for example 8 concurrent workers, each pinned with `taskset -c 0`, each looping the two cancel tests 100 times, expecting 0 failures after the fix (it produced a failure in 96 runs before). The reproduction used the already-built facade lib test binary directly (`target/debug/deps/paladin-<hash>`), which avoids cargo startup per run.
2. Run the loop on the **final tree**, after FIXES-07 and FIXES-08 land, because those change the same binary's test load.

## Common Pitfalls

### Pitfall 1: Asserting "at most one execution" for a failed commit write
**What goes wrong:** the fault test written to the criterion's literal wording fails (or is quietly weakened) at the terminal write.
**Why it happens:** execution and its settlement precede the terminal write; a write that changes nothing leaves a `Running` row that the `Running` arm re-executes under `attempt + 1` (`worker.rs:1240-1244`, `redelivered_running_run_settles_under_the_bumped_attempt` at `worker.rs:3382`).
**How to avoid:** test the true invariants (Pattern 4) and get the criterion reworded (Open Question 1). Do not "fix" it with an in-place retry loop.
**Warning signs:** a fault test that only passes because the injector failed *after* applying.

### Pitfall 2: A default method silently inherited by delegating test doubles
**What goes wrong:** `OrderRecordingRepository`, `FailingWriteRepository`, `ParkingRepository` forward everything to an inner in-memory repository; a default method calls the wrapper's own `update_status` and `record_outcome`, so a fault injector counts two writes and tests the old shape.
**How to avoid:** required method (compiler forces the forward), or override by hand in all three.

### Pitfall 3: Rewriting the order-pinning tests too late
**What goes wrong:** `halting_transition_records_the_outcome_before_the_status_flip` and the `FailAt::StatusTo/Outcome` tests assert the old two-write shape and go red the moment the worker migrates, blocking an unrelated commit.
**How to avoid:** put their rewrite in the same task as the call-site migration.

### Pitfall 4: The cross-instance gate that opens a debounce race
See R6. Gate the start, keep per-node delays above the probe interval.

### Pitfall 5: Treating `Drop`'s no-runtime branch as dead
**What goes wrong:** `tokio::spawn` outside a runtime panics; `submit` is an `async fn` callable under another executor.
**How to avoid:** `Handle::try_current()` and an inline fallback; D-07's "no runtime" case then gives the admission back and logs at error level.

### Pitfall 6: Legacy rows and readers
**What goes wrong:** a v0.11.x row that is `Completed` or `Failed` with no `output`/`error` meets new code.
**Why it is safe today:** `output`, `error`, `final_waypoint_id`, `halt_reason` are `Option` end to end (`RunOutcomeRecord`, `Run`, SQL `NULL`); `crates/paladin-web/src/run_controller.rs` has no `.output` access and `grep` for `unwrap()`/`expect(` on those fields in `src/application/services/run` and `paladin-web/src` finds only a test.
**How to avoid:** add one read test that a terminal row with all-`None` outcome round-trips through the repository and serialises through the run DTO without panicking (D-05 "no reader may crash"). No schema change, no new marker.

### Pitfall 7: Wiping the atomic write's redaction guarantee
`persist_failure` redacts then bounds the text before any repository call (`worker.rs:2097`, `bounded_run_error` `:154`). The new call must keep receiving `error_text` from that line; the security review item "redact before truncate" applies.

### Pitfall 8: Postgres clauses skip silently
The Postgres contract wrappers early-return with a printed `SKIP` when the server is unreachable (`postgres.rs:927-944`, default `localhost:5433`, env `STORAGE_POSTGRES_TEST_URL`). A green local run proves nothing about Postgres. The proof is the CI `Postgres Storage` live-server job or a local server (see Environment Availability).

### Pitfall 9: The numeric rule applied to the wrong layer
A `deserialize_with` that calls `deserialize_string` sees only the already-stringified float and cannot refuse anything. It must call `deserialize_any`.

## Code Examples

### Money deserializer visitor (sketch)
```rust
// Source: derived from config-0.15.23 src/de.rs:40-57 (deserialize_any dispatch by ValueKind)
struct MoneyVisitor;
impl<'de> serde::de::Visitor<'de> for MoneyVisitor {
    type Value = String;
    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a decimal string or a number")
    }
    fn visit_str<E>(self, v: &str) -> Result<String, E> { Ok(v.to_owned()) }          // quoted: byte-identical
    fn visit_i64<E>(self, v: i64) -> Result<String, E> { Ok(v.to_string()) }          // exact
    fn visit_u64<E>(self, v: u64) -> Result<String, E> { Ok(v.to_string()) }
    fn visit_f64<E: serde::de::Error>(self, v: f64) -> Result<String, E> {
        let mantissa_digits = format!("{v:e}")
            .split('e').next().unwrap_or("")
            .chars().filter(char::is_ascii_digit).count();
        if mantissa_digits > 15 { return Err(E::custom("an unquoted number cannot hold ... quote the value")); }
        Ok(v.to_string())
    }
}
// pub(crate) fn money_string<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> { d.deserialize_any(MoneyVisitor) }
```
(`unwrap_or` here is on `Option<&str>` from `split`, not a panic; production code must still avoid `unwrap()`/`expect()` per CLAUDE.md.)

### Gated slow node for the cancel tests (sketch)
```rust
// Source: pattern from existing SlowNode (cancel_tests.rs:78-95); level-triggered release
struct GatedNode { entered: Arc<Semaphore>, release: Arc<Semaphore>, delay: Duration, first: AtomicBool }
// run(): if first.swap(false) { entered.add_permits(1); release.acquire().await?.forget(); }
//        tokio::time::sleep(self.delay).await;   // MUST stay > the probe's min_probe_interval (R6)
// test:  entered.acquire().await?.forget(); service.cancel(..).await?; release.add_permits(1);
```

### Drop-at-every-poll loop (sketch)
```rust
// Source: tokio-test task::spawn idiom; the doubles `yield_now().await` before each port call so
// every await is a real Pending. Fresh service, repository, queue and treasurer per iteration.
for n in 0.. {
    let mut fut = tokio_test::task::spawn(service.submit(request()));
    let mut completed = false;
    for _ in 0..n {
        if fut.poll().is_ready() { completed = true; break; }
    }
    drop(fut);                           // the caller disconnects here
    if !completed { treasurer.settled().await; }   // Notify fired by confirm/abandon, no sleep
    assert_invariants(&treasurer, &repo, &queue, n);
    if completed { break; }              // n now exceeds the number of awaits: done
}
```
(`settled()` must also resolve when no admission was ever won, for drops before `admit`; assert counts `(0,0,0)` there instead of awaiting.)

### Contract-suite wiring pattern (existing)
```rust
// Source: crates/paladin-storage/src/run/postgres.rs:1067-1073
#[tokio::test]
async fn record_outcome_before_status_flip_is_accepted() {
    let Some(store) = store_or_skip().await else { return };
    contract_tests::record_outcome_before_status_flip_is_accepted(&store).await;
}
```

### The three-artifact break (FIXES-04), exact shapes
```toml
# .cargo/semver-checks-allowlist.toml  (append; header comment says the file is empty as of Phase 52)
[[entry]]
crate = "paladin-eval"
lint = "enum_variant_added"
migration_row = "paladin-eval | `RunStatusValue`"
requirement_id = "FIXES-04"
justification = "..."
# crates/paladin-eval/Cargo.toml
[package.metadata.cargo-semver-checks.lints]
enum_variant_added = "allow"
```
MIGRATION.md 12.2 row: `| \`paladin-eval\` | \`RunStatusValue\` (\`crates/paladin-eval/src/scenario.rs\`) | new variant \`Cancelled\` ... | none possible: ... | Y — ... | \`FIXES-04\` |`. Next free behavioural id in 12.1 is **M-B-56** (12.1 currently ends at `M-B-55`). [VERIFIED: MIGRATION.md]

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Status write then outcome write (agent completion, failure) | One atomic status-plus-outcome write | This phase | Closes 57-REVIEW CR-01 |
| Outcome first for halts (G14 by write order) | Same property by atomicity | This phase | Removes the Phase 42 IN-8 window; rewrite the `worker.rs:1506-1516` comment |
| `Drop` reads the run row to decide confirm/abandon | A detached task owns persist, enqueue and settle; `Drop` is last-resort give-back | This phase | Removes the read-then-abandon race and a stranded-row hole |
| "The result is deterministic" as the ADR-0058 rationale | Bound stated plainly, non-deterministic nodes named | This phase | Honest note; three doc sites corrected |

**Deprecated/outdated:** `.planning/research/ARCHITECTURE.md` item 6 and the WS5 table's "prefer the reorder, no port change" are overruled by D-01; its todo-derived line numbers have drifted (cancel tests `:308/:366` are now `:178/:312`).

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | HTTP handler futures in `paladin-web` are dropped when the client disconnects (hyper/axum behaviour), which is the trigger for the stranded-row hole | R4, Pattern 2 | Low: the guard exists in code regardless; only changes how likely the hole is in production |
| A2 | `cargo-semver-checks` flags the trait only in the defining crate (`paladin-ports`), not in the re-exporting facade `paladin-ai` | R3 | Low-medium: if the facade is also flagged the allowlist needs a second entry; CI's `Semver Checks` job will say. The tool is not installed here, so this could not be run |
| A3 | There are no downstream implementors of `RunRepositoryPort` outside this workspace that the required-method break would hit unannounced | R3 | Medium: the break is deliberate and registered either way; a known third-party implementor would favour the default method |
| A4 | A local PostgreSQL 16 can be started from the installed binaries (`initdb`, `pg_ctl`, `postgres` exist under `/usr/lib/postgresql/16/bin`) to run the Postgres contract clauses without Docker | Environment Availability | Low: CI has a live-server job; only affects local proof |
| A5 | The 1-in-96 cancel-test failure rate under pinned-CPU stress generalises as "about 1% under load" | R6 | Low: only sizes the stress variant |
| A6 | Candidates C1/C2 in R2 are the leading explanations for the treasury flake | R2 | These are candidates, explicitly not a finding |

## Open Questions (RESOLVED)

All six questions were resolved at plan time (2026-12-04). Each carries a **RESOLVED** line naming
the decision or plan choice that settled it and the plan that carries it out; the original
analysis is kept unchanged above each resolution.

1. **How should FIXES-07's "at most one execution and one settlement" be read for a failed commit write?**
   - What we know: with the atomic method, a commit write that changes nothing leaves a `Running` row that is re-executed under `attempt + 1` and settles again (`worker.rs:1240-1244`, `:3382`). That is the pre-existing at-least-once window, not a regression, and the old first-write failure behaved identically (`agent_completion_whose_status_write_fails_...` already asserts the row stays `Running`). A commit that lands but reports an error (fail-after-apply) is fully fixed: one execution, one settlement, outcome present.
   - What's unclear: whether the owner intends the criterion to demand idempotent execution (which no repository change can deliver) or the narrower "no partial terminal row and no re-execution after a landed commit".
   - Recommendation: write the plan against the narrower, true invariants in Pattern 4, put the exact wording in the plan's must-haves and in the `MIGRATION.md` 12.1 row, and ask the owner to confirm at plan review. Do not add an in-place retry loop to make the test pass.
   - **RESOLVED by D-18 (61-CONTEXT.md):** the narrower invariant, stated as (a) no partial terminal row, (b) no re-execution or second settlement after a landed commit, (c) a commit that changed nothing leaves the row `Running` and redelivery re-executes under a bumped attempt (the existing at-least-once window). No in-place retry. Proven on the agent completion route in plan 61-04 (must-haves D-18 a/b/c and the no-retry prohibition) and on every other terminal route in plan 61-07, both fault modes; the 12.1 row stating the window is written in plan 61-08 Task 2.

2. **Required or default port method?**
   - What we know: facts in R3; recommendation is required.
   - What's unclear: whether any third party implements `RunRepositoryPort` (A3).
   - Recommendation: required, recorded as a `Y` row; revisit only if a known external implementor appears.
   - **RESOLVED in plan 61-01 (Claude's-discretion choice, recorded in its objective): required.** `transition_with_outcome` has no default body (prohibition: no two-write fallback); the break is registered in the same commit per D-17 as a MIGRATION 12.2 `Y` row, a mirrored `.cargo/semver-checks-allowlist.toml` entry (`trait_method_added`) and a crate-wide allow in `crates/paladin-ports/Cargo.toml`. A3 stays the revisit trigger; assumption A2 (facade not flagged) is a CI-only item in plan 61-08.

3. **`clear_pending_responses` on a resumed graph run.**
   - What we know: it is a repository write after execution and before the terminal write (`worker.rs:1437-1439`), propagated with `?`; a failure re-executes the resume.
   - What's unclear: whether to leave it (treat it as another commit-class write, which the matrix must include) or fold the clearing into the atomic operation. Folding changes the port signature further and the `AwaitingInput` re-park case needs the clear to happen *before* the new park.
   - Recommendation: leave it, include it in the fault matrix, document it as the same at-least-once class. Do not reorder it after the terminal write.
   - **RESOLVED (recommendation adopted):** `clear_pending_responses` stays where it is and is not folded into the atomic operation (plan 61-04 planning notes). Plan 61-04's `FaultInjectingRepository` counts it as a fault point, and plan 61-07 Task 2 (`graph_resume_with_answers_fault_matrix_holds_the_d18_invariants`) covers it in both modes, asserting the D-18 (c) shape for fail-before-apply (must-have "D-18 (c)" in 61-07).

4. **The treasury flake cause (R2).**
   - What we know: mechanism candidates, a cause-independent fix, a diagnostic.
   - What's unclear: the actual cause.
   - Recommendation: ship the explicit-`until` fix plus diagnostics; record in the evidence file that the cause is eliminated rather than proven. Only commission a CI-side loop if the owner wants a proven cause.
   - **RESOLVED by D-19 (61-CONTEXT.md):** the cause-independent fix ships (explicit `until` after the last settle, every `settle` asserted `Settled`, the rendered table printed on assertion failure) in plan 61-03 Task 3; no CI-side reproduction loop. Plan 61-08 Task 3 runs the 20-run bar and records "exposure was eliminated" and "cause was not established" in 61-CORRECTNESS-EVIDENCE.md.

5. **Scope of the cancel-test fix.** `same_instance_cancel_streams_done_cancelled`, `cross_instance_cancel_streams_done_cancelled` and the tracer treasury test share the race class but are not named by FIXES-10/11. Recommendation: fix the treasury tracer with the same helper (it is the same two-line change); note but do not widen the cancel scope.
   - **RESOLVED (recommendation adopted):** plan 61-03 Task 3 applies the same explicit-window helper to the sibling `treasury_spend_tracer_reads_settlements_from_sqlite_ledger` (D-19 names it). The two cancel siblings (and `cancel_and_capture_done`) are out of scope: plan 61-03 Task 2 leaves them byte-unchanged (diff-gated) and lists them under "Known sibling exposure, not in scope" in its SUMMARY; plan 61-08's evidence file repeats that they keep their race class.

6. **Eval: "an eval scenario can assert `run_status: cancelled`".** The eval runner has no cancel seam (grep of `crates/paladin-eval/src` finds `cancel` only in doc text and the assertion), so no scenario can *produce* a cancelled run. Satisfy the criterion at the assertion level: YAML `run_status: cancelled` deserializes, `evaluate` passes on a `RunFinished { status: Cancelled }` record and fails on `Completed`, and the golden schema carries the new value. Adding a cancel seam to the runner is a new capability and out of scope.
   - **RESOLVED (recommendation adopted):** plan 61-06 Task 1 proves the criterion at the assertion level (YAML deserialises to `RunStatusValue::Cancelled`, evaluates passed on a `Cancelled` `RunFinished` record and failed on `Completed`, schema golden refreshed to list `cancelled`), per D-15; no cancel seam is added to the eval runner.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| `cargo` / `rustc` | everything | yes | 1.97.1 (MSRV is 1.88; CI `msrv` job proves it) | none needed |
| Built facade test binary | stress and 20-run loops | yes | `target/debug/deps/paladin-6d60afe3c570d7ea` (1,536 tests, 21.5 s) | rebuild: `cargo test --offline -p paladin-ai --lib --features web-server --no-run` |
| `cargo-semver-checks` | FIXES-04 and FIXES-07 gate | **no** (`cargo semver-checks` is not installed; not in `~/.cargo/bin`) | CI pins 0.50.0 | CI `Semver Checks` job; locally run `scripts/check-migration-allowlist.sh` (offline, needs `python3` 3.11+, present: 3.13.18) |
| `cargo-public-api` | `make api-surface` | yes (in `~/.cargo/bin`) | — | — |
| `cargo-audit`, `cargo-deny` | `make security` | yes | — | — |
| PostgreSQL server | Postgres contract clauses | binaries present (`/usr/lib/postgresql/16/bin/{initdb,pg_ctl,postgres}`), **server not running**, Docker daemon **not running** (`/var/run/docker.sock` absent) | 16 | start a throwaway cluster with `initdb` + `pg_ctl -o "-p 5433"` and create `paladin`/`paladin_run_test`, or rely on CI `Postgres Storage`; the clauses skip silently otherwise |
| Redis | not needed (doc-only FIXES-09) | binary present (7.0.15) | — | — |
| `taskset`, `python3` | stress variant, helper scripts | yes | — | — |
| `/usr/bin/time` | timing | no | — | shell `date +%s` |
| Disk | builds | 7.8 GiB free of 252 GiB (89% used); `target/` is 48 GB | — | avoid a second target dir or a scratch workspace; reuse the existing `target/` |

**Missing dependencies with no fallback:** none blocking.
**Missing dependencies with fallback:** `cargo-semver-checks` (CI is the gate); Postgres (CI job, or a local cluster).

## Validation Architecture

`workflow.nyquist_validation` is `true` in `.planning/config.json`.

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust `cargo test` (libtest), `tokio::test`, `libtest-mimic` for evals, `insta` snapshots; coverage via `cargo llvm-cov` (floor 82%) |
| Config file | workspace `Cargo.toml`; no per-test config; `crates/paladin-eval/tests/schema_golden.rs` for the golden |
| Quick run command | `cargo test --offline -p paladin-ai --lib --features web-server -- application::services::run::` (276 tests, 4.4 s on the built binary) |
| Full suite command | `cargo test --offline -p paladin-ai --lib --features web-server -- --skip build_run_api_persists` (1,536 tests, 21.5 s) plus `cargo test --offline --workspace` before the phase gate |

### Phase Requirements -> Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| FIXES-07 | Atomic method clauses (success, CAS mismatch leaves outcome untouched, illegal edge, not found, terminal absorbs) on three adapters | contract | `cargo test --offline -p paladin-storage --lib run::` (Postgres needs a live server) | no, Wave 0 (`contract_tests.rs` + 3 wrappers) |
| FIXES-07 | Fault matrix, both modes, all five terminal routes, `ResumeWith` clear write, ack failure | unit | `cargo test --offline -p paladin-ai --lib --features web-server -- application::services::run::worker_tests` | no, Wave 0 (harness) |
| FIXES-07 | G14/PLAT-09 by atomicity (one `get` shows status and reason) | unit | same | rewrite of `worker_tests.rs:392-580` |
| FIXES-07 | Legacy terminal row with no outcome reads and serialises | unit | `cargo test --offline -p paladin-storage --lib run::` and a `paladin-web` DTO test | no, Wave 0 |
| FIXES-08 | Drop at every poll: no abandon when a row exists, row exists iff enqueued | unit | `... -- application::services::run::submission::tests` | no, Wave 0 (yield shim, notify-on-settle) |
| FIXES-08 | `Drop` with no runtime gives back and logs | unit | same | no, Wave 0 |
| FIXES-09 | Note present in ADR-0058 (g); the two Rust files change by comments only | review gate | `git diff -U0 -- crates/paladin-storage/src/redis_fence.rs crates/paladin-storage/src/node_cache/redis.rs \| grep '^[+-]' \| grep -v '^[+-]\s*//\|^+++\|^---'` must be empty; `cargo doc -p paladin-storage --features redis-cache --no-deps` | n/a |
| FIXES-10 | Gated cancel tests, plus 20 full-binary runs, plus the stress variant | flake proof | loop in R6 | edit existing |
| FIXES-11 | Treasury tests with explicit `until`, diagnostics, `Settled` asserts, plus 20 full-binary runs | flake proof | loop in R6 | edit existing |
| FIXES-12 | 19-digit refusal; quoted byte-identical; credible unquoted unchanged; boundary at 15/16 digits; i64-range integer survives; `>i64` integer refused | integration + unit | `cargo test --offline -p paladin-ai --test config_example_roundtrip` and `--lib config::treasurer` | partly (`config_example_roundtrip.rs` exists; add tests) |
| FIXES-04 | `run_status: cancelled` deserializes; `evaluate` passes/fails correctly; golden refreshed | unit + golden | `cargo test --offline -p paladin-eval` (includes `schema_golden`); refresh with `UPDATE_EVAL_SCHEMA=1 cargo test -p paladin-eval --test schema_golden` | edit existing |
| FIXES-04, FIXES-07 | 12.2 rows, allowlist entries and crate-wide allows reconcile | gate | `./scripts/check-migration-allowlist.sh` (offline); `make check-semver` in CI | edit existing |

### Sampling Rate
- **Per task commit:** the crate-scoped quick command for the touched crate.
- **Per wave merge:** the facade full-binary command, `cargo test --offline -p paladin-storage --lib`, `cargo test --offline -p paladin-eval`, `./scripts/check-migration-allowlist.sh`, `make api-surface`, `cargo clippy -- -D warnings`, `cargo fmt --check`.
- **Phase gate:** full suite green, then the 20-run loop and the stress variant on the **final** tree, `make security`, Postgres clauses on a live server (CI or local), before `/gsd-verify-work`.

### Wave 0 Gaps
- [ ] New contract clauses and three wrappers in `crates/paladin-storage/src/run/contract_tests.rs` plus `in_memory.rs`, `sqlite.rs`, `postgres.rs` test modules (covers FIXES-07)
- [ ] Mutating-call-counting, two-mode fault repository and a zero-delay requeue queue double in `worker_tests.rs` (covers FIXES-07)
- [ ] Yield-shim doubles and a settle `Notify` on `RecordingTreasurer` in `submission.rs` tests (covers FIXES-08)
- [ ] Gated node plus `entered`/`release` semaphores in `cancel_tests.rs` (covers FIXES-10)
- [ ] Clock-injection ledger wrapper for the deterministic C1 reproduction (covers FIXES-11, diagnostic only)
- [ ] Refusal tests in `tests/config_example_roundtrip.rs` using a non-panicking load (covers FIXES-12)
- [ ] Optional: a stress script (kept in the evidence file, not committed as tooling) for the cancel tests

## Security Domain

`security_enforcement` is not set to `false` in `.planning/config.json`, so the section applies.

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | no auth change |
| V3 Session Management | no | — |
| V4 Access Control | no | the submission tenant guard and run read scope are untouched; the new port method must not widen any read (it takes a `run_id` only, like `update_status`) |
| V5 Input Validation | **yes** | the money deserializer refuses lossy numbers at the config boundary; SQL uses `push_bind` only (no interpolation), as every existing adapter query |
| V6 Cryptography | no | none; the webhook HMAC path is not touched (the signed bytes and `enqueue_webhook_delivery` are unchanged) |
| V7 Error handling / logging | **yes** | error text is redacted then bounded before it reaches the repository (`bounded_run_error`); the new error-level log in `AdmissionSettlement::drop` names the run id only, never an admission body or a key |
| V8 Data protection | yes (light) | the refused-price message must not echo secrets (prices are not secrets); no new secret-bearing field |
| V11 Business logic | **yes** | exactly-once settlement per `(run_id, attempt)` is a money control; the fault matrix is the evidence |

### Known Threat Patterns for this stack

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Silent precision loss in a billing figure | Tampering | refuse at load (D-12); quoted strings stay byte-identical |
| Duplicate spend on redelivery after a partial terminal write | Repudiation / Elevation of spend | atomic terminal write; stale-message ack for terminal rows |
| Credential or secret text persisted in a run `error` | Information disclosure | redact then bound before the atomic write |
| SQL injection through a new statement | Tampering | `QueryBuilder::push_bind` for every value; column list is a literal |
| Stranded `Queued` run blocking a thread (availability) | Denial of service | spawned persist-and-enqueue |
| Log injection via error text | Tampering | already bounded and redacted; log run id only |

The manual credential-handling review in `.github/instructions/security.instructions.md` applies to touched code: confirm no new log line interpolates a webhook secret or API key (the submission and worker paths do not carry one) and that no `Debug` of a config type carrying a secret is added.

## Sources

### Primary (HIGH confidence) — read in the live tree
- `src/application/services/run/worker.rs` (claim `:1217-1251`; graph terminal `:1501-1546`; agent `:1632-2137`)
- `src/application/services/run/submission.rs` (`:191-266`, `:410-499`, `:504-758`, tests `:1767-1990`)
- `src/application/services/run/worker_tests.rs`, `cancel_tests.rs`, `cancel.rs`
- `crates/paladin-ports/src/output/run_repository_port.rs`; `crates/paladin-storage/src/run/{in_memory,sqlite,postgres,contract_tests}.rs`; `run_queue/in_memory.rs`
- `crates/paladin-battalion/src/engine/{graph.rs,superstep.rs,cache_key.rs}`; `crates/paladin-storage/src/{redis_fence.rs,node_cache/redis.rs}`
- `src/config/{treasurer.rs,settings.rs}`, `tests/config_example_roundtrip.rs`, `config.example.yml`
- `src/application/cli/commands/treasury.rs`, `crates/paladin-storage/src/treasury/sqlite.rs`
- `crates/paladin-eval/src/{scenario,assertion}.rs`, `tests/schema_golden.rs`, `docs/schemas/eval-scenario.schema.json`
- `MIGRATION.md` section 12, `.cargo/semver-checks-allowlist.toml`, `scripts/check-migration-allowlist.sh`, `scripts/check-semver.sh`
- `.planning/decisions/0058-rate-pacing-cadence.md`, the seven folded todos, `57-REVIEW.md`, `PITFALLS.md` Pitfall 11, `55-CORRECTNESS-EVIDENCE.md`, `55-03-SUMMARY.md`, `58-CI-EVIDENCE.md`
- Registry source (the exact versions in `Cargo.lock`): `config-0.15.23` (`de.rs`, `error.rs`, `value.rs`, `file/format/yaml.rs`), `yaml-rust2-0.11.0` (`yaml.rs:682-710`), `tokio-1.53.3` (`runtime/task/join.rs:18`, `task/spawn.rs:101-103`)
- Local measurements: facade lib test binary runs, stress harness, Python SQL-sequence replay (scratch only)

### Secondary (MEDIUM confidence)
- [CITED: github.com/obi1kenobi/cargo-semver-checks `src/lints/trait_method_added.ron`] lint `trait_method_added`, required update major, excludes methods with a default body
- [CITED: github.com/obi1kenobi/cargo-semver-checks README] `[package.metadata.cargo-semver-checks.lints]`, levels `deny`/`warn`/`allow`, per-package or workspace-level

### Tertiary (LOW confidence)
- None used for a recommendation. The treasury candidates in R2 are labelled candidates.

**Tools not used and why:** the `research-plan` / `research-store` seams and Context7 were not used because every library fact needed here was readable from the exact registry source the build uses, and the two external tool facts came from the cargo-semver-checks repository. No package was added, so `package-legitimacy` was not run.

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — nothing new; versions read from `Cargo.lock` and registry source
- Architecture / write enumeration: HIGH — every line read; the one semantic claim (a failed commit write re-executes) is backed by an existing test (`worker.rs:3382`) and the `Running` arm
- Pitfalls: HIGH for the worker, submission, debounce and numeric-rule pitfalls; MEDIUM for facade semver behaviour (A2)
- Treasury flake root cause: LOW — not established; candidates only
- Cancel-test race: HIGH — reproduced

**Research date:** 2026-12-04
**Valid until:** 2026-12-18 (the worker, submission and storage files are touched by Phases 60, 62 and 63; re-read line numbers before planning if any of them merges first)
