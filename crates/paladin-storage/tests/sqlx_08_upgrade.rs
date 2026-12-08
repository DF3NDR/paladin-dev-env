#![cfg(feature = "sqlite")]
//! SEC-12 / D-07 / D-08 / D-18 proof that SQLite databases written by Paladin on sqlx 0.8.6
//! still open through every real SQLite store constructor.
//!
//! The fixtures under `tests/fixtures/sqlx-0.8.6/` are genuine 0.8.6 output. They are never
//! regenerated once the lock has moved: each generator below refuses to run unless the workspace
//! `Cargo.lock` still locks sqlx 0.8.6, an explicit environment variable is set, and the fixture
//! file does not exist yet.
//!
//! The tests are lock-agnostic. They pass on 0.8.6 (the baseline, taken before the bump) and must
//! pass unchanged on 0.9 (the proof): each opens a temporary copy of a fixture through the real
//! store constructor, reads the seeded row back through the port, and asserts that every column
//! of every `_sqlx_migrations` row is identical before and after the open.
//!
//! All SQL in this file is a string literal so the file compiles unchanged on sqlx 0.9.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::Duration;

use chrono::{DateTime, TimeZone, Utc};
use paladin_core::platform::container::run::RunId;
use paladin_core::platform::container::waypoint::{ThreadId, Waypoint, WaypointId};
use paladin_ports::output::waypoint_port::WaypointPort;
use paladin_storage::waypoint::contract_tests::sample_waypoint_at;
use paladin_storage::waypoint::sqlite::SqliteWaypointStore;
use sqlx::Row;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

/// File name of the committed shared-migrator fixture (`migrations/sqlite`, seven stores).
const MIGRATOR_FIXTURE: &str = "storage_sqlite_0.8.6.db";
/// Environment variable that switches the generators on (test-only).
const GENERATE_ENV: &str = "PALADIN_WRITE_SQLX_086_FIXTURES";
/// File name of the committed inline-DDL fixture (`SqliteStore`, workflow and user repositories).
const INLINE_DDL_FIXTURE: &str = "storage_inline_ddl_0.8.6.db";
/// The versions the shared migrator records: 001-008 and 010-014 (there is no 009).
const EXPECTED_VERSIONS: [i64; 13] = [1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14];

/// Thread the seeded Waypoint belongs to.
const FIXTURE_THREAD_ID: &str = "fixture-thread-0001";
/// Identity of the seeded Waypoint (a UUID, as `WaypointId` requires).
const FIXTURE_WAYPOINT_ID: &str = "0193a5c0-0000-7000-8000-000000000001";
/// Identity of the seeded Run (a UUID, as `RunId` requires).
const FIXTURE_RUN_ID: &str = "0193a5c0-0000-7000-8000-000000000002";
/// Identity of the seeded Assistant.
const FIXTURE_ASSISTANT_ID: &str = "fixture-assistant-0001";
/// Identity of the seeded RunSchedule (a UUID).
const FIXTURE_SCHEDULE_ID: &str = "0193a5c0-0000-7000-8000-000000000003";
/// Identity of the seeded WebhookDelivery (a UUID).
const FIXTURE_DELIVERY_ID: &str = "0193a5c0-0000-7000-8000-000000000004";
/// Thread the seeded trace record belongs to.
const FIXTURE_TRACE_THREAD_ID: &str = "fixture-trace-thread-0001";
/// Identity of the seeded treasury notice (a UUID string).
const FIXTURE_NOTICE_ID: &str = "0193a5c0-0000-7000-8000-000000000005";
/// Tenant the treasury rows are attributed to.
const FIXTURE_TENANT: &str = "fixture-tenant";
/// API key label the treasury rows are attributed to.
const FIXTURE_API_KEY: &str = "fixture-key";
/// Model name in the settled spend breakdown.
const FIXTURE_MODEL: &str = "fixture-model";
/// Identity of the seeded content item (a UUID).
const FIXTURE_CONTENT_ID: &str = "0193a5c0-0000-7000-8000-000000000006";
/// Identity of the seeded persisted workflow (a UUID).
const FIXTURE_WORKFLOW_ID: &str = "0193a5c0-0000-7000-8000-000000000007";
/// Identity of the seeded user (a UUID).
const FIXTURE_USER_ID: &str = "0193a5c0-0000-7000-8000-000000000008";
/// Username of the seeded user.
const FIXTURE_USER_NAME: &str = "fixture-user";
/// Email of the seeded user (a reserved, undeliverable domain).
const FIXTURE_USER_EMAIL: &str = "fixture@example.invalid";
/// Password-hash column of the seeded user: a benign string, not a secret.
const FIXTURE_USER_HASH: &str = "fixture-hash-not-a-secret";
/// Benign free text carried by every seeded row.
const FIXTURE_NOTE: &str = "sqlx 0.8.6 fixture";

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

