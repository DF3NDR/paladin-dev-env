---
phase: 63-sqlx-0-9-msrv-1-94
plan: 02
subsystem: testing
tags: [sqlx, sqlite, migrations, fixtures, upgrade-test, packaging]

requires:
  - phase: 59-61
    provides: workspace on sqlx 0.8.6 with the shared migrations/sqlite migrator and the inline-DDL stores
provides:
  - genuine sqlx 0.8.6 database written by all seven migrations/sqlite store constructors
  - genuine sqlx 0.8.6 database written by the three inline-DDL stores
  - twelve lock-agnostic constructor-level upgrade tests for paladin-storage (baseline green on 0.8.6)
  - paladin-storage package exclude for the fixtures and the test that needs them (D-17)
affects: [63-03 sqlx bump, 63-05, 63-06]

tech-stack:
  added: []
  patterns:
    - "Guarded fixture generator: #[ignore] test, explicit env var, asserts locked sqlx 0.8.6 and refuses to overwrite"
    - "One shared open-and-compare helper (assert_migrator_fixture_opens) with one named test per constructor so a failure names the store"
    - "Literal SQL only (count_rows uses one literal query per arm) so the file compiles unchanged on sqlx 0.9"

key-files:
  created:
    - crates/paladin-storage/tests/sqlx_08_upgrade.rs
    - crates/paladin-storage/tests/fixtures/sqlx-0.8.6/storage_sqlite_0.8.6.db
    - crates/paladin-storage/tests/fixtures/sqlx-0.8.6/storage_inline_ddl_0.8.6.db
    - crates/paladin-storage/tests/fixtures/sqlx-0.8.6/README.md
  modified:
    - crates/paladin-storage/Cargo.toml

key-decisions:
  - "Both fixtures are generated once on the 0.8.6 tree and never regenerated; each generator refuses after the lock moves or when the file exists (D-07)"
  - "The inline-DDL generator opens SqliteStore with ?mode=rwc because its constructor does not create a missing file"
  - "paladin-storage excludes tests/fixtures/ and tests/sqlx_08_upgrade.rs from the published crate; tests/sqlite_writer_contract.rs needs no fixture and stays packaged (D-17)"
  - "SEC-12 stays Pending: this plan is the 0.8.6 baseline; the post-bump proof lands in 63-03"

patterns-established:
  - "Upgrade proof: copy fixture to tempdir, snapshot _sqlx_migrations ORDER BY version on all six columns, open through the real constructor, read the seeded row, assert snapshot unchanged"

requirements-completed: []
requirements-contributed: [SEC-12]

coverage:
  - id: D1
    description: "Genuine sqlx 0.8.6 database written by all seven shared-migrator store constructors, committed with provenance README"
    requirement: "SEC-12"
    verification:
      - kind: unit
        ref: "cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade"
        status: pass
    human_judgment: false
  - id: D2
    description: "Each of the seven migrator constructors opens the 0.8.6 database, reads its seeded row and leaves _sqlx_migrations identical (baseline on 0.8.6)"
    requirement: "SEC-12"
    verification:
      - kind: unit
        ref: "crates/paladin-storage/tests/sqlx_08_upgrade.rs#waypoint_store_opens_sqlx_086_database, run_repository_opens_sqlx_086_database, assistant_repository_opens_sqlx_086_database, run_schedule_repository_opens_sqlx_086_database, webhook_delivery_repository_opens_sqlx_086_database, run_trace_store_opens_sqlx_086_database, treasury_ledger_opens_sqlx_086_database"
        status: pass
    human_judgment: false
  - id: D3
    description: "The 009 gap (versions 1-8 and 10-14, 13 rows) and the fresh-file case hold on 0.8.6"
    requirement: "SEC-12"
    verification:
      - kind: unit
        ref: "crates/paladin-storage/tests/sqlx_08_upgrade.rs#sqlx_086_history_has_thirteen_rows_with_the_009_gap, fresh_file_migrates_to_thirteen_versions"
        status: pass
    human_judgment: false
  - id: D4
    description: "The three inline-DDL stores (SqliteStore, SqliteWorkflowRepository, SqliteUserRepository) open a database sqlx 0.8.6 wrote and read their seeded row (D-18)"
    requirement: "SEC-12"
    verification:
      - kind: unit
        ref: "crates/paladin-storage/tests/sqlx_08_upgrade.rs#sqlite_store_opens_sqlx_086_database, workflow_repository_opens_sqlx_086_database, user_repository_opens_sqlx_086_database"
        status: pass
    human_judgment: false
  - id: D5
    description: "Neither fixture nor the upgrade test ships in the published paladin-storage crate (D-17)"
    verification:
      - kind: unit
        ref: "cargo package --list -p paladin-storage --allow-dirty (0 paths under tests/fixtures/ or tests/sqlx_08_upgrade.rs)"
        status: pass
    human_judgment: false

