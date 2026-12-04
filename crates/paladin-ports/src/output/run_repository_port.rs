//! Run Repository Port — Persisting and Reading Back `Run`s (D-03)
//!
//! [`RunRepositoryPort`](crate::output::run_repository_port::RunRepositoryPort) is the WHOLE contract every backend adapter
//! (`InMemoryRunRepository`, `SqliteRunRepository`, `PostgresRunRepository`,
//! all `paladin-storage`) implements, defined here up front (interface
//! first) so plans 27-02…27-15 build against a fixed interface rather than
//! growing it incrementally.
//!
//! ## Compare-and-set, never read-modify-write (D-04)
//!
//! [`RunRepositoryPort::update_status`](crate::output::run_repository_port::RunRepositoryPort::update_status) must compile to a single
//! conditional update — `UPDATE runs SET status = ?to WHERE run_id = ?id
//! AND status = ?from` on a SQL backend — never a read-then-write. Zero rows
//! affected is [`RunRepositoryError::IllegalTransition`](crate::output::run_repository_port::RunRepositoryError::IllegalTransition), never a silent
//! no-op. This is what keeps monotonicity true under concurrent workers with
//! no application lock.
//!
//! ## Tenant-scoped listing (D-12)
//!
//! [`RunQuery::scope`](crate::output::run_repository_port::RunQuery::scope) carries the caller's [`RunReadScope`](paladin_core::platform::container::principal::RunReadScope). The default,
//! [`RunReadScope::All`](paladin_core::platform::container::principal::RunReadScope::All), is what every internal caller (the thread-owner
//! lookup, the run inspector, the schedule service) relies on; only the HTTP
//! `GET /runs` handler narrows it, from the authenticated principal. Every
//! adapter applies the scope INSIDE its own query -- a `WHERE tenant_id = ?`
//! predicate in the same statement as the other filters, ahead of `ORDER BY
//! ... LIMIT` -- never by post-filtering a fetched page, so a scoped page is
//! exactly as full as an unscoped one and `next_cursor` keeps walking the
//! keyset with no gap and no overlap.
//!
//! ## Only `insert`/`get`/`update_status`/`record_outcome` are exercised by
//! this slice
//!
//! This plan's tracer test only drives the four methods above; every other
//! method still needs a real (non-`todo!`) implementation on
//! [`crate::output::run_repository_port`]'s in-memory adapter (a few lines
//! over the map each) so plan 27-02's contract suite runs against it
//! unchanged.

use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use thiserror::Error;

use paladin_core::platform::container::allowance::HaltReason;
use paladin_core::platform::container::parley::ParleyResponse;
use paladin_core::platform::container::principal::RunReadScope;
use paladin_core::platform::container::run::{Run, RunCursor, RunId, RunStatus};
use paladin_core::platform::container::waypoint::ThreadId;

/// A page of [`Run`]s returned by [`RunRepositoryPort::list`], ordered
/// `(submitted_at DESC, run_id DESC)`.
#[derive(Debug, Clone)]
pub struct RunPage {
    /// The page's runs, in the documented order.
    pub items: Vec<Run>,
    /// Opaque cursor for the next page, `None` on the last page.
    pub next_cursor: Option<RunCursor>,
}

/// Filter/pagination parameters for [`RunRepositoryPort::list`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunQuery {
    /// Restrict to a single thread.
    pub thread_id: Option<ThreadId>,
    /// Restrict to a single assistant.
    pub assistant_id: Option<String>,
    /// Restrict to a single status.
    pub status: Option<RunStatus>,
    /// Maximum number of items to return.
    pub limit: u32,
    /// Opaque keyset cursor from a previous page's `next_cursor`.
    pub cursor: Option<RunCursor>,
    /// Which runs the caller may see (D-12). `All` (the `Default`) leaves
    /// every existing internal caller unchanged; `Tenant(t)` restricts the
    /// page to runs whose recorded `submitted_by.tenant_id` is `t` and is
    /// applied by every adapter inside its own query -- never by
    /// post-filtering a fetched page -- so `limit` and `next_cursor` stay a
    /// correct keyset walk.
    pub scope: RunReadScope,
}

