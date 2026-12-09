# Phase 61: Durable-Runtime Correctness - Pattern Map

**Mapped:** 2026-12-04
**Files analyzed:** 27 new/modified (production, test, doc and register files)
**Analogs found:** 25 / 27 (2 partial: the two-mode fault repository and the poll-N-then-drop harness extend existing doubles)

All line numbers were read at the live tree. Phases 60, 62 and 63 touch the same files, so re-read ranges before editing.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `crates/paladin-ports/src/output/run_repository_port.rs` (new required method `transition_with_outcome`, doctest impl `InMemoryRuns` at :215) | port | CRUD / CAS | same file `update_status` :355 + `record_outcome` :365 | exact |
| `crates/paladin-storage/src/run/in_memory.rs` | adapter | CRUD / CAS under write lock | same file `update_status` :100, `record_outcome` :134 | exact |
| `crates/paladin-storage/src/run/sqlite.rs` | adapter | CRUD / single-statement CAS | same file `update_status` :469 + `record_outcome` :516 | exact |
| `crates/paladin-storage/src/run/postgres.rs` | adapter | CRUD / single-statement CAS | same file `update_status` :496, `record_outcome` :547 | exact |
| `crates/paladin-storage/src/run/contract_tests.rs` (new clauses, written FIRST) | test (contract) | CRUD | `record_outcome_before_status_flip_is_accepted` :734 | exact |
| `src/application/services/run/worker.rs` (5 write-pair sites) | service | event-driven / request-response | the five existing pairs themselves (:1517-1528, :1814-1836, :1994-2012, :2099-2116) | exact |
| `src/application/services/run/worker_tests.rs` (rewrite order-pinning tests; two-mode fault matrix) | test | event-driven | `FailingWriteRepository` :1419, `AckNackQueue` :1511 | role-match |
| `src/application/services/run/submission.rs` (spawned persist task; slim `AdmissionSettlement`) | service | request-response | `AdmissionSettlement` :191-266, `admit_and_persist` :463-499 | exact |
| `src/application/services/run/submission.rs` tests (drop-at-every-poll) | test | event-driven | `ParkingRepository` :1761 + `RecordingTreasurer` | partial |
| `src/application/services/treasurer/mod.rs` (residual paragraph :20-28) | doc | n/a | self | exact |
| `src/config/treasurer.rs` (shared money deserializer, 7 fields) | utility / config | transform | `PriceRowConfig` :665, `AllowanceEntryConfig` :416 | role-match |
| `tests/config_example_roundtrip.rs` (19-digit refusal test) | test | request-response | `unquoted_credible_prices_keep_their_decimal_value` :719 | exact |
| `config.example.yml` (comments :287-289, :317) | config | n/a | self | exact |
| `crates/paladin-eval/src/scenario.rs` (`RunStatusValue::Cancelled`) | model | transform | `RunStatusValue` :578 | exact |
| `crates/paladin-eval/src/assertion.rs` (`run_status_matches` arm) | utility | transform | `run_status_matches` :422 | exact |
| `docs/schemas/eval-scenario.schema.json`, `docs/src/user-guides/eval-harness.md:77`, `crates/paladin-eval/CHANGELOG.md` | golden / doc | n/a | refresh via `UPDATE_EVAL_SCHEMA=1` | exact |
| `MIGRATION.md` (12.1 behavioural rows from M-B-56; two 12.2 `Y` rows) | register | n/a | existing `paladin-ports` rows around :312 | exact |
| `.cargo/semver-checks-allowlist.toml` (two `[[entry]]`) | config | n/a | schema comment :27-32 | exact |
| `crates/paladin-ports/Cargo.toml`, `crates/paladin-eval/Cargo.toml` (crate-wide lint allow) | config | n/a | precedent text at MIGRATION.md:995 | role-match |
| `src/application/services/run/cancel_tests.rs` (gated node) | test | event-driven | `SlowNode` :78-92 | exact |
| `src/application/cli/commands/treasury.rs` tests | test | request-response | `treasury_spend_prints_one_row_per_currency` :466 | exact |
| `.planning/decisions/0058-rate-pacing-cadence.md` (note in (g)) | ADR | n/a | its own 2026-11-04 amendment (~line 266) | exact |
| `crates/paladin-storage/src/redis_fence.rs:63-67`, `node_cache/redis.rs:28-36` | doc comments only | n/a | self | exact |
| paladin-web fakes (`run_controller.rs:1646`, `thread_controller.rs:2471`) | test double | CRUD | each file's existing `update_status`/`record_outcome` stubs | exact |
| webhook test doubles (`webhook/tests.rs:128,208,286`), `cancel.rs:246`, `paladin-ports` tests (:536, :679) | test double | CRUD | existing stubs in each | exact |
| `worker_tests.rs` `OrderRecordingRepository` :411 | test double | CRUD | delegating wrapper | exact |
| `submission.rs` `ParkingRepository` :1761 | test double | CRUD | delegating wrapper | exact |

