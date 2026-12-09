---
phase: 63-sqlx-0-9-msrv-1-94
plan: 01
subsystem: testing
tags: [sqlx, sqlite, wal, migrations, fixtures, upgrade-test, concurrency]

requires:
  - phase: 59-61
    provides: workspace on sqlx 0.8.6 with SqliteGarrison, SqliteVault and SqliteAssistantRepository
provides:
  - genuine sqlx 0.8.6 Garrison/Vault SQLite fixture with verifiable provenance
  - constructor-level upgrade tests for SqliteGarrison and SqliteVault (lock-agnostic)
  - D-02 concurrent-writer contract (WAL autocommit, WAL BEGIN IMMEDIATE, shared-cache memory)
affects: [63-03 sqlx bump, 63-04, 63-05 red-run evidence, 63-06]

tech-stack:
  added: []
  patterns:
    - "Guarded fixture generator: #[ignore] test, explicit env var, asserts locked sqlx version and refuses to overwrite"
    - "Inspect committed WAL-mode fixtures only through a scratch copy"
    - "Contract tests use literal SQL only so they compile unchanged across the sqlx 0.8 -> 0.9 move"

key-files:
  created:
    - crates/paladin-memory/tests/sqlx_08_upgrade.rs
    - crates/paladin-memory/tests/fixtures/sqlx-0.8.6/memory_sqlite_0.8.6.db
    - crates/paladin-memory/tests/fixtures/sqlx-0.8.6/README.md
    - crates/paladin-storage/tests/sqlite_writer_contract.rs
    - .gitattributes
  modified:
    - crates/paladin-memory/Cargo.toml
    - .gitignore

key-decisions:
  - "Fixture is generated once on the 0.8.6 tree and never regenerated; the generator refuses after the lock moves (D-07)"
  - "Deferred read-then-write transactions are excluded from the writer contract: they fail with SQLITE_BUSY on 0.8.6 and 0.9.1 alike"
  - "paladin-memory package excludes tests/fixtures/ and the upgrade test so the published crate carries neither (D-17)"
  - "SEC-11 and SEC-12 are not marked complete by this plan: they need the lock move (63-03) and the post-bump proof runs"

patterns-established:
  - "Upgrade proof: copy fixture to tempdir, snapshot _sqlx_migrations, open through the real constructor, assert snapshot unchanged and seeded data readable"

requirements-completed: []
requirements-contributed: [SEC-11, SEC-12]

coverage:
  - id: D1
    description: "Genuine sqlx 0.8.6 Garrison/Vault database committed with provenance README"
    requirement: "SEC-12"
    verification:
      - kind: unit
        ref: "cargo test -p paladin-memory --features sqlite --test sqlx_08_upgrade"
        status: pass
    human_judgment: false
  - id: D2
    description: "SqliteGarrison and SqliteVault open the 0.8.6 database with the migration history unchanged (baseline on 0.8.6)"
    requirement: "SEC-12"
    verification:
      - kind: unit
        ref: "crates/paladin-memory/tests/sqlx_08_upgrade.rs#garrison_opens_sqlx_086_database, vault_opens_sqlx_086_database, fresh_file_migrates_to_three_versions"
        status: pass
    human_judgment: false
  - id: D3
    description: "SQLite concurrent-writer contract committed green on sqlx 0.8.6"
    requirement: "SEC-11"
    verification:
      - kind: unit
        ref: "cargo test -p paladin-storage --features sqlite --test sqlite_writer_contract (3 consecutive runs)"
        status: pass
    human_judgment: false

duration: 12min
completed: 2026-12-08
status: complete
---

# Phase 63 Plan 01: sqlx 0.8.6 Fixture, Upgrade Tests and Writer Contract Summary

**A genuine sqlx 0.8.6 Garrison/Vault SQLite database is committed with provenance and opened through both real constructors with an unchanged migration history, and the SQLite concurrent-writer contract (WAL autocommit, WAL BEGIN IMMEDIATE, shared-cache memory) is committed green on 0.8.6 ahead of the lock move.**

## Performance

- **Duration:** 12 min (tracer and checkpoint wait included in the plan clock)
- **Started:** 2026-12-08T15:42:03Z
- **Completed:** 2026-12-08T15:54:00Z
- **Tasks:** 2 (1 tracer, 1 auto)
- **Files modified:** 7 (5 created, 2 modified)

## Fixture commit

**313581b** adds `crates/paladin-memory/tests/fixtures/sqlx-0.8.6/memory_sqlite_0.8.6.db`. Its parent, **6733c06c8e82bbb5c06b4b6653d8c67b401c3e60**, is the generating commit: `Cargo.lock` there locks sqlx 0.8.6 and libsqlite3-sys 0.30.1.

