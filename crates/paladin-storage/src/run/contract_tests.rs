//! Shared `RunRepositoryPort` contract suite (D-04, D-17, D-18).
//!
//! One generic async function per contract clause, each taking `&dyn
//! RunRepositoryPort` (or, for the concurrency stress test, `Arc<dyn
//! RunRepositoryPort>`) and asserting inside. Every backend
//! (`InMemoryRunRepository`, `SqliteRunRepository`, `PostgresRunRepository`)
//! invokes these unchanged from its own `#[tokio::test]`s, so "identical
//! suite across backends" is enforced by construction rather than by
//! convention, mirroring `crate::waypoint::contract_tests`'s house pattern
//! (D-09 precedent). Named per-clause (not a declarative macro) so a failure
//! names the violated contract clause rather than a line number.

use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};

use paladin_core::platform::container::allowance::{
    AllowanceLimitKind, AllowanceRefusal, AllowanceScopeKind, HaltReason,
};
use paladin_core::platform::container::assistant::AssistantId;
use paladin_core::platform::container::cost::{Cost, CurrencyCode};
use paladin_core::platform::container::parley::{ParleyId, ParleyKind, ParleyResponse};
use paladin_core::platform::container::principal::{RunAttribution, RunReadScope, TenantId};
use paladin_core::platform::container::run::{
    AssistantRef, ForkSpec, Run, RunEventKind, RunId, RunStatus, WebhookSpec,
};
use paladin_core::platform::container::waypoint::ThreadId;
use paladin_ports::output::assistant_repository_port::AssistantRepositoryPort;
use paladin_ports::output::run_repository_port::{
    RunOutcomeRecord, RunPage, RunQuery, RunRepositoryError, RunRepositoryPort,
};

use crate::assistant::contract_tests::sample_new_version as sample_assistant_new_version;
use crate::run::storage_timestamp;

/// The current instant, truncated to the narrowest resolution any supported
/// backend persists (microseconds, via `storage_timestamp`).
///
/// Every fixture and `at` value in this suite is stamped through this
/// function rather than reading the system clock directly, which typically
/// yields nanosecond-precision sub-second digits that a value written
/// through `PostgresRunRepository` cannot round-trip exactly (`TIMESTAMPTZ`
/// holds microseconds). If a clause built its fixture from an unnormalised
/// clock read instead, the only way to make its `assert_eq!` pass on
/// Postgres would be to weaken that assertion into a tolerance-based
/// comparison, which would stop proving the field round-trips at all.
/// Stamping fixtures at the storage resolution instead keeps every
/// `assert_eq!` in this file exact, on every backend, including the ones
/// (SQLite, in-memory) that would have preserved the finer resolution just
/// fine on their own.
pub fn contract_timestamp() -> DateTime<Utc> {
    storage_timestamp(Utc::now())
}

/// Build a `Run` fixture for `thread`/`assistant_id`, stamped with the given
/// `submitted_at`. Every contract function should build fixtures through
/// this function so all backends exercise identical inputs.
pub fn sample_run(thread: &ThreadId, assistant_id: &str, submitted_at: DateTime<Utc>) -> Run {
    let mut run = Run::new(
        RunId::new_v7(),
        thread.clone(),
        AssistantRef {
            assistant_id: assistant_id.to_string(),
            version: 1,
        },
        serde_json::json!({ "key": "value" }),
    );
    run.submitted_at = submitted_at;
    run
}

/// A fixture `ParleyResponse` "answering" a made-up parley, carrying the full
/// field set so round-trip tests exercise every field.
fn sample_parley_response(responded_by: &str) -> ParleyResponse {
    ParleyResponse {
        parley_id: ParleyId::new(),
        kind: ParleyKind::Choice,
        prompt: "which option?".to_string(),
        value: serde_json::json!("a"),
        responded_by: Some(responded_by.to_string()),
        responded_at: contract_timestamp(),
        defaulted: false,
    }
}

// ── Round trip (D-01) ─────────────────────────────────────────────────────

/// `insert` then `get` round-trips every `Run` field, including `input`,
/// `webhook` (with `secret`), `pending_responses` and `fork_from`.
pub async fn insert_then_get_round_trips_every_field(port: &dyn RunRepositoryPort) {
    let thread = ThreadId::new("contract-run-insert-get-round-trip").unwrap();
    let mut run = sample_run(&thread, "assistant-a", contract_timestamp())
        .with_webhook(WebhookSpec {
            url: "https://example.com/hook".to_string(),
            secret: Some("shh-secret".to_string()),
            events: vec![RunEventKind::Completed, RunEventKind::Failed],
        })
        .with_fork_from(ForkSpec {
            from_waypoint_id: "wp-parent".to_string(),
            edit: Some(serde_json::json!({ "patched": true })),
        });
    run.pending_responses = vec![sample_parley_response("responder-a")];

    port.insert(&run).await.unwrap();
    let loaded = port.get(&run.run_id).await.unwrap().unwrap();

    assert_eq!(loaded.run_id, run.run_id);
    assert_eq!(loaded.thread_id, run.thread_id);
    assert_eq!(loaded.assistant, run.assistant);
    assert_eq!(loaded.input, run.input);
    assert_eq!(loaded.status, run.status);
    assert_eq!(loaded.submitted_at, run.submitted_at);
    assert_eq!(loaded.attempt, run.attempt);
    assert_eq!(loaded.cancel_requested, run.cancel_requested);
    assert_eq!(
        loaded.webhook.as_ref().map(|w| w.url.clone()),
        run.webhook.as_ref().map(|w| w.url.clone())
    );
    assert_eq!(
        loaded.webhook.as_ref().and_then(|w| w.secret.clone()),
        run.webhook.as_ref().and_then(|w| w.secret.clone())
    );
    assert_eq!(
        loaded.webhook.as_ref().map(|w| w.events.clone()),
        run.webhook.as_ref().map(|w| w.events.clone())
    );
    assert_eq!(loaded.pending_responses, run.pending_responses);
    assert_eq!(loaded.fork_from, run.fork_from);
    assert_eq!(loaded.schema_version, run.schema_version);
}

// ── Compare-and-set status transitions (D-04) ────────────────────────────

/// `update_status(Queued, Running, t)` succeeds and sets `started_at = t`; a
/// second call claiming the row is still `Queued` fails with
/// `IllegalTransition` because the row is no longer `Queued` (the CAS check).
pub async fn update_status_queued_to_running_sets_started_at_then_stale_cas_fails(
    port: &dyn RunRepositoryPort,
) {
    let thread = ThreadId::new("contract-run-cas-queued-running").unwrap();
    let run = sample_run(&thread, "assistant-a", contract_timestamp());
    port.insert(&run).await.unwrap();

    let at = contract_timestamp();
    port.update_status(&run.run_id, RunStatus::Queued, RunStatus::Running, at)
        .await
        .unwrap();
    let loaded = port.get(&run.run_id).await.unwrap().unwrap();
    assert_eq!(loaded.status, RunStatus::Running);
    assert_eq!(loaded.started_at, Some(at));

    let err = port
        .update_status(&run.run_id, RunStatus::Queued, RunStatus::Cancelled, at)
        .await
        .unwrap_err();
    assert!(matches!(err, RunRepositoryError::IllegalTransition { .. }));
}

/// `update_status(Running, Completed, t)` sets `finished_at = t`; any
/// transition attempted out of a now-terminal status fails with
/// `IllegalTransition`.
pub async fn update_status_running_to_completed_sets_finished_at_then_terminal_is_absorbing(
    port: &dyn RunRepositoryPort,
) {
    let thread = ThreadId::new("contract-run-cas-running-completed").unwrap();
    let run = sample_run(&thread, "assistant-a", contract_timestamp());
    port.insert(&run).await.unwrap();
    let started_at = contract_timestamp();
    port.update_status(
        &run.run_id,
        RunStatus::Queued,
        RunStatus::Running,
        started_at,
    )
    .await
    .unwrap();

    let finished_at = contract_timestamp();
    port.update_status(
        &run.run_id,
        RunStatus::Running,
        RunStatus::Completed,
        finished_at,
    )
    .await
    .unwrap();
    let loaded = port.get(&run.run_id).await.unwrap().unwrap();
    assert_eq!(loaded.status, RunStatus::Completed);
    assert_eq!(loaded.finished_at, Some(finished_at));

    let err = port
        .update_status(
            &run.run_id,
            RunStatus::Completed,
            RunStatus::Running,
            finished_at,
        )
        .await
        .unwrap_err();
    assert!(matches!(err, RunRepositoryError::IllegalTransition { .. }));
}