duration: 25min
completed: 2026-12-08
status: complete
---

# Phase 63 Plan 02: sqlx 0.8.6 Storage Fixtures and Upgrade Tests Summary

**Two genuine sqlx 0.8.6 SQLite databases (the shared `migrations/sqlite` migrator written by all seven stores, and the three inline-DDL stores) are committed with provenance, and twelve lock-agnostic tests open every one of the ten constructors against them on 0.8.6, ready to be rerun unchanged under sqlx 0.9 in 63-03.**

## Performance

- **Duration:** about 25 min including the tracer checkpoint wait (estimate; the plan clock was not recorded at the first spawn)
- **Completed:** 2026-12-08T16:05Z
- **Tasks:** 3 (1 tracer, 2 auto)
- **Files:** 5 (4 created, 1 modified)

## Fixture commits

| Fixture | Fixture commit | Generating commit (parent) | Size | sha256 |
|---------|----------------|----------------------------|------|--------|
| `storage_sqlite_0.8.6.db` | `1a338b1` | `d89a4aba03631658f78b9b88916460ad8c6ad9e7` | 167936 bytes | `6392cefcd6cc1e54d2df3eb3263f87e0d1c0b9302af9c54d9a2035927b8c26f4` |
| `storage_inline_ddl_0.8.6.db` | `64d0525` | `267cf9d7f7e7d23c79a10dcbbbb68bb24e133998` | 98304 bytes | `a887056c1482ce3be7f83ec3fae8b1a4f63dcbd35df93cbcb6d7ada4d9a3c581` |

Both generating commits lock sqlx 0.8.6 and libsqlite3-sys 0.30.1 (rustc 1.97.1). Both fixtures use the default DELETE journal mode and no `-wal`, `-shm` or `-journal` sidecar exists. Each generator function is added by the same commit as its fixture, so it is absent from the generating (parent) commit; it ran against that commit's lock file and store code. Each committed blob's sha256 equals the README value.

## Seed table

Migrator fixture (`storage_sqlite_0.8.6.db`, `_sqlx_migrations` versions 1-8 and 10-14, 13 rows):

| Store | Constructor | Write method | Identifier | Read method |
|-------|-------------|--------------|------------|-------------|
| Waypoint | `SqliteWaypointStore::new` | `WaypointPort::save` | thread `fixture-thread-0001`, waypoint `0193a5c0-0000-7000-8000-000000000001` | `WaypointPort::get` |
| Assistant | `SqliteAssistantRepository::new` | `AssistantRepositoryPort::create` | `fixture-assistant-0001` | `AssistantRepositoryPort::get` |
| Run | `SqliteRunRepository::new` | `RunRepositoryPort::insert` | `0193a5c0-0000-7000-8000-000000000002` | `RunRepositoryPort::get` |
| RunSchedule | `SqliteRunScheduleRepository::new` | `RunScheduleRepositoryPort::insert` | `0193a5c0-0000-7000-8000-000000000003` | `RunScheduleRepositoryPort::get` |
| WebhookDelivery | `SqliteWebhookDeliveryRepository::new` | `WebhookDeliveryRepositoryPort::enqueue` | `0193a5c0-0000-7000-8000-000000000004` | `WebhookDeliveryRepositoryPort::get` |
| RunTrace | `SqliteRunTraceStore::new` | `RunTracePort::append` | thread `fixture-trace-thread-0001`, seq 1 | `RunTracePort::read` |
| Treasury ledger | `SqliteTreasuryLedger::new` | `reserve` then `settle` (7 nano USD) | tenant `fixture-tenant`, key `fixture-key` | `TreasuryLedgerPort::spend` |
| Treasury notice | `SqliteTreasuryLedger::new` | `TreasuryNoticePort::record` | `0193a5c0-0000-7000-8000-000000000005` | `TreasuryNoticePort::notices_for_run` |

Inline-DDL fixture (`storage_inline_ddl_0.8.6.db`, no `_sqlx_migrations`):