| Field | Value |
|-------|-------|
| Fixture commit | `313581b` |
| Generating commit | `6733c06c8e82bbb5c06b4b6653d8c67b401c3e60` |
| sqlx / libsqlite3-sys | 0.8.6 / 0.30.1 |
| rustc | 1.97.1 (8bab26f4f 2026-07-14) |
| Size | 94208 bytes |
| sha256 | `26d177cb7cbaf48757a2861c380093255535b80dd79edfb780676ea7315bd732` |
| Journal mode | WAL, checkpointed with TRUNCATE, no sidecars committed |
| Independent reader (python3 sqlite3, scratch copy) | 3 `_sqlx_migrations` rows, 2 Garrison entries, 1 Vault record |

## Accomplishments

- Guarded generator (`generate_sqlx_086_fixture`, `#[ignore]`) wrote the fixture through `SqliteGarrison::connect` and `SqliteVault::new`; it needs `PALADIN_WRITE_SQLX_086_FIXTURES=1`, a locked sqlx of 0.8.6 and no existing file.
- Three lock-agnostic upgrade tests pass on 0.8.6: Garrison open, Vault open (seeded data read back, all six `_sqlx_migrations` columns identical before and after), and a fresh-file case leaving exactly 3 history rows. They run unchanged after the bump in 63-03, which is the SEC-12 proof for the `paladin-memory` migrator.
- `.gitattributes` (`*.db binary`) and `.gitignore` rules for `-wal`, `-shm` and `-journal` fixture sidecars; `paladin-memory` `exclude` keeps the fixture and the test out of the published crate (D-17).
- D-02 writer contract in `crates/paladin-storage/tests/sqlite_writer_contract.rs` (commit `22703dc`): 32 tasks x 100 autocommit inserts and 32 x 100 `BEGIN IMMEDIATE` inserts through one 10-connection WAL file pool each commit 3200 rows, plus the shared-cache `sqlite::memory:` case reusing the public `concurrent_append_admits_exactly_one_per_version` (versions 2..=11).

## Contract-run outcomes (sqlx 0.8.6 tree)

Three consecutive runs of `cargo test -p paladin-storage --features sqlite --test sqlite_writer_contract`:

| Run | wal_file_autocommit_writers_all_commit | wal_file_begin_immediate_writers_all_commit | shared_cache_memory_writers_wait_for_table_locks | Result | Time |
|-----|----|----|----|----|----|
| 1 | ok | ok | ok | 3 passed, exit 0 | 3.62s |
| 2 | ok | ok | ok | 3 passed, exit 0 | 3.40s |
| 3 | ok | ok | ok | 3 passed, exit 0 | 3.55s |

## Task Commits

1. **Task 1 (tracer): sqlx 0.8.6 fixture and upgrade tests** - `313581b` (test) - tracer gate approved by the user
2. **Task 2: SQLite concurrent-writer contract** - `22703dc` (test) - touches only `sqlite_writer_contract.rs`

**Plan metadata:** committed with this SUMMARY (docs).

## Verification

- `cargo test -p paladin-memory --features sqlite`: 150 unit tests plus `sqlx_08_upgrade` 3 passed, 1 ignored (generator)
- `cargo clippy -p paladin-memory -p paladin-storage --all-targets --features sqlite -- -D warnings`: clean
- `cargo fmt --check`: clean
- `make api-surface`: unchanged (4331 items), as expected for a tests-only plan
- Task 2 acceptance greps: `begin_with("BEGIN IMMEDIATE")` 1, `concurrent_append_admits_exactly_one_per_version` 2, const triple 3
- `Cargo.lock` is byte-identical to the phase-start commit and still locks sqlx 0.8.6

## Deviations from Plan

None - plan executed exactly as written. The `cargo fmt --all` pass reformatted the new contract file (one long signature) before the commit; no behavioural change.

## Issues Encountered

None.

## Known Stubs

None.

## Threat Flags

None. The only new surface is a committed binary fixture, already covered by T-63-01..T-63-03 (benign seed text, byte-regex credential scan, generator guards, sidecar checks).

## Next Phase Readiness

- 63-03 can move the lock with two guards already in place: the upgrade tests (SEC-12, `paladin-memory`) and the writer contract (SEC-11 feature choice). Both compile unchanged on sqlx 0.9 (literal SQL only).
- 63-05 should record the red runs the contract's doc comments name (no `sqlite-unlock-notify`; too-small busy timeout).
- SEC-11 and SEC-12 stay Pending in REQUIREMENTS.md: this plan contributes baselines only; the requirement-closing evidence arrives with the bump and the post-bump runs.

## Self-Check: PASSED

- FOUND: crates/paladin-storage/tests/sqlite_writer_contract.rs
- FOUND: crates/paladin-memory/tests/sqlx_08_upgrade.rs
- FOUND: crates/paladin-memory/tests/fixtures/sqlx-0.8.6/memory_sqlite_0.8.6.db
- FOUND: crates/paladin-memory/tests/fixtures/sqlx-0.8.6/README.md
- FOUND: commit 313581b, commit 22703dc