/// The terminal outcome fields [`RunRepositoryPort::record_outcome`]
/// persists alongside a status transition.
///
/// # Examples
///
/// A spend halt records the typed reason beside the Waypoint to resume from; `error` stays
/// `None` because a halt is a resume point, not a failure:
///
/// ```
/// use paladin_core::platform::container::allowance::HaltReason;
/// use paladin_ports::output::run_repository_port::RunOutcomeRecord;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let outcome = RunOutcomeRecord {
///     final_waypoint_id: Some("wp-halted".to_string()),
///     halt_reason: Some(HaltReason::LedgerUnavailable),
///     ..Default::default()
/// };
/// assert!(outcome.error.is_none());
/// assert_eq!(
///     outcome.halt_reason.as_ref().map(HaltReason::as_str),
///     Some("ledger_unavailable"),
/// );
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RunOutcomeRecord {
    /// The engine's error, for a `Failed` outcome.
    pub error: Option<String>,
    /// The final output, for an `Agent`-kind assistant.
    pub output: Option<serde_json::Value>,
    /// The final Waypoint id reached, if any.
    pub final_waypoint_id: Option<String>,
    /// Why the run halted, for a spend halt (ALLOW-03, Phase 42 D-06). `None` for every outcome
    /// that is not a spend halt. Persisted as the typed [`HaltReason`] (figures as integer
    /// nano-units); an adapter rejects a stored value that is not valid `HaltReason` JSON with
    /// a serialization error on read, never a panic.
    pub halt_reason: Option<HaltReason>,
}

