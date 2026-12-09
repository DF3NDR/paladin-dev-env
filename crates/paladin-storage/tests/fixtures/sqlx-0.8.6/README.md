# sqlx 0.8.6 storage fixtures

Two genuine SQLite databases written by `paladin-storage` store constructors on a tree whose
`Cargo.lock` locks sqlx 0.8.6 (SEC-12, Phase 63 D-07, D-08, D-09, D-18). The upgrade tests in
`crates/paladin-storage/tests/sqlx_08_upgrade.rs` open a temporary copy of each through the real
store constructors, read the seeded rows back through the port, and assert that every column of
every `_sqlx_migrations` row is identical before and after the open.

The files must never be regenerated after the lock moves to sqlx 0.9: a file written by 0.9
proves nothing about 0.8 databases. Each generator refuses to run unless the lock still reads
sqlx 0.8.6 and its fixture does not exist. The shipped migration files under
`crates/paladin-storage/migrations/` are never edited to make a fixture open (D-09). To reproduce
the bytes, follow "Reproducing the bytes" below.

## Reproducing the bytes

The generator tests live in `crates/paladin-storage/tests/sqlx_08_upgrade.rs`. Each generator is
added by the same commit as its fixture, so it is absent from that fixture's generating (parent)
commit. To reproduce a fixture:

1. Check out its generating commit (listed in the fixture's provenance table) in a scratch
   worktree. It locks sqlx 0.8.6 and has no copy of that fixture.
2. Copy the test file from the commit that adds the fixture (also listed in the provenance
   table): `git checkout <adding commit> -- crates/paladin-storage/tests/sqlx_08_upgrade.rs`.
3. Run that fixture's generator command.

On any tree whose `Cargo.lock` locks sqlx 0.9 the `#[ignore]` generators are inert by design: each
asserts that the lock reads `0.8.6` and that its fixture does not exist, so running one on the
current tree fails or writes nothing, and none of them regenerates a committed file.

## storage_sqlite_0.8.6.db (shared `migrations/sqlite` migrator, D-08)

Written by all seven constructors that embed `sqlx::migrate!("migrations/sqlite")`, one after the
other on the same file, each dropped before the next opens.

| Field | Value |
|-------|-------|
| Generating commit | `d89a4aba03631658f78b9b88916460ad8c6ad9e7` (parent of the commit that adds this file) |
| Commit that adds the file and the generator | `1a338b163e9b3f898929a8c56ce67203917571eb` |
| sqlx | 0.8.6 (as locked at the generating commit) |
| libsqlite3-sys | 0.30.1 (as locked at the generating commit) |
| rustc | `rustc 1.97.1 (8bab26f4f 2026-07-14)` |
| Generator command | `PALADIN_WRITE_SQLX_086_FIXTURES=1 cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade -- --ignored generate_sqlx_086_migrator_fixture --nocapture` |
| Journal mode | DELETE; no `-wal`, `-shm` or `-journal` sidecar exists |
| Size | 167936 bytes |
| sha256 | `6392cefcd6cc1e54d2df3eb3263f87e0d1c0b9302af9c54d9a2035927b8c26f4` |

The migration sequence has no 009: the history is versions 1-8 and 10-14 (13 rows).

### Seeds

| Store | Constructor | Write method | Identifier | Read method |
|-------|-------------|--------------|------------|-------------|
| Waypoint | `SqliteWaypointStore::new` | `WaypointPort::save` | thread `fixture-thread-0001`, waypoint `0193a5c0-0000-7000-8000-000000000001` | `WaypointPort::get` |
| Assistant | `SqliteAssistantRepository::new` | `AssistantRepositoryPort::create` | `fixture-assistant-0001` | `AssistantRepositoryPort::get` |
| Run | `SqliteRunRepository::new` | `RunRepositoryPort::insert` | run `0193a5c0-0000-7000-8000-000000000002` (assistant `fixture-assistant-0001`, thread `fixture-thread-0001`) | `RunRepositoryPort::get` |
| RunSchedule | `SqliteRunScheduleRepository::new` | `RunScheduleRepositoryPort::insert` | `0193a5c0-0000-7000-8000-000000000003` | `RunScheduleRepositoryPort::get` |
| WebhookDelivery | `SqliteWebhookDeliveryRepository::new` | `WebhookDeliveryRepositoryPort::enqueue` | `0193a5c0-0000-7000-8000-000000000004` (run `...0002`) | `WebhookDeliveryRepositoryPort::get` |
| RunTrace | `SqliteRunTraceStore::new` | `RunTracePort::append` | thread `fixture-trace-thread-0001`, seq 1 | `RunTracePort::read` |
| Treasury ledger | `SqliteTreasuryLedger::new` | `TreasuryLedgerPort::reserve` then `settle` (7 nano USD, model `fixture-model`) | tenant `fixture-tenant`, key `fixture-key`, run `...0002` | `TreasuryLedgerPort::spend` |
| Treasury notice | `SqliteTreasuryLedger::new` | `TreasuryNoticePort::record` | notice `0193a5c0-0000-7000-8000-000000000005` (run `...0002`) | `TreasuryNoticePort::notices_for_run` |

### Independent reader (python3 `sqlite3` 3.53.1, on a scratch copy)

| Query | Result |
|-------|--------|
| `SELECT version FROM _sqlx_migrations ORDER BY version` | `1,2,3,4,5,6,7,8,10,11,12,13,14` |
| `SELECT count(*) FROM _sqlx_migrations` | 13 |
| `PRAGMA journal_mode` | `delete` |
| `waypoints` / `runs` / `assistants` / `assistant_versions` | 1 / 1 / 1 / 1 |
| `run_schedules` / `webhook_deliveries` / `run_traces` | 1 / 1 / 1 |
| `treasury_ledger` / `treasury_notices` | 2 (reserve and settle) / 1 |

## storage_inline_ddl_0.8.6.db (inline-DDL stores, D-18)

Written by the three stores that create their own tables inline with `CREATE TABLE IF NOT EXISTS`
instead of a migrator: `SqliteStore`, `SqliteWorkflowRepository` and `SqliteUserRepository`, one
after the other on the same file, each dropped before the next opens. These stores do not use
`_sqlx_migrations`, so this fixture proves the open path (connect, re-run the inline DDL, read the
seeded row), not a migrator. `SqliteStore::new` does not create a missing file, so the generator
opens it first with `?mode=rwc`. `SqliteUserRepository::new` also re-runs
`ALTER TABLE users ADD COLUMN role ...` against a table that already has the column, which
exercises its duplicate-column branch.

| Field | Value |
|-------|-------|
| Generating commit | `267cf9d7f7e7d23c79a10dcbbbb68bb24e133998` (parent of the commit that adds this file) |
| Commit that adds the file and the generator | `64d05251b9fff4a580aca10e7467c55c13f90fe0` |
| sqlx | 0.8.6 (as locked at the generating commit) |
| libsqlite3-sys | 0.30.1 (as locked at the generating commit) |
| rustc | `rustc 1.97.1 (8bab26f4f 2026-07-14)` |
| Generator command | `PALADIN_WRITE_SQLX_086_FIXTURES=1 cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade -- --ignored generate_sqlx_086_inline_ddl_fixture --nocapture` |
| Journal mode | DELETE; no `-wal`, `-shm` or `-journal` sidecar exists |
| Size | 98304 bytes |
| sha256 | `a887056c1482ce3be7f83ec3fae8b1a4f63dcbd35df93cbcb6d7ada4d9a3c581` |

The generator function itself is added by the same commit as the fixture, so it is absent from the
generating (parent) commit: copy the test file from the adding commit as described in "Reproducing
the bytes". It then runs against the generating commit's lock file and store code. (The parent
already carries the migrator generator and its test file, so copying the adding commit's version
of the file replaces it.)

