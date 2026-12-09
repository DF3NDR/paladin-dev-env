/*
SQLite Run Repository

Concrete `RunRepositoryPort` implementation over SQLite (PLAT-01, PLAT-02,
D-03, D-04, D-17). Every status write is a single compare-and-set `UPDATE
... WHERE status = ?from` (D-04, Pattern 1); `insert`'s unique-constraint
violation on `idx_runs_thread_active` maps to `ThreadBusy` via
`DatabaseError::is_unique_violation()` BEFORE the generic error wrap
(D-17, 27-RESEARCH.md Pattern 2) -- `wrap_error` itself never sees that
class of error, unlike the waypoint adapters' collapse-everything helper.
Every statement uses bound parameters or `sqlx::QueryBuilder`'s
`push_bind`; no query string is ever built by formatting a caller-supplied
value into it. Migrations follow the versioned-file convention at
`crates/paladin-storage/migrations/sqlite/` (D-03), embedded at compile
time via `sqlx::migrate!` and applied automatically on construction.
*/

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::sqlite::{Sqlite, SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use sqlx::{QueryBuilder, Row, sqlite::SqliteRow};
use std::str::FromStr;

use paladin_core::platform::container::allowance::HaltReason;
use paladin_core::platform::container::parley::ParleyResponse;
use paladin_core::platform::container::principal::{RunAttribution, RunReadScope, TenantId};
use paladin_core::platform::container::run::{
    AssistantRef, ForkSpec, RUN_SCHEMA_VERSION, Run, RunCursor, RunId, RunStatus, WebhookSpec,
};
use paladin_core::platform::container::waypoint::ThreadId;
use paladin_ports::output::run_repository_port::{
    RunOutcomeRecord, RunPage, RunQuery, RunRepositoryError, RunRepositoryPort,
};

use crate::waypoint::redact::redact_database_url_password;

// Every top-level query string below is a plain `&'static str` literal (or,
// for `list`'s dynamic filters, an `sqlx::QueryBuilder` seeded with one) --
// never a runtime string-formatting call building a SQL keyword's text --
// so no caller-supplied value can ever be interpolated into SQL text. The
// `('queued','running','awaiting_input')` busy set appears verbatim in
// three of these constants AND in `idx_runs_thread_active`
// (migration `002_create_runs_table.sql`, D-18): keep all four in sync if
// the busy set ever changes.

const INSERT_RUN: &str = "INSERT INTO runs \
     (run_id, thread_id, assistant_id, assistant_version, status, input, submitted_at, \
      started_at, finished_at, attempt, cancel_requested, error, webhook, pending_responses, \
      fork_from, output, final_waypoint_id, schema_version, tenant_id, api_key_id, \
      halt_reason) \
     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)";

const SELECT_RUN_BY_ID: &str = "SELECT run_id, thread_id, assistant_id, assistant_version, \
     status, input, submitted_at, started_at, finished_at, attempt, cancel_requested, error, \
     webhook, pending_responses, fork_from, output, final_waypoint_id, schema_version, \
     tenant_id, api_key_id, halt_reason \
     FROM runs WHERE run_id = ?";

const SELECT_ACTIVE_RUN_FOR_THREAD: &str = "SELECT run_id, thread_id, assistant_id, \
     assistant_version, status, input, submitted_at, started_at, finished_at, attempt, \
     cancel_requested, error, webhook, pending_responses, fork_from, output, \
     final_waypoint_id, schema_version, tenant_id, api_key_id, halt_reason FROM runs \
     WHERE thread_id = ? \
     AND status IN ('queued','running','awaiting_input') LIMIT 1";

/// Phase 57 D-02: a thread's OWNER run in ONE row. Attributed runs sort first
/// (`tenant_id IS NULL` is 0 for them, 1 for an unattributed run), then the oldest
/// `submitted_at`, then the smallest `run_id` -- the exact reverse of `list`'s
/// `submitted_at DESC, run_id DESC`. `LIMIT 1` is the point (row 86): only the owner row is
/// ever decoded, so an unreadable or newer-schema row that is not the owner cannot fail the
/// lookup. No caller value is interpolated; `thread_id` is bound.
const SELECT_OWNER_RUN_FOR_THREAD: &str = "SELECT run_id, thread_id, assistant_id, \
     assistant_version, status, input, submitted_at, started_at, finished_at, attempt, \
     cancel_requested, error, webhook, pending_responses, fork_from, output, \
     final_waypoint_id, schema_version, tenant_id, api_key_id, halt_reason FROM runs \
     WHERE thread_id = ? \
     ORDER BY (tenant_id IS NULL) ASC, submitted_at ASC, run_id ASC LIMIT 1";

const UPDATE_REQUEST_CANCEL: &str = "UPDATE runs SET cancel_requested = 1 WHERE run_id = ? \
     AND status IN ('queued','running','awaiting_input')";

const SELECT_CANCEL_REQUESTED_FOR_ACTIVE_THREAD: &str = "SELECT cancel_requested FROM runs \
     WHERE thread_id = ? AND status IN ('queued','running','awaiting_input') LIMIT 1";

const LIST_SELECT_PREFIX: &str = "SELECT run_id, thread_id, assistant_id, assistant_version, \
     status, input, submitted_at, started_at, finished_at, attempt, cancel_requested, error, \
     webhook, pending_responses, fork_from, output, final_waypoint_id, schema_version, \
     tenant_id, api_key_id, halt_reason \
     FROM runs WHERE 1 = 1";

/// D-30: resolves and freezes `assistant_version` onto the new row from the
/// referenced assistant's CURRENT `latest` inside this ONE statement --
/// `assistant_version` is never a bound parameter, it is `a.latest`,
/// selected atomically alongside every other column. Zero rows affected
/// means the `WHERE` clause found no matching, non-deleted assistant row
/// (`RunRepositoryError::UnknownAssistant`, checked by the caller); a
/// unique-constraint violation on `idx_runs_thread_active` (the run WOULD
/// have inserted, but the thread is busy) surfaces as a `sqlx::Error` and is
/// mapped to `ThreadBusy` by the same `map_insert_error` `insert` uses.
const INSERT_RUN_WITH_LATEST: &str = "INSERT INTO runs \
     (run_id, thread_id, assistant_id, assistant_version, status, input, submitted_at, \
      started_at, finished_at, attempt, cancel_requested, error, webhook, pending_responses, \
      fork_from, output, final_waypoint_id, schema_version, tenant_id, api_key_id, \
      halt_reason) \
     SELECT ?, ?, ?, a.latest, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ? \
     FROM assistants a WHERE a.assistant_id = ? AND a.deleted_at IS NULL";

const SELECT_RESOLVED_ASSISTANT_VERSION: &str =
    "SELECT assistant_version FROM runs WHERE run_id = ?";

static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("migrations/sqlite");

/// SQLite `RunRepositoryPort` implementation (PLAT-01, Tier 1: always
/// exercised in CI, no external service required).
#[derive(Debug)]
pub struct SqliteRunRepository {
    pool: SqlitePool,
    /// Kept so every error this store returns can be redacted of the
    /// connection URL's password, not just construction-time connection
    /// errors -- mirrors `SqliteWaypointStore`'s rationale (T-22-18).
    database_url: String,
}

impl SqliteRunRepository {
    /// Connect to `database_url`, creating the database file if missing, and
    /// apply the versioned migration. Safe to call more than once against
    /// the same database file: the migration is idempotent (`CREATE TABLE
    /// IF NOT EXISTS`/`CREATE INDEX IF NOT EXISTS`) and
    /// `sqlx::migrate::Migrator` itself tracks applied versions.
    pub async fn new(database_url: &str) -> Result<Self, RunRepositoryError> {
        let options = SqliteConnectOptions::from_str(database_url)
            .map_err(|e| Self::wrap(database_url, e))?
            .create_if_missing(true);

        let pool = SqlitePoolOptions::new()
            .connect_with(options)
            .await
            .map_err(|e| Self::wrap(database_url, e))?;

        MIGRATOR
            .run(&pool)
            .await
            .map_err(|e| Self::wrap(database_url, e))?;

        Ok(Self {
            pool,
            database_url: database_url.to_string(),
        })
    }

    /// Connect over a shared on-disk file with WAL journaling, so multiple
    /// pooled connections (needed for the true-concurrency stress test,
    /// D-52) observe each other's writes -- unlike `new`, which callers use
    /// with `sqlite::memory:` and a single connection. Test-only: production
    /// callers always go through `new`.
    #[cfg(test)]
    async fn new_shared_file(database_url: &str) -> Result<Self, RunRepositoryError> {
        let options = SqliteConnectOptions::from_str(database_url)
            .map_err(|e| Self::wrap(database_url, e))?
            .create_if_missing(true)
            .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal);

        let pool = SqlitePoolOptions::new()
            .connect_with(options)
            .await
            .map_err(|e| Self::wrap(database_url, e))?;

        MIGRATOR
            .run(&pool)
            .await
            .map_err(|e| Self::wrap(database_url, e))?;

        Ok(Self {
            pool,
            database_url: database_url.to_string(),
        })
    }

    /// Wrap a driver/migration error into `RunRepositoryError::Backend`,
    /// with the connection URL's password redacted from the error text
    /// first (redact before any truncation, per this project's security
    /// instructions).
    fn wrap(database_url: &str, err: impl std::error::Error) -> RunRepositoryError {
        let redacted = redact_database_url_password(&err.to_string(), database_url);
        RunRepositoryError::Backend {
            source: redacted.into(),
        }
    }

    fn wrap_error(&self, err: sqlx::Error) -> RunRepositoryError {
        Self::wrap(&self.database_url, err)
    }

    /// Map an `insert` failure: a unique-constraint violation on
    /// `idx_runs_thread_active` is `ThreadBusy` (D-17) -- checked BEFORE the
    /// generic wrap, per 27-RESEARCH.md Pattern 2. Every other `sqlx::Error`
    /// falls through to the generic `Backend` wrap.
    fn map_insert_error(&self, err: sqlx::Error, thread_id: &ThreadId) -> RunRepositoryError {
        match &err {
            sqlx::Error::Database(db_err) if db_err.is_unique_violation() => {
                RunRepositoryError::ThreadBusy {
                    thread_id: thread_id.clone(),
                }
            }
            _ => self.wrap_error(err),
        }
    }

    /// `SELECT status FROM runs WHERE run_id = ?`, `None` if the row does
    /// not exist -- used to distinguish `NotFound` from a CAS-affected-zero
    /// -rows failure across `update_status`/`request_cancel`/`record_resume`.
    async fn current_status(
        &self,
        run_id: &RunId,
    ) -> Result<Option<RunStatus>, RunRepositoryError> {
        let row = sqlx::query("SELECT status FROM runs WHERE run_id = ?")
            .bind(run_id.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| self.wrap_error(e))?;
        match row {
            Some(row) => {
                let status_str: String = row
                    .try_get("status")
                    .map_err(|e| RunRepositoryError::Backend { source: e.into() })?;
                let status = RunStatus::from_str(&status_str).map_err(|e| {
                    RunRepositoryError::Serialization {
                        message: e.to_string(),
                    }
                })?;
                Ok(Some(status))
            }
            None => Ok(None),
        }
    }

    /// Deserialize a full `Run` from a `runs` row, enforcing the
    /// schema-version check (X-04): a row written by an unrecognised newer
    /// release maps to `UnknownSchemaVersion` rather than a
    /// structurally-successful misparse.
    fn row_to_run(row: &SqliteRow) -> Result<Run, RunRepositoryError> {
        let backend_err = |e: sqlx::Error| RunRepositoryError::Backend { source: e.into() };
        let ser_err = |e: serde_json::Error| RunRepositoryError::Serialization {
            message: e.to_string(),
        };

        let run_id_str: String = row.try_get("run_id").map_err(backend_err)?;
        let run_id = RunId::parse(run_id_str).map_err(|e| RunRepositoryError::Serialization {
            message: format!("invalid run_id: {e}"),
        })?;

        let thread_id_str: String = row.try_get("thread_id").map_err(backend_err)?;
        let thread_id =
            ThreadId::new(thread_id_str).map_err(|e| RunRepositoryError::Serialization {
                message: format!("invalid thread_id: {e}"),
            })?;

        let assistant_id: String = row.try_get("assistant_id").map_err(backend_err)?;
        let assistant_version: i64 = row.try_get("assistant_version").map_err(backend_err)?;

        let status_str: String = row.try_get("status").map_err(backend_err)?;
        let status =
            RunStatus::from_str(&status_str).map_err(|e| RunRepositoryError::Serialization {
                message: e.to_string(),
            })?;

        let input_str: String = row.try_get("input").map_err(backend_err)?;
        let input: serde_json::Value = serde_json::from_str(&input_str).map_err(ser_err)?;

        let submitted_at: DateTime<Utc> = row.try_get("submitted_at").map_err(backend_err)?;
        let started_at: Option<DateTime<Utc>> = row.try_get("started_at").map_err(backend_err)?;
        let finished_at: Option<DateTime<Utc>> = row.try_get("finished_at").map_err(backend_err)?;

        let attempt: i64 = row.try_get("attempt").map_err(backend_err)?;
        let cancel_requested: i64 = row.try_get("cancel_requested").map_err(backend_err)?;
        let error: Option<String> = row.try_get("error").map_err(backend_err)?;

        let webhook_str: Option<String> = row.try_get("webhook").map_err(backend_err)?;
        let webhook: Option<WebhookSpec> = webhook_str
            .map(|s| serde_json::from_str(&s))
            .transpose()
            .map_err(ser_err)?;

        let pending_responses_str: String =
            row.try_get("pending_responses").map_err(backend_err)?;
        let pending_responses: Vec<ParleyResponse> =
            serde_json::from_str(&pending_responses_str).map_err(ser_err)?;

        let fork_from_str: Option<String> = row.try_get("fork_from").map_err(backend_err)?;
        let fork_from: Option<ForkSpec> = fork_from_str
            .map(|s| serde_json::from_str(&s))
            .transpose()
            .map_err(ser_err)?;

        let output_str: Option<String> = row.try_get("output").map_err(backend_err)?;
        let output: Option<serde_json::Value> = output_str
            .map(|s| serde_json::from_str(&s))
            .transpose()
            .map_err(ser_err)?;

        let final_waypoint_id: Option<String> =
            row.try_get("final_waypoint_id").map_err(backend_err)?;
        let schema_version: String = row.try_get("schema_version").map_err(backend_err)?;

        if schema_version != RUN_SCHEMA_VERSION {
            return Err(RunRepositoryError::UnknownSchemaVersion {
                found: schema_version,
            });
        }

        let tenant_id_str: Option<String> = row.try_get("tenant_id").map_err(backend_err)?;
        let api_key_id: Option<String> = row.try_get("api_key_id").map_err(backend_err)?;
        let submitted_by = match (tenant_id_str, api_key_id) {
            (Some(tenant_id_str), Some(api_key_id)) => {
                let tenant_id = TenantId::new(tenant_id_str).map_err(|e| {
                    RunRepositoryError::Serialization {
                        message: format!("invalid tenant_id: {e}"),
                    }
                })?;
                Some(RunAttribution::new(tenant_id, api_key_id))
            }
            (None, None) => None,
            _ => {
                return Err(RunRepositoryError::Serialization {
                    message: "run row attribution is incomplete: tenant_id and api_key_id must \
                              both be set or both be NULL"
                        .to_string(),
                });
            }
        };

        // ALLOW-03 / D-06: NULL (every pre-013 row, every non-spend outcome) reads back as
        // `None`. A stored value that is not valid `HaltReason` JSON (a variant a newer binary
        // wrote, read by an older one, or a corrupt row) also reads back as `None`, never a
        // panic and never an error: one unreadable reason must not take down `GET /runs`, `get`
        // or the SSE degraded poller for every other run (T-42-11, Phase 42 review IN-6). The
        // write side stays strict. Only the run id is logged -- the stored text and the serde
        // message can quote it.
        let halt_reason_str: Option<String> = row.try_get("halt_reason").map_err(backend_err)?;
        let halt_reason: Option<HaltReason> =
            halt_reason_str.and_then(|text| match serde_json::from_str(&text) {
                Ok(reason) => Some(reason),
                Err(_) => {
                    log::error!(
                        "run {run_id}: stored halt_reason is unreadable and is read as none"
                    );
                    None
                }
            });

        let mut run = Run::new(
            run_id,
            thread_id,
            AssistantRef {
                assistant_id,
                version: assistant_version as u32,
            },
            input,
        );
        run.status = status;
        run.submitted_at = submitted_at;
        run.started_at = started_at;
        run.finished_at = finished_at;
        run.attempt = attempt as u32;
        run.cancel_requested = cancel_requested != 0;
        run.error = error;
        run.webhook = webhook;
        run.pending_responses = pending_responses;
        run.fork_from = fork_from;
        run.output = output;
        run.final_waypoint_id = final_waypoint_id;
        run.submitted_by = submitted_by;
        run.halt_reason = halt_reason;
        run.schema_version = schema_version;
        Ok(run)
    }
}