/// A self-transition (`Running -> Running`) fails with
/// `IllegalTransition { from: Running, to: Running }`.
pub async fn update_status_self_transition_fails(port: &dyn RunRepositoryPort) {
    let thread = ThreadId::new("contract-run-cas-self-transition").unwrap();
    let run = sample_run(&thread, "assistant-a", contract_timestamp());
    port.insert(&run).await.unwrap();
    let at = contract_timestamp();
    port.update_status(&run.run_id, RunStatus::Queued, RunStatus::Running, at)
        .await
        .unwrap();

    let err = port
        .update_status(&run.run_id, RunStatus::Running, RunStatus::Running, at)
        .await
        .unwrap_err();
    match err {
        RunRepositoryError::IllegalTransition { from, to } => {
            assert_eq!(from, RunStatus::Running);
            assert_eq!(to, RunStatus::Running);
        }
        other => {
            panic!("expected IllegalTransition {{ from: Running, to: Running }}, got {other:?}")
        }
    }
}

// ── D-17 / D-18: one-active-run-per-thread ───────────────────────────────

/// A second `insert` for a thread whose latest run is `Queued`, `Running` or
/// `AwaitingInput` fails with `ThreadBusy`; after the first run reaches a
/// terminal status, a new `insert` on that thread succeeds (D-18).
pub async fn insert_rejects_second_active_run_then_succeeds_after_terminal(
    port: &dyn RunRepositoryPort,
) {
    for active in [
        RunStatus::Queued,
        RunStatus::Running,
        RunStatus::AwaitingInput,
    ] {
        let thread =
            ThreadId::new(format!("contract-run-thread-busy-{}", active.as_str())).unwrap();
        let first = sample_run(&thread, "assistant-a", contract_timestamp());
        port.insert(&first).await.unwrap();

        // Drive the first run to `active`'s status (Queued needs no
        // transition at all).
        match active {
            RunStatus::Queued => {}
            RunStatus::Running => {
                port.update_status(
                    &first.run_id,
                    RunStatus::Queued,
                    RunStatus::Running,
                    contract_timestamp(),
                )
                .await
                .unwrap();
            }
            RunStatus::AwaitingInput => {
                port.update_status(
                    &first.run_id,
                    RunStatus::Queued,
                    RunStatus::Running,
                    contract_timestamp(),
                )
                .await
                .unwrap();
                port.update_status(
                    &first.run_id,
                    RunStatus::Running,
                    RunStatus::AwaitingInput,
                    contract_timestamp(),
                )
                .await
                .unwrap();
            }
            _ => unreachable!("only active statuses are iterated"),
        }

        let second = sample_run(&thread, "assistant-a", contract_timestamp());
        let err = port.insert(&second).await.unwrap_err();
        assert!(
            matches!(err, RunRepositoryError::ThreadBusy { .. }),
            "expected ThreadBusy while the thread's active run is {active:?}, got {err:?}"
        );

        // Retire the first run to a terminal status (every active status has
        // a legal edge to `Cancelled`, per `RunStatus::try_transition`),
        // then confirm the thread is no longer busy.
        port.update_status(
            &first.run_id,
            active,
            RunStatus::Cancelled,
            contract_timestamp(),
        )
        .await
        .unwrap();

        let third = sample_run(&thread, "assistant-a", contract_timestamp());
        port.insert(&third).await.unwrap();
    }
}

// ── Listing and pagination ────────────────────────────────────────────────

/// `list(RunQuery { limit: 2, .. })` over five runs with two sharing a
/// `submitted_at` returns pages ordered by `(submitted_at DESC, run_id
/// DESC)` with no overlap and no gap across three pages, and `next_cursor`
/// is `None` exactly when the page ends on the last row.
pub async fn list_paginates_by_submitted_at_and_run_id_with_no_overlap_or_gap(
    port: &dyn RunRepositoryPort,
) {
    // Five DISTINCT threads (D-17/D-18 forbid five active runs on one
    // thread), scoped to this test via a unique `assistant_id` so pagination
    // sees exactly these five rows regardless of what else the backend
    // holds.
    let assistant_id = "contract-run-list-pagination-fixture";
    let base = contract_timestamp();
    let mut inserted = Vec::new();
    for i in 0..5u32 {
        // Runs 0 and 1 deliberately share a `submitted_at` (both `base`) so
        // the `run_id` tiebreak is exercised; the rest strictly increase.
        let ts = if i <= 1 {
            base
        } else {
            base + chrono::Duration::seconds(i as i64)
        };
        let thread = ThreadId::new(format!("contract-run-list-pagination-{i}")).unwrap();
        let run = sample_run(&thread, assistant_id, ts);
        port.insert(&run).await.unwrap();
        inserted.push(run);
    }

    // Expected order: (submitted_at DESC, run_id DESC).
    let mut expected = inserted.clone();
    expected.sort_by(|a, b| {
        b.submitted_at
            .cmp(&a.submitted_at)
            .then_with(|| b.run_id.as_str().cmp(a.run_id.as_str()))
    });
    let expected_ids: Vec<RunId> = expected.iter().map(|r| r.run_id.clone()).collect();

    let mut seen = Vec::new();
    let mut cursor = None;
    for _ in 0..3 {
        let page = port
            .list(RunQuery {
                assistant_id: Some(assistant_id.to_string()),
                limit: 2,
                cursor: cursor.clone(),
                ..Default::default()
            })
            .await
            .unwrap();
        for item in &page.items {
            assert!(
                !seen.contains(&item.run_id),
                "run {} appeared on more than one page (overlap)",
                item.run_id
            );
            seen.push(item.run_id.clone());
        }
        cursor = page.next_cursor.clone();
        if cursor.is_none() {
            break;
        }
    }

    assert_eq!(seen, expected_ids, "no gap: every run seen, in order");
}