| Store | Constructor | Write method | Identifier | Read method |
|-------|-------------|--------------|------------|-------------|
| Content | `SqliteStore::new` (`?mode=rwc` when generating) | `ContentRepository::create` | `0193a5c0-0000-7000-8000-000000000006` | `ContentRepository::get_by_id` |
| Workflow | `SqliteWorkflowRepository::new` | `WorkflowRepositoryPort::save` | `0193a5c0-0000-7000-8000-000000000007` | `WorkflowRepositoryPort::load` |
| User | `SqliteUserRepository::new` | `UserRepositoryPort::save` | uuid `0193a5c0-0000-7000-8000-000000000008`, `fixture-user`, `fixture@example.invalid`, hash column `fixture-hash-not-a-secret` | `UserRepositoryPort::find_by_username` |

An independent python3 `sqlite3` reader on scratch copies confirmed: 13 migrator history rows with versions 1-8 and 10-14, at least one seeded row in every store table (treasury ledger 2 rows for reserve and settle), and 1 row each in `content_items`, `workflow_state` and `users` of the inline-DDL file.

## Accomplishments

- `crates/paladin-storage/tests/sqlx_08_upgrade.rs`: constants, `MigrationRow`, helpers (`fixture_dir`, `copy_fixture`, `migration_history`, `locked_sqlx_version`, `sqlite_url`, `assert_no_sidecars`, `count_rows`), one shared `assert_migrator_fixture_opens` helper, two guarded generators and 12 passing tests plus 2 ignored generators.
- Every history snapshot is read `ORDER BY version` and compared on all six `_sqlx_migrations` columns, so equality never depends on rowid or insertion order.
- `SqliteUserRepository::new` is exercised against a table that already has the `role` column, covering the duplicate-column branch of its `ALTER TABLE`.
- `exclude = ["tests/fixtures/", "tests/sqlx_08_upgrade.rs"]` in `crates/paladin-storage/Cargo.toml` with a D-17 comment; `cargo package --list -p paladin-storage --allow-dirty` lists no path under `tests/fixtures/` and not `tests/sqlx_08_upgrade.rs` (it still lists `src/lib.rs` and `tests/sqlite_writer_contract.rs`).

## Task Commits

1. **Task 1 (tracer): migrator fixture, waypoint/009-gap/fresh-file tests** - `1a338b1` (test) - tracer gate approved by the user
2. **Task 2: six remaining migrator constructors** - `267cf9d` (test) - touches only `sqlx_08_upgrade.rs`
3. **Task 3: inline-DDL fixture, tests, README section, package exclude** - `64d0525` (test)

**Plan metadata:** committed with this SUMMARY (docs).

## Verification

- `cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade`: 12 passed, 2 ignored
- `cargo test -p paladin-storage --features sqlite --lib`: 531 passed
- `cargo clippy -p paladin-storage --all-targets --features sqlite -- -D warnings`: clean
- `cargo fmt --check`: clean
- `make api-surface`: unchanged (4331 items)
- Byte-regex credential scan (`sk-`, `AKIA`, `ghp_`, `xox[abp]-`, PEM private-key header): clean on both fixtures
- Re-running both generators with `PALADIN_WRITE_SQLX_086_FIXTURES=1`: both fail with "already exists: the fixture is never overwritten"; both fixture sha256 values unchanged
- `git diff --name-only 6733c06 HEAD -- crates/paladin-storage/migrations/` prints nothing (D-09)
- `Cargo.lock` untouched; still locks sqlx 0.8.6

## Deviations from Plan

None - plan executed exactly as written. Two small compile fixes during Task 2 (a `Run` exposes `assistant.assistant_id`, not `assistant_id`) were part of ordinary test authoring and changed no fixture or behaviour.

## Issues Encountered

None.

## Known Stubs

None.

## Threat Flags

None. The only new surface is two committed binary fixtures, covered by T-63-05..T-63-08 (benign seed constants recorded in the README, credential byte scan, generator guards, sidecar assertions, D-09 diff check).

## Next Phase Readiness

- 63-03 can move the lock and rerun `cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade` unchanged: all SQL in the file is literal and no explicit `QueryBuilder` lifetime or query `Display` is used. That rerun is the SEC-12 proof for `paladin-storage`.
- SEC-12 stays Pending in REQUIREMENTS.md: this plan contributes the 0.8.6 baseline only.

## Self-Check: PASSED

- FOUND: crates/paladin-storage/tests/sqlx_08_upgrade.rs
- FOUND: crates/paladin-storage/tests/fixtures/sqlx-0.8.6/storage_sqlite_0.8.6.db
- FOUND: crates/paladin-storage/tests/fixtures/sqlx-0.8.6/storage_inline_ddl_0.8.6.db
- FOUND: crates/paladin-storage/tests/fixtures/sqlx-0.8.6/README.md
- FOUND: commit 1a338b1, commit 267cf9d, commit 64d0525