/// Serialise a run's typed halt reason to the `halt_reason` TEXT column's JSON (`None` binds
/// NULL). The stored form is `HaltReason`'s own serde form -- figures as integer nano-units plus
/// a currency, never display strings -- and is bound as a parameter, never interpolated into
/// SQL text (T-42-10).
fn halt_reason_to_sql(reason: Option<&HaltReason>) -> Result<Option<String>, RunRepositoryError> {
    reason
        .map(serde_json::to_string)
        .transpose()
        .map_err(|e| RunRepositoryError::Serialization {
            message: e.to_string(),
        })
}

#[async_trait]
impl RunRepositoryPort for SqliteRunRepository {
    async fn insert(&self, run: &Run) -> Result<(), RunRepositoryError> {
        let input =
            serde_json::to_string(&run.input).map_err(|e| RunRepositoryError::Serialization {
                message: e.to_string(),
            })?;
        let webhook = run
            .webhook
            .as_ref()
            .map(serde_json::to_string)
            .transpose()
            .map_err(|e| RunRepositoryError::Serialization {
                message: e.to_string(),
            })?;
        let pending_responses = serde_json::to_string(&run.pending_responses).map_err(|e| {
            RunRepositoryError::Serialization {
                message: e.to_string(),
            }
        })?;
        let fork_from = run
            .fork_from
            .as_ref()
            .map(serde_json::to_string)
            .transpose()
            .map_err(|e| RunRepositoryError::Serialization {
                message: e.to_string(),
            })?;
        let output = run
            .output
            .as_ref()
            .map(serde_json::to_string)
            .transpose()
            .map_err(|e| RunRepositoryError::Serialization {
                message: e.to_string(),
            })?;
        let halt_reason = halt_reason_to_sql(run.halt_reason.as_ref())?;

        sqlx::query(INSERT_RUN)
            .bind(run.run_id.as_str())
            .bind(run.thread_id.as_str())
            .bind(&run.assistant.assistant_id)
            .bind(run.assistant.version as i64)
            .bind(run.status.as_str())
            .bind(input)
            .bind(run.submitted_at)
            .bind(run.started_at)
            .bind(run.finished_at)
            .bind(run.attempt as i64)
            .bind(run.cancel_requested as i64)
            .bind(&run.error)
            .bind(webhook)
            .bind(pending_responses)
            .bind(fork_from)
            .bind(output)
            .bind(&run.final_waypoint_id)
            .bind(&run.schema_version)
            .bind(run.submitted_by.as_ref().map(|a| a.tenant_id.as_str()))
            .bind(run.submitted_by.as_ref().map(|a| a.api_key_id.as_str()))
            .bind(halt_reason)
            .execute(&self.pool)
            .await
            .map_err(|e| self.map_insert_error(e, &run.thread_id))?;

        Ok(())
    }