/// A whole-second instant every seeded timestamp is built from, so rows read back byte-identical
/// on a backend that stores sub-second precision.
fn fixture_instant() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 8, 12, 0, 0)
        .single()
        .expect("a valid UTC instant")
}

/// Directory holding the committed fixtures.
fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("sqlx-0.8.6")
}

/// Copies the committed fixture `file` into `dir` and returns the copy's path. The committed
/// file is never opened in place.
fn copy_fixture(dir: &Path, file: &str) -> PathBuf {
    let target = dir.join(file);
    std::fs::copy(fixture_dir().join(file), &target).unwrap();
    target
}

/// A `sqlite://` URL for `path`, as the store constructors take it.
fn sqlite_url(path: &Path) -> String {
    format!("sqlite://{}", path.display())
}

/// Reads every `_sqlx_migrations` row, ordered by version, through an independent
/// single-connection pool and closes that pool before returning, so a constructor can open the
/// file afterwards. Ordering by `version` keeps equality independent of rowid or insertion order.
async fn migration_history(path: &Path) -> Vec<MigrationRow> {
    let options = SqliteConnectOptions::from_str(&sqlite_url(path)).unwrap();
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

/// Asserts that none of the rollback-journal or WAL sidecars of `path` exists.
fn assert_no_sidecars(path: &Path) {
    for sidecar in ["-wal", "-shm", "-journal"] {
        let side = PathBuf::from(format!("{}{sidecar}", path.display()));
        assert!(
            !side.exists(),
            "{} left behind: never commit a fixture whose sidecars existed",
            side.display()
        );
    }
}

/// Shared open-and-compare steps for every store that runs the `migrations/sqlite` migrator.
///
/// Copies the migrator fixture into its own tempdir, snapshots `_sqlx_migrations`, hands the
/// copy's URL to `open_and_read` (which opens the real constructor, reads the seeded row back
/// and drops the store), then asserts the history is identical on all six columns.
async fn assert_migrator_fixture_opens<F, Fut>(open_and_read: F)
where
    F: FnOnce(String) -> Fut,
    Fut: Future<Output = ()>,
{
    let dir = tempfile::tempdir().unwrap();
    let copy = copy_fixture(dir.path(), MIGRATOR_FIXTURE);

    let before = migration_history(&copy).await;
    let versions: Vec<i64> = before.iter().map(|row| row.version).collect();
    assert_eq!(versions, EXPECTED_VERSIONS.to_vec());

    open_and_read(sqlite_url(&copy)).await;
    tokio::time::sleep(Duration::from_millis(250)).await;

    let after = migration_history(&copy).await;
    assert_eq!(before, after);
}

/// The seeded Waypoint: the shared contract sample, pinned to the fixture identifiers.
fn fixture_waypoint() -> Waypoint {
    let thread = ThreadId::new(FIXTURE_THREAD_ID).unwrap();
    let mut waypoint = sample_waypoint_at(&thread, 0, fixture_instant());
    waypoint.waypoint_id = fixture_waypoint_id();
    waypoint
}

/// The seeded Waypoint's identity (`WaypointId` serialises as a bare UUID string).
fn fixture_waypoint_id() -> WaypointId {
    serde_json::from_value(serde_json::json!(FIXTURE_WAYPOINT_ID)).unwrap()
}

/// The seeded Run's identity.
fn fixture_run_id() -> RunId {
    RunId::parse(FIXTURE_RUN_ID).unwrap()
}

/// Writes the committed shared-migrator fixture through the seven real constructors that run
/// `migrations/sqlite`. Ignored by default and guarded: it only runs with
/// `PALADIN_WRITE_SQLX_086_FIXTURES=1`, only while the lock is on sqlx 0.8.6 (D-07), and never
/// overwrites an existing file.
#[tokio::test]
#[ignore = "generator: writes the committed sqlx 0.8.6 fixture, see PALADIN_WRITE_SQLX_086_FIXTURES"]
async fn generate_sqlx_086_migrator_fixture() {
    use paladin_core::platform::container::allowance::{
        AllowanceLimitKind, AllowanceScopeKind, AllowanceWarning, NoticeKind, NoticeRecord,
    };
    use paladin_core::platform::container::assistant::AssistantId;
    use paladin_core::platform::container::cost::{Cost, CurrencyCode};
    use paladin_core::platform::container::run_schedule::RunScheduleId;
    use paladin_core::platform::container::treasury_ledger::{
        LedgerScope, ReserveRequest, SettleRequest, SettlementKey,
    };
    use paladin_core::platform::container::webhook::WebhookDeliveryId;
    use paladin_ports::output::assistant_repository_port::AssistantRepositoryPort;
    use paladin_ports::output::run_repository_port::RunRepositoryPort;
    use paladin_ports::output::run_schedule_repository_port::RunScheduleRepositoryPort;
    use paladin_ports::output::run_trace_port::RunTracePort;
    use paladin_ports::output::treasury_ledger_port::TreasuryLedgerPort;
    use paladin_ports::output::treasury_notice_port::TreasuryNoticePort;
    use paladin_ports::output::webhook_delivery_port::WebhookDeliveryRepositoryPort;
    use paladin_storage::assistant::contract_tests::sample_new_version;
    use paladin_storage::assistant::sqlite::SqliteAssistantRepository;
    use paladin_storage::run::contract_tests::sample_run;
    use paladin_storage::run::sqlite::SqliteRunRepository;
    use paladin_storage::run_schedule::contract_tests::sample_schedule;
    use paladin_storage::run_schedule::sqlite::SqliteRunScheduleRepository;
    use paladin_storage::run_trace::contract_tests::sample_record;
    use paladin_storage::run_trace::sqlite::SqliteRunTraceStore;
    use paladin_storage::treasury::sqlite::SqliteTreasuryLedger;
    use paladin_storage::webhook::contract_tests::sample_delivery;
    use paladin_storage::webhook::sqlite::SqliteWebhookDeliveryRepository;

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
    let path = dir.join(MIGRATOR_FIXTURE);
    assert!(
        !path.exists(),
        "{} already exists: the fixture is never overwritten",
        path.display()
    );
    std::fs::create_dir_all(&dir).unwrap();
    let url = sqlite_url(&path);
    let settle = || tokio::time::sleep(Duration::from_millis(250));

    // 1. Waypoint.
    let waypoint_store = SqliteWaypointStore::new(&url).await.unwrap();
    waypoint_store.save(&fixture_waypoint()).await.unwrap();
    drop(waypoint_store);
    settle().await;

    // 2. Assistant first, then the Run that names it.
    let assistants = SqliteAssistantRepository::new(&url).await.unwrap();
    let assistant_id = AssistantId::new(FIXTURE_ASSISTANT_ID).unwrap();
    assistants
        .create(&assistant_id, sample_new_version("fixture"))
        .await
        .unwrap();
    drop(assistants);
    settle().await;

    let runs = SqliteRunRepository::new(&url).await.unwrap();
    let thread = ThreadId::new(FIXTURE_THREAD_ID).unwrap();
    let mut run = sample_run(&thread, FIXTURE_ASSISTANT_ID, fixture_instant());
    run.run_id = fixture_run_id();
    runs.insert(&run).await.unwrap();
    drop(runs);
    settle().await;

    // 3. RunSchedule.
    let schedules = SqliteRunScheduleRepository::new(&url).await.unwrap();
    let mut schedule = sample_schedule("fixture");
    schedule.schedule_id = RunScheduleId::parse(FIXTURE_SCHEDULE_ID).unwrap();
    schedules.insert(schedule).await.unwrap();
    drop(schedules);
    settle().await;

    // 4. WebhookDelivery.
    let deliveries = SqliteWebhookDeliveryRepository::new(&url).await.unwrap();
    let mut delivery = sample_delivery("fixture", fixture_instant());
    delivery.delivery_id = WebhookDeliveryId::parse(FIXTURE_DELIVERY_ID).unwrap();
    delivery.run_id = fixture_run_id();
    deliveries.enqueue(delivery).await.unwrap();
    drop(deliveries);
    settle().await;

    // 5. RunTrace.
    let traces = SqliteRunTraceStore::new(&url).await.unwrap();
    let trace_thread = ThreadId::new(FIXTURE_TRACE_THREAD_ID).unwrap();
    let mut record = sample_record(&trace_thread, 1, 0);
    record.at = fixture_instant();
    traces.append(&[record]).await.unwrap();
    drop(traces);
    settle().await;

    // 6. Treasury: a reserved-then-settled spend row plus one recorded notice.
    let treasury = SqliteTreasuryLedger::new(&url).await.unwrap();
    let usd = CurrencyCode::new("USD").unwrap();
    let scope = LedgerScope::new(FIXTURE_TENANT, FIXTURE_API_KEY);
    let key = SettlementKey::new(fixture_run_id(), 1, 1);
    let window_start = fixture_instant();
    let window_end = window_start + chrono::Duration::hours(24);
    let reservation = treasury
        .reserve(ReserveRequest {
            scope: scope.clone(),
            hold: Cost::new(10, usd.clone()),
            ceiling: Cost::new(100, usd.clone()),
            window_start,
            window_end,
            key: Some(key.clone()),
        })
        .await
        .unwrap();
    treasury
        .settle(SettleRequest {
            scope,
            key,
            amount: Cost::new(7, usd.clone()),
            model_breakdown: std::collections::BTreeMap::from([(FIXTURE_MODEL.to_string(), 7)]),
            reservation: Some(reservation),
        })
        .await
        .unwrap();
    treasury
        .record(&NoticeRecord {
            notice_id: FIXTURE_NOTICE_ID.to_string(),
            tenant_id: FIXTURE_TENANT.to_string(),
            api_key_id: Some(FIXTURE_API_KEY.to_string()),
            warning: AllowanceWarning {
                scope_kind: AllowanceScopeKind::ApiKey,
                limit_kind: AllowanceLimitKind::Window,
                balance: Cost::new(80, usd.clone()),
                ceiling: Cost::new(100, usd),
                window_start: Some(window_start),
                window_end: Some(window_end),
                warn_at: 80,
            },
            run_id: Some(fixture_run_id()),
            recorded_at: window_start,
            kind: NoticeKind::Warning,
        })
        .await
        .unwrap();
    drop(treasury);
    settle().await;

    assert_no_sidecars(&path);
    println!("wrote {} ({FIXTURE_NOTE})", path.display());
}

/// The three tables the inline-DDL stores create and the fixture seeds.
#[derive(Debug, Clone, Copy)]
enum InlineTable {
    ContentItems,
    WorkflowState,
    Users,
}

/// Counts the rows of one inline-DDL table through an independent single-connection pool that is
/// closed before returning, so a constructor can open the file afterwards. Each arm is a literal
/// query so the file compiles unchanged on sqlx 0.9.
async fn count_rows(path: &Path, table: InlineTable) -> i64 {
    let options = SqliteConnectOptions::from_str(&sqlite_url(path)).unwrap();
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .unwrap();
    let count: i64 = match table {
        InlineTable::ContentItems => sqlx::query_scalar("SELECT COUNT(*) FROM content_items")
            .fetch_one(&pool)
            .await
            .unwrap(),
        InlineTable::WorkflowState => sqlx::query_scalar("SELECT COUNT(*) FROM workflow_state")
            .fetch_one(&pool)
            .await
            .unwrap(),
        InlineTable::Users => sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(&pool)
            .await
            .unwrap(),
    };
    pool.close().await;
    count
}

/// The seeded content item: a text item pinned to the fixture identity and instant.
fn fixture_content_item() -> paladin_core::platform::container::content::ContentItem {
    use paladin_core::base::entity::Entity;
    use paladin_core::platform::container::content::{
        ContentData, ContentItem, ContentType, TextContent,
    };

    let data = ContentData {
        content: ContentType::Text(TextContent {
            path: None,
            content: Some(FIXTURE_NOTE.to_string()),
            filesize: 18,
        }),
        url: None,
        hash: Some("fixture-content-hash".to_string()),
        source_id: None,
        source_url: None,
        description: Some(FIXTURE_NOTE.to_string()),
        tags: None,
        source: Some("fixture".to_string()),
        author: None,
        pub_date: None,
        mod_date: None,
    };
    ContentItem {
        entity: Entity {
            uuid: uuid::Uuid::parse_str(FIXTURE_CONTENT_ID).unwrap(),
            created: fixture_instant(),
            modified: fixture_instant(),
            data,
            name: Some("fixture content".to_string()),
            version: true,
        },
    }
}

/// The seeded persisted workflow: an empty pending definition pinned to the fixture identity.
fn fixture_persisted_workflow() -> paladin_ports::output::workflow_repository_port::PersistedWorkflow
{
    use paladin_core::platform::container::orchestration_context::OrchestrationContext;
    use paladin_core::platform::container::workflow::{Workflow, WorkflowExecutionOrder};
    use paladin_ports::output::workflow_repository_port::PersistedWorkflow;

    let id = uuid::Uuid::parse_str(FIXTURE_WORKFLOW_ID).unwrap();
    let mut context = OrchestrationContext::new("fixture".to_string(), "fixture".to_string());
    context.started_at = fixture_instant();
    let definition = Workflow {
        id,
        name: "fixture-workflow".to_string(),
        description: FIXTURE_NOTE.to_string(),
        jobs: Vec::new(),
        listeners: Vec::new(),
        queues: Vec::new(),
        execution_order: WorkflowExecutionOrder::Sequential,
        context,
        created_at: fixture_instant(),
        updated_at: fixture_instant(),
    };
    let mut record = PersistedWorkflow::pending(definition);
    record.updated_at = fixture_instant();
    record
}

/// The seeded user: benign username, email and password-hash strings pinned to the fixture
/// identity and instant.
fn fixture_user() -> paladin_core::platform::container::user::User {
    use paladin_core::platform::container::user::{Email, User};

    let email = Email::new(FIXTURE_USER_EMAIL.to_string()).unwrap();
    let mut user = User::new_user(
        FIXTURE_USER_NAME.to_string(),
        email,
        FIXTURE_USER_HASH.to_string(),
        None,
    );
    user.uuid = uuid::Uuid::parse_str(FIXTURE_USER_ID).unwrap();
    user.created = fixture_instant();
    user.modified = fixture_instant();
    user
}

/// Writes the committed inline-DDL fixture through the three stores that run their own
/// `CREATE TABLE IF NOT EXISTS` (D-18). Ignored by default and guarded exactly like the migrator
/// generator: `PALADIN_WRITE_SQLX_086_FIXTURES=1`, sqlx 0.8.6 locked, no existing file.
#[tokio::test]
#[ignore = "generator: writes the committed sqlx 0.8.6 fixture, see PALADIN_WRITE_SQLX_086_FIXTURES"]
async fn generate_sqlx_086_inline_ddl_fixture() {
    use paladin_ports::output::repository_port::ContentRepository;
    use paladin_ports::output::user_repository_port::UserRepositoryPort;
    use paladin_ports::output::workflow_repository_port::WorkflowRepositoryPort;
    use paladin_storage::sqlite_content_repository::SqliteStore;
    use paladin_storage::sqlite_user_repository::SqliteUserRepository;
    use paladin_storage::sqlite_workflow_repository::SqliteWorkflowRepository;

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
    let path = dir.join(INLINE_DDL_FIXTURE);
    assert!(
        !path.exists(),
        "{} already exists: the fixture is never overwritten",
        path.display()
    );
    std::fs::create_dir_all(&dir).unwrap();
    let url = sqlite_url(&path);
    let settle = || tokio::time::sleep(Duration::from_millis(250));

    // `SqliteStore::new` does not create a missing file, so the first open asks for it.
    let content = SqliteStore::new(&format!("{url}?mode=rwc")).await.unwrap();
    content.create(fixture_content_item()).await.unwrap();
    drop(content);
    settle().await;

    let workflows = SqliteWorkflowRepository::new(&url).await.unwrap();
    workflows.save(&fixture_persisted_workflow()).await.unwrap();
    drop(workflows);
    settle().await;

    let users = SqliteUserRepository::new(&url).await.unwrap();
    users.save(fixture_user()).await.unwrap();
    drop(users);
    settle().await;

    assert_no_sidecars(&path);
    println!("wrote {} ({FIXTURE_NOTE})", path.display());
}

/// A sqlx 0.8.6 database opens through `SqliteWaypointStore::new`, keeps its seeded Waypoint and
/// leaves the migration history untouched.
#[tokio::test(flavor = "multi_thread")]
async fn waypoint_store_opens_sqlx_086_database() {
    assert_migrator_fixture_opens(|url| async move {
        let store = SqliteWaypointStore::new(&url).await.unwrap();
        let thread = ThreadId::new(FIXTURE_THREAD_ID).unwrap();
        let loaded = store
            .get(&thread, &fixture_waypoint_id())
            .await
            .unwrap()
            .expect("the seeded waypoint is present");
        assert_eq!(loaded.thread_id, thread);
        assert_eq!(loaded.waypoint_id, fixture_waypoint_id());
        drop(store);
    })
    .await;
}

/// A sqlx 0.8.6 database opens through `SqliteRunRepository::new` and keeps its seeded Run.
#[tokio::test(flavor = "multi_thread")]
async fn run_repository_opens_sqlx_086_database() {
    use paladin_ports::output::run_repository_port::RunRepositoryPort;
    use paladin_storage::run::sqlite::SqliteRunRepository;

    assert_migrator_fixture_opens(|url| async move {
        let repository = SqliteRunRepository::new(&url).await.unwrap();
        let loaded = repository
            .get(&fixture_run_id())
            .await
            .unwrap()
            .expect("the seeded run is present");
        assert_eq!(loaded.run_id, fixture_run_id());
        assert_eq!(loaded.assistant.assistant_id, FIXTURE_ASSISTANT_ID);
        assert_eq!(loaded.thread_id.as_str(), FIXTURE_THREAD_ID);
        drop(repository);
    })
    .await;
}

/// A sqlx 0.8.6 database opens through `SqliteAssistantRepository::new` and keeps its seeded
/// Assistant.
#[tokio::test(flavor = "multi_thread")]
async fn assistant_repository_opens_sqlx_086_database() {
    use paladin_core::platform::container::assistant::AssistantId;
    use paladin_ports::output::assistant_repository_port::AssistantRepositoryPort;
    use paladin_storage::assistant::sqlite::SqliteAssistantRepository;

    assert_migrator_fixture_opens(|url| async move {
        let repository = SqliteAssistantRepository::new(&url).await.unwrap();
        let id = AssistantId::new(FIXTURE_ASSISTANT_ID).unwrap();
        let loaded = repository
            .get(&id)
            .await
            .unwrap()
            .expect("the seeded assistant is present");
        assert_eq!(loaded.assistant_id, id);
        assert_eq!(loaded.latest, 1);
        drop(repository);
    })
    .await;
}

/// A sqlx 0.8.6 database opens through `SqliteRunScheduleRepository::new` and keeps its seeded
/// RunSchedule.
#[tokio::test(flavor = "multi_thread")]
async fn run_schedule_repository_opens_sqlx_086_database() {
    use paladin_core::platform::container::run_schedule::RunScheduleId;
    use paladin_ports::output::run_schedule_repository_port::RunScheduleRepositoryPort;
    use paladin_storage::run_schedule::sqlite::SqliteRunScheduleRepository;

    assert_migrator_fixture_opens(|url| async move {
        let repository = SqliteRunScheduleRepository::new(&url).await.unwrap();
        let id = RunScheduleId::parse(FIXTURE_SCHEDULE_ID).unwrap();
        let loaded = repository
            .get(&id)
            .await
            .unwrap()
            .expect("the seeded schedule is present");
        assert_eq!(loaded.schedule_id, id);
        drop(repository);
    })
    .await;
}

/// A sqlx 0.8.6 database opens through `SqliteWebhookDeliveryRepository::new` and keeps its
/// seeded WebhookDelivery.
#[tokio::test(flavor = "multi_thread")]
async fn webhook_delivery_repository_opens_sqlx_086_database() {
    use paladin_core::platform::container::webhook::WebhookDeliveryId;
    use paladin_ports::output::webhook_delivery_port::WebhookDeliveryRepositoryPort;
    use paladin_storage::webhook::sqlite::SqliteWebhookDeliveryRepository;

    assert_migrator_fixture_opens(|url| async move {
        let repository = SqliteWebhookDeliveryRepository::new(&url).await.unwrap();
        let id = WebhookDeliveryId::parse(FIXTURE_DELIVERY_ID).unwrap();
        let loaded = repository
            .get(&id)
            .await
            .unwrap()
            .expect("the seeded delivery is present");
        assert_eq!(loaded.delivery_id, id);
        assert_eq!(loaded.run_id, fixture_run_id());
        drop(repository);
    })
    .await;
}

/// A sqlx 0.8.6 database opens through `SqliteRunTraceStore::new` and keeps its seeded record.
#[tokio::test(flavor = "multi_thread")]
async fn run_trace_store_opens_sqlx_086_database() {
    use paladin_ports::output::run_trace_port::RunTracePort;
    use paladin_storage::run_trace::sqlite::SqliteRunTraceStore;

    assert_migrator_fixture_opens(|url| async move {
        let store = SqliteRunTraceStore::new(&url).await.unwrap();
        let thread = ThreadId::new(FIXTURE_TRACE_THREAD_ID).unwrap();
        let records = store.read(&thread, 0, 10).await.unwrap();
        assert_eq!(records.len(), 1, "exactly the seeded record is present");
        assert_eq!(records[0].thread_id, thread);
        assert_eq!(records[0].seq, 1);
        drop(store);
    })
    .await;
}

/// A sqlx 0.8.6 database opens through `SqliteTreasuryLedger::new`, keeps the settled spend row
/// and the recorded notice.
#[tokio::test(flavor = "multi_thread")]
async fn treasury_ledger_opens_sqlx_086_database() {
    use paladin_core::platform::container::cost::{Cost, CurrencyCode};
    use paladin_core::platform::container::treasury_ledger::SpendQuery;
    use paladin_ports::output::treasury_ledger_port::TreasuryLedgerPort;
    use paladin_ports::output::treasury_notice_port::TreasuryNoticePort;
    use paladin_storage::treasury::sqlite::SqliteTreasuryLedger;

    assert_migrator_fixture_opens(|url| async move {
        let ledger = SqliteTreasuryLedger::new(&url).await.unwrap();
        let spend = ledger.spend(SpendQuery::default()).await.unwrap();
        assert_eq!(spend.len(), 1, "one tenant group is present");
        assert_eq!(spend[0].group, FIXTURE_TENANT);
        assert_eq!(
            spend[0].amount,
            Cost::new(7, CurrencyCode::new("USD").unwrap())
        );
        assert_eq!(spend[0].settlements, 1);
        let notices = ledger.notices_for_run(&fixture_run_id()).await.unwrap();
        assert_eq!(notices.len(), 1, "exactly the seeded notice is present");
        assert_eq!(notices[0].notice_id, FIXTURE_NOTICE_ID);
        drop(ledger);
    })
    .await;
}

/// The adjacency edge: 008 and 010 are both applied and nothing fills 009.
#[tokio::test(flavor = "multi_thread")]
async fn sqlx_086_history_has_thirteen_rows_with_the_009_gap() {
    let dir = tempfile::tempdir().unwrap();
    let copy = copy_fixture(dir.path(), MIGRATOR_FIXTURE);

    let history = migration_history(&copy).await;
    assert_eq!(history.len(), 13);
    let versions: Vec<i64> = history.iter().map(|row| row.version).collect();
    assert_eq!(versions, EXPECTED_VERSIONS.to_vec());
    assert!(!versions.contains(&9), "there is no migration 009");
    for row in &history {
        assert!(
            row.success,
            "migration {} is not marked successful",
            row.version
        );
        assert!(
            !row.checksum.is_empty(),
            "migration {} has an empty checksum",
            row.version
        );
    }
}

/// The empty-database edge: a brand-new file migrates to exactly the thirteen versions.
#[tokio::test(flavor = "multi_thread")]
async fn fresh_file_migrates_to_thirteen_versions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fresh.db");

    let store = SqliteWaypointStore::new(&sqlite_url(&path)).await.unwrap();
    drop(store);
    tokio::time::sleep(Duration::from_millis(250)).await;

    let versions: Vec<i64> = migration_history(&path)
        .await
        .iter()
        .map(|row| row.version)
        .collect();
    assert_eq!(versions, EXPECTED_VERSIONS.to_vec());
}

