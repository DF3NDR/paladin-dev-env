# Phase 63 sqlx 0.9 and MSRV 1.94 — Negative-Run Evidence Record (D-05, D-16)

**Phase:** 63-sqlx-0-9-msrv-1-94
**Plan:** 63-05
**Written:** 2026-12-08 (UTC)
**Exported HEAD (`NEG_HEAD`):** `a0f933920c4314e7f9b319b38d496182a2c3f142`
**63-03 Task commit:** `5484bfc1dbaf7f500777cf1a49a77995ba79cb4b` (`build(63-03)!: move to sqlx 0.9 and MSRV 1.94, floor libsqlite3-sys, retire two advisory rows`)

Every figure is the output of a command run in a scratch export of the SHA above; the repository was never edited.
Each run used `git archive a0f933920c4314e7f9b319b38d496182a2c3f142 | tar -x -C <scratch dir>` under the session
scratch directory, a scratch `CARGO_TARGET_DIR`, and was deleted afterwards. No permanent self-test fixture was
added (D-05). Tools: cargo-deny 0.22.3, rustc 1.97.1, python3 3.13.18.

---

## Local sweep

| Command | Exit | Result |
|---------|------|--------|
| `cargo deny check bans` (run c: unmodified export) | 0 | `bans ok` |
| `cargo update -p libsqlite3-sys --precise 0.30.1` (run a: floor present) | 101 | `failed to select a version for the requirement `libsqlite3-sys = ">=0.39.0"``; `Cargo.lock` byte-identical afterwards |
| `cargo metadata --locked --format-version 1` (run d: floor removed, lock untouched) | 101 | `cannot update the lock file ... because --locked was passed to prevent this` |
| `cargo deny check bans` (run d: same tree) | 0 | `bans ok` (lock still holds libsqlite3-sys 0.40.0) |
| `cargo deny --locked check bans` (run b: floor removed, lock regressed to 0.30.1) | 2 | `error[banned]: crate 'libsqlite3-sys = 0.30.1' is explicitly banned`; `bans FAILED` |
| `cargo deny --locked check` (run b: same tree, full make-deny equivalent) | 3 | `error[banned]` plus `error[vulnerability]: libsqlite3-sys via C SQLite CVE-2026-119375` (RUSTSEC-2026-0459); `advisories FAILED, bans FAILED, licenses ok, sources ok` |
| `scripts/check-version-strings.sh` (run g: Dockerfile:10 `rust:1.94-slim-bookworm`, equal to the floor) | 0 | `OK ... every MSRV literal agrees with rust-version '1.94'` |
| `scripts/check-version-strings.sh` (run f: Dockerfile:10 `rust:1.93-slim-bookworm`, one minor below) | 1 | `MSRV_BELOW_FLOOR: Dockerfile:10: 1.93 is below rust-version 1.94` |
| `scripts/check-version-strings.sh` (run e: README.md:8 badge reverted to `rust-1.88%2B`) | 1 | `MSRV_MISMATCH: README.md:8: MSRV badge states 1.88, workspace rust-version is 1.94` |
| `cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade` (run h: migration 3 edited) | 101 | 5 passed, 7 failed, 2 ignored; every failure is `migration 3 was previously applied but has been modified` |
| `cargo test -p paladin-memory --features sqlite --test sqlx_08_upgrade` (run h': vault migration 3 edited) | 101 | 1 passed, 2 failed, 1 ignored; `garrison_opens_sqlx_086_database` and `vault_opens_sqlx_086_database` fail with `migration 3 was previously applied but has been modified` |
| `cargo test -p paladin-storage --features sqlite --test sqlite_writer_contract` x3 (run i: `sqlite-unlock-notify` removed) | 101, 101, 101 | each run: `shared_cache_memory_writers_wait_for_table_locks` FAILED with `(code: 262) database table is locked`; both `wal_file_*` ok (2 passed, 1 failed) |
| `cargo test -p paladin-storage --features sqlite --test sqlite_writer_contract wal_file` x3 (run j: `BUSY_TIMEOUT` = 1 ms) | 101, 101, 101 | both `wal_file_*` FAILED every run with `(code: 5) database is locked` (2330 to 2691 of 3200 writes failed) |

Rows (h), (h'), (i) and (j) are the scratch-tree compile-time runs described under `## Compile-time negative runs` below.

---

### Run (c): control, unmodified tree

Scratch tree: `git archive` of `NEG_HEAD`, no edit.

```
$ cargo deny check bans
...
bans ok
exit=0
```

### Run (a): floor present, regression attempted

Scratch tree: unmodified export; `Cargo.toml` still has `libsqlite3-sys = { version = ">=0.39.0", default-features = false }`.

```
$ cargo update -p libsqlite3-sys --precise 0.30.1
    Updating crates.io index
error: failed to select a version for the requirement `libsqlite3-sys = ">=0.39.0"`
candidate versions found which didn't match: 0.30.1
location searched: crates.io index
required by package `paladin-storage v0.11.1 (<scratch>/neg-floor/crates/paladin-storage)`
exit=101
```

`cmp Cargo.lock <copy taken before the command>` reported no difference: the lock was not changed.
The floor stops resolution regressing.

### Run (d): floor removed alone, lock untouched

Scratch tree edits (the floor and every reference to it): the workspace `libsqlite3-sys = { version = ">=0.39.0", ... }`
line (`Cargo.toml:54`) removed; `libsqlite3-sys = { workspace = true, optional = true }` removed from
`crates/paladin-storage/Cargo.toml:76` and `crates/paladin-memory/Cargo.toml:50`; `"dep:libsqlite3-sys"` removed from
storage features `sqlite`, `mysql`, `postgres` and memory feature `sqlite`. `Cargo.lock` not touched.

```
$ cargo metadata --locked --format-version 1 > /dev/null
error: cannot update the lock file <scratch>/neg-floor/Cargo.lock because --locked was passed to prevent this
help: to generate the lock file without accessing the network, remove the --locked flag and use --offline instead.
exit=101

$ cargo deny check bans
...
bans ok
exit=0
```

Two further observations from the same tree, recorded because they bound the claim:

- `cargo deny check bans` (without `--locked`) is green but rewrites two dependency lines in `Cargo.lock`
  (the `"libsqlite3-sys",` edges of `paladin-storage` and `paladin-memory` disappear); the locked
  `libsqlite3-sys` stays at 0.40.0 because `sqlx-sqlite` 0.9.1 still pulls it in.
- `cargo deny --locked check bans` on the same untouched lock exits 1 with
  `cannot update the lock file ... because --locked was passed to prevent this`. So a floor removal is red under
  `--locked` resolution, but the unlocked `make deny` (`cargo deny check`) does not see it.

### Run (b): floor removed and the lock regressed

Scratch tree: the same edits as run (d). Then:

```
$ cargo update -p libsqlite3-sys --precise 0.30.1
    Updating crates.io index
 Downgrading libsqlite3-sys v0.40.0 -> v0.30.1
note: pass `--verbose` to see 272 unchanged dependencies behind latest
exit=0
```

The downgrade succeeds because `sqlx-sqlite` 0.9.1 itself accepts 0.30.1; only the manifest floor stopped it.
`Cargo.lock` now has `name = "libsqlite3-sys"` / `version = "0.30.1"`.

```
$ cargo deny --locked check bans
error[banned]: crate 'libsqlite3-sys = 0.30.1' is explicitly banned
    ┌─ <scratch>/neg-floor/deny.toml:105:16
    │
105 │     { crate = "libsqlite3-sys:<0.39.0", reason = "RUSTSEC-2026-0459: libsqlite3-sys < 0.39.0 bundles SQLite < 3.54.0" },
    │                ━━━━━━━━━━━━━━━━━━━━━━             ────────────────────────────────────────────────────────────────── reason
    │                │
    │                banned here
    │
    ├ libsqlite3-sys v0.30.1
      └── sqlx-sqlite v0.9.1
          ├── sqlx v0.9.1
          │   ├── paladin-ai v0.11.1
          │   ├── paladin-memory v0.11.1
...
bans FAILED
exit=2

$ cargo deny --locked check
error[banned]: crate 'libsqlite3-sys = 0.30.1' is explicitly banned
error[vulnerability]: `libsqlite3-sys` via C SQLite CVE-2026-119375
    ┌─ <scratch>/neg-floor/Cargo.lock:273:1
    │
273 │ libsqlite3-sys 0.30.1 registry+https://github.com/rust-lang/crates.io-index
    ...
    ├ ID: RUSTSEC-2026-0459
    ├ Advisory: https://rustsec.org/advisories/RUSTSEC-2026-0459
...
advisories FAILED, bans FAILED, licenses ok, sources ok
exit=3
```

The exit codes are cargo-deny's per-check bitmask (bans 2, advisories 1; 3 is both). The ban fires on the regressed
lock, and the advisory check fires as well, so `make deny` (`cargo deny check`) is red on this regression.

### Run (g): GATE-09 at the floor

Scratch tree: fresh export; `Dockerfile:10` changed from `FROM rust:1.97.1-slim-bookworm AS builder` to
`FROM rust:1.94-slim-bookworm AS builder`. The unedited export first printed the same OK line with exit 0.

```
$ bash scripts/check-version-strings.sh
✅ OK: 128 file(s) scanned, every copyable version string equals '0.11.1' and every MSRV literal agrees with rust-version '1.94' (class 1 Cargo pins: 42; ... class 8 MSRV toolchain floor: 6; exempt files: 1)
exit=0
```

### Run (f): GATE-09 one minor below the floor

Scratch tree: same export; `Dockerfile:10` changed to `FROM rust:1.93-slim-bookworm AS builder`.

```
$ bash scripts/check-version-strings.sh
❌ Version-string check failed (MSRV_BELOW_FLOOR)

MSRV_BELOW_FLOOR: Dockerfile:10: 1.93 is below rust-version 1.94
exit=1
```

### Run (e): GATE-09 on a reverted README badge

Scratch tree: same export, `Dockerfile:10` restored from the committed file; `README.md:8` changed from
`rust-1.94%2B` to `rust-1.88%2B`.

```
$ bash scripts/check-version-strings.sh
❌ Version-string check failed (MSRV_MISMATCH)

MSRV_MISMATCH: README.md:8: MSRV badge states 1.88, workspace rust-version is 1.94
exit=1
```

---

## Verification note (D-16)

Removing the manifest floor alone is not red in `make deny`: run (d) shows `cargo deny check bans` printing
`bans ok` with the floor gone, because `cargo-deny` only reads the lock and the lock still holds 0.40.0. The floor's
job is to stop resolution regressing (run a: `cargo update --precise 0.30.1` fails with "failed to select a
version"). The evidence for "a manifest floor whose removal turns a check red" is run (b): with the floor dropped the
lock regresses to 0.30.1 (the downgrade succeeds, so the floor was the only thing preventing it), and the
`libsqlite3-sys:<0.39.0` ban turns `cargo deny --locked check bans` red (exit 2) and the full `cargo deny --locked check`
red (exit 3, with RUSTSEC-2026-0459 reported as well). Under `--locked`, removing the floor alone is also red
(run d, `cargo metadata --locked` exit 101), but that is a stale-lock failure, not a guard on the floor. No permanent
manifest guard was added (D-05, D-16).

## Flagged assumption (SEC-11)

FLAGGED ASSUMPTION, not resolved by this phase (SEC-11, edge probe "unclassified", status unresolved): SEC-11 asks
for a floor "that stops it regressing", and ROADMAP success criterion 2 asks for "a manifest floor whose removal
turns a check red". Measured (RESEARCH Pitfall 7, D-16): removing the manifest floor alone is not red in `make deny`;
it is red only under `--locked` resolution on a stale lock (run d) or once the lock actually regresses, where the
`libsqlite3-sys:<0.39.0` ban fires (run b). The phase relies on D-05/D-16's recorded negative run as the evidence and
adds no permanent manifest guard. If the owner later wants floor removal alone to be red, that is a new guard script
and an owner decision, not part of this phase.

---

## Compile-time negative runs

**Exported HEAD for these runs:** `249506b4aae01ba96f2a0246a41f938f4892c73b` (`git archive HEAD` after the Task 1 evidence
commit; the source tree is identical to `NEG_HEAD`, only this file differs). One scratch `CARGO_TARGET_DIR`
(`neg-target`) was shared by all runs and deleted afterwards. Free disk before the first build: 20 GB. The first run
included the full sqlx 0.9 / bundled SQLite compile; the later runs reused the scratch target.

### Run (h): storage migration history edited (SEC-12)

Scratch edit: the line `-- negative-run edit (plan 63-05)` appended to
`crates/paladin-storage/migrations/sqlite/003_create_assistants_tables.sql`.

```
$ cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade
running 14 tests
test run_repository_opens_sqlx_086_database ... FAILED
test run_schedule_repository_opens_sqlx_086_database ... FAILED
test assistant_repository_opens_sqlx_086_database ... FAILED
test run_trace_store_opens_sqlx_086_database ... FAILED
test treasury_ledger_opens_sqlx_086_database ... FAILED
test waypoint_store_opens_sqlx_086_database ... FAILED
test webhook_delivery_repository_opens_sqlx_086_database ... FAILED
test sqlx_086_history_has_thirteen_rows_with_the_009_gap ... ok
test fresh_file_migrates_to_thirteen_versions ... ok
test sqlite_store_opens_sqlx_086_database ... ok
test user_repository_opens_sqlx_086_database ... ok
test workflow_repository_opens_sqlx_086_database ... ok
test generate_sqlx_086_inline_ddl_fixture ... ignored
test generate_sqlx_086_migrator_fixture ... ignored
...
called `Result::unwrap()` on an `Err` value: Backend { source: "migration 3 was previously applied but has been modified" }
test result: FAILED. 5 passed; 7 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.37s
exit=101
```

All seven shared-migrator constructor cases fail with the modified-migration error for version 3; the history-only
case, the fresh-file case and the three inline-DDL cases (which do not use the migrator) pass, as expected. The
edit was reverted from `HEAD` and the test re-run: 12 passed, 2 ignored.

### Run (h'): memory migration history edited (SEC-12)

Scratch edit: the same line appended to `crates/paladin-memory/migrations/003_create_vault_tables.sql`
(the storage edit having been reverted first).

```
$ cargo test -p paladin-memory --features sqlite --test sqlx_08_upgrade
running 4 tests
test garrison_opens_sqlx_086_database ... FAILED
test vault_opens_sqlx_086_database ... FAILED
test fresh_file_migrates_to_three_versions ... ok
test generate_sqlx_086_fixture ... ignored
called `Result::unwrap()` on an `Err` value: StorageError("Migration failed: migration 3 was previously applied but has been modified")
called `Result::unwrap()` on an `Err` value: Storage { message: "migration 3 was previously applied but has been modified" }
test result: FAILED. 1 passed; 2 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.27s
exit=101
```

Reverted from `HEAD`; the test re-run: 3 passed, 1 ignored.

### Run (i): `sqlite-unlock-notify` removed (D-14), three runs

Scratch edit: `"sqlite-unlock-notify", ` removed from the root `Cargo.toml:50` sqlx feature list (all other features kept).

```
$ cargo test -p paladin-storage --features sqlite --test sqlite_writer_contract
running 3 tests
test shared_cache_memory_writers_wait_for_table_locks ... FAILED
test wal_file_autocommit_writers_all_commit ... ok
test wal_file_begin_immediate_writers_all_commit ... ok
thread 'shared_cache_memory_writers_wait_for_table_locks' panicked at crates/paladin-storage/src/assistant/contract_tests.rs:360:18:
append_version must retry to success under contention: Backend { source: "error returned from database: (code: 262) database table is locked" }
test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.27s
exit=101
```

| Run | shared_cache_memory_writers_wait_for_table_locks | wal_file_autocommit | wal_file_begin_immediate | Result line | Error |
|-----|----|----|----|----|----|
| 1 | FAILED | ok | ok | `2 passed; 1 failed`, 2.27s, exit 101 | `(code: 262) database table is locked` |
| 2 | FAILED | ok | ok | `2 passed; 1 failed`, 2.30s, exit 101 | `(code: 262) database table is locked: assistants` |
| 3 | FAILED | ok | ok | `2 passed; 1 failed`, 2.11s, exit 101 | `(code: 262) database table is locked` |

Both WAL cases stay green, as RESEARCH section 1 predicts: unlock-notify only reacts to shared-cache table locks.
The feature was restored from `HEAD`.

### Run (j): busy timeout of 1 ms (D-02)

Scratch edit: `crates/paladin-storage/tests/sqlite_writer_contract.rs:42` changed from
`Duration::from_secs(5)` to `Duration::from_millis(1)`. Three runs of
`cargo test -p paladin-storage --features sqlite --test sqlite_writer_contract wal_file`; every run was red on the first
setting, so the zero-timeout retry the plan allows was not needed.

```
$ cargo test -p paladin-storage --features sqlite --test sqlite_writer_contract wal_file
test wal_file_begin_immediate_writers_all_commit ... FAILED
test wal_file_autocommit_writers_all_commit ... FAILED
thread 'wal_file_begin_immediate_writers_all_commit' panicked at crates/paladin-storage/tests/sqlite_writer_contract.rs:73:5:
2691 of 3200 writes failed; first error: error returned from database: (code: 5) database is locked (contains "database is locked": true)
thread 'wal_file_autocommit_writers_all_commit' panicked at crates/paladin-storage/tests/sqlite_writer_contract.rs:73:5:
2379 of 3200 writes failed; first error: error returned from database: (code: 5) database is locked (contains "database is locked": true)
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.72s
exit=101
```

| Run | autocommit failed writes | BEGIN IMMEDIATE failed writes | Result | Error |
|-----|----|----|----|----|
| 1 | 2379 of 3200 | 2691 of 3200 | 0 passed; 2 failed, 0.72s | `(code: 5) database is locked` |
| 2 | 2361 of 3200 | 2655 of 3200 | 0 passed; 2 failed, 0.58s | `(code: 5) database is locked` |
| 3 | 2330 of 3200 | 2653 of 3200 | 0 passed; 2 failed, 0.57s | `(code: 5) database is locked` |

The WAL half of the contract is therefore shown able to fail.

### Restored-green confirmation

After restoring every edited file from `HEAD` in the scratch tree (`diff -r` of `crates/` and `diff` of `Cargo.toml`
against the repository showed no difference), in the same scratch target:

```
$ cargo test -p paladin-storage --features sqlite --test sqlite_writer_contract
test shared_cache_memory_writers_wait_for_table_locks ... ok
test wal_file_autocommit_writers_all_commit ... ok
test wal_file_begin_immediate_writers_all_commit ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.85s
$ cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade
test result: ok. 12 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.79s
$ cargo test -p paladin-memory --features sqlite --test sqlx_08_upgrade
test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.28s
```

### Repository untouched

`git status --porcelain` over `Cargo.toml Cargo.lock deny.toml README.md Dockerfile crates/paladin-storage/Cargo.toml
crates/paladin-memory/Cargo.toml` and both crates' `migrations` and `tests` directories printed nothing before each
evidence commit; `git worktree list` showed only the main tree; every scratch tree and scratch target directory was
deleted after its run.