    async fn get(&self, run_id: &RunId) -> Result<Option<Run>, RunRepositoryError> {
        let row = sqlx::query(SELECT_RUN_BY_ID)
            .bind(run_id.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| self.wrap_error(e))?;

        row.as_ref().map(Self::row_to_run).transpose()
    }

    async fn update_status(
        &self,
        run_id: &RunId,
        from: RunStatus,
        to: RunStatus,
        at: DateTime<Utc>,
    ) -> Result<(), RunRepositoryError> {
        // Legality is checked against the pure state machine FIRST: without
        // this, a stale `from` that happens to equal the row's actual
        // (different) current status could still match the CAS predicate
        // below if the caller passed a `to` that is illegal from the row's
        // real status but legal from the (wrong) `from` supplied.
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

        let result = builder
            .build()
            .execute(&self.pool)
            .await
            .map_err(|e| self.wrap_error(e))?;

        if result.rows_affected() == 0 {
            return match self.current_status(run_id).await? {
                None => Err(RunRepositoryError::NotFound {
                    run_id: run_id.clone(),
                }),
                Some(_) => Err(RunRepositoryError::IllegalTransition { from, to }),
            };
        }
        Ok(())
    }

    async fn record_outcome(
        &self,
        run_id: &RunId,
        outcome: RunOutcomeRecord,
    ) -> Result<(), RunRepositoryError> {
        let output = outcome
            .output
            .as_ref()
            .map(serde_json::to_string)
            .transpose()
            .map_err(|e| RunRepositoryError::Serialization {
                message: e.to_string(),
            })?;

        let halt_reason = halt_reason_to_sql(outcome.halt_reason.as_ref())?;

        let result = sqlx::query(
            "UPDATE runs SET error = ?, output = ?, final_waypoint_id = ?, halt_reason = ? \
             WHERE run_id = ?",
        )
        .bind(&outcome.error)
        .bind(output)
        .bind(&outcome.final_waypoint_id)
        .bind(halt_reason)
        .bind(run_id.as_str())
        .execute(&self.pool)
        .await
        .map_err(|e| self.wrap_error(e))?;

        if result.rows_affected() == 0 {
            return Err(RunRepositoryError::NotFound {
                run_id: run_id.clone(),
            });
        }
        Ok(())
    }

