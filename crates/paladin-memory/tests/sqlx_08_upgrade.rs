#![cfg(feature = "sqlite")]
//! SEC-12 / D-07 proof that a database written by Paladin on sqlx 0.8.6 still opens through the
//! real constructors.
//!
//! The fixture under `tests/fixtures/sqlx-0.8.6/` is genuine 0.8.6 output. It is never
//! regenerated once the lock has moved: the generator below refuses to run unless the workspace
//! `Cargo.lock` still locks sqlx 0.8.6, an explicit environment variable is set, and the fixture
//! file does not exist yet.
//!
//! The tests are lock-agnostic. They pass on 0.8.6 (the baseline, taken before the bump) and on
//! 0.9 (the proof): each opens a temporary copy of the fixture through
//! [`SqliteGarrison::connect`] or [`SqliteVault::new`], reads the seeded data back, and asserts
//! that every column of every `_sqlx_migrations` row is identical before and after the open.
//!
//! All SQL in this file is a string literal so the file compiles unchanged on sqlx 0.9.

use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::Duration;

use paladin_core::platform::container::garrison::{
    ConversationRole, GarrisonConfig, GarrisonEntry,
};
use paladin_core::platform::container::vault::Namespace;
use paladin_memory::garrison::SqliteGarrison;
use paladin_memory::vault::SqliteVault;
use paladin_ports::output::garrison_port::GarrisonPort;
use paladin_ports::output::vault_port::VaultPort;
use serde_json::json;
use sqlx::Row;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

/// File name of the committed fixture.
const FIXTURE_FILE: &str = "memory_sqlite_0.8.6.db";
/// Environment variable that switches the generator on (test-only).
const GENERATE_ENV: &str = "PALADIN_WRITE_SQLX_086_FIXTURES";
/// Paladin id the Garrison entries are seeded under.
const FIXTURE_PALADIN_ID: &str = "fixture-paladin";
/// Vault namespace the seeded record lives in.
const FIXTURE_NAMESPACE: &str = "fixture-garrison-notes";
/// Vault key of the seeded record.
const FIXTURE_KEY: &str = "fixture-key";
/// First seeded Garrison entry text.
const FIXTURE_ENTRY_ONE: &str = "Garrison fixture entry one written by sqlx 0.8.6";
/// Second seeded Garrison entry text.
const FIXTURE_ENTRY_TWO: &str = "Garrison fixture entry two written by sqlx 0.8.6";
/// Note inside the seeded Vault record's JSON value.
const FIXTURE_VAULT_NOTE: &str = "vault fixture record written by sqlx 0.8.6";

/// One row of `_sqlx_migrations`, every column, for before/after comparison.
#[derive(Debug, Clone, PartialEq)]
struct MigrationRow {
    version: i64,
    description: String,
    installed_on: String,
    success: bool,
    checksum: Vec<u8>,
    execution_time: i64,
}

/// Directory holding the committed fixture.
fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("sqlx-0.8.6")
}

/// Copies the committed fixture into `dir` and returns the copy's path. The committed file is
/// never opened in place (a WAL-mode open can leave `-wal` / `-shm` sidecars next to it).
fn copy_fixture(dir: &Path) -> PathBuf {
    let target = dir.join(FIXTURE_FILE);
    std::fs::copy(fixture_dir().join(FIXTURE_FILE), &target).unwrap();
    target
}

/// Reads every `_sqlx_migrations` row through an independent single-connection pool and closes
/// that pool before returning, so a constructor can open the file afterwards.
async fn migration_history(path: &Path) -> Vec<MigrationRow> {
    let options = SqliteConnectOptions::from_str(&format!("sqlite://{}", path.display())).unwrap();
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .unwrap();
    let rows = sqlx::query(
        "SELECT version, description, CAST(installed_on AS TEXT) AS installed_on, success, \
         checksum, execution_time FROM _sqlx_migrations ORDER BY version",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let history = rows
        .iter()
        .map(|row| MigrationRow {
            version: row.try_get("version").unwrap(),
            description: row.try_get("description").unwrap(),
            installed_on: row.try_get("installed_on").unwrap(),
            success: row.try_get("success").unwrap(),
            checksum: row.try_get("checksum").unwrap(),
            execution_time: row.try_get("execution_time").unwrap(),
        })
        .collect();
    pool.close().await;
    history
}

/// The sqlx version the workspace `Cargo.lock` currently locks.
fn locked_sqlx_version() -> String {
    let lock = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("Cargo.lock");
    let text = std::fs::read_to_string(lock).unwrap();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if line == "name = \"sqlx\"" {
            let version_line = lines.next().unwrap();
            return version_line
                .trim_start_matches("version = ")
                .trim_matches('"')
                .to_string();
        }
    }
    panic!("Cargo.lock has no sqlx package entry");
}