## Pattern Assignments

### `crates/paladin-ports/src/output/run_repository_port.rs` (port, CAS)

**Analog:** same file, `update_status` and `record_outcome` (lines 346-369). The new method is declared REQUIRED (no body) per research R3, so each implementor, including delegating test wrappers, is forced to forward it.

**Declaration shape to copy** (lines 346-369):
```rust
    /// Compare-and-set status transition (D-04): sets `started_at` on
    /// entering `Running`, `finished_at` on a terminal `to`.
    ///
    /// # Errors
    ///
    /// Returns [`RunRepositoryError::IllegalTransition`] when the row's
    /// current status is not `from` (zero rows affected) or when `from` ->
    /// `to` is not a legal edge, and [`RunRepositoryError::NotFound`] when
    /// `run_id` does not exist.
    async fn update_status(
        &self,
        run_id: &RunId,
        from: RunStatus,
        to: RunStatus,
        at: DateTime<Utc>,
    ) -> Result<(), RunRepositoryError>;
```
New method (name is discretionary) takes the same four args plus `outcome: RunOutcomeRecord` (struct at :110-122, fields `error`, `output`, `final_waypoint_id`, `halt_reason`). Rustdoc must state that rows written by v0.11.x as `Completed`/`Failed` with no outcome are unrecoverable (D-05). Add a rustdoc note on `record_outcome` that terminal transitions use the atomic method (do not `#[deprecated]`). The `InMemoryRuns` doctest impl at :215 and the two test impls at :536/:679 need the new method.

**Precedent for non-breaking default (NOT chosen, for reference):** `insert_with_latest` at :503 documents "adding this method does not break any pre-existing implementor (X-10.4)".

---

### `crates/paladin-storage/src/run/sqlite.rs` and `postgres.rs` (adapter, single-statement CAS)