    async fn transition_with_outcome(
        &self,
        run_id: &RunId,
        from: RunStatus,
        to: RunStatus,
        at: DateTime<Utc>,
        outcome: RunOutcomeRecord,
    ) -> Result<(), RunRepositoryError> {
        // Legality first, as in `update_status`: a stale `from` must not slip past the CAS
        // predicate because it happens to equal the row's real status.
        RunStatus::try_transition(from, to)
            .map_err(|_| RunRepositoryError::IllegalTransition { from, to })?;

        // Encode every outcome field BEFORE building the statement, so an encoding failure
        // writes nothing.
        let output = outcome
            .output
            .as_ref()
            .map(serde_json::to_string)
            .transpose()
            .map_err(|e| RunRepositoryError::Serialization {
                message: e.to_string(),
            })?;
        let halt_reason = halt_reason_to_sql(outcome.halt_reason.as_ref())?;

        // ONE UPDATE statement sets the status, its timestamp and all four outcome columns,
        // guarded by `status = from`: a single statement is atomic by itself, so no reader
        // sees the status without its outcome and of two racing callers exactly one matches
        // the row. Every value goes through `push_bind`; only column names are literal.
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
        builder.push(", error = ");
        builder.push_bind(outcome.error);
        builder.push(", output = ");
        builder.push_bind(output);
        builder.push(", final_waypoint_id = ");
        builder.push_bind(outcome.final_waypoint_id);
        builder.push(", halt_reason = ");
        builder.push_bind(halt_reason);
        builder.push(" WHERE run_id = ");
        builder.push_bind(run_id.as_str().to_string());
        builder.push(" AND status = ");
        builder.push_bind(from.as_str().to_string());

        let result = builder
            .build()
            .execute(&self.pool)
            .await
            .map_err(|e| self.wrap_error(e))?;

        if result.rows_affected() == 0 {
            return match self.current_status(run_id).await? {
                None => Err(RunRepositoryError::NotFound {
                    run_id: run_id.clone(),
                }),
                Some(_) => Err(RunRepositoryError::IllegalTransition { from, to }),
            };
        }
        Ok(())
    }

    async fn list(&self, query: RunQuery) -> Result<RunPage, RunRepositoryError> {
        let unlimited = query.limit == 0;
        let effective_limit: u32 = if unlimited { u32::MAX } else { query.limit };
        let fetch_limit: i64 = if unlimited {
            effective_limit as i64
        } else {
            effective_limit as i64 + 1
        };

        let mut builder: QueryBuilder<Sqlite> = QueryBuilder::new(LIST_SELECT_PREFIX);
        if let Some(thread_id) = &query.thread_id {
            builder.push(" AND thread_id = ");
            builder.push_bind(thread_id.as_str().to_string());
        }
        if let Some(assistant_id) = &query.assistant_id {
            builder.push(" AND assistant_id = ");
            builder.push_bind(assistant_id.clone());
        }
        if let Some(status) = &query.status {
            builder.push(" AND status = ");
            builder.push_bind(status.as_str().to_string());
        }
        // D-12: the tenant scope is a predicate INSIDE this statement, ahead of
        // the cursor clause and `ORDER BY ... LIMIT`, never a Rust post-filter
        // over a fetched page -- so a scoped page is exactly as full as an
        // unscoped one and `next_cursor` keeps a correct keyset walk. The
        // tenant id is bound, never interpolated (T-40-10).
        match &query.scope {
            RunReadScope::All => {}
            RunReadScope::Tenant(tenant) => {
                builder.push(" AND tenant_id = ");
                builder.push_bind(tenant.as_str().to_string());
            }
        }
        if let Some(cursor) = &query.cursor {
            builder.push(" AND (submitted_at < ");
            builder.push_bind(cursor.submitted_at);
            builder.push(" OR (submitted_at = ");
            builder.push_bind(cursor.submitted_at);
            builder.push(" AND run_id < ");
            builder.push_bind(cursor.run_id.as_str().to_string());
            builder.push("))");
        }
        builder.push(" ORDER BY submitted_at DESC, run_id DESC LIMIT ");
        builder.push_bind(fetch_limit);

        let rows = builder
            .build()
            .fetch_all(&self.pool)
            .await
            .map_err(|e| self.wrap_error(e))?;

        let mut items: Vec<Run> = rows
            .iter()
            .map(Self::row_to_run)
            .collect::<Result<_, _>>()?;

        let next_cursor = if !unlimited && items.len() > effective_limit as usize {
            items.pop();
            items.last().map(|last| RunCursor {
                submitted_at: last.submitted_at,
                run_id: last.run_id.clone(),
            })
        } else {
            None
        };

        Ok(RunPage { items, next_cursor })
    }

    async fn active_run_for_thread(
        &self,
        thread_id: &ThreadId,
    ) -> Result<Option<Run>, RunRepositoryError> {
        let row = sqlx::query(SELECT_ACTIVE_RUN_FOR_THREAD)
            .bind(thread_id.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| self.wrap_error(e))?;

        row.as_ref().map(Self::row_to_run).transpose()
    }

    async fn owner_run_for_thread(
        &self,
        thread_id: &ThreadId,
    ) -> Result<Option<Run>, RunRepositoryError> {
        let row = sqlx::query(SELECT_OWNER_RUN_FOR_THREAD)
            .bind(thread_id.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| self.wrap_error(e))?;

        row.as_ref().map(Self::row_to_run).transpose()
    }