### Seeds

| Store | Constructor | Write method | Identifier | Read method |
|-------|-------------|--------------|------------|-------------|
| Content | `SqliteStore::new` (URL ends `?mode=rwc` when generating) | `ContentRepository::create` | `0193a5c0-0000-7000-8000-000000000006` | `ContentRepository::get_by_id` |
| Workflow | `SqliteWorkflowRepository::new` | `WorkflowRepositoryPort::save` | `0193a5c0-0000-7000-8000-000000000007` | `WorkflowRepositoryPort::load` |
| User | `SqliteUserRepository::new` | `UserRepositoryPort::save` | uuid `0193a5c0-0000-7000-8000-000000000008`, username `fixture-user`, email `fixture@example.invalid`, password-hash column `fixture-hash-not-a-secret` | `UserRepositoryPort::find_by_username` |

### Independent reader (python3 `sqlite3` 3.53.1, on a scratch copy)

| Query | Result |
|-------|--------|
| tables | `content_items`, `content_list_items`, `content_lists`, `users`, `workflow_state`; no `_sqlx_migrations` |
| `PRAGMA journal_mode` | `delete` |
| `content_items` / `workflow_state` / `users` | 1 / 1 / 1 |

The seed text is benign by construction (free text is `sqlx 0.8.6 fixture` or a fixed identifier).
The files are binary, so the repository key-shape scan skips them; a byte-level regex scan for
credential shapes (`sk-`, `AKIA`, `ghp_`, `xox[abp]-`, PEM private-key header) was run against each
instead (T-63-05).
