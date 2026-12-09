#![cfg(feature = "sqlite")]
//! SQLite concurrent-writer contract (Phase 63, D-02 / D-14).
//!
//! The sqlx SQLite feature set chosen for the workspace must keep concurrent
//! writers *waiting* instead of *failing*:
//!
//! - A file-backed WAL pool waits on SQLite's busy handler (`busy_timeout`).
//! - A multi-connection `sqlite::memory:` pool, which sqlx maps to a
//!   shared-cache database, waits on a table lock only when sqlx is built
//!   with unlock-notify. sqlx 0.8.6 had it always on; sqlx 0.9 makes it the
//!   `sqlite-unlock-notify` feature, so dropping that feature turns the
//!   shared-cache case red.
//!
//! Deferred read-then-write transactions are deliberately not part of this
//! contract: they fail with `SQLITE_BUSY` / `SQLITE_BUSY_SNAPSHOT` on sqlx
//! 0.8.6 and 0.9.1 alike, because a reader that upgrades to a writer cannot
//! wait for a snapshot that has moved on. The contract therefore writes with
//! autocommit statements or `BEGIN IMMEDIATE`, which take the write lock up
//! front and can wait on it.
//!
//! This file is a permanent regression guard (D-02). It uses string-literal
//! SQL only, so it compiles unchanged on sqlx 0.8.6 and sqlx 0.9.

use std::path::Path;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

use paladin_ports::output::assistant_repository_port::AssistantRepositoryPort;
use paladin_storage::assistant::contract_tests::concurrent_append_admits_exactly_one_per_version;
use paladin_storage::assistant::sqlite::SqliteAssistantRepository;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePool, SqlitePoolOptions};

/// Concurrent writer tasks per WAL case.
const WRITER_TASKS: usize = 32;
/// Single-row writes each task performs.
const WRITES_PER_TASK: usize = 100;
/// Connections in the one shared pool (more connections than one forces real
/// cross-connection write contention).
const POOL_CONNECTIONS: u32 = 10;
/// sqlx's own default busy timeout, set explicitly so the contract names it.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);
/// Upper bound on one whole workload; a hang is a failure, not a wait.
const WORKLOAD_DEADLINE: Duration = Duration::from_secs(60);

/// Opens a 10-connection pool on a file-backed WAL database in `dir` and
/// creates the `contract_writes` table.
async fn wal_pool(dir: &Path) -> SqlitePool {
    let path = dir.join("writer_contract.db");
    let url = format!("sqlite://{}?mode=rwc", path.display());
    let options = SqliteConnectOptions::from_str(&url)
        .unwrap()
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(BUSY_TIMEOUT);
    let pool = SqlitePoolOptions::new()
        .max_connections(POOL_CONNECTIONS)
        .connect_with(options)
        .await
        .unwrap();
    sqlx::query(
        "CREATE TABLE contract_writes (\
         task INTEGER NOT NULL, n INTEGER NOT NULL, PRIMARY KEY (task, n))",
    )
    .execute(&pool)
    .await
    .unwrap();
    pool
}

/// Asserts that no writer reported an error and that every row landed.
async fn assert_all_committed(pool: &SqlitePool, errors: &[String]) {
    assert!(
        errors.is_empty(),
        "{} of {} writes failed; first error: {} (contains \"database is locked\": {})",
        errors.len(),
        WRITER_TASKS * WRITES_PER_TASK,
        errors.first().map_or("", String::as_str),
        errors.iter().any(|e| e.contains("database is locked")),
    );
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM contract_writes")
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(
        count,
        i64::try_from(WRITER_TASKS * WRITES_PER_TASK).unwrap(),
        "every write must have committed"
    );
}

/// 32 tasks x 100 single-statement (autocommit) inserts through one
/// 10-connection pool on a WAL file all commit.
///
/// Red when the busy timeout is far below the contention window: SQLite
/// returns code 5, "database is locked".
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn wal_file_autocommit_writers_all_commit() {
    let dir = tempfile::tempdir().unwrap();
    let pool = wal_pool(dir.path()).await;

    let handles: Vec<_> = (0..WRITER_TASKS)
        .map(|task| {
            let pool = pool.clone();
            tokio::spawn(async move {
                let mut errors = Vec::new();
                for n in 0..WRITES_PER_TASK {
                    let result =
                        sqlx::query("INSERT INTO contract_writes (task, n) VALUES (?1, ?2)")
                            .bind(i64::try_from(task).unwrap())
                            .bind(i64::try_from(n).unwrap())
                            .execute(&pool)
                            .await;
                    if let Err(e) = result {
                        errors.push(e.to_string());
                    }
                }
                errors
            })
        })
        .collect();

    let errors = collect_errors(handles).await;
    assert_all_committed(&pool, &errors).await;
}

/// The same workload where each write is its own `BEGIN IMMEDIATE`
/// transaction: 3200 commits, no error.
///
/// Red when the busy timeout is far below the contention window: SQLite
/// returns code 5, "database is locked", from `BEGIN IMMEDIATE`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn wal_file_begin_immediate_writers_all_commit() {
    let dir = tempfile::tempdir().unwrap();
    let pool = wal_pool(dir.path()).await;

    let handles: Vec<_> = (0..WRITER_TASKS)
        .map(|task| {
            let pool = pool.clone();
            tokio::spawn(async move {
                let mut errors = Vec::new();
                for n in 0..WRITES_PER_TASK {
                    let result = write_in_immediate_tx(&pool, task, n).await;
                    if let Err(e) = result {
                        errors.push(e.to_string());
                    }
                }
                errors
            })
        })
        .collect();

    let errors = collect_errors(handles).await;
    assert_all_committed(&pool, &errors).await;
}

/// One insert inside its own `BEGIN IMMEDIATE` transaction.
async fn write_in_immediate_tx(
    pool: &SqlitePool,
    task: usize,
    n: usize,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    sqlx::query("INSERT INTO contract_writes (task, n) VALUES (?1, ?2)")
        .bind(i64::try_from(task).unwrap())
        .bind(i64::try_from(n).unwrap())
        .execute(&mut *tx)
        .await?;
    tx.commit().await
}

/// Joins every writer task under [`WORKLOAD_DEADLINE`] and flattens the error
/// strings they collected.
async fn collect_errors(handles: Vec<tokio::task::JoinHandle<Vec<String>>>) -> Vec<String> {
    tokio::time::timeout(WORKLOAD_DEADLINE, async {
        let mut errors = Vec::new();
        for handle in handles {
            errors.extend(handle.await.expect("writer task must not panic"));
        }
        errors
    })
    .await
    .expect("the writer workload must not hang")
}

/// Ten concurrent `append_version` calls on a `sqlite::memory:`
/// `SqliteAssistantRepository` (a multi-connection shared-cache database) all
/// succeed with versions `2..=11`.
///
/// Red when sqlx is built without unlock-notify (`sqlite-unlock-notify` on
/// 0.9): a writer that meets a table lock fails at once with code 262,
/// "database table is locked", instead of waiting for it.
#[tokio::test(flavor = "multi_thread")]
async fn shared_cache_memory_writers_wait_for_table_locks() {
    let repo = SqliteAssistantRepository::new("sqlite::memory:")
        .await
        .unwrap();
    let port: Arc<dyn AssistantRepositoryPort> = Arc::new(repo);
    concurrent_append_admits_exactly_one_per_version(port).await;
}