    async fn request_cancel(&self, run_id: &RunId) -> Result<RunStatus, RunRepositoryError> {
        let result = sqlx::query(UPDATE_REQUEST_CANCEL)
            .bind(run_id.as_str())
            .execute(&self.pool)
            .await
            .map_err(|e| self.wrap_error(e))?;

        if result.rows_affected() == 0 {
            return match self.current_status(run_id).await? {
                None => Err(RunRepositoryError::NotFound {
                    run_id: run_id.clone(),
                }),
                Some(status) => Err(RunRepositoryError::AlreadyTerminal {
                    run_id: run_id.clone(),
                    status,
                }),
            };
        }

        self.current_status(run_id)
            .await?
            .ok_or_else(|| RunRepositoryError::NotFound {
                run_id: run_id.clone(),
            })
    }

    async fn is_cancel_requested(&self, thread_id: &ThreadId) -> Result<bool, RunRepositoryError> {
        let row = sqlx::query(SELECT_CANCEL_REQUESTED_FOR_ACTIVE_THREAD)
            .bind(thread_id.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| self.wrap_error(e))?;

        match row {
            Some(row) => {
                let cancel_requested: i64 = row
                    .try_get("cancel_requested")
                    .map_err(|e| RunRepositoryError::Backend { source: e.into() })?;
                Ok(cancel_requested != 0)
            }
            None => Ok(false),
        }
    }

    async fn bump_attempt(&self, run_id: &RunId) -> Result<u32, RunRepositoryError> {
        let result = sqlx::query("UPDATE runs SET attempt = attempt + 1 WHERE run_id = ?")
            .bind(run_id.as_str())
            .execute(&self.pool)
            .await
            .map_err(|e| self.wrap_error(e))?;

        if result.rows_affected() == 0 {
            return Err(RunRepositoryError::NotFound {
                run_id: run_id.clone(),
            });
        }

        let row = sqlx::query("SELECT attempt FROM runs WHERE run_id = ?")
            .bind(run_id.as_str())
            .fetch_one(&self.pool)
            .await
            .map_err(|e| self.wrap_error(e))?;
        let attempt: i64 = row
            .try_get("attempt")
            .map_err(|e| RunRepositoryError::Backend { source: e.into() })?;
        Ok(attempt as u32)
    }

    async fn record_resume(
        &self,
        run_id: &RunId,
        responses: Vec<ParleyResponse>,
    ) -> Result<u32, RunRepositoryError> {
        let pending_responses =
            serde_json::to_string(&responses).map_err(|e| RunRepositoryError::Serialization {
                message: e.to_string(),
            })?;

        let result = sqlx::query(
            "UPDATE runs SET pending_responses = ?, attempt = attempt + 1 \
             WHERE run_id = ? AND status = 'awaiting_input'",
        )
        .bind(pending_responses)
        .bind(run_id.as_str())
        .execute(&self.pool)
        .await
        .map_err(|e| self.wrap_error(e))?;

        if result.rows_affected() == 0 {
            let from =
                self.current_status(run_id)
                    .await?
                    .ok_or_else(|| RunRepositoryError::NotFound {
                        run_id: run_id.clone(),
                    })?;
            return Err(RunRepositoryError::IllegalTransition {
                from,
                to: RunStatus::AwaitingInput,
            });
        }

        let row = sqlx::query("SELECT attempt FROM runs WHERE run_id = ?")
            .bind(run_id.as_str())
            .fetch_one(&self.pool)
            .await
            .map_err(|e| self.wrap_error(e))?;
        let attempt: i64 = row
            .try_get("attempt")
            .map_err(|e| RunRepositoryError::Backend { source: e.into() })?;
        Ok(attempt as u32)
    }

    async fn clear_pending_responses(&self, run_id: &RunId) -> Result<(), RunRepositoryError> {
        let result = sqlx::query("UPDATE runs SET pending_responses = '[]' WHERE run_id = ?")
            .bind(run_id.as_str())
            .execute(&self.pool)
            .await
            .map_err(|e| self.wrap_error(e))?;

        if result.rows_affected() == 0 {
            return Err(RunRepositoryError::NotFound {
                run_id: run_id.clone(),
            });
        }
        Ok(())
    }