/// `list` filtered by `thread_id`, by `assistant_id` and by `status` returns
/// only matching rows.
pub async fn list_filters_by_thread_assistant_and_status(port: &dyn RunRepositoryPort) {
    let thread_a = ThreadId::new("contract-run-list-filter-thread-a").unwrap();
    let thread_b = ThreadId::new("contract-run-list-filter-thread-b").unwrap();

    let run_a = sample_run(&thread_a, "assistant-x", contract_timestamp());
    let run_b = sample_run(
        &thread_b,
        "assistant-y",
        contract_timestamp() + chrono::Duration::seconds(1),
    );
    port.insert(&run_a).await.unwrap();
    port.insert(&run_b).await.unwrap();
    port.update_status(
        &run_b.run_id,
        RunStatus::Queued,
        RunStatus::Running,
        contract_timestamp(),
    )
    .await
    .unwrap();

    let by_thread = port
        .list(RunQuery {
            thread_id: Some(thread_a.clone()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(by_thread.items.len(), 1);
    assert_eq!(by_thread.items[0].run_id, run_a.run_id);

    let by_assistant = port
        .list(RunQuery {
            assistant_id: Some("assistant-y".to_string()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(by_assistant.items.len(), 1);
    assert_eq!(by_assistant.items[0].run_id, run_b.run_id);

    // The status filter is asserted within this test's own threads: the Postgres suite shares
    // one database across every contract clause (`--test-threads=1`, no truncation), and other
    // clauses legitimately leave `Running` runs behind (`insert_running_run`), so an unscoped
    // `status = Running` query would count their rows too. Scoping by thread keeps the
    // assertion about the status filter itself: thread B's run is Running, thread A's is not.
    let by_status = port
        .list(RunQuery {
            thread_id: Some(thread_b.clone()),
            status: Some(RunStatus::Running),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(by_status.items.len(), 1);
    assert_eq!(by_status.items[0].run_id, run_b.run_id);

    let not_running_in_b = port
        .list(RunQuery {
            thread_id: Some(thread_b),
            status: Some(RunStatus::Queued),
            ..Default::default()
        })
        .await
        .unwrap();
    assert!(not_running_in_b.items.is_empty());

    let running_in_a = port
        .list(RunQuery {
            thread_id: Some(thread_a),
            status: Some(RunStatus::Running),
            ..Default::default()
        })
        .await
        .unwrap();
    assert!(running_in_a.items.is_empty());
}

// ── Cancellation ───────────────────────────────────────────────────────────

/// `request_cancel` on a non-terminal run sets `cancel_requested = true`, is
/// idempotent, and returns the current status; on a terminal run it fails
/// with `AlreadyTerminal`.
pub async fn request_cancel_is_idempotent_and_rejects_terminal(port: &dyn RunRepositoryPort) {
    let thread = ThreadId::new("contract-run-request-cancel").unwrap();
    let run = sample_run(&thread, "assistant-a", contract_timestamp());
    port.insert(&run).await.unwrap();

    let status = port.request_cancel(&run.run_id).await.unwrap();
    assert_eq!(status, RunStatus::Queued);
    let status_again = port.request_cancel(&run.run_id).await.unwrap();
    assert_eq!(status_again, RunStatus::Queued);

    port.update_status(
        &run.run_id,
        RunStatus::Queued,
        RunStatus::Cancelled,
        contract_timestamp(),
    )
    .await
    .unwrap();

    let err = port.request_cancel(&run.run_id).await.unwrap_err();
    assert!(matches!(err, RunRepositoryError::AlreadyTerminal { .. }));
}

/// `is_cancel_requested(thread)` reflects the flag of the thread's active
/// run and is `false` for an unknown thread.
pub async fn is_cancel_requested_reflects_active_run_flag(port: &dyn RunRepositoryPort) {
    let thread = ThreadId::new("contract-run-is-cancel-requested").unwrap();
    let unknown = ThreadId::new("contract-run-is-cancel-requested-unknown").unwrap();
    let run = sample_run(&thread, "assistant-a", contract_timestamp());
    port.insert(&run).await.unwrap();

    assert!(!port.is_cancel_requested(&thread).await.unwrap());
    assert!(!port.is_cancel_requested(&unknown).await.unwrap());

    port.request_cancel(&run.run_id).await.unwrap();
    assert!(port.is_cancel_requested(&thread).await.unwrap());
}

// ── Attempt/resume bookkeeping ───────────────────────────────────────────

/// `bump_attempt` returns the incremented value and persists it.
pub async fn bump_attempt_increments_and_persists(port: &dyn RunRepositoryPort) {
    let thread = ThreadId::new("contract-run-bump-attempt").unwrap();
    let run = sample_run(&thread, "assistant-a", contract_timestamp());
    port.insert(&run).await.unwrap();

    let first = port.bump_attempt(&run.run_id).await.unwrap();
    let second = port.bump_attempt(&run.run_id).await.unwrap();
    assert_eq!(second, first + 1);

    let loaded = port.get(&run.run_id).await.unwrap().unwrap();
    assert_eq!(loaded.attempt, second);
}

/// `record_resume` on an `AwaitingInput` run stores the responses,
/// increments `attempt` and returns it; on any other status it fails with
/// `IllegalTransition { from: <status>, to: AwaitingInput }`.
/// `clear_pending_responses` empties the list.
pub async fn record_resume_on_awaiting_input_then_clear_pending_responses(
    port: &dyn RunRepositoryPort,
) {
    let thread = ThreadId::new("contract-run-record-resume").unwrap();
    let run = sample_run(&thread, "assistant-a", contract_timestamp());
    port.insert(&run).await.unwrap();

    // Not AwaitingInput yet: record_resume must fail.
    let err = port
        .record_resume(&run.run_id, vec![sample_parley_response("early")])
        .await
        .unwrap_err();
    assert!(matches!(err, RunRepositoryError::IllegalTransition { .. }));

    port.update_status(
        &run.run_id,
        RunStatus::Queued,
        RunStatus::Running,
        contract_timestamp(),
    )
    .await
    .unwrap();
    port.update_status(
        &run.run_id,
        RunStatus::Running,
        RunStatus::AwaitingInput,
        contract_timestamp(),
    )
    .await
    .unwrap();

    let before_attempt = port.get(&run.run_id).await.unwrap().unwrap().attempt;
    let responses = vec![sample_parley_response("resumer")];
    let new_attempt = port
        .record_resume(&run.run_id, responses.clone())
        .await
        .unwrap();
    assert_eq!(new_attempt, before_attempt + 1);

    let loaded = port.get(&run.run_id).await.unwrap().unwrap();
    assert_eq!(loaded.pending_responses, responses);
    assert_eq!(loaded.attempt, new_attempt);

    port.clear_pending_responses(&run.run_id).await.unwrap();
    let cleared = port.get(&run.run_id).await.unwrap().unwrap();
    assert!(cleared.pending_responses.is_empty());
}

// ── Outcome recording ──────────────────────────────────────────────────────

/// `record_outcome` persists `error`, `output` and `final_waypoint_id`
/// without touching `status`.
pub async fn record_outcome_persists_fields_without_touching_status(port: &dyn RunRepositoryPort) {
    let thread = ThreadId::new("contract-run-record-outcome").unwrap();
    let run = sample_run(&thread, "assistant-a", contract_timestamp());
    port.insert(&run).await.unwrap();
    port.update_status(
        &run.run_id,
        RunStatus::Queued,
        RunStatus::Running,
        contract_timestamp(),
    )
    .await
    .unwrap();

    port.record_outcome(
        &run.run_id,
        RunOutcomeRecord {
            error: Some("boom".to_string()),
            output: Some(serde_json::json!({ "ok": false })),
            final_waypoint_id: Some("wp-1".to_string()),
            halt_reason: None,
        },
    )
    .await
    .unwrap();

    let loaded = port.get(&run.run_id).await.unwrap().unwrap();
    assert_eq!(loaded.status, RunStatus::Running);
    assert_eq!(loaded.error.as_deref(), Some("boom"));
    assert_eq!(loaded.output, Some(serde_json::json!({ "ok": false })));
    assert_eq!(loaded.final_waypoint_id.as_deref(), Some("wp-1"));
    assert_eq!(loaded.halt_reason, None);
}

// ── Halt reason (ALLOW-03, Phase 42 D-06, G14) ─────────────────────────────

/// The whole-second instant used by the halt-reason fixtures. Whole seconds are what the
/// Treasurer stamps (`AllowanceRefusal::evaluated_at` is truncated to the second), and they
/// round-trip exactly through every backend's JSON encoding.
fn halt_instant(hour: u32) -> DateTime<Utc> {
    use chrono::TimeZone;
    Utc.with_ymd_and_hms(2026, 10, 6, hour, 0, 0)
        .single()
        .expect("a valid UTC instant")
}

/// A window-ceiling refusal whose ceiling is one nano-unit past a round figure, so a
/// floating-point or display-string round trip would visibly lose it (D-00h).
fn sample_exhausted_reason() -> HaltReason {
    let usd = CurrencyCode::new("USD").expect("USD is a valid currency code");
    HaltReason::AllowanceExhausted(AllowanceRefusal {
        scope_kind: AllowanceScopeKind::ApiKey,
        limit_kind: AllowanceLimitKind::Window,
        balance: Cost::new(1_000_000_001, usd.clone()),
        ceiling: Cost::new(1_000_000_001, usd),
        window: Some((halt_instant(0), halt_instant(23))),
        evaluated_at: halt_instant(12),
    })
}

/// Insert a fresh `Running` run on `thread` and return it.
async fn insert_running_run(port: &dyn RunRepositoryPort, thread: &str) -> Run {
    let thread = ThreadId::new(thread).unwrap();
    let run = sample_run(&thread, "assistant-a", contract_timestamp());
    port.insert(&run).await.unwrap();
    port.update_status(
        &run.run_id,
        RunStatus::Queued,
        RunStatus::Running,
        contract_timestamp(),
    )
    .await
    .unwrap();
    run
}

/// `record_outcome` persists a typed `halt_reason` and `get` reads the identical value back:
/// an `AllowanceExhausted` reason round-trips its balance and ceiling as exact integer
/// nano-units (a ceiling of `1_000_000_001` reads back as `1_000_000_001`), and a
/// `LedgerUnavailable` reason round-trips too. `status` is untouched and `error` stays `None`
/// (a halt is a resume point, not a failure).
pub async fn halt_reason_round_trips_on_record_outcome(port: &dyn RunRepositoryPort) {
    let exhausted = sample_exhausted_reason();
    let run = insert_running_run(port, "contract-run-halt-reason-exhausted").await;
    port.record_outcome(
        &run.run_id,
        RunOutcomeRecord {
            final_waypoint_id: Some("wp-halted".to_string()),
            halt_reason: Some(exhausted.clone()),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    let loaded = port.get(&run.run_id).await.unwrap().unwrap();
    assert_eq!(loaded.halt_reason, Some(exhausted.clone()));
    assert_eq!(loaded.error, None, "a halt never populates error");
    assert_eq!(loaded.final_waypoint_id.as_deref(), Some("wp-halted"));
    assert_eq!(
        loaded.status,
        RunStatus::Running,
        "record_outcome never moves status"
    );
    match loaded.halt_reason {
        Some(HaltReason::AllowanceExhausted(refusal)) => {
            assert_eq!(refusal.ceiling.nanos(), 1_000_000_001);
            assert_eq!(refusal.balance.nanos(), 1_000_000_001);
        }
        other => panic!("expected AllowanceExhausted, got {other:?}"),
    }

    let unavailable = insert_running_run(port, "contract-run-halt-reason-unavailable").await;
    port.record_outcome(
        &unavailable.run_id,
        RunOutcomeRecord {
            halt_reason: Some(HaltReason::LedgerUnavailable),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let loaded = port.get(&unavailable.run_id).await.unwrap().unwrap();
    assert_eq!(loaded.halt_reason, Some(HaltReason::LedgerUnavailable));
}

/// A run that never recorded a reason (the shape of every row written before the
/// `halt_reason` column existed) reads back `halt_reason == None` through `get`, and through
/// `list`, both before and after an outcome without a reason is recorded.
pub async fn legacy_row_reads_back_without_a_halt_reason(port: &dyn RunRepositoryPort) {
    let thread = ThreadId::new("contract-run-halt-reason-legacy").unwrap();
    let run = sample_run(&thread, "assistant-a", contract_timestamp());
    port.insert(&run).await.unwrap();

    let loaded = port.get(&run.run_id).await.unwrap().unwrap();
    assert_eq!(loaded.halt_reason, None);

    port.record_outcome(
        &run.run_id,
        RunOutcomeRecord {
            output: Some(serde_json::json!({ "ok": true })),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let loaded = port.get(&run.run_id).await.unwrap().unwrap();
    assert_eq!(loaded.halt_reason, None);

    let page = port
        .list(RunQuery {
            thread_id: Some(thread),
            limit: 10,
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].halt_reason, None);
}

/// Writing the outcome (with its reason) BEFORE flipping the status is accepted by every
/// adapter: `record_outcome` has no status guard, so a `Running` run takes the reason first and
/// the `Running -> Halted` flip second, and no reader can observe `halted` without the reason
/// (G14, PLAT-09). The same order holds for `Cancelled`.
pub async fn record_outcome_before_status_flip_is_accepted(port: &dyn RunRepositoryPort) {
    let reason = sample_exhausted_reason();
    let run = insert_running_run(port, "contract-run-outcome-before-flip").await;

    port.record_outcome(
        &run.run_id,
        RunOutcomeRecord {
            final_waypoint_id: Some("wp-halted".to_string()),
            halt_reason: Some(reason.clone()),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    // Between the two writes the run is still `Running` and already carries its reason.
    let mid = port.get(&run.run_id).await.unwrap().unwrap();
    assert_eq!(mid.status, RunStatus::Running);
    assert_eq!(mid.halt_reason, Some(reason.clone()));

    port.update_status(
        &run.run_id,
        RunStatus::Running,
        RunStatus::Halted,
        contract_timestamp(),
    )
    .await
    .unwrap();

    let loaded = port.get(&run.run_id).await.unwrap().unwrap();
    assert_eq!(loaded.status, RunStatus::Halted);
    assert_eq!(loaded.halt_reason, Some(reason));
    assert_eq!(loaded.final_waypoint_id.as_deref(), Some("wp-halted"));
    assert_eq!(loaded.error, None);

    let cancelled = insert_running_run(port, "contract-run-outcome-before-cancel").await;
    port.record_outcome(
        &cancelled.run_id,
        RunOutcomeRecord {
            final_waypoint_id: Some("wp-cancelled".to_string()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    port.update_status(
        &cancelled.run_id,
        RunStatus::Running,
        RunStatus::Cancelled,
        contract_timestamp(),
    )
    .await
    .unwrap();
    let loaded = port.get(&cancelled.run_id).await.unwrap().unwrap();
    assert_eq!(loaded.status, RunStatus::Cancelled);
    assert_eq!(loaded.final_waypoint_id.as_deref(), Some("wp-cancelled"));
}

// ── Atomic terminal transition (FIXES-07, D-01, D-03, D-05) ─────────────

/// `transition_with_outcome` applies the status, its timestamp and all four outcome fields in
/// one step: after ONE `get` the row shows `to`, `finished_at == at` exactly when `to` is
/// terminal (and no `finished_at` otherwise), an unchanged `started_at`, and every outcome
/// field equal to the record passed in (FIXES-07, 57-REVIEW CR-01).
pub async fn transition_with_outcome_writes_status_and_outcome_together(
    port: &dyn RunRepositoryPort,
) {
    let cases: Vec<(&str, RunStatus, RunOutcomeRecord)> = vec![
        (
            "contract-run-twio-completed",
            RunStatus::Completed,
            RunOutcomeRecord {
                output: Some(serde_json::json!({ "answer": 42 })),
                ..Default::default()
            },
        ),
        (
            "contract-run-twio-failed",
            RunStatus::Failed,
            RunOutcomeRecord {
                error: Some("engine blew up".to_string()),
                ..Default::default()
            },
        ),
        (
            "contract-run-twio-halted",
            RunStatus::Halted,
            RunOutcomeRecord {
                final_waypoint_id: Some("wp-halted".to_string()),
                halt_reason: Some(sample_exhausted_reason()),
                ..Default::default()
            },
        ),
        (
            "contract-run-twio-cancelled",
            RunStatus::Cancelled,
            RunOutcomeRecord {
                final_waypoint_id: Some("wp-cancelled".to_string()),
                ..Default::default()
            },
        ),
        (
            "contract-run-twio-awaiting-input",
            RunStatus::AwaitingInput,
            RunOutcomeRecord {
                final_waypoint_id: Some("wp-parked".to_string()),
                ..Default::default()
            },
        ),
    ];

    for (thread, to, outcome) in cases {
        let run = insert_running_run(port, thread).await;
        let before = port.get(&run.run_id).await.unwrap().unwrap();
        let at = contract_timestamp();

        port.transition_with_outcome(&run.run_id, RunStatus::Running, to, at, outcome.clone())
            .await
            .unwrap();

        let loaded = port.get(&run.run_id).await.unwrap().unwrap();
        assert_eq!(loaded.status, to, "status for {to:?}");
        if to.is_terminal() {
            assert_eq!(loaded.finished_at, Some(at), "finished_at for {to:?}");
        } else {
            assert_eq!(loaded.finished_at, None, "finished_at for {to:?}");
        }
        assert_eq!(
            loaded.started_at, before.started_at,
            "started_at for {to:?}"
        );
        assert_eq!(loaded.error, outcome.error, "error for {to:?}");
        assert_eq!(loaded.output, outcome.output, "output for {to:?}");
        assert_eq!(
            loaded.final_waypoint_id, outcome.final_waypoint_id,
            "final_waypoint_id for {to:?}"
        );
        assert_eq!(
            loaded.halt_reason, outcome.halt_reason,
            "halt_reason for {to:?}"
        );
    }
}

/// A call whose `from` no longer matches the row is refused with `IllegalTransition` and
/// changes NOTHING: the status and every outcome field stay exactly as they were. The target
/// (`Running -> Completed`) is a LEGAL edge, so only the compare-and-set can refuse it; an
/// outcome-first sequence (write the outcome, then CAS the status) would have overwritten the
/// parked row's outcome before failing, which is the half-written row this method exists to
/// make impossible.
pub async fn transition_with_outcome_on_status_mismatch_changes_nothing(
    port: &dyn RunRepositoryPort,
) {
    let run = insert_running_run(port, "contract-run-twio-mismatch").await;
    port.record_outcome(
        &run.run_id,
        RunOutcomeRecord {
            final_waypoint_id: Some("wp-before".to_string()),
            output: Some(serde_json::json!({ "before": true })),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    port.update_status(
        &run.run_id,
        RunStatus::Running,
        RunStatus::AwaitingInput,
        contract_timestamp(),
    )
    .await
    .unwrap();
    let before = port.get(&run.run_id).await.unwrap().unwrap();

    let err = port
        .transition_with_outcome(
            &run.run_id,
            RunStatus::Running,
            RunStatus::Completed,
            contract_timestamp(),
            RunOutcomeRecord {
                error: Some("must not land".to_string()),
                output: Some(serde_json::json!({ "after": true })),
                final_waypoint_id: Some("wp-after".to_string()),
                halt_reason: Some(sample_exhausted_reason()),
            },
        )
        .await
        .unwrap_err();
    assert!(
        matches!(err, RunRepositoryError::IllegalTransition { .. }),
        "expected IllegalTransition, got {err:?}"
    );

    let after = port.get(&run.run_id).await.unwrap().unwrap();
    assert_eq!(after.status, RunStatus::AwaitingInput);
    assert_eq!(after.status, before.status);
    assert_eq!(after.finished_at, before.finished_at);
    assert_eq!(after.error, before.error);
    assert_eq!(after.output, before.output);
    assert_eq!(after.final_waypoint_id, before.final_waypoint_id);
    assert_eq!(after.final_waypoint_id.as_deref(), Some("wp-before"));
    assert_eq!(after.halt_reason, before.halt_reason);
}

/// An edge `RunStatus::try_transition` rejects (`Queued -> Completed`) is refused with
/// `IllegalTransition` even when `from` equals the row's real status, and the row is unchanged.
pub async fn transition_with_outcome_rejects_an_illegal_edge(port: &dyn RunRepositoryPort) {
    let thread = ThreadId::new("contract-run-twio-illegal-edge").unwrap();
    let run = sample_run(&thread, "assistant-a", contract_timestamp());
    port.insert(&run).await.unwrap();

    let err = port
        .transition_with_outcome(
            &run.run_id,
            RunStatus::Queued,
            RunStatus::Completed,
            contract_timestamp(),
            RunOutcomeRecord {
                output: Some(serde_json::json!({ "must": "not land" })),
                ..Default::default()
            },
        )
        .await
        .unwrap_err();
    assert!(
        matches!(err, RunRepositoryError::IllegalTransition { .. }),
        "expected IllegalTransition, got {err:?}"
    );

    let after = port.get(&run.run_id).await.unwrap().unwrap();
    assert_eq!(after.status, RunStatus::Queued);
    assert_eq!(after.finished_at, None);
    assert_eq!(after.output, None);
    assert_eq!(after.error, None);
}

/// `transition_with_outcome` on a run that does not exist fails with `NotFound`.
pub async fn transition_with_outcome_on_an_unknown_run_is_not_found(port: &dyn RunRepositoryPort) {
    let unknown = RunId::new_v7();
    let err = port
        .transition_with_outcome(
            &unknown,
            RunStatus::Running,
            RunStatus::Completed,
            contract_timestamp(),
            RunOutcomeRecord::default(),
        )
        .await
        .unwrap_err();
    assert!(
        matches!(&err, RunRepositoryError::NotFound { run_id } if *run_id == unknown),
        "expected NotFound for the unknown run, got {err:?}"
    );
}

/// A terminal row keeps its FIRST outcome: a second call from `Running` (stale `from`) and a
/// call from the terminal status itself are both refused, and the row still shows `Completed`
/// with the first output and no error.
pub async fn transition_with_outcome_from_a_terminal_status_keeps_the_first_outcome(
    port: &dyn RunRepositoryPort,
) {
    let run = insert_running_run(port, "contract-run-twio-terminal-keeps-first").await;
    let first = serde_json::json!({ "winner": "A" });
    port.transition_with_outcome(
        &run.run_id,
        RunStatus::Running,
        RunStatus::Completed,
        contract_timestamp(),
        RunOutcomeRecord {
            output: Some(first.clone()),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    let second = RunOutcomeRecord {
        error: Some("B".to_string()),
        ..Default::default()
    };
    for from in [RunStatus::Running, RunStatus::Completed] {
        let err = port
            .transition_with_outcome(
                &run.run_id,
                from,
                RunStatus::Failed,
                contract_timestamp(),
                second.clone(),
            )
            .await
            .unwrap_err();
        assert!(
            matches!(err, RunRepositoryError::IllegalTransition { .. }),
            "from {from:?}: expected IllegalTransition, got {err:?}"
        );
    }

    let after = port.get(&run.run_id).await.unwrap().unwrap();
    assert_eq!(after.status, RunStatus::Completed);
    assert_eq!(after.output, Some(first));
    assert_eq!(after.error, None);
}

/// Two `transition_with_outcome` calls racing from `Running` on one run have exactly one `Ok`
/// winner; the loser gets `IllegalTransition`; the row carries only the winner's status and
/// outcome, never a mix of the two.
pub async fn concurrent_terminal_transitions_have_exactly_one_winner(port: &dyn RunRepositoryPort) {
    let run = insert_running_run(port, "contract-run-twio-concurrent").await;
    let output_a = serde_json::json!({ "winner": "A" });

    let complete = port.transition_with_outcome(
        &run.run_id,
        RunStatus::Running,
        RunStatus::Completed,
        contract_timestamp(),
        RunOutcomeRecord {
            output: Some(output_a.clone()),
            ..Default::default()
        },
    );
    let fail = port.transition_with_outcome(
        &run.run_id,
        RunStatus::Running,
        RunStatus::Failed,
        contract_timestamp(),
        RunOutcomeRecord {
            error: Some("B".to_string()),
            ..Default::default()
        },
    );
    let (complete, fail) = tokio::time::timeout(Duration::from_secs(10), async {
        tokio::join!(complete, fail)
    })
    .await
    .expect("two racing terminal transitions must not hang");

    let loaded = port.get(&run.run_id).await.unwrap().unwrap();
    match (&complete, &fail) {
        (Ok(()), Err(RunRepositoryError::IllegalTransition { .. })) => {
            assert_eq!(loaded.status, RunStatus::Completed);
            assert_eq!(loaded.output, Some(output_a));
            assert_eq!(loaded.error, None);
        }
        (Err(RunRepositoryError::IllegalTransition { .. }), Ok(())) => {
            assert_eq!(loaded.status, RunStatus::Failed);
            assert_eq!(loaded.error.as_deref(), Some("B"));
            assert_eq!(loaded.output, None);
        }
        other => panic!("expected exactly one winner and one IllegalTransition, got {other:?}"),
    }
}

/// D-05: a `Completed` or `Failed` row whose outcome was never written (`update_status` alone,
/// as v0.11.x could leave it) reads back through `get` with `Ok(Some(run))`, the terminal
/// status, and every outcome field `None`. No reader may fail on such a pre-fix row.
pub async fn legacy_terminal_row_without_an_outcome_reads_back(port: &dyn RunRepositoryPort) {
    for (thread, to) in [
        ("contract-run-legacy-completed", RunStatus::Completed),
        ("contract-run-legacy-failed", RunStatus::Failed),
    ] {
        let run = insert_running_run(port, thread).await;
        port.update_status(&run.run_id, RunStatus::Running, to, contract_timestamp())
            .await
            .unwrap();

        let loaded = port
            .get(&run.run_id)
            .await
            .unwrap()
            .expect("a legacy terminal row must read back");
        assert_eq!(loaded.status, to);
        assert!(loaded.finished_at.is_some());
        assert_eq!(loaded.error, None);
        assert_eq!(loaded.output, None);
        assert_eq!(loaded.final_waypoint_id, None);
        assert_eq!(loaded.halt_reason, None);
    }
}

// ── Schema versioning (X-04) ────────────────────────────────────────────

/// A row whose `schema_version` does not match the currently supported
/// version fails `get` with `UnknownSchemaVersion { found }`, never a panic.
pub async fn get_on_unsupported_schema_version_fails(port: &dyn RunRepositoryPort) {
    let thread = ThreadId::new("contract-run-unknown-schema-version").unwrap();
    let mut run = sample_run(&thread, "assistant-a", contract_timestamp());
    run.schema_version = "v99-from-the-future".to_string();
    port.insert(&run).await.unwrap();

    let err = port.get(&run.run_id).await.unwrap_err();
    match err {
        RunRepositoryError::UnknownSchemaVersion { found } => {
            assert_eq!(found, "v99-from-the-future");
        }
        other => panic!("expected UnknownSchemaVersion, got {other:?}"),
    }
}

// ── Concurrency stress test (D-52, X-05) ──────────────────────────────────

/// Ten concurrent `insert` calls for the same thread against a fresh store
/// yield exactly one `Ok` and nine `ThreadBusy` (PLAT-FR-05 at the storage
/// layer, D-52).
pub async fn ten_concurrent_inserts_one_thread_exactly_one_accepted(
    port: Arc<dyn RunRepositoryPort>,
) {
    let thread = ThreadId::new("contract-run-ten-concurrent-inserts").unwrap();
    let mut handles = Vec::new();
    for _ in 0..10 {
        let port = Arc::clone(&port);
        let run = sample_run(&thread, "assistant-a", contract_timestamp());
        handles.push(tokio::spawn(async move { port.insert(&run).await }));
    }

    let mut ok_count = 0;
    let mut busy_count = 0;
    tokio::time::timeout(Duration::from_secs(10), async {
        for handle in handles {
            match handle.await.expect("task must not panic") {
                Ok(()) => ok_count += 1,
                Err(RunRepositoryError::ThreadBusy { .. }) => busy_count += 1,
                Err(other) => panic!("unexpected error: {other:?}"),
            }
        }
    })
    .await
    .expect("ten concurrent inserts must not hang");

    assert_eq!(ok_count, 1, "exactly one insert must be accepted");
    assert_eq!(
        busy_count, 9,
        "the other nine must be rejected as ThreadBusy"
    );
}

// ── insert_with_latest / freeze-at-submit (D-30) ─────────────────────────
//
// These clauses require a REAL `insert_with_latest` override (D-30) --
// they are not run against the port's own default (verbatim-insert)
// implementation, which has no concept of an assistant repository and
// therefore cannot demonstrate freeze-at-submit at all.

/// `insert_with_latest` resolves and freezes the assistant's CURRENT
/// `latest` onto the row, ignoring whatever `assistant.version` the caller
/// already set on the `Run`; a later `append_version` is picked up by the
/// next `insert_with_latest` call.
pub async fn insert_with_latest_resolves_current_latest_and_freezes_it(
    run_port: &dyn RunRepositoryPort,
    assistant_port: &dyn AssistantRepositoryPort,
) {
    let assistant_id = AssistantId::new("contract-run-insert-with-latest").unwrap();
    assistant_port
        .create(&assistant_id, sample_assistant_new_version("v1"))
        .await
        .unwrap();

    let thread1 = ThreadId::new("contract-run-insert-with-latest-t1").unwrap();
    let mut run1 = sample_run(&thread1, assistant_id.as_str(), contract_timestamp());
    run1.assistant.version = 999; // must be ignored -- resolved from `latest`, not the caller
    let resolved1 = run_port.insert_with_latest(&run1).await.unwrap();
    assert_eq!(resolved1, 1);
    let loaded1 = run_port.get(&run1.run_id).await.unwrap().unwrap();
    assert_eq!(loaded1.assistant.version, 1);

    assistant_port
        .append_version(&assistant_id, sample_assistant_new_version("v2"))
        .await
        .unwrap();

    let thread2 = ThreadId::new("contract-run-insert-with-latest-t2").unwrap();
    let run2 = sample_run(&thread2, assistant_id.as_str(), contract_timestamp());
    let resolved2 = run_port.insert_with_latest(&run2).await.unwrap();
    assert_eq!(resolved2, 2);
    let loaded2 = run_port.get(&run2.run_id).await.unwrap().unwrap();
    assert_eq!(loaded2.assistant.version, 2);
}

/// `insert_with_latest` against an assistant that does not exist fails
/// `UnknownAssistant`.
pub async fn insert_with_latest_unknown_assistant_fails(run_port: &dyn RunRepositoryPort) {
    let thread = ThreadId::new("contract-run-insert-with-latest-unknown").unwrap();
    let run = sample_run(
        &thread,
        "definitely-unknown-assistant",
        contract_timestamp(),
    );
    let err = run_port.insert_with_latest(&run).await.unwrap_err();
    assert!(matches!(err, RunRepositoryError::UnknownAssistant { .. }));
}

/// `insert_with_latest` against a soft-deleted assistant fails
/// `UnknownAssistant` (a deleted assistant cannot resolve a fresh `latest`).
pub async fn insert_with_latest_soft_deleted_assistant_fails(
    run_port: &dyn RunRepositoryPort,
    assistant_port: &dyn AssistantRepositoryPort,
) {
    let assistant_id = AssistantId::new("contract-run-insert-with-latest-deleted").unwrap();
    assistant_port
        .create(&assistant_id, sample_assistant_new_version("v1"))
        .await
        .unwrap();
    assistant_port.soft_delete(&assistant_id).await.unwrap();

    let thread = ThreadId::new("contract-run-insert-with-latest-deleted-thread").unwrap();
    let run = sample_run(&thread, assistant_id.as_str(), contract_timestamp());
    let err = run_port.insert_with_latest(&run).await.unwrap_err();
    assert!(matches!(err, RunRepositoryError::UnknownAssistant { .. }));
}

/// Twenty alternating `append_version`/`insert_with_latest` calls on
/// distinct threads: every run's resolved version exists and is `<=` the
/// `latest` observed after the loop; no run resolves version `0` or a
/// version greater than `latest` (PLAT-FR-08 as a database property, D-52).
pub async fn assistant_version_freeze_at_submit(
    run_port: Arc<dyn RunRepositoryPort>,
    assistant_port: Arc<dyn AssistantRepositoryPort>,
) {
    let assistant_id = AssistantId::new("contract-run-freeze-at-submit").unwrap();
    assistant_port
        .create(&assistant_id, sample_assistant_new_version("v1"))
        .await
        .unwrap();

    let mut append_handles = Vec::new();
    for i in 0..10 {
        let assistant_port = Arc::clone(&assistant_port);
        let assistant_id = assistant_id.clone();
        append_handles.push(tokio::spawn(async move {
            assistant_port
                .append_version(
                    &assistant_id,
                    sample_assistant_new_version(&format!("a{i}")),
                )
                .await
        }));
    }

    let mut insert_handles = Vec::new();
    for i in 0..10 {
        let run_port = Arc::clone(&run_port);
        let thread = ThreadId::new(format!("contract-run-freeze-thread-{i}")).unwrap();
        let run = sample_run(&thread, assistant_id.as_str(), contract_timestamp());
        let run_id = run.run_id.clone();
        insert_handles.push(tokio::spawn(async move {
            run_port
                .insert_with_latest(&run)
                .await
                .map(|version| (run_id, version))
        }));
    }

    tokio::time::timeout(Duration::from_secs(20), async {
        for handle in append_handles {
            handle
                .await
                .expect("append_version task must not panic")
                .expect("append_version must succeed");
        }
    })
    .await
    .expect("append_version tasks must not hang");

    let mut resolved = Vec::new();
    tokio::time::timeout(Duration::from_secs(20), async {
        for handle in insert_handles {
            resolved.push(
                handle
                    .await
                    .expect("insert_with_latest task must not panic")
                    .expect("insert_with_latest must succeed"),
            );
        }
    })
    .await
    .expect("insert_with_latest tasks must not hang");

    let final_latest = assistant_port
        .get(&assistant_id)
        .await
        .unwrap()
        .unwrap()
        .latest;
    assert_eq!(final_latest, 11, "ten appends onto version 1 must reach 11");

    for (run_id, version) in &resolved {
        assert!(
            *version >= 1 && *version <= final_latest,
            "run {run_id} resolved version {version}, outside [1, {final_latest}]"
        );
        let exists = assistant_port
            .get_version(&assistant_id, *version)
            .await
            .unwrap();
        assert!(
            exists.is_some(),
            "run {run_id}'s resolved version {version} must exist"
        );
    }
}

// ── Run attribution and tenant-scoped listing (Phase 40, TENANT-02, PLAT-07) ─
//
// Every clause below scopes itself to uuid-suffixed tenant ids, thread ids and
// `assistant_id`s, so a shared PostgreSQL database (the Docker-gated Tier 2
// suite) cannot leak rows between clauses or between repeated runs.

/// Build an attributed `Run` fixture: `sample_run` plus `submitted_by =
/// RunAttribution { tenant, api_key_id }` (D-08/D-09). Every attribution and
/// scoped-list clause builds its rows through this helper so all backends
/// exercise identical inputs.
pub fn sample_attributed_run(
    thread: &ThreadId,
    assistant_id: &str,
    submitted_at: DateTime<Utc>,
    tenant: &TenantId,
    api_key_id: &str,
) -> Run {
    sample_run(thread, assistant_id, submitted_at)
        .with_submitted_by(RunAttribution::new(tenant.clone(), api_key_id))
}

/// A fresh, per-clause unique identifier: `{prefix}-{uuid}`.
fn unique(prefix: &str) -> String {
    format!("{prefix}-{}", uuid::Uuid::new_v4())
}

fn unique_tenant(prefix: &str) -> TenantId {
    TenantId::new(unique(prefix)).unwrap()
}

fn unique_thread(prefix: &str) -> ThreadId {
    ThreadId::new(unique(prefix)).unwrap()
}

/// `insert` then `get` round-trips `submitted_by` exactly (D-09).
pub async fn insert_then_get_round_trips_attribution(port: &dyn RunRepositoryPort) {
    let tenant = unique_tenant("contract-attr-tenant");
    let thread = unique_thread("contract-attr-round-trip");
    let run = sample_attributed_run(
        &thread,
        "contract-attr-round-trip",
        contract_timestamp(),
        &tenant,
        "svc-a",
    );

    port.insert(&run).await.unwrap();
    let loaded = port.get(&run.run_id).await.unwrap().unwrap();

    assert_eq!(
        loaded.submitted_by,
        Some(RunAttribution::new(tenant, "svc-a")),
        "submitted_by must round-trip byte-for-byte"
    );
}

/// A run submitted with no principal reads back with `submitted_by: None`
/// (edge TENANT-02/empty, D-10) and is never listed under a `Tenant` scope.
pub async fn unattributed_run_round_trips_null_attribution(port: &dyn RunRepositoryPort) {
    let assistant_id = unique("contract-attr-null");
    let thread = unique_thread("contract-attr-null");
    let run = sample_run(&thread, &assistant_id, contract_timestamp());
    assert!(run.submitted_by.is_none(), "fixture must be unattributed");

    port.insert(&run).await.unwrap();
    let loaded = port.get(&run.run_id).await.unwrap().unwrap();
    assert_eq!(loaded.submitted_by, None);

    let unscoped = port
        .list(RunQuery {
            assistant_id: Some(assistant_id.clone()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(unscoped.items.len(), 1, "All sees the unattributed run");

    let scoped = port
        .list(RunQuery {
            assistant_id: Some(assistant_id),
            scope: RunReadScope::Tenant(unique_tenant("contract-attr-null-tenant")),
            ..Default::default()
        })
        .await
        .unwrap();
    assert!(
        scoped.items.is_empty(),
        "no Tenant scope ever lists an unattributed run"
    );
    assert!(scoped.next_cursor.is_none());
}

/// Attribution set at insert is never mutated: every mutating repository
/// method leaves `submitted_by` byte-for-byte unchanged (edge
/// TENANT-02/ordering, T-40-11).
pub async fn attribution_survives_every_status_and_attempt_update(port: &dyn RunRepositoryPort) {
    let tenant = unique_tenant("contract-attr-immutable-tenant");
    let thread = unique_thread("contract-attr-immutable");
    let run = sample_attributed_run(
        &thread,
        "contract-attr-immutable",
        contract_timestamp(),
        &tenant,
        "svc-a",
    );
    let expected = run.submitted_by.clone();
    assert!(expected.is_some());
    port.insert(&run).await.unwrap();

    async fn assert_unchanged(
        port: &dyn RunRepositoryPort,
        run_id: &RunId,
        expected: &Option<RunAttribution>,
        step: &str,
    ) {
        let loaded = port.get(run_id).await.unwrap().unwrap();
        assert_eq!(
            &loaded.submitted_by, expected,
            "submitted_by changed after {step}"
        );
    }
    let check = |step: &'static str| assert_unchanged(port, &run.run_id, &expected, step);

    port.update_status(
        &run.run_id,
        RunStatus::Queued,
        RunStatus::Running,
        contract_timestamp(),
    )
    .await
    .unwrap();
    check("update_status Queued -> Running").await;

    port.bump_attempt(&run.run_id).await.unwrap();
    check("bump_attempt").await;

    port.request_cancel(&run.run_id).await.unwrap();
    check("request_cancel").await;

    port.update_status(
        &run.run_id,
        RunStatus::Running,
        RunStatus::AwaitingInput,
        contract_timestamp(),
    )
    .await
    .unwrap();
    check("update_status Running -> AwaitingInput").await;

    port.record_resume(&run.run_id, vec![sample_parley_response("resumer")])
        .await
        .unwrap();
    check("record_resume").await;

    port.clear_pending_responses(&run.run_id).await.unwrap();
    check("clear_pending_responses").await;

    port.update_status(
        &run.run_id,
        RunStatus::AwaitingInput,
        RunStatus::Running,
        contract_timestamp(),
    )
    .await
    .unwrap();
    check("update_status AwaitingInput -> Running").await;

    port.record_outcome(
        &run.run_id,
        RunOutcomeRecord {
            error: None,
            output: Some(serde_json::json!({ "ok": true })),
            final_waypoint_id: Some("wp-final".to_string()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    check("record_outcome").await;

    port.update_status(
        &run.run_id,
        RunStatus::Running,
        RunStatus::Completed,
        contract_timestamp(),
    )
    .await
    .unwrap();
    check("update_status Running -> Completed").await;
}

/// `list` under `Tenant(A)` returns tenant A's runs from two different API
/// keys (edge PLAT-07/adjacency), never tenant B's, never an unattributed
/// run; `All` returns every one of them; `Tenant(A)` combined with B's
/// `thread_id` is an empty page (D-14: filters compose by AND).
pub async fn list_scoped_to_tenant_returns_only_that_tenants_runs(port: &dyn RunRepositoryPort) {
    let assistant_id = unique("contract-scope-list");
    let tenant_a = unique_tenant("contract-scope-a");
    let tenant_b = unique_tenant("contract-scope-b");
    let base = contract_timestamp();

    let a1 = sample_attributed_run(
        &unique_thread("contract-scope-a1"),
        &assistant_id,
        base,
        &tenant_a,
        "a1",
    );
    let a2 = sample_attributed_run(
        &unique_thread("contract-scope-a2"),
        &assistant_id,
        base + chrono::Duration::seconds(1),
        &tenant_a,
        "a2",
    );
    let thread_b = unique_thread("contract-scope-b1");
    let b1 = sample_attributed_run(
        &thread_b,
        &assistant_id,
        base + chrono::Duration::seconds(2),
        &tenant_b,
        "b1",
    );
    let unattributed = sample_run(
        &unique_thread("contract-scope-none"),
        &assistant_id,
        base + chrono::Duration::seconds(3),
    );
    for run in [&a1, &a2, &b1, &unattributed] {
        port.insert(run).await.unwrap();
    }

    let ids =
        |page: &RunPage| -> Vec<RunId> { page.items.iter().map(|r| r.run_id.clone()).collect() };

    let scoped_a = port
        .list(RunQuery {
            assistant_id: Some(assistant_id.clone()),
            scope: RunReadScope::Tenant(tenant_a.clone()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(
        ids(&scoped_a),
        vec![a2.run_id.clone(), a1.run_id.clone()],
        "Tenant(A) sees exactly A's two runs (both keys), newest first"
    );
    assert!(scoped_a.next_cursor.is_none());
    for run in &scoped_a.items {
        assert_eq!(
            run.submitted_by.as_ref().map(|a| &a.tenant_id),
            Some(&tenant_a)
        );
    }

    let scoped_b = port
        .list(RunQuery {
            assistant_id: Some(assistant_id.clone()),
            scope: RunReadScope::Tenant(tenant_b.clone()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(ids(&scoped_b), vec![b1.run_id.clone()]);

    let all = port
        .list(RunQuery {
            assistant_id: Some(assistant_id.clone()),
            scope: RunReadScope::All,
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(
        ids(&all),
        vec![
            unattributed.run_id.clone(),
            b1.run_id.clone(),
            a2.run_id.clone(),
            a1.run_id.clone(),
        ],
        "All sees every run including the unattributed one"
    );

    let cross = port
        .list(RunQuery {
            assistant_id: Some(assistant_id),
            thread_id: Some(thread_b),
            scope: RunReadScope::Tenant(tenant_a),
            ..Default::default()
        })
        .await
        .unwrap();
    assert!(
        cross.items.is_empty(),
        "another tenant's thread id under Tenant(A) is simply an empty page (D-14)"
    );
    assert!(cross.next_cursor.is_none());
}

/// `list` scoped to a tenant that owns no runs answers an empty page --
/// `items == []`, `next_cursor == None` -- never an error (edge
/// PLAT-07/empty).
pub async fn list_scoped_to_a_tenant_with_no_runs_is_an_empty_page(port: &dyn RunRepositoryPort) {
    let assistant_id = unique("contract-scope-empty");
    let occupied = unique_tenant("contract-scope-empty-occupied");
    let run = sample_attributed_run(
        &unique_thread("contract-scope-empty"),
        &assistant_id,
        contract_timestamp(),
        &occupied,
        "svc",
    );
    port.insert(&run).await.unwrap();

    let page = port
        .list(RunQuery {
            assistant_id: Some(assistant_id),
            limit: 20,
            scope: RunReadScope::Tenant(unique_tenant("contract-scope-empty-fresh")),
            ..Default::default()
        })
        .await
        .unwrap();
    assert!(page.items.is_empty());
    assert!(page.next_cursor.is_none());
}

/// Paginating `Tenant(A)` at `limit: 2` over five A runs interleaved with
/// five B runs (two A runs sharing a `submitted_at`) yields pages of sizes
/// 2, 2, 1 in `(submitted_at DESC, run_id DESC)` order, with every non-final
/// page exactly full, no overlap, no gap, and `next_cursor` `None` only on
/// the last page (edge PLAT-07/ordering, T-40-09) -- which is only possible
/// if the tenant predicate lives inside the adapter's own query rather than
/// post-filtering a fetched page (D-12).
pub async fn list_scoped_pagination_has_no_gap_or_overlap(port: &dyn RunRepositoryPort) {
    let assistant_id = unique("contract-scope-paging");
    let tenant_a = unique_tenant("contract-scope-paging-a");
    let tenant_b = unique_tenant("contract-scope-paging-b");
    let base = contract_timestamp();

    let mut a_runs = Vec::new();
    for i in 0..5u32 {
        // A runs 0 and 1 share `submitted_at` to exercise the run_id tiebreak.
        let ts = if i <= 1 {
            base
        } else {
            base + chrono::Duration::seconds(i as i64 * 2)
        };
        let a = sample_attributed_run(
            &unique_thread("contract-scope-paging-a"),
            &assistant_id,
            ts,
            &tenant_a,
            "a-key",
        );
        port.insert(&a).await.unwrap();
        a_runs.push(a);

        // A B run interleaved between every pair of A timestamps.
        let b = sample_attributed_run(
            &unique_thread("contract-scope-paging-b"),
            &assistant_id,
            ts + chrono::Duration::seconds(1),
            &tenant_b,
            "b-key",
        );
        port.insert(&b).await.unwrap();
    }

    let mut expected = a_runs.clone();
    expected.sort_by(|x, y| {
        y.submitted_at
            .cmp(&x.submitted_at)
            .then_with(|| y.run_id.as_str().cmp(x.run_id.as_str()))
    });
    let expected_ids: Vec<RunId> = expected.iter().map(|r| r.run_id.clone()).collect();

    let limit = 2u32;
    let mut seen = Vec::new();
    let mut page_sizes = Vec::new();
    let mut cursor = None;
    for _ in 0..4 {
        let page = port
            .list(RunQuery {
                assistant_id: Some(assistant_id.clone()),
                limit,
                cursor: cursor.clone(),
                scope: RunReadScope::Tenant(tenant_a.clone()),
                ..Default::default()
            })
            .await
            .unwrap();
        for item in &page.items {
            assert_eq!(
                item.submitted_by.as_ref().map(|a| &a.tenant_id),
                Some(&tenant_a),
                "a B row leaked into an A-scoped page"
            );
            assert!(
                !seen.contains(&item.run_id),
                "run {} appeared on more than one page (overlap)",
                item.run_id
            );
            seen.push(item.run_id.clone());
        }
        page_sizes.push(page.items.len());
        cursor = page.next_cursor.clone();
        if cursor.is_none() {
            break;
        }
        assert_eq!(
            page.items.len(),
            limit as usize,
            "every non-final scoped page must be exactly full"
        );
    }

    assert_eq!(page_sizes, vec![2, 2, 1], "pages of sizes 2, 2, 1");
    assert_eq!(seen, expected_ids, "no gap: every A run seen, in order");
}

// ── Thread ownership (Phase 57 D-01/D-02, WINDOWS rows 86 and 87) ────────
//
// A thread carries no tenant of its own. It belongs to the tenant of its
// OWNER run: the earliest run carrying `submitted_by`, ordered
// `(submitted_at ASC, run_id ASC)`. `RunRepositoryPort::owner_run_for_thread`
// is the one read that answers it, and every adapter must agree.

/// Drive a freshly inserted run to `Completed` so the next `insert` on the
/// same thread is not rejected with `ThreadBusy` (D-18: one active run per
/// thread).
async fn finish_run(port: &dyn RunRepositoryPort, run: &Run) {
    port.update_status(
        &run.run_id,
        RunStatus::Queued,
        RunStatus::Running,
        contract_timestamp(),
    )
    .await
    .unwrap();
    port.update_status(
        &run.run_id,
        RunStatus::Running,
        RunStatus::Completed,
        contract_timestamp(),
    )
    .await
    .unwrap();
}

/// A run added after the owner run -- by an Admin acting under another
/// tenant's attribution, or by a schedule (`submitted_by: None`) -- never
/// changes who owns the thread (P-02-1, row 87, T-57-05).
pub async fn owner_run_for_thread_ignores_later_admin_and_unattributed_runs(
    port: &dyn RunRepositoryPort,
) {
    let acme = unique_tenant("contract-owner-acme");
    let ops = unique_tenant("contract-owner-ops");
    let thread = unique_thread("contract-owner-ignores-later");
    let assistant_id = unique("contract-owner-ignores-later");
    let t0 = contract_timestamp();

    let acme_run = sample_attributed_run(&thread, &assistant_id, t0, &acme, "svc-acme");
    port.insert(&acme_run).await.unwrap();
    finish_run(port, &acme_run).await;

    let scheduled = sample_run(&thread, &assistant_id, t0 + chrono::Duration::seconds(1));
    port.insert(&scheduled).await.unwrap();
    finish_run(port, &scheduled).await;

    let admin_fork = sample_attributed_run(
        &thread,
        &assistant_id,
        t0 + chrono::Duration::seconds(2),
        &ops,
        "admin-key",
    );
    port.insert(&admin_fork).await.unwrap();
    finish_run(port, &admin_fork).await;

    let owner = port
        .owner_run_for_thread(&thread)
        .await
        .unwrap()
        .expect("a thread with runs has an owner run");
    assert_eq!(
        owner.run_id, acme_run.run_id,
        "a later Admin-tenant run or a later unattributed run must not move ownership"
    );
    assert_eq!(
        owner.submitted_by.as_ref().map(|a| &a.tenant_id),
        Some(&acme)
    );
}

/// The owner is the earliest attributed run. Two attributed runs that share a `submitted_at`
/// are separated by `run_id` ascending (the exact reverse of `list`'s order), and a later
/// run from another tenant never takes the thread over.
pub async fn owner_run_for_thread_returns_the_earliest_attributed_run(
    port: &dyn RunRepositoryPort,
) {
    let acme = unique_tenant("contract-owner-first-acme");
    let globex = unique_tenant("contract-owner-first-globex");
    let thread = unique_thread("contract-owner-first");
    let assistant_id = unique("contract-owner-first");
    let t0 = contract_timestamp();

    let first = sample_attributed_run(&thread, &assistant_id, t0, &acme, "svc-1");
    port.insert(&first).await.unwrap();
    finish_run(port, &first).await;

    let second = sample_attributed_run(
        &thread,
        &assistant_id,
        t0 + chrono::Duration::seconds(1),
        &acme,
        "svc-2",
    );
    port.insert(&second).await.unwrap();
    finish_run(port, &second).await;

    let rival = sample_attributed_run(
        &thread,
        &assistant_id,
        t0 + chrono::Duration::seconds(2),
        &globex,
        "svc-3",
    );
    port.insert(&rival).await.unwrap();

    let owner = port
        .owner_run_for_thread(&thread)
        .await
        .unwrap()
        .expect("a thread with runs has an owner run");
    assert_eq!(owner.run_id, first.run_id, "the earliest attributed run");
    assert_eq!(
        owner.submitted_by.as_ref().map(|a| &a.tenant_id),
        Some(&acme),
        "a later run from another tenant must not take the thread over"
    );

    // Tie on `submitted_at`: the smaller `run_id` string wins.
    let tied_thread = unique_thread("contract-owner-first-tie");
    let tied_at = contract_timestamp();
    let a = sample_attributed_run(&tied_thread, &assistant_id, tied_at, &acme, "svc-a");
    port.insert(&a).await.unwrap();
    finish_run(port, &a).await;
    let b = sample_attributed_run(&tied_thread, &assistant_id, tied_at, &globex, "svc-b");
    port.insert(&b).await.unwrap();
    let expected = if a.run_id.as_str() < b.run_id.as_str() {
        &a
    } else {
        &b
    };
    let tied_owner = port
        .owner_run_for_thread(&tied_thread)
        .await
        .unwrap()
        .expect("a thread with runs has an owner run");
    assert_eq!(
        tied_owner.run_id, expected.run_id,
        "equal `submitted_at` is broken by the smaller `run_id`"
    );
}

/// A thread whose runs are all unattributed (a schedule-only thread) has the EARLIEST run as
/// its owner, so it stays Admin-only: a `Tenant` scope does not permit it, and a tenant cannot
/// claim it as thread birth (P-02-3, T-57-06). `None` is reserved for a thread with no run.
pub async fn owner_run_for_thread_falls_back_to_the_earliest_run_when_none_is_attributed(
    port: &dyn RunRepositoryPort,
) {
    let thread = unique_thread("contract-owner-unattributed");
    let assistant_id = unique("contract-owner-unattributed");
    let t0 = contract_timestamp();

    let first = sample_run(&thread, &assistant_id, t0);
    port.insert(&first).await.unwrap();
    finish_run(port, &first).await;
    let second = sample_run(&thread, &assistant_id, t0 + chrono::Duration::seconds(1));
    port.insert(&second).await.unwrap();

    let owner = port
        .owner_run_for_thread(&thread)
        .await
        .unwrap()
        .expect("a thread with only unattributed runs still has an owner run");
    assert_eq!(owner.run_id, first.run_id, "the earliest run overall");
    assert!(owner.submitted_by.is_none());

    let tenant_scope = RunReadScope::Tenant(unique_tenant("contract-owner-unattributed-tenant"));
    assert!(
        !tenant_scope.permits_thread(Some(&owner)),
        "no tenant may claim a thread that only unattributed runs ever touched"
    );
    assert!(RunReadScope::All.permits_thread(Some(&owner)));
}

/// A thread with no run at all has no owner: `Ok(None)`.
pub async fn owner_run_for_thread_is_none_for_a_thread_with_no_runs(port: &dyn RunRepositoryPort) {
    let thread = unique_thread("contract-owner-none");
    let owner = port.owner_run_for_thread(&thread).await.unwrap();
    assert!(owner.is_none(), "no run on the thread means no owner");
}

/// The owner lookup reads and decodes exactly one row (row 86, T-57-07): a newer-schema row
/// that is not the owner never fails it, whether it comes after the owner or sorts first by
/// time but is unattributed.
pub async fn owner_run_for_thread_decodes_only_the_owner_row(port: &dyn RunRepositoryPort) {
    let acme = unique_tenant("contract-owner-decode-acme");
    let assistant_id = unique("contract-owner-decode");
    let t0 = contract_timestamp();

    // A valid owner, then a LATER row this build cannot decode.
    let thread = unique_thread("contract-owner-decode-later");
    let owner_run = sample_attributed_run(&thread, &assistant_id, t0, &acme, "svc-a");
    port.insert(&owner_run).await.unwrap();
    finish_run(port, &owner_run).await;
    let mut from_the_future = sample_attributed_run(
        &thread,
        &assistant_id,
        t0 + chrono::Duration::seconds(1),
        &acme,
        "svc-a",
    );
    from_the_future.schema_version = "v99-from-the-future".to_string();
    port.insert(&from_the_future).await.unwrap();

    let owner = port
        .owner_run_for_thread(&thread)
        .await
        .expect("a non-owner newer-schema row must not fail the lookup")
        .expect("the owner exists");
    assert_eq!(owner.run_id, owner_run.run_id);

    // An EARLIER unattributed row this build cannot decode, then a valid attributed run: the
    // attributed run is the owner, and the unreadable row sorts after it and is never decoded.
    let thread = unique_thread("contract-owner-decode-earlier");
    let mut early_unreadable =
        sample_run(&thread, &assistant_id, t0 - chrono::Duration::seconds(1));
    early_unreadable.schema_version = "v99-from-the-future".to_string();
    port.insert(&early_unreadable).await.unwrap();
    port.update_status(
        &early_unreadable.run_id,
        RunStatus::Queued,
        RunStatus::Running,
        contract_timestamp(),
    )
    .await
    .unwrap();
    port.update_status(
        &early_unreadable.run_id,
        RunStatus::Running,
        RunStatus::Completed,
        contract_timestamp(),
    )
    .await
    .unwrap();
    let attributed = sample_attributed_run(&thread, &assistant_id, t0, &acme, "svc-a");
    port.insert(&attributed).await.unwrap();

    let owner = port
        .owner_run_for_thread(&thread)
        .await
        .expect("an unreadable unattributed row must not fail the lookup")
        .expect("the owner exists");
    assert_eq!(owner.run_id, attributed.run_id);
}