/// Errors returned by [`RunRepositoryPort`] methods (X-06 — structured,
/// never a bare `bool`/`String`).
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum RunRepositoryError {
    /// No run exists with the given id.
    #[error("run not found: {run_id}")]
    NotFound {
        /// The requested run id.
        run_id: RunId,
    },
    /// A CAS [`RunRepositoryPort::update_status`] call affected zero rows.
    #[error("illegal run status transition from {from} to {to}")]
    IllegalTransition {
        /// The status the transition was attempted from.
        from: RunStatus,
        /// The status the transition was attempted to.
        to: RunStatus,
    },
    /// [`RunRepositoryPort::insert`] was rejected because the target thread
    /// already has an active run (D-17/D-18).
    #[error("thread busy: {thread_id}")]
    ThreadBusy {
        /// The busy thread.
        thread_id: ThreadId,
    },
    /// A mutating call was rejected because the run is already terminal.
    #[error("run {run_id} is already terminal ({status})")]
    AlreadyTerminal {
        /// The terminal run.
        run_id: RunId,
        /// Its current (terminal) status.
        status: RunStatus,
    },
    /// The underlying storage backend failed.
    #[error("run repository backend error: {source}")]
    Backend {
        /// The underlying backend error.
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    /// A stored (or to-be-stored) `Run` could not be (de)serialized.
    #[error("run serialization error: {message}")]
    Serialization {
        /// Description of the serialization failure.
        message: String,
    },
    /// A stored `Run` carries a schema version this build does not know how
    /// to read.
    #[error("unsupported run schema version: found {found}")]
    UnknownSchemaVersion {
        /// The schema version found on the stored data.
        found: String,
    },
    /// [`RunRepositoryPort::insert_with_latest`] could not resolve
    /// `latest` because `assistant_id` does not exist, or is soft-deleted
    /// (D-30).
    #[error("unknown or deleted assistant: {assistant_id}")]
    UnknownAssistant {
        /// The assistant reference that could not be resolved.
        assistant_id: String,
    },
}

/// Port trait for persisting and reading back [`Run`]s (D-03).
///
/// # Thread Safety
///
/// Implementations must be `Send + Sync`: runs are inserted, transitioned
/// and read back concurrently across HTTP handlers and worker tasks.
///
/// # Examples
///
/// ```
/// use std::collections::HashMap;
/// use std::sync::Mutex;
///
/// use async_trait::async_trait;
/// use chrono::{DateTime, Utc};
/// use paladin_core::platform::container::parley::ParleyResponse;
/// use paladin_core::platform::container::run::{AssistantRef, Run, RunId, RunStatus};
/// use paladin_core::platform::container::waypoint::ThreadId;
/// use paladin_ports::output::run_repository_port::{
///     RunOutcomeRecord, RunPage, RunQuery, RunRepositoryError, RunRepositoryPort,
/// };
///
/// struct InMemoryRuns {
///     runs: Mutex<HashMap<RunId, Run>>,
/// }
///
/// #[async_trait]
/// impl RunRepositoryPort for InMemoryRuns {
///     async fn insert(&self, run: &Run) -> Result<(), RunRepositoryError> {
///         self.runs
///             .lock()
///             .unwrap()
///             .insert(run.run_id.clone(), run.clone());
///         Ok(())
///     }
///
///     async fn get(&self, run_id: &RunId) -> Result<Option<Run>, RunRepositoryError> {
///         Ok(self.runs.lock().unwrap().get(run_id).cloned())
///     }
///
///     async fn update_status(
///         &self,
///         _run_id: &RunId,
///         _from: RunStatus,
///         _to: RunStatus,
///         _at: DateTime<Utc>,
///     ) -> Result<(), RunRepositoryError> {
///         Ok(())
///     }
///
///     async fn record_outcome(
///         &self,
///         _run_id: &RunId,
///         _outcome: RunOutcomeRecord,
///     ) -> Result<(), RunRepositoryError> {
///         Ok(())
///     }
///
///     async fn transition_with_outcome(
///         &self,
///         run_id: &RunId,
///         from: RunStatus,
///         to: RunStatus,
///         at: DateTime<Utc>,
///         outcome: RunOutcomeRecord,
///     ) -> Result<(), RunRepositoryError> {
///         // One critical section: both checks pass before any field is assigned.
///         let mut runs = self.runs.lock().unwrap();
///         let run = runs
///             .get_mut(run_id)
///             .ok_or_else(|| RunRepositoryError::NotFound {
///                 run_id: run_id.clone(),
///             })?;
///         if run.status != from {
///             return Err(RunRepositoryError::IllegalTransition {
///                 from: run.status,
///                 to,
///             });
///         }
///         RunStatus::try_transition(from, to)
///             .map_err(|_| RunRepositoryError::IllegalTransition { from, to })?;
///         run.status = to;
///         if to.is_terminal() {
///             run.finished_at = Some(at);
///         }
///         run.error = outcome.error;
///         run.output = outcome.output;
///         run.final_waypoint_id = outcome.final_waypoint_id;
///         run.halt_reason = outcome.halt_reason;
///         Ok(())
///     }
///
///     async fn list(&self, query: RunQuery) -> Result<RunPage, RunRepositoryError> {
///         let items = self
///             .runs
///             .lock()
///             .unwrap()
///             .values()
///             .filter(|r| query.thread_id.as_ref().is_none_or(|t| *t == r.thread_id))
///             .cloned()
///             .collect();
///         Ok(RunPage {
///             items,
///             next_cursor: None,
///         })
///     }
///
///     async fn active_run_for_thread(
///         &self,
///         _thread_id: &ThreadId,
///     ) -> Result<Option<Run>, RunRepositoryError> {
///         Ok(None)
///     }
///
///     async fn request_cancel(&self, run_id: &RunId) -> Result<RunStatus, RunRepositoryError> {
///         Err(RunRepositoryError::NotFound {
///             run_id: run_id.clone(),
///         })
///     }
///
///     async fn is_cancel_requested(
///         &self,
///         _thread_id: &ThreadId,
///     ) -> Result<bool, RunRepositoryError> {
///         Ok(false)
///     }
///
///     async fn bump_attempt(&self, _run_id: &RunId) -> Result<u32, RunRepositoryError> {
///         Ok(1)
///     }
///
///     async fn record_resume(
///         &self,
///         _run_id: &RunId,
///         _responses: Vec<ParleyResponse>,
///     ) -> Result<u32, RunRepositoryError> {
///         Ok(1)
///     }
///
///     async fn clear_pending_responses(&self, _run_id: &RunId) -> Result<(), RunRepositoryError> {
///         Ok(())
///     }
/// }
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let repo = InMemoryRuns {
///         runs: Mutex::new(HashMap::new()),
///     };
///     let run = Run::new(
///         RunId::new_v7(),
///         ThreadId::new("thread-1")?,
///         AssistantRef {
///             assistant_id: "assistant-1".to_string(),
///             version: 1,
///         },
///         serde_json::json!({"input": "hello"}),
///     );
///
///     repo.insert(&run).await?;
///     let fetched = repo.get(&run.run_id).await?;
///     assert_eq!(
///         fetched.map(|r| r.run_id),
///         Some(run.run_id.clone()),
///         "the inserted run round-trips back out of get"
///     );
///
///     // A terminal status and its outcome land together, or neither does: the run is
///     // cancelled with its final Waypoint in one call, and a second call from the same
///     // `from` is refused instead of overwriting the first outcome.
///     repo.transition_with_outcome(
///         &run.run_id,
///         RunStatus::Queued,
///         RunStatus::Cancelled,
///         chrono::Utc::now(),
///         RunOutcomeRecord {
///             final_waypoint_id: Some("wp-cancelled".to_string()),
///             ..Default::default()
///         },
///     )
///     .await?;
///     let cancelled = repo.get(&run.run_id).await?.ok_or("run is stored")?;
///     assert_eq!(cancelled.status, RunStatus::Cancelled);
///     assert_eq!(cancelled.final_waypoint_id.as_deref(), Some("wp-cancelled"));
///     let refused = repo
///         .transition_with_outcome(
///             &run.run_id,
///             RunStatus::Queued,
///             RunStatus::Cancelled,
///             chrono::Utc::now(),
///             RunOutcomeRecord::default(),
///         )
///         .await;
///     assert!(matches!(
///         refused,
///         Err(RunRepositoryError::IllegalTransition { .. })
///     ));
///
///     // `owner_run_for_thread` is not implemented above: the trait's default body answers it
///     // by paging `list`. A thread with one run is owned by that run; a thread with none has
///     // no owner.
///     let owner = repo.owner_run_for_thread(&run.thread_id).await?;
///     assert_eq!(owner.map(|r| r.run_id), Some(run.run_id.clone()));
///     let unused = ThreadId::new("thread-without-runs")?;
///     assert!(repo.owner_run_for_thread(&unused).await?.is_none());
///     Ok(())
/// }
/// ```
#[async_trait]
pub trait RunRepositoryPort: Send + Sync {
    /// Persist a newly submitted `Run`.
    ///
    /// # Errors
    ///
    /// Returns [`RunRepositoryError::ThreadBusy`] when `run.thread_id`
    /// already has an active run (`Queued`, `Running` or `AwaitingInput`,
    /// D-18).
    async fn insert(&self, run: &Run) -> Result<(), RunRepositoryError>;

    /// Load a run by id. `Ok(None)` if it does not exist — never an error on
    /// its own.
    async fn get(&self, run_id: &RunId) -> Result<Option<Run>, RunRepositoryError>;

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

    /// Record a run's terminal outcome fields alongside (but not instead of)
    /// its own [`update_status`](Self::update_status) call.
    ///
    /// Terminal transitions go through
    /// [`transition_with_outcome`](Self::transition_with_outcome), which writes the status and
    /// the outcome together. This method stays for compatibility and has no in-tree terminal
    /// caller after Phase 61; it is not deprecated, because removing it would be another
    /// breaking change to this port.
    async fn record_outcome(
        &self,
        run_id: &RunId,
        outcome: RunOutcomeRecord,
    ) -> Result<(), RunRepositoryError>;

    /// Apply a status transition and the run's outcome in ONE atomic compare-and-set step
    /// (FIXES-07, 57-REVIEW CR-01).
    ///
    /// On success the row has, in a single step: status `to`; `started_at = at` when `to` is
    /// [`RunStatus::Running`]; `finished_at = at` when `to` is terminal; and all four
    /// [`RunOutcomeRecord`] fields REPLACED by the values given (a `None` clears the field).
    /// Legality is checked with [`RunStatus::try_transition`]. On any error nothing is
    /// written, so no reader ever sees `to` without its outcome, or the outcome without `to`,
    /// and a second terminal call can never overwrite the first outcome.
    ///
    /// # Implementor contract
    ///
    /// Implement this as one SQL statement or transaction, or one critical section, that
    /// matches the row on both `run_id` and the expected status `from`. It has no provided
    /// body on purpose: a fallback of [`update_status`](Self::update_status) then
    /// [`record_outcome`](Self::record_outcome) is two writes, and the second one failing
    /// leaves a terminal row with no outcome, which is the defect this method removes.
    ///
    /// # Legacy rows
    ///
    /// Rows written by v0.11.x as `Completed` or `Failed` through `update_status` alone, with
    /// the outcome write lost, predate this method. Their outcome is unrecoverable. They read
    /// back through [`get`](Self::get) with `error`, `output`, `final_waypoint_id` and
    /// `halt_reason` all `None`, and every reader must accept that.
    ///
    /// # Errors
    ///
    /// Returns [`RunRepositoryError::IllegalTransition`] when the row's current status is not
    /// `from` or when `from` -> `to` is not a legal edge, [`RunRepositoryError::NotFound`]
    /// when `run_id` does not exist, [`RunRepositoryError::Serialization`] when an outcome
    /// field cannot be encoded by the adapter, and [`RunRepositoryError::Backend`] for a
    /// storage failure.
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin_core::platform::container::run::{RunId, RunStatus};
    /// use paladin_ports::output::run_repository_port::{
    ///     RunOutcomeRecord, RunRepositoryError, RunRepositoryPort,
    /// };
    ///
    /// # async fn finish(
    /// #     repo: &dyn RunRepositoryPort,
    /// #     run_id: &RunId,
    /// # ) -> Result<(), RunRepositoryError> {
    /// repo.transition_with_outcome(
    ///     run_id,
    ///     RunStatus::Running,
    ///     RunStatus::Completed,
    ///     chrono::Utc::now(),
    ///     RunOutcomeRecord {
    ///         output: Some(serde_json::json!({ "answer": 42 })),
    ///         ..Default::default()
    ///     },
    /// )
    /// .await?;
    /// # Ok(())
    /// # }
    /// ```
    async fn transition_with_outcome(
        &self,
        run_id: &RunId,
        from: RunStatus,
        to: RunStatus,
        at: DateTime<Utc>,
        outcome: RunOutcomeRecord,
    ) -> Result<(), RunRepositoryError>;

    /// Page through runs matching `query`, ordered `(submitted_at DESC,
    /// run_id DESC)`.
    ///
    /// `query.scope` (D-12) is a predicate inside the adapter's own query --
    /// on a SQL backend a `WHERE tenant_id = ?` clause in the same statement
    /// as the other filters, before `ORDER BY ... LIMIT` -- never a Rust
    /// post-filter over a fetched page, so `limit` and `next_cursor` remain
    /// a correct keyset walk under [`RunReadScope::Tenant`].
    /// [`RunReadScope::All`] (the default) adds no predicate at all.
    async fn list(&self, query: RunQuery) -> Result<RunPage, RunRepositoryError>;

    /// The thread's currently active run (`Queued`, `Running` or
    /// `AwaitingInput`), if any.
    async fn active_run_for_thread(
        &self,
        thread_id: &ThreadId,
    ) -> Result<Option<Run>, RunRepositoryError>;

    /// The thread's **owner run**: the one run whose attribution decides which tenant the
    /// thread belongs to.
    ///
    /// The owner is the earliest run that carries `submitted_by`, ordered `(submitted_at
    /// ASC, run_id ASC)`. When no run on the thread is attributed, it is the earliest run
    /// overall (an unattributed one), so a thread that only a schedule ever ran stays
    /// Admin-only and a tenant cannot claim it as a brand-new thread. `Ok(None)` means
    /// exactly one thing: the thread has no run at all.
    ///
    /// Why the earliest attributed run (ADR-0063 as amended by Phase 57 D-02): a run added
    /// to the thread later, whether by an Admin forking it, by a schedule (`submitted_by:
    /// None`) or by another tenant, must never move or hide the thread. A recency rule
    /// let any of those do so.
    ///
    /// This is an internal authorization read: it always reads the unrestricted scope
    /// ([`RunReadScope::All`]), never the caller's. The caller then judges the result
    /// with `RunReadScope::permits_thread`.
    ///
    /// # Default implementation
    ///
    /// Pages [`list`](Self::list) for the thread (`limit: 100`, following `next_cursor`
    /// until it is `None`) and keeps the best candidate by the key above (attributed
    /// first, then `submitted_at`, then `run_id`). It therefore decodes every run on the
    /// thread, so one unreadable row anywhere fails the lookup. That is acceptable for a
    /// third-party implementor, and it means adding this method does not break any
    /// pre-existing implementor of this trait (X-10.4). The three real adapters override
    /// it with a single-row read (`LIMIT 1`) so a corrupt or newer-schema row that is not
    /// the owner cannot fail the lookup.
    ///
    /// # Errors
    ///
    /// Returns [`RunRepositoryError::Backend`] when the store fails, and
    /// [`RunRepositoryError::Serialization`] or [`RunRepositoryError::UnknownSchemaVersion`]
    /// when a row the lookup has to decode is unreadable (for the default implementation,
    /// any run on the thread; for a single-row override, the owner run only).
    async fn owner_run_for_thread(
        &self,
        thread_id: &ThreadId,
    ) -> Result<Option<Run>, RunRepositoryError> {
        let mut owner: Option<Run> = None;
        let mut cursor: Option<RunCursor> = None;
        loop {
            let page = self
                .list(RunQuery {
                    thread_id: Some(thread_id.clone()),
                    limit: 100,
                    cursor: cursor.take(),
                    ..Default::default()
                })
                .await?;
            for run in page.items {
                let earlier = owner
                    .as_ref()
                    .is_none_or(|best| owner_order_key(&run) < owner_order_key(best));
                if earlier {
                    owner = Some(run);
                }
            }
            match page.next_cursor {
                Some(next) => cursor = Some(next),
                None => return Ok(owner),
            }
        }
    }

    /// Idempotently request cancellation of `run_id`, returning its current
    /// status. `AlreadyTerminal` on a terminal run.
    async fn request_cancel(&self, run_id: &RunId) -> Result<RunStatus, RunRepositoryError>;

    /// Whether `thread_id`'s active run has a cancellation requested.
    async fn is_cancel_requested(&self, thread_id: &ThreadId) -> Result<bool, RunRepositoryError>;

    /// Increment and return `run_id`'s `attempt` counter (redelivery path).
    async fn bump_attempt(&self, run_id: &RunId) -> Result<u32, RunRepositoryError>;

    /// Record a resume's responses onto `run_id` (only legal from
    /// `AwaitingInput`), incrementing `attempt` and returning the new value.
    async fn record_resume(
        &self,
        run_id: &RunId,
        responses: Vec<ParleyResponse>,
    ) -> Result<u32, RunRepositoryError>;

    /// Clear `run_id`'s parked `pending_responses` (after a worker consumes
    /// them).
    async fn clear_pending_responses(&self, run_id: &RunId) -> Result<(), RunRepositoryError>;

    /// Insert `run`, resolving and freezing its `assistant.version` onto the
    /// row from the referenced assistant's CURRENT `latest` inside the same
    /// insert (D-30) — `run.assistant.version` as passed in is ignored for
    /// this resolution. Returns the resolved version.
    ///
    /// A concrete adapter with an assistant repository wired in (all of
    /// `InMemoryRunRepository::with_assistants`, `SqliteRunRepository`,
    /// `PostgresRunRepository`) does this atomically: a concurrent
    /// `AssistantRepositoryPort::append_version` call is observed either
    /// strictly before or strictly after this call, never torn.
    ///
    /// # Default implementation
    ///
    /// Inserts `run` as-is, using its already-set `assistant.version`
    /// verbatim rather than resolving `latest` — this is the correct
    /// fallback for a test double or a repository with no assistant concept
    /// wired in, and it means adding this method does not break any
    /// pre-existing implementor of this trait (X-10.4). Override it to get
    /// the real freeze-at-submit resolution.
    ///
    /// # Errors
    ///
    /// Returns [`RunRepositoryError::UnknownAssistant`] when
    /// `run.assistant.assistant_id` does not exist or is soft-deleted (real
    /// overrides only — the default never returns this), and
    /// [`RunRepositoryError::ThreadBusy`] under the same condition
    /// [`insert`](Self::insert) does.
    async fn insert_with_latest(&self, run: &Run) -> Result<u32, RunRepositoryError> {
        self.insert(run).await?;
        Ok(run.assistant.version)
    }
}

/// The ordering key behind [`RunRepositoryPort::owner_run_for_thread`]: attributed runs
/// sort before unattributed ones, then oldest `submitted_at`, then smallest `run_id`.
fn owner_order_key(run: &Run) -> (bool, DateTime<Utc>, &str) {
    (
        run.submitted_by.is_none(),
        run.submitted_at,
        run.run_id.as_str(),
    )
}

/// A no-op lease duration placeholder some call sites need — re-exported so
/// adapters share one `Duration` type without each importing `std::time`
/// under a different alias.
pub type LeaseDuration = Duration;

#[cfg(test)]
mod tests {
    use super::*;
    use paladin_core::platform::container::principal::{RunAttribution, TenantId};
    use paladin_core::platform::container::run::AssistantRef;
    use std::sync::Arc;

    /// A minimal mock, mirroring `waypoint_port.rs`'s `MockWaypointStore`
    /// convention: proves the trait is implementable and object-safe.
    struct MockRepository;

    #[async_trait]
    impl RunRepositoryPort for MockRepository {
        async fn insert(&self, _run: &Run) -> Result<(), RunRepositoryError> {
            Ok(())
        }

        async fn get(&self, _run_id: &RunId) -> Result<Option<Run>, RunRepositoryError> {
            Ok(None)
        }

        async fn update_status(
            &self,
            _run_id: &RunId,
            _from: RunStatus,
            _to: RunStatus,
            _at: DateTime<Utc>,
        ) -> Result<(), RunRepositoryError> {
            Ok(())
        }

        async fn record_outcome(
            &self,
            _run_id: &RunId,
            _outcome: RunOutcomeRecord,
        ) -> Result<(), RunRepositoryError> {
            Ok(())
        }

        async fn transition_with_outcome(
            &self,
            _run_id: &RunId,
            _from: RunStatus,
            _to: RunStatus,
            _at: DateTime<Utc>,
            _outcome: RunOutcomeRecord,
        ) -> Result<(), RunRepositoryError> {
            Ok(())
        }

        async fn list(&self, _query: RunQuery) -> Result<RunPage, RunRepositoryError> {
            Ok(RunPage {
                items: vec![],
                next_cursor: None,
            })
        }

        async fn active_run_for_thread(
            &self,
            _thread_id: &ThreadId,
        ) -> Result<Option<Run>, RunRepositoryError> {
            Ok(None)
        }

        async fn request_cancel(&self, run_id: &RunId) -> Result<RunStatus, RunRepositoryError> {
            Err(RunRepositoryError::NotFound {
                run_id: run_id.clone(),
            })
        }

        async fn is_cancel_requested(
            &self,
            _thread_id: &ThreadId,
        ) -> Result<bool, RunRepositoryError> {
            Ok(false)
        }

        async fn bump_attempt(&self, _run_id: &RunId) -> Result<u32, RunRepositoryError> {
            Ok(1)
        }

        async fn record_resume(
            &self,
            _run_id: &RunId,
            _responses: Vec<ParleyResponse>,
        ) -> Result<u32, RunRepositoryError> {
            Ok(1)
        }

        async fn clear_pending_responses(&self, _run_id: &RunId) -> Result<(), RunRepositoryError> {
            Ok(())
        }
    }

    #[test]
    fn trait_is_object_safe() {
        let _: Option<Arc<dyn RunRepositoryPort>> = None;
    }

    #[tokio::test]
    async fn mock_repository_implements_trait() {
        let repo = MockRepository;
        let thread = ThreadId::new("t1").unwrap();
        assert!(repo.get(&RunId::new_v7()).await.unwrap().is_none());
        assert!(repo.active_run_for_thread(&thread).await.unwrap().is_none());
        assert!(!repo.is_cancel_requested(&thread).await.unwrap());
    }

    #[test]
    fn run_query_default_has_no_filters() {
        let query = RunQuery::default();
        assert!(query.thread_id.is_none());
        assert!(query.assistant_id.is_none());
        assert!(query.status.is_none());
        assert!(query.cursor.is_none());
    }

    #[test]
    fn run_outcome_record_default_is_empty() {
        let record = RunOutcomeRecord::default();
        assert!(record.error.is_none());
        assert!(record.output.is_none());
        assert!(record.final_waypoint_id.is_none());
    }

    #[test]
    fn assistant_ref_is_reachable_from_this_module_scope() {
        // Sanity check that the port module's imports compile against the
        // full `paladin-core` run type set this trait's methods reference.
        let reference = AssistantRef {
            assistant_id: "a".to_string(),
            version: 1,
        };
        assert_eq!(reference.version, 1);
    }

    #[tokio::test]
    async fn default_impl_of_the_latest_freezing_insert_method_inserts_verbatim() {
        // MockRepository does not override `insert_with_latest`, so this
        // proves the DEFAULT method (X-10.4: adding a required method here
        // would have broken every pre-existing implementor) inserts the run
        // as-is and returns its already-set `assistant.version`, never
        // resolving a `latest` it has no concept of.
        let repo = MockRepository;
        let run = Run::new(
            RunId::new_v7(),
            ThreadId::new("t-insert-with-latest-default").unwrap(),
            AssistantRef {
                assistant_id: "a1".to_string(),
                version: 7,
            },
            serde_json::json!({}),
        );
        let resolved = repo.insert_with_latest(&run).await.unwrap();
        assert_eq!(resolved, 7);
    }

    /// A repository whose `list` serves two fixed pages, recording each call, so the
    /// default `owner_run_for_thread` can be shown to follow `next_cursor` to the end.
    struct PagedRepository {
        first_page: Vec<Run>,
        second_page: Vec<Run>,
        queries: std::sync::Mutex<Vec<RunQuery>>,
    }

    #[async_trait]
    impl RunRepositoryPort for PagedRepository {
        async fn insert(&self, _run: &Run) -> Result<(), RunRepositoryError> {
            Ok(())
        }

        async fn get(&self, _run_id: &RunId) -> Result<Option<Run>, RunRepositoryError> {
            Ok(None)
        }

        async fn update_status(
            &self,
            _run_id: &RunId,
            _from: RunStatus,
            _to: RunStatus,
            _at: DateTime<Utc>,
        ) -> Result<(), RunRepositoryError> {
            Ok(())
        }

        async fn record_outcome(
            &self,
            _run_id: &RunId,
            _outcome: RunOutcomeRecord,
        ) -> Result<(), RunRepositoryError> {
            Ok(())
        }

        async fn transition_with_outcome(
            &self,
            _run_id: &RunId,
            _from: RunStatus,
            _to: RunStatus,
            _at: DateTime<Utc>,
            _outcome: RunOutcomeRecord,
        ) -> Result<(), RunRepositoryError> {
            Ok(())
        }

        async fn list(&self, query: RunQuery) -> Result<RunPage, RunRepositoryError> {
            let on_first_page = query.cursor.is_none();
            let next_cursor = on_first_page.then(|| RunCursor {
                submitted_at: Utc::now(),
                run_id: RunId::new_v7(),
            });
            self.queries.lock().unwrap().push(query);
            let items = if on_first_page {
                self.first_page.clone()
            } else {
                self.second_page.clone()
            };
            Ok(RunPage { items, next_cursor })
        }

        async fn active_run_for_thread(
            &self,
            _thread_id: &ThreadId,
        ) -> Result<Option<Run>, RunRepositoryError> {
            Ok(None)
        }

        async fn request_cancel(&self, run_id: &RunId) -> Result<RunStatus, RunRepositoryError> {
            Err(RunRepositoryError::NotFound {
                run_id: run_id.clone(),
            })
        }

        async fn is_cancel_requested(
            &self,
            _thread_id: &ThreadId,
        ) -> Result<bool, RunRepositoryError> {
            Ok(false)
        }

        async fn bump_attempt(&self, _run_id: &RunId) -> Result<u32, RunRepositoryError> {
            Ok(1)
        }

        async fn record_resume(
            &self,
            _run_id: &RunId,
            _responses: Vec<ParleyResponse>,
        ) -> Result<u32, RunRepositoryError> {
            Ok(1)
        }

        async fn clear_pending_responses(&self, _run_id: &RunId) -> Result<(), RunRepositoryError> {
            Ok(())
        }
    }

    fn run_at(
        thread: &ThreadId,
        submitted_at: DateTime<Utc>,
        tenant: Option<&str>,
    ) -> Result<Run, Box<dyn std::error::Error>> {
        let mut run = Run::new(
            RunId::new_v7(),
            thread.clone(),
            AssistantRef {
                assistant_id: "a1".to_string(),
                version: 1,
            },
            serde_json::json!({}),
        );
        run.submitted_at = submitted_at;
        if let Some(tenant) = tenant {
            run = run.with_submitted_by(RunAttribution::new(TenantId::new(tenant)?, "key"));
        }
        Ok(run)
    }

    #[tokio::test]
    async fn default_impl_of_owner_run_for_thread_walks_every_page()
    -> Result<(), Box<dyn std::error::Error>> {
        // PagedRepository does not override `owner_run_for_thread`, so this proves the DEFAULT
        // follows `next_cursor` to the last page, and that the earliest ATTRIBUTED run beats
        // both an earlier unattributed run and a later attributed one, wherever they sit.
        let thread = ThreadId::new("t-owner-default")?;
        let t0 = Utc::now();
        let unattributed_first = run_at(&thread, t0, None)?;
        let late_attributed = run_at(&thread, t0 + chrono::Duration::seconds(5), Some("late"))?;
        let owner = run_at(&thread, t0 + chrono::Duration::seconds(1), Some("acme"))?;
        let repo = PagedRepository {
            first_page: vec![late_attributed, unattributed_first],
            second_page: vec![owner.clone()],
            queries: std::sync::Mutex::new(Vec::new()),
        };

        let found = repo.owner_run_for_thread(&thread).await?;
        assert_eq!(found.map(|r| r.run_id), Some(owner.run_id));

        let queries = repo.queries.lock().unwrap();
        assert_eq!(queries.len(), 2, "both pages are read");
        assert!(
            queries
                .iter()
                .all(|q| q.thread_id.as_ref() == Some(&thread))
        );
        assert!(queries.iter().all(|q| q.limit == 100));
        assert!(queries.iter().all(|q| q.scope == RunReadScope::All));
        assert!(queries[0].cursor.is_none() && queries[1].cursor.is_some());
        Ok(())
    }

    #[tokio::test]
    async fn default_impl_of_owner_run_for_thread_falls_back_to_the_earliest_unattributed_run()
    -> Result<(), Box<dyn std::error::Error>> {
        let thread = ThreadId::new("t-owner-default-fallback")?;
        let t0 = Utc::now();
        let earliest = run_at(&thread, t0, None)?;
        let later = run_at(&thread, t0 + chrono::Duration::seconds(1), None)?;
        let repo = PagedRepository {
            first_page: vec![later],
            second_page: vec![earliest.clone()],
            queries: std::sync::Mutex::new(Vec::new()),
        };

        let found = repo.owner_run_for_thread(&thread).await?;
        assert_eq!(found.map(|r| r.run_id), Some(earliest.run_id));

        // A repository with no run on the thread has no owner.
        assert!(
            MockRepository
                .owner_run_for_thread(&thread)
                .await?
                .is_none()
        );
        Ok(())
    }
}