    async fn insert_with_latest(&self, run: &Run) -> Result<u32, RunRepositoryError> {
        let input =
            serde_json::to_string(&run.input).map_err(|e| RunRepositoryError::Serialization {
                message: e.to_string(),
            })?;
        let webhook = run
            .webhook
            .as_ref()
            .map(serde_json::to_string)
            .transpose()
            .map_err(|e| RunRepositoryError::Serialization {
                message: e.to_string(),
            })?;
        let pending_responses = serde_json::to_string(&run.pending_responses).map_err(|e| {
            RunRepositoryError::Serialization {
                message: e.to_string(),
            }
        })?;
        let fork_from = run
            .fork_from
            .as_ref()
            .map(serde_json::to_string)
            .transpose()
            .map_err(|e| RunRepositoryError::Serialization {
                message: e.to_string(),
            })?;
        let output = run
            .output
            .as_ref()
            .map(serde_json::to_string)
            .transpose()
            .map_err(|e| RunRepositoryError::Serialization {
                message: e.to_string(),
            })?;
        let halt_reason = halt_reason_to_sql(run.halt_reason.as_ref())?;

        let result = sqlx::query(INSERT_RUN_WITH_LATEST)
            .bind(run.run_id.as_str())
            .bind(run.thread_id.as_str())
            .bind(&run.assistant.assistant_id)
            .bind(run.status.as_str())
            .bind(input)
            .bind(run.submitted_at)
            .bind(run.started_at)
            .bind(run.finished_at)
            .bind(run.attempt as i64)
            .bind(run.cancel_requested as i64)
            .bind(&run.error)
            .bind(webhook)
            .bind(pending_responses)
            .bind(fork_from)
            .bind(output)
            .bind(&run.final_waypoint_id)
            .bind(&run.schema_version)
            .bind(run.submitted_by.as_ref().map(|a| a.tenant_id.as_str()))
            .bind(run.submitted_by.as_ref().map(|a| a.api_key_id.as_str()))
            .bind(halt_reason)
            .bind(&run.assistant.assistant_id)
            .execute(&self.pool)
            .await
            .map_err(|e| self.map_insert_error(e, &run.thread_id))?;

        if result.rows_affected() == 0 {
            return Err(RunRepositoryError::UnknownAssistant {
                assistant_id: run.assistant.assistant_id.clone(),
            });
        }

        let row = sqlx::query(SELECT_RESOLVED_ASSISTANT_VERSION)
            .bind(run.run_id.as_str())
            .fetch_one(&self.pool)
            .await
            .map_err(|e| self.wrap_error(e))?;
        let version: i64 = row
            .try_get("assistant_version")
            .map_err(|e| RunRepositoryError::Backend { source: e.into() })?;
        Ok(version as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::contract_tests;
    use std::sync::Arc;

    // One #[tokio::test] per shared contract function (D-09 precedent),
    // each against a fresh in-memory database, so a failure names the
    // violated contract clause. See `contract_tests` for the assertions
    // themselves -- this file only wires `SqliteRunRepository` into them,
    // unchanged.

    async fn fresh_store() -> SqliteRunRepository {
        SqliteRunRepository::new("sqlite::memory:").await.unwrap()
    }

    #[tokio::test]
    async fn insert_then_get_round_trips_every_field() {
        contract_tests::insert_then_get_round_trips_every_field(&fresh_store().await).await;
    }

    #[tokio::test]
    async fn update_status_queued_to_running_sets_started_at_then_stale_cas_fails() {
        contract_tests::update_status_queued_to_running_sets_started_at_then_stale_cas_fails(
            &fresh_store().await,
        )
        .await;
    }

    #[tokio::test]
    async fn update_status_running_to_completed_sets_finished_at_then_terminal_is_absorbing() {
        contract_tests::update_status_running_to_completed_sets_finished_at_then_terminal_is_absorbing(
            &fresh_store().await,
        )
        .await;
    }

    #[tokio::test]
    async fn update_status_self_transition_fails() {
        contract_tests::update_status_self_transition_fails(&fresh_store().await).await;
    }

    #[tokio::test]
    async fn insert_rejects_second_active_run_then_succeeds_after_terminal() {
        contract_tests::insert_rejects_second_active_run_then_succeeds_after_terminal(
            &fresh_store().await,
        )
        .await;
    }

    #[tokio::test]
    async fn list_paginates_by_submitted_at_and_run_id_with_no_overlap_or_gap() {
        contract_tests::list_paginates_by_submitted_at_and_run_id_with_no_overlap_or_gap(
            &fresh_store().await,
        )
        .await;
    }

    #[tokio::test]
    async fn list_filters_by_thread_assistant_and_status() {
        contract_tests::list_filters_by_thread_assistant_and_status(&fresh_store().await).await;
    }

    #[tokio::test]
    async fn request_cancel_is_idempotent_and_rejects_terminal() {
        contract_tests::request_cancel_is_idempotent_and_rejects_terminal(&fresh_store().await)
            .await;
    }

    #[tokio::test]
    async fn is_cancel_requested_reflects_active_run_flag() {
        contract_tests::is_cancel_requested_reflects_active_run_flag(&fresh_store().await).await;
    }

    #[tokio::test]
    async fn bump_attempt_increments_and_persists() {
        contract_tests::bump_attempt_increments_and_persists(&fresh_store().await).await;
    }

    #[tokio::test]
    async fn record_resume_on_awaiting_input_then_clear_pending_responses() {
        contract_tests::record_resume_on_awaiting_input_then_clear_pending_responses(
            &fresh_store().await,
        )
        .await;
    }

    #[tokio::test]
    async fn record_outcome_persists_fields_without_touching_status() {
        contract_tests::record_outcome_persists_fields_without_touching_status(
            &fresh_store().await,
        )
        .await;
    }

    #[tokio::test]
    async fn halt_reason_round_trips_on_record_outcome() {
        contract_tests::halt_reason_round_trips_on_record_outcome(&fresh_store().await).await;
    }

    #[tokio::test]
    async fn legacy_row_reads_back_without_a_halt_reason() {
        contract_tests::legacy_row_reads_back_without_a_halt_reason(&fresh_store().await).await;
    }

    #[tokio::test]
    async fn record_outcome_before_status_flip_is_accepted() {
        contract_tests::record_outcome_before_status_flip_is_accepted(&fresh_store().await).await;
    }

    #[tokio::test]
    async fn transition_with_outcome_writes_status_and_outcome_together() {
        contract_tests::transition_with_outcome_writes_status_and_outcome_together(
            &fresh_store().await,
        )
        .await;
    }

    #[tokio::test]
    async fn transition_with_outcome_on_status_mismatch_changes_nothing() {
        contract_tests::transition_with_outcome_on_status_mismatch_changes_nothing(
            &fresh_store().await,
        )
        .await;
    }

    #[tokio::test]
    async fn transition_with_outcome_rejects_an_illegal_edge() {
        contract_tests::transition_with_outcome_rejects_an_illegal_edge(&fresh_store().await).await;
    }

    #[tokio::test]
    async fn transition_with_outcome_on_an_unknown_run_is_not_found() {
        contract_tests::transition_with_outcome_on_an_unknown_run_is_not_found(
            &fresh_store().await,
        )
        .await;
    }

    #[tokio::test]
    async fn transition_with_outcome_from_a_terminal_status_keeps_the_first_outcome() {
        contract_tests::transition_with_outcome_from_a_terminal_status_keeps_the_first_outcome(
            &fresh_store().await,
        )
        .await;
    }

    #[tokio::test]
    async fn concurrent_terminal_transitions_have_exactly_one_winner() {
        contract_tests::concurrent_terminal_transitions_have_exactly_one_winner(
            &fresh_store().await,
        )
        .await;
    }

    #[tokio::test]
    async fn legacy_terminal_row_without_an_outcome_reads_back() {
        contract_tests::legacy_terminal_row_without_an_outcome_reads_back(&fresh_store().await)
            .await;
    }

    #[tokio::test]
    async fn get_on_unsupported_schema_version_fails() {
        contract_tests::get_on_unsupported_schema_version_fails(&fresh_store().await).await;
    }

    #[tokio::test]
    async fn owner_run_for_thread_ignores_later_admin_and_unattributed_runs() {
        contract_tests::owner_run_for_thread_ignores_later_admin_and_unattributed_runs(
            &fresh_store().await,
        )
        .await;
    }

    #[tokio::test]
    async fn owner_run_for_thread_returns_the_earliest_attributed_run() {
        contract_tests::owner_run_for_thread_returns_the_earliest_attributed_run(
            &fresh_store().await,
        )
        .await;
    }

    #[tokio::test]
    async fn owner_run_for_thread_falls_back_to_the_earliest_run_when_none_is_attributed() {
        contract_tests::owner_run_for_thread_falls_back_to_the_earliest_run_when_none_is_attributed(&fresh_store().await).await;
    }

    #[tokio::test]
    async fn owner_run_for_thread_is_none_for_a_thread_with_no_runs() {
        contract_tests::owner_run_for_thread_is_none_for_a_thread_with_no_runs(
            &fresh_store().await,
        )
        .await;
    }

    #[tokio::test]
    async fn owner_run_for_thread_decodes_only_the_owner_row() {
        contract_tests::owner_run_for_thread_decodes_only_the_owner_row(&fresh_store().await).await;
    }

    // The one clause that needs a REAL shared on-disk database -- proving
    // the partial unique index (not an in-process lock) enforces the
    // one-active-run-per-thread invariant under true multi-connection
    // concurrency (D-52).
    #[tokio::test(flavor = "multi_thread")]
    async fn ten_concurrent_inserts_one_thread_exactly_one_accepted_on_disk() {
        let path = std::env::temp_dir().join(format!(
            "paladin_run_repo_concurrency_test_{}.sqlite",
            uuid::Uuid::new_v4()
        ));
        let url = format!("sqlite://{}", path.display());
        let store: Arc<dyn RunRepositoryPort> =
            Arc::new(SqliteRunRepository::new_shared_file(&url).await.unwrap());

        contract_tests::ten_concurrent_inserts_one_thread_exactly_one_accepted(store).await;

        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(format!("{}-wal", path.display()));
        let _ = std::fs::remove_file(format!("{}-shm", path.display()));
    }

    #[tokio::test]
    async fn connection_error_redacts_password_from_database_url() {
        let url = "sqlite://user:hunter2-secret@/nonexistent/path/that/does/not/exist.db";
        let err = SqliteRunRepository::new(url).await.unwrap_err();
        let message = err.to_string();
        assert!(
            !message.contains("hunter2-secret"),
            "connection error leaked the password: {message}"
        );
    }

    // ── insert_with_latest / freeze-at-submit (D-30) ─────────────────────
    // These clauses need a `SqliteRunRepository` AND a
    // `SqliteAssistantRepository` reading/writing the SAME on-disk
    // database -- the `INSERT ... SELECT ... FROM assistants` statement
    // (`INSERT_RUN_WITH_LATEST`) only sees an assistant row committed
    // through the SAME file, and `sqlx::migrate!` embeds every file under
    // `migrations/sqlite/` (so either constructor's own migration run
    // already creates both tables on that shared file).

    async fn shared_file_stores() -> (
        SqliteRunRepository,
        crate::assistant::sqlite::SqliteAssistantRepository,
        std::path::PathBuf,
    ) {
        let path = std::env::temp_dir().join(format!(
            "paladin_run_assistant_freeze_test_{}.sqlite",
            uuid::Uuid::new_v4()
        ));
        let url = format!("sqlite://{}", path.display());
        let run_repo = SqliteRunRepository::new_shared_file(&url).await.unwrap();
        let assistant_repo =
            crate::assistant::sqlite::SqliteAssistantRepository::new_shared_file(&url)
                .await
                .unwrap();
        (run_repo, assistant_repo, path)
    }

    fn cleanup_shared_file(path: &std::path::Path) {
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(format!("{}-wal", path.display()));
        let _ = std::fs::remove_file(format!("{}-shm", path.display()));
    }

    #[tokio::test]
    async fn insert_with_latest_resolves_current_latest_and_freezes_it() {
        let (run_repo, assistant_repo, path) = shared_file_stores().await;
        contract_tests::insert_with_latest_resolves_current_latest_and_freezes_it(
            &run_repo,
            &assistant_repo,
        )
        .await;
        cleanup_shared_file(&path);
    }

    #[tokio::test]
    async fn insert_with_latest_unknown_assistant_fails() {
        let (run_repo, _assistant_repo, path) = shared_file_stores().await;
        contract_tests::insert_with_latest_unknown_assistant_fails(&run_repo).await;
        cleanup_shared_file(&path);
    }

    #[tokio::test]
    async fn insert_with_latest_soft_deleted_assistant_fails() {
        let (run_repo, assistant_repo, path) = shared_file_stores().await;
        contract_tests::insert_with_latest_soft_deleted_assistant_fails(&run_repo, &assistant_repo)
            .await;
        cleanup_shared_file(&path);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn assistant_version_freeze_at_submit() {
        let (run_repo, assistant_repo, path) = shared_file_stores().await;
        let run_repo: Arc<dyn RunRepositoryPort> = Arc::new(run_repo);
        let assistant_repo: Arc<
            dyn paladin_ports::output::assistant_repository_port::AssistantRepositoryPort,
        > = Arc::new(assistant_repo);
        contract_tests::assistant_version_freeze_at_submit(run_repo, assistant_repo).await;
        cleanup_shared_file(&path);
    }

    // ── Run attribution + tenant-scoped list contract clauses (Phase 40) ──

    #[tokio::test]
    async fn insert_then_get_round_trips_attribution() {
        contract_tests::insert_then_get_round_trips_attribution(&fresh_store().await).await;
    }

    #[tokio::test]
    async fn unattributed_run_round_trips_null_attribution() {
        contract_tests::unattributed_run_round_trips_null_attribution(&fresh_store().await).await;
    }

    #[tokio::test]
    async fn attribution_survives_every_status_and_attempt_update() {
        contract_tests::attribution_survives_every_status_and_attempt_update(&fresh_store().await)
            .await;
    }

    #[tokio::test]
    async fn list_scoped_to_tenant_returns_only_that_tenants_runs() {
        contract_tests::list_scoped_to_tenant_returns_only_that_tenants_runs(&fresh_store().await)
            .await;
    }

    #[tokio::test]
    async fn list_scoped_to_a_tenant_with_no_runs_is_an_empty_page() {
        contract_tests::list_scoped_to_a_tenant_with_no_runs_is_an_empty_page(&fresh_store().await)
            .await;
    }

    #[tokio::test]
    async fn list_scoped_pagination_has_no_gap_or_overlap() {
        contract_tests::list_scoped_pagination_has_no_gap_or_overlap(&fresh_store().await).await;
    }

    // ── Run attribution (Phase 40, TENANT-02, D-08/D-09) ─────────────────

    fn bare_run() -> Run {
        Run::new(
            RunId::new_v7(),
            ThreadId::new(format!("thread-attr-{}", uuid::Uuid::new_v4())).unwrap(),
            AssistantRef {
                assistant_id: "assistant-1".to_string(),
                version: 1,
            },
            serde_json::json!({}),
        )
    }

    #[tokio::test]
    async fn migration_008_adds_nullable_attribution_columns_and_the_scoped_index() {
        let store = fresh_store().await;

        let columns = sqlx::query("PRAGMA table_info(runs)")
            .fetch_all(&store.pool)
            .await
            .unwrap();
        for column_name in ["tenant_id", "api_key_id"] {
            let column = columns
                .iter()
                .find(|row| row.get::<String, _>("name") == column_name)
                .unwrap_or_else(|| panic!("column {column_name} missing from runs table"));
            let notnull: i64 = column.get("notnull");
            assert_eq!(notnull, 0, "{column_name} must be nullable");
        }

        let index = sqlx::query(
            "SELECT name FROM sqlite_master WHERE type = 'index' AND name = 'idx_runs_tenant_submitted'",
        )
        .fetch_optional(&store.pool)
        .await
        .unwrap();
        assert!(
            index.is_some(),
            "idx_runs_tenant_submitted index missing from runs table"
        );
    }

    #[test]
    fn sql_constants_name_the_attribution_columns() {
        for constant in [
            INSERT_RUN,
            INSERT_RUN_WITH_LATEST,
            SELECT_RUN_BY_ID,
            SELECT_ACTIVE_RUN_FOR_THREAD,
            LIST_SELECT_PREFIX,
        ] {
            assert!(
                constant.contains("tenant_id"),
                "constant missing tenant_id: {constant}"
            );
            assert!(
                constant.contains("api_key_id"),
                "constant missing api_key_id: {constant}"
            );
        }
        assert!(
            INSERT_RUN_WITH_LATEST
                .trim_end()
                .ends_with("a.assistant_id = ? AND a.deleted_at IS NULL"),
            "INSERT_RUN_WITH_LATEST must still end with the a.assistant_id = ? bind: {INSERT_RUN_WITH_LATEST}"
        );
    }

    #[tokio::test]
    async fn insert_with_latest_persists_attribution() {
        use crate::assistant::contract_tests::sample_new_version;
        use paladin_core::platform::container::assistant::AssistantId;
        use paladin_ports::output::assistant_repository_port::AssistantRepositoryPort;

        let (run_repo, assistant_repo, path) = shared_file_stores().await;

        let assistant_id = AssistantId::new("attr-insert-with-latest").unwrap();
        assistant_repo
            .create(&assistant_id, sample_new_version("v1"))
            .await
            .unwrap();

        let attribution = RunAttribution::new(TenantId::new("acme").unwrap(), "svc-a".to_string());
        let run = Run::new(
            RunId::new_v7(),
            ThreadId::new(format!("thread-latest-{}", uuid::Uuid::new_v4())).unwrap(),
            AssistantRef {
                assistant_id: assistant_id.as_str().to_string(),
                version: 0,
            },
            serde_json::json!({}),
        )
        .with_submitted_by(attribution.clone());

        run_repo.insert_with_latest(&run).await.unwrap();
        let fetched = run_repo.get(&run.run_id).await.unwrap().unwrap();
        assert_eq!(fetched.submitted_by, Some(attribution));
        cleanup_shared_file(&path);
    }

    #[tokio::test]
    async fn unattributed_run_is_stored_as_sql_null() {
        let store = fresh_store().await;
        let run = bare_run();
        assert!(run.submitted_by.is_none());
        store.insert(&run).await.unwrap();

        let row = sqlx::query(
            "SELECT tenant_id IS NULL AND api_key_id IS NULL AS both_null FROM runs WHERE run_id = ?",
        )
        .bind(run.run_id.as_str())
        .fetch_one(&store.pool)
        .await
        .unwrap();
        let both_null: i64 = row.get("both_null");
        assert_eq!(both_null, 1);
    }

    #[tokio::test]
    async fn half_attributed_row_is_a_serialization_error() {
        let store = fresh_store().await;
        let run = bare_run();
        store.insert(&run).await.unwrap();

        sqlx::query("UPDATE runs SET tenant_id = ? WHERE run_id = ?")
            .bind("acme")
            .bind(run.run_id.as_str())
            .execute(&store.pool)
            .await
            .unwrap();

        let err = store.get(&run.run_id).await.unwrap_err();
        assert!(matches!(err, RunRepositoryError::Serialization { .. }));
    }

    // ── Run halt reason (Phase 42, ALLOW-03, D-06) ───────────────────────

    #[tokio::test]
    async fn migration_013_adds_one_nullable_halt_reason_text_column() {
        let store = fresh_store().await;

        let columns = sqlx::query("PRAGMA table_info(runs)")
            .fetch_all(&store.pool)
            .await
            .unwrap();
        let column = columns
            .iter()
            .find(|row| row.get::<String, _>("name") == "halt_reason")
            .expect("column halt_reason missing from runs table");
        let notnull: i64 = column.get("notnull");
        assert_eq!(notnull, 0, "halt_reason must be nullable");
        let declared: String = column.get("type");
        assert_eq!(declared, "TEXT");
    }

    #[test]
    fn sql_constants_name_the_halt_reason_column() {
        for constant in [
            INSERT_RUN,
            INSERT_RUN_WITH_LATEST,
            SELECT_RUN_BY_ID,
            SELECT_ACTIVE_RUN_FOR_THREAD,
            LIST_SELECT_PREFIX,
        ] {
            assert!(
                constant.contains("halt_reason"),
                "constant missing halt_reason: {constant}"
            );
        }
    }

    #[tokio::test]
    async fn a_run_inserted_with_a_halt_reason_reads_it_back() {
        let store = fresh_store().await;
        let mut run = bare_run();
        run.halt_reason = Some(HaltReason::LedgerUnavailable);
        store.insert(&run).await.unwrap();

        let loaded = store.get(&run.run_id).await.unwrap().unwrap();
        assert_eq!(loaded.halt_reason, Some(HaltReason::LedgerUnavailable));
    }

    #[tokio::test]
    async fn a_stored_halt_reason_is_json_text_with_integer_nano_figures() {
        let store = fresh_store().await;
        let run = bare_run();
        store.insert(&run).await.unwrap();
        store
            .record_outcome(
                &run.run_id,
                RunOutcomeRecord {
                    halt_reason: Some(HaltReason::LedgerUnavailable),
                    ..Default::default()
                },
            )
            .await
            .unwrap();

        let row = sqlx::query("SELECT halt_reason FROM runs WHERE run_id = ?")
            .bind(run.run_id.as_str())
            .fetch_one(&store.pool)
            .await
            .unwrap();
        let stored: String = row.get("halt_reason");
        assert_eq!(stored, r#"{"reason":"ledger_unavailable"}"#);
    }

    #[tokio::test]
    async fn an_unreadable_stored_halt_reason_reads_as_none_not_an_error() {
        let store = fresh_store().await;
        let run = bare_run();
        store.insert(&run).await.unwrap();

        sqlx::query("UPDATE runs SET halt_reason = ? WHERE run_id = ?")
            .bind("this is not json")
            .bind(run.run_id.as_str())
            .execute(&store.pool)
            .await
            .unwrap();

        let read = store
            .get(&run.run_id)
            .await
            .unwrap()
            .expect("the row exists");
        assert!(
            read.halt_reason.is_none(),
            "an unreadable reason reads as none"
        );

        // A well-formed JSON object that is not a known HaltReason (a future variant) is the
        // same: the row still reads, without a reason.
        sqlx::query("UPDATE runs SET halt_reason = ? WHERE run_id = ?")
            .bind(r#"{"reason":"made_up"}"#)
            .bind(run.run_id.as_str())
            .execute(&store.pool)
            .await
            .unwrap();
        let read = store
            .get(&run.run_id)
            .await
            .unwrap()
            .expect("the row exists");
        assert!(read.halt_reason.is_none());

        // `list` keeps returning the page, including the other runs on it, instead of failing
        // as a whole because of one row.
        let other = bare_run();
        store.insert(&other).await.unwrap();
        let page = store
            .list(RunQuery {
                limit: 10,
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(
            page.items.len(),
            2,
            "one unreadable reason must not fail the page"
        );
    }
}