**Analog:** `sqlite.rs` `update_status` (469-514) merged with `record_outcome` (516-551). Postgres mirrors it at :496 / :547 (placeholders are `$n` via `QueryBuilder<Postgres>`; copy that file's own idiom).

**Legality first, then one builder with the CAS in the WHERE** (sqlite.rs 476-514):
```rust
        RunStatus::try_transition(from, to)
            .map_err(|_| RunRepositoryError::IllegalTransition { from, to })?;

        let mut builder: QueryBuilder<Sqlite> = QueryBuilder::new("UPDATE runs SET status = ");
        builder.push_bind(to.as_str().to_string());
        if to == RunStatus::Running {
            builder.push(", started_at = ");
            builder.push_bind(at);
        }
        if to.is_terminal() {
            builder.push(", finished_at = ");
            builder.push_bind(at);
        }
        builder.push(" WHERE run_id = ");
        builder.push_bind(run_id.as_str().to_string());
        builder.push(" AND status = ");
        builder.push_bind(from.as_str().to_string());

        let result = builder.build().execute(&self.pool).await
            .map_err(|e| self.wrap_error(e))?;

        if result.rows_affected() == 0 {
            return match self.current_status(run_id).await? {
                None => Err(RunRepositoryError::NotFound { run_id: run_id.clone() }),
                Some(_) => Err(RunRepositoryError::IllegalTransition { from, to }),
            };
        }
        Ok(())
```
**Outcome column encoding to fold into the same `SET`** (sqlite.rs 521-541): `output` is `serde_json::to_string` mapped to `RunRepositoryError::Serialization { message }`; `halt_reason` goes through `halt_reason_to_sql(outcome.halt_reason.as_ref())?`; columns are `error`, `output`, `final_waypoint_id`, `halt_reason`. Add them as `, error = ` / `push_bind` pairs on the same builder. Keep `push_bind` for every value (no interpolation).

---

### `crates/paladin-storage/src/run/in_memory.rs` (adapter, CAS under write lock)

**Analog:** same file, `update_status` (100-132) and `record_outcome` (134-150). Do both mutations inside one `self.runs.write().await` critical section.

```rust
        let mut runs = self.runs.write().await;
        let run = runs.get_mut(run_id)
            .ok_or_else(|| RunRepositoryError::NotFound { run_id: run_id.clone() })?;
        if run.status != from {
            return Err(RunRepositoryError::IllegalTransition { from: run.status, to });
        }
        let new_status = RunStatus::try_transition(from, to)
            .map_err(|_| RunRepositoryError::IllegalTransition { from, to })?;
        run.status = new_status;
        if new_status == RunStatus::Running { run.started_at = Some(at); }
        if new_status.is_terminal() { run.finished_at = Some(at); }
        // then, same lock:
        run.error = outcome.error;
        run.output = outcome.output;
        run.final_waypoint_id = outcome.final_waypoint_id;
        run.halt_reason = outcome.halt_reason;
        Ok(())
```
Check the CAS and legality BEFORE assigning any outcome field so a mismatch leaves outcome untouched (the contract clause pins this).

---

### `crates/paladin-storage/src/run/contract_tests.rs` (contract clauses, written first per D-03)

**Analog:** `record_outcome_before_status_flip_is_accepted` (734-790). Clause shape: `pub async fn <name>(port: &dyn RunRepositoryPort)`, uses `insert_running_run(port, "<unique-id>")`, `sample_exhausted_reason()`, `contract_timestamp()`, `.unwrap()` on port calls.

```rust
pub async fn record_outcome_before_status_flip_is_accepted(port: &dyn RunRepositoryPort) {
    let reason = sample_exhausted_reason();
    let run = insert_running_run(port, "contract-run-outcome-before-flip").await;
    port.record_outcome(&run.run_id, RunOutcomeRecord {
        final_waypoint_id: Some("wp-halted".to_string()),
        halt_reason: Some(reason.clone()),
        ..Default::default()
    }).await.unwrap();
    let mid = port.get(&run.run_id).await.unwrap().unwrap();
    assert_eq!(mid.status, RunStatus::Running);
    ...
```
This clause keeps passing (`record_outcome` stays). New clauses to add (research R3): success sets status/timestamps/all four outcome fields in one `get` for Completed, Failed, Halted, Cancelled, AwaitingInput; CAS mismatch returns `IllegalTransition` and leaves every outcome field untouched; illegal edge; unknown run is `NotFound`; terminal absorbs and does not overwrite the first outcome; plus a legacy all-`None` terminal row reads back (D-05).

**Wrapper wiring, three per clause** (postgres.rs 1067-1073; sqlite.rs ~962 and in_memory.rs ~613 are the same shape):
```rust
    #[tokio::test]
    async fn record_outcome_before_status_flip_is_accepted() {
        let Some(store) = store_or_skip().await else { return };
        contract_tests::record_outcome_before_status_flip_is_accepted(&store).await;
    }
```
Postgres wrappers skip silently when the server is unreachable (default `localhost:5433`, `STORAGE_POSTGRES_TEST_URL`); a green local run proves nothing for Postgres.

---

### `src/application/services/run/worker.rs` (service, terminal-write migration)

**Analog:** the five existing sites; each becomes a single call to the new method. Redaction must stay above it.

**Graph transition with the IN-8 comment to rewrite** (1506-1528):
```rust
                let halt_reason = record.halt_reason.clone();
                if matches!(to, RunStatus::Halted | RunStatus::Cancelled) {
                    self.repository.record_outcome(&run.run_id, record).await?;
                    self.repository
                        .update_status(&run.run_id, RunStatus::Running, to, chrono::Utc::now())
                        .await?;
                } else {
                    self.repository
                        .update_status(&run.run_id, RunStatus::Running, to, chrono::Utc::now())
                        .await?;
                    self.repository.record_outcome(&run.run_id, record).await?;
                }
                self.queue.ack(&leased.token).await?;
```
Collapse both arms into one call; rewrite the 1506-1516 comment (G14/PLAT-09 now holds by atomicity; IN-8 window gone).

**Agent completion** (1814-1836): the inner `async { update_status(Running->Completed); record_outcome(RunOutcomeRecord { error: None, output: Some(Value::String(result.output)), final_waypoint_id: None, halt_reason: None }) }` wrapped in `let written: Result<(), RunRepositoryError>`; the `match written { Ok => ack ..., Err => nack(1s) }` structure around it (:1837, nack at ~1862) is kept.

**`persist_agent_halt`** (1994-2013): outcome-first pair, then `self.queue.ack(&leased.token).await?; on_committed(); self.enqueue_webhook_delivery(...)`. Note it propagates the error with `?` (no nack), unlike completion/failure; keep that behaviour.

**`persist_failure`** (2097-2116): the redact-then-bound line stays above the call (security review item):
```rust
        let error_text = bounded_run_error(&error_text);
        let now = chrono::Utc::now();
        let record_result: Result<(), RunRepositoryError> = async {
            self.repository.update_status(&run.run_id, RunStatus::Running, RunStatus::Failed, now).await?;
            self.repository.record_outcome(&run.run_id, RunOutcomeRecord {
                error: Some(error_text.clone()), output: None,
                final_waypoint_id: None, halt_reason: None,
            }).await?;
            Ok(())
        }.await;
```
Keep as is: the claim arms in `run_once` (:1217-1251: `update_status(Queued->Running)`, `update_status(AwaitingInput->Running)`, `bump_attempt`, stale-terminal ack), `clear_pending_responses` (:1437-1439), and `LeaveRunningAndRequeue` (:1543-1545). The claim writes legitimately stay on `update_status`.

---

### `src/application/services/run/worker_tests.rs` (test, two-mode fault matrix)

**Analog:** `FailingWriteRepository` (1419-1507) and `AckNackQueue` (1511). Delegating wrapper over `InMemoryRunRepository`; one fixed `injected()` error.

```rust
enum FailAt { StatusTo(RunStatus), Outcome }
struct FailingWriteRepository { inner: InMemoryRunRepository, fail_at: FailAt }
impl FailingWriteRepository {
    fn injected() -> RunRepositoryError {
        RunRepositoryError::Backend { source: "injected write failure".into() }
    }
}
// each trait method: `self.inner.<method>(...).await`, with one guarded early `return Err(Self::injected())`
```
Extend (research Pattern 4): a counter over every mutating call (`update_status`, `record_outcome`, new method, `bump_attempt`, `clear_pending_responses`), a `Mode { BeforeApply, AfterApply }`, and a dry run to measure K then loop `N in 1..=K` for both modes. `AfterApply` calls `self.inner.<method>` first, then returns `Err(injected())`. Because the new method is required, `FailAt::StatusTo/Outcome` tests (:1616-1700, :3481) and `OrderRecordingRepository` tests (:392-580, `halting_transition_records_the_outcome_before_the_status_flip`) must be rewritten in the same task as the call-site migration. Use a zero-delay requeue queue (`InMemoryRunQueue` uses `std::time::Instant`, so paused time does not help); no fixed sleeps (Phase 55 D-09).

---

### `src/application/services/run/submission.rs` (service, spawned settlement)

**Analog:** `AdmissionSettlement` (191-266) and `admit_and_persist` (463-499).

**Current guard to slim** (237-265): `Drop` reads the row and picks confirm/abandon. New `Drop` per D-07: no `repository` field, no read; give the admission back and `log::error!` naming the run id only.
```rust
impl Drop for AdmissionSettlement {
    fn drop(&mut self) {
        let Some(admission) = self.admission.take() else { return };
        let Ok(handle) = tokio::runtime::Handle::try_current() else {
            log::error!("the allowance admission for run {} could not be settled: no runtime", self.run_id);
            return;
        };
        ...
        handle.spawn(async move { /* now: treasurer.abandon(&admission).await */ });
    }
}
```
**Settle** (226-234) stays: `async fn settle(mut self, persisted: bool)` with `self.admission.take()` then `confirm`/`abandon`.

**Where the spawn goes** (493-498):
```rust
        let persisted = self.persist_and_enqueue(run, use_latest).await;
        if let Some(settlement) = settlement {
            settlement.settle(persisted.is_ok()).await;
        }
        persisted
```
`persist_and_enqueue` (410-438) takes `&mut Run` and mutates `run.assistant.version` after `insert_with_latest`, so the spawned task needs an owned `Run` (and cloned `Arc` repository/queue) and must hand the resolved `Run` back through the `JoinHandle`. Spawn unconditionally (not only with a Treasurer), guard with `Handle::try_current()` and fall back to inline, map `JoinError` to `RunSubmissionError::Backend` (never unwrap). Error mapping helpers to reuse: `map_repository_error`, `map_queue_error`, `map_admission_error`. Update the doc at 440-448 and the `AdmissionSettlement` doc at 191-200, plus `treasurer/mod.rs:20-28` (D-08).

**Tests analog:** `ParkingRepository` (1761-1809), a delegating wrapper whose `insert` does `self.entered.notify_one(); std::future::pending::<()>().await;`. The two existing tests `a_submission_dropped_before_its_row_is_written_gives_the_notice_back` / `..._after_its_row_is_written_confirms_the_notice` (~1925-1990) invert under D-06 and must be rewritten. Do not copy `counts_settle_to` (:1893, 10 ms polling); give `RecordingTreasurer` a `Notify` fired on `confirm`/`abandon`. Pattern for the harness is in research "Drop-at-every-poll loop".

---

### `src/config/treasurer.rs` (utility, `deserialize_with` money visitor)

**Analog:** the fields themselves; keep types `String` / `Option<String>` (no public type change, no newtype). Fields to annotate: `PriceRowConfig` :665-679 and `AllowanceEntryConfig` :416-429.

**Current field shape** (665-678):
```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PriceRowConfig {
    pub prompt: String,
    pub completion: String,
    #[serde(default)]
    pub cache_read: Option<String>,
    ...
}
```
Apply `#[serde(deserialize_with = "...")]` on `prompt`, `completion`, `amount`; `#[serde(default, deserialize_with = "...")]` on the `Option` fields (`cache_read`, `cache_write`, `reasoning`, `lifetime`). The visitor goes through `deserializer.deserialize_any` (Pitfall 9: `deserialize_string` cannot see the number). Rule from research R5: `visit_str` byte-identical; `visit_i64/u64` exact `to_string()`; `visit_f64` refuses when `format!("{v:e}")` mantissa has more than 15 digits, else `v.to_string()`; refusal text tells the operator to quote the value. Avoid `unwrap()`/`expect()` (CLAUDE.md); the research sketch's `unwrap_or` on `Option<&str>` is fine.

**Test analog** (`tests/config_example_roundtrip.rs` 718-741): `probe_config(...)`, `load_probe_row(...)`, `normalise_decimal`. `load_probe_row` panics through `load_to_json`, so the new refusal test calls `Settings::load_from_file` directly and asserts the `Err` text. Keep `quoted_money_strings_arrive_byte_identical` and the above passing.

---

### `crates/paladin-eval/src/scenario.rs` and `assertion.rs` (model, enum variant)

**Analog:** `RunStatusValue` (scenario.rs 563-587) and `run_status_matches` (assertion.rs 420-433).

```rust
// scenario.rs 576-587: add `Cancelled` and rewrite the rustdoc (lines 563-575 explain the gap)
#[derive(Debug, Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RunStatusValue { Completed, Failed, Halted, AwaitingInput }

// assertion.rs 422-432: add `(RunFinishStatus::Cancelled, RunStatusValue::Cancelled)`; rewrite the :420-421 doc
fn run_status_matches(actual: &RunFinishStatus, expected: RunStatusValue) -> bool {
    matches!((actual, expected),
        (RunFinishStatus::Completed, RunStatusValue::Completed)
        | (RunFinishStatus::Failed, RunStatusValue::Failed)
        | (RunFinishStatus::Halted, RunStatusValue::Halted)
        | (RunFinishStatus::AwaitingInput, RunStatusValue::AwaitingInput))
}
```
Refresh the golden with `UPDATE_EVAL_SCHEMA=1 cargo test -p paladin-eval --test schema_golden`. The eval runner has no cancel seam (research Open Question 6), so cover the criterion at assertion level (YAML `run_status: cancelled` deserializes; `evaluate` passes on `RunFinished { status: Cancelled }`, fails on `Completed`).

---

### Break register: `MIGRATION.md`, `.cargo/semver-checks-allowlist.toml`, crate `Cargo.toml` lint allows

**Analog:** the `paladin-ports` rows near MIGRATION.md:312 (`| \`paladin-ports\` | \`ForkRun\` | ... | Y — ... | TENANT-01, TENANT-02 |`). Register header is `| Crate | Type / Trait | Change | Mitigation | Deliberate-breaking? | Req |`; `scripts/check-migration-allowlist.sh` reads only section 12.2. Next free 12.1 behavioural id is M-B-56.

**Allowlist entry shape** (file is empty; schema in lines 27-32), two entries:
```toml
[[entry]]
crate = "paladin-ports"
lint = "trait_method_added"
migration_row = "paladin-ports | `RunRepositoryPort`"
requirement_id = "FIXES-07"
justification = "..."

[[entry]]
crate = "paladin-eval"
lint = "enum_variant_added"
migration_row = "paladin-eval | `RunStatusValue`"
requirement_id = "FIXES-04"
justification = "..."
```
Each also needs, in the same commit, the crate-wide `[package.metadata.cargo-semver-checks.lints]` allow in `crates/paladin-ports/Cargo.toml` (`trait_method_added = "allow"`) and `crates/paladin-eval/Cargo.toml` (`enum_variant_added = "allow"`); state in the justification that the allow is crate-wide and is retired when the baseline re-pins. Verify with `./scripts/check-migration-allowlist.sh` (offline). `cargo-semver-checks` is not installed locally; CI is the gate.

---

### `src/application/services/run/cancel_tests.rs` (test, gated node)

**Analog:** `SlowNode` (75-92) and `build_slow_chain_graph` (97-):
```rust
struct SlowNode { delay: Duration }
#[async_trait]
impl StateNode for SlowNode {
    async fn run(&self, _state: &Battlefield, _ctx: &NodeContext) -> Result<Directive, StateNodeError> {
        tokio::time::sleep(self.delay).await;
        Ok(StateDelta::new().into())
    }
}
```
Add a gated variant (research sketch): first dispatch adds a permit to `entered` then awaits a level-triggered `release` (`tokio::sync::Semaphore`, not a bare `Notify::notify_waiters`), then still sleeps `delay`. Tests: `local_cancel_signals_token` (~312) and `cross_instance_cancel_probe` (~178) await `entered`, call `cancel()`, then `release`. The per-node `delay` must stay larger than the probe's 50 ms debounce (comment this invariant). The factory is a sync `Fn(CancellationToken) -> WarEngine`, so the gate lives in the node it builds. `same_instance_cancel_streams_done_cancelled` and `cross_instance_cancel_streams_done_cancelled` share the exposure but are out of FIXES-10 scope.

---

### `src/application/cli/commands/treasury.rs` (test, flake fix)

**Analog:** `treasury_spend_prints_one_row_per_currency` (466-501); sibling `treasury_spend_tracer_reads_settlements_from_sqlite_ledger` (~340-395) has the same shape. Fix is test-only: after the last `settle`, read `ledger.store.store_now()` once and set `args.until = Some(store_now + Duration::seconds(1))`; add `{rendered}` messages to the `contains("USD")`/`contains("EUR")` asserts and `assert_eq!(outcome, SettleOutcome::Settled)` on each settle. Do not change the ledger's contract-pinned half-open `<`. Root cause is not established (research R2); record "eliminated, not proven".

---

### ADR-0058 note and doc-only Rust comments (FIXES-09)

**Analog:** the existing amendment at `.planning/decisions/0058-rate-pacing-cadence.md` ~line 266 ("Amended <date> (Phase <n>, <finding>)"). Add the note in group (g) using the wording points in research R1. Edit comment lines only in `crates/paladin-storage/src/redis_fence.rs:63-67` and `node_cache/redis.rs:28-36`; the diff check is in the research Validation table.

## Shared Patterns

### CAS plus legality-first ordering
**Source:** `sqlite.rs` 476-514 and `in_memory.rs` 107-131
**Apply to:** the new method in all three adapters. Check legality with `RunStatus::try_transition` before the write; a zero-row result is disambiguated into `NotFound` vs `IllegalTransition` via `current_status`.

### Redact, then bound, before any repository write
**Source:** `worker.rs` 2097 (`bounded_run_error`)
**Apply to:** `persist_failure` and any new path persisting `error` text (security.instructions.md: redact before truncate).

### Delegating test doubles forward every method
**Source:** `FailingWriteRepository` (worker_tests.rs 1419-1507), `ParkingRepository` (submission.rs 1761-1809)
**Apply to:** every `impl RunRepositoryPort for` in the 14-implementor census (research R3); a required method makes the compiler enforce the forward and the fault counter.

### Contract clause + three wrappers
**Source:** `contract_tests.rs` 734 and `postgres.rs` 1067-1073
**Apply to:** every new storage clause (in-memory, SQLite, Postgres wrapper).

### Gates, never sleeps
**Source:** Phase 55 D-09; `ParkingRepository`'s `entered: Arc<Notify>`
**Apply to:** all new tests (fault matrix, drop harness, cancel gates, treasury).

### Three-artifact deliberate break
**Source:** MIGRATION.md 12.2 row + allowlist `[[entry]]` + crate-wide Cargo.toml allow
**Apply to:** FIXES-07 (`paladin-ports`) and FIXES-04 (`paladin-eval`), same commit as the code.

### Error handling
`RunRepositoryError::{NotFound, IllegalTransition, Serialization, Backend}`, `RunSubmissionError::Backend`; no `unwrap()`/`expect()`/`panic!` in library code, so map `JoinError` and serde errors to these.

## No Analog Found

| File | Role | Data Flow | Reason |
|------|------|-----------|--------|
| Two-mode (BeforeApply/AfterApply) counting fault repository | test double | event-driven | Only `FailingWriteRepository` exists (BeforeApply, fixed target); extend it |
| Yield-shim doubles + poll-N-then-drop loop | test harness | event-driven | No existing harness polls a future N times then drops; `tokio-test` 0.4 and `futures` 0.3 are already dev-deps |
| Clock-injection ledger wrapper (diagnostic C1 reproduction) | test double | request-response | No existing `store_now` override |

Use RESEARCH.md (Patterns 3 and 4, Code Examples) for these.

## Metadata

**Analog search scope:** `crates/paladin-ports`, `crates/paladin-storage/src/run`, `crates/paladin-eval/src`, `src/application/services/run`, `src/application/cli/commands`, `src/config`, `tests/`, `MIGRATION.md`, `.cargo/`
**Files scanned:** about 20 read or grepped (plus RESEARCH.md line references)
**Pattern extraction date:** 2026-12-04