/// A sqlx 0.8.6 database opens through `SqliteStore::new` and keeps its seeded content item.
#[tokio::test(flavor = "multi_thread")]
async fn sqlite_store_opens_sqlx_086_database() {
    use paladin_ports::output::repository_port::ContentRepository;
    use paladin_storage::sqlite_content_repository::SqliteStore;

    let dir = tempfile::tempdir().unwrap();
    let copy = copy_fixture(dir.path(), INLINE_DDL_FIXTURE);
    let before = count_rows(&copy, InlineTable::ContentItems).await;
    assert_eq!(before, 1);

    let store = SqliteStore::new(&sqlite_url(&copy)).await.unwrap();
    let id = uuid::Uuid::parse_str(FIXTURE_CONTENT_ID).unwrap();
    let loaded = store
        .get_by_id(id)
        .await
        .unwrap()
        .expect("the seeded content item is present");
    assert_eq!(loaded.uuid(), id);
    drop(store);
    tokio::time::sleep(Duration::from_millis(250)).await;

    assert_eq!(count_rows(&copy, InlineTable::ContentItems).await, before);
}

/// A sqlx 0.8.6 database opens through `SqliteWorkflowRepository::new` and keeps its seeded
/// persisted workflow.
#[tokio::test(flavor = "multi_thread")]
async fn workflow_repository_opens_sqlx_086_database() {
    use paladin_ports::output::workflow_repository_port::WorkflowRepositoryPort;
    use paladin_storage::sqlite_workflow_repository::SqliteWorkflowRepository;

    let dir = tempfile::tempdir().unwrap();
    let copy = copy_fixture(dir.path(), INLINE_DDL_FIXTURE);
    let before = count_rows(&copy, InlineTable::WorkflowState).await;
    assert_eq!(before, 1);

    let repository = SqliteWorkflowRepository::new(&sqlite_url(&copy))
        .await
        .unwrap();
    let id = uuid::Uuid::parse_str(FIXTURE_WORKFLOW_ID).unwrap();
    let loaded = repository
        .load(id)
        .await
        .unwrap()
        .expect("the seeded workflow is present");
    assert_eq!(loaded.workflow_id, id);
    drop(repository);
    tokio::time::sleep(Duration::from_millis(250)).await;

    assert_eq!(count_rows(&copy, InlineTable::WorkflowState).await, before);
}

