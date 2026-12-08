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
the bytes, check out the generating commit below and run the generator command.

## storage_sqlite_0.8.6.db (shared `migrations/sqlite` migrator, D-08)

Written by all seven constructors that embed `sqlx::migrate!("migrations/sqlite")`, one after the
other on the same file, each dropped before the next opens.

| Field | Value |
|-------|-------|
| Generating commit | `d89a4aba03631658f78b9b88916460ad8c6ad9e7` (parent of the commit that adds this file) |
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

Filled in by the commit that adds this file.

The seed text is benign by construction (free text is `sqlx 0.8.6 fixture` or a fixed identifier).
The files are binary, so the repository key-shape scan skips them; a byte-level regex scan for
credential shapes (`sk-`, `AKIA`, `ghp_`, `xox[abp]-`, PEM private-key header) was run against each
instead (T-63-05).