/// Writes the committed fixture through the real constructors. Ignored by default and guarded:
/// it only runs with `PALADIN_WRITE_SQLX_086_FIXTURES=1`, only while the lock is on sqlx 0.8.6
/// (D-07), and never overwrites an existing file.
#[tokio::test]
#[ignore = "generator: writes the committed sqlx 0.8.6 fixture, see PALADIN_WRITE_SQLX_086_FIXTURES"]
async fn generate_sqlx_086_fixture() {
    if std::env::var(GENERATE_ENV).as_deref() != Ok("1") {
        println!("{GENERATE_ENV} is not set to 1: generator skipped, nothing written");
        return;
    }
    assert_eq!(
        locked_sqlx_version(),
        "0.8.6",
        "fixtures are only generated on the sqlx 0.8.6 tree (D-07)"
    );
    let dir = fixture_dir();
    let path = dir.join(FIXTURE_FILE);
    assert!(
        !path.exists(),
        "{} already exists: the fixture is never overwritten",
        path.display()
    );
    std::fs::create_dir_all(&dir).unwrap();

    let garrison = SqliteGarrison::connect(&path, GarrisonConfig::default(), FIXTURE_PALADIN_ID)
        .await
        .unwrap();
    garrison
        .remember(GarrisonEntry::new(
            ConversationRole::User,
            FIXTURE_ENTRY_ONE.to_string(),
        ))
        .await
        .unwrap();
    garrison
        .remember(GarrisonEntry::new(
            ConversationRole::User,
            FIXTURE_ENTRY_TWO.to_string(),
        ))
        .await
        .unwrap();
    drop(garrison);
    tokio::time::sleep(Duration::from_millis(250)).await;

    let vault = SqliteVault::new(&path).await.unwrap();
    let namespace = Namespace::parse(FIXTURE_NAMESPACE).unwrap();
    vault
        .put(
            &namespace,
            FIXTURE_KEY,
            json!({ "note": FIXTURE_VAULT_NOTE }),
        )
        .await
        .unwrap();
    drop(vault);
    tokio::time::sleep(Duration::from_millis(250)).await;

    // The checkpoint connection must be the last one open: closing it removes -wal and -shm.
    let options = SqliteConnectOptions::from_str(&format!("sqlite://{}", path.display())).unwrap();
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .unwrap();
    sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
        .execute(&pool)
        .await
        .unwrap();
    pool.close().await;
    tokio::time::sleep(Duration::from_millis(250)).await;

    for sidecar in ["-wal", "-shm"] {
        let side = PathBuf::from(format!("{}{sidecar}", path.display()));
        assert!(
            !side.exists(),
            "{} left behind: never commit a fixture whose sidecars existed",
            side.display()
        );
    }
    println!("wrote {}", path.display());
}

/// A sqlx 0.8.6 database opens through `SqliteGarrison::connect`, keeps its seeded entries and
/// leaves the migration history untouched.
#[tokio::test(flavor = "multi_thread")]
async fn garrison_opens_sqlx_086_database() {
    let dir = tempfile::tempdir().unwrap();
    let copy = copy_fixture(dir.path());

    let before = migration_history(&copy).await;
    let versions: Vec<i64> = before.iter().map(|row| row.version).collect();
    assert_eq!(versions, vec![1, 2, 3]);

    let garrison = SqliteGarrison::connect(&copy, GarrisonConfig::default(), FIXTURE_PALADIN_ID)
        .await
        .unwrap();
    let recalled = garrison.recall_recent(10).await.unwrap();
    let texts: Vec<&str> = recalled
        .iter()
        .map(|entry| entry.content.as_str())
        .collect();
    assert!(texts.contains(&FIXTURE_ENTRY_ONE), "entries: {texts:?}");
    assert!(texts.contains(&FIXTURE_ENTRY_TWO), "entries: {texts:?}");
    drop(garrison);
    tokio::time::sleep(Duration::from_millis(250)).await;

    let after = migration_history(&copy).await;
    assert_eq!(before, after);
}

/// A sqlx 0.8.6 database opens through `SqliteVault::new`, keeps its seeded record and leaves the
/// migration history untouched.
#[tokio::test(flavor = "multi_thread")]
async fn vault_opens_sqlx_086_database() {
    let dir = tempfile::tempdir().unwrap();
    let copy = copy_fixture(dir.path());

    let before = migration_history(&copy).await;
    let versions: Vec<i64> = before.iter().map(|row| row.version).collect();
    assert_eq!(versions, vec![1, 2, 3]);

    let vault = SqliteVault::new(&copy).await.unwrap();
    let namespace = Namespace::parse(FIXTURE_NAMESPACE).unwrap();
    let record = vault
        .get(&namespace, FIXTURE_KEY)
        .await
        .unwrap()
        .expect("the seeded vault record is present");
    assert_eq!(record.value(), &json!({ "note": FIXTURE_VAULT_NOTE }));
    drop(vault);
    tokio::time::sleep(Duration::from_millis(250)).await;

    let after = migration_history(&copy).await;
    assert_eq!(before, after);
}

/// The empty-database edge: a brand-new file migrates to exactly three versions.
#[tokio::test(flavor = "multi_thread")]
async fn fresh_file_migrates_to_three_versions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fresh.db");

    let garrison = SqliteGarrison::connect(&path, GarrisonConfig::default(), FIXTURE_PALADIN_ID)
        .await
        .unwrap();
    drop(garrison);
    tokio::time::sleep(Duration::from_millis(250)).await;

    let history = migration_history(&path).await;
    assert_eq!(history.len(), 3);
}