/// A sqlx 0.8.6 database opens through `SqliteUserRepository::new`, which re-runs its inline
/// `CREATE TABLE` and the duplicate-column-tolerant `ALTER TABLE users ADD COLUMN role`, and
/// keeps its seeded user.
#[tokio::test(flavor = "multi_thread")]
async fn user_repository_opens_sqlx_086_database() {
    use paladin_ports::output::user_repository_port::UserRepositoryPort;
    use paladin_storage::sqlite_user_repository::SqliteUserRepository;

    let dir = tempfile::tempdir().unwrap();
    let copy = copy_fixture(dir.path(), INLINE_DDL_FIXTURE);
    let before = count_rows(&copy, InlineTable::Users).await;
    assert_eq!(before, 1);

    let repository = SqliteUserRepository::new(&sqlite_url(&copy)).await.unwrap();
    let loaded = repository
        .find_by_username(FIXTURE_USER_NAME)
        .await
        .unwrap()
        .expect("the seeded user is present");
    assert_eq!(loaded.username(), FIXTURE_USER_NAME);
    assert_eq!(loaded.uuid.to_string(), FIXTURE_USER_ID);
    drop(repository);
    tokio::time::sleep(Duration::from_millis(250)).await;

    assert_eq!(count_rows(&copy, InlineTable::Users).await, before);
}
