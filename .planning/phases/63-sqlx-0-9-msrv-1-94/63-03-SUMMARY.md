---
phase: 63-sqlx-0-9-msrv-1-94
plan: 03
subsystem: infra
tags: [sqlx, sqlite, msrv, libsqlite3-sys, cargo-deny, advisory-register, migrations]

requires:
  - phase: 63-01
    provides: sqlx 0.8.6 Garrison/Vault fixture, upgrade tests, D-02 writer contract
  - phase: 63-02
    provides: sqlx 0.8.6 migrator and inline-DDL fixtures, storage upgrade tests
provides:
  - workspace on sqlx 0.9.1 with the D-14 SQLite feature set and MSRV 1.94
  - libsqlite3-sys floored at 0.39.0 (lock 0.40.0) behind a cargo-deny ban
  - RUSTSEC-2026-0459 and RUSTSEC-2023-0071 retired from all three mirrored files; rsa out of Cargo.lock
  - advisory-register harness independent of the retired rsa row
  - SEC-12 proof: every 0.8.6 fixture opens under sqlx 0.9 through every SQLite constructor, unchanged
affects: [63-04 MIGRATION 12.3 and CHANGELOG, 63-05 negative runs, 63-06 Docker evidence, 64]

tech-stack:
  added: [sqlx 0.9.1, libsqlite3-sys 0.40.0 (floor >=0.39.0)]
  patterns:
    - "Atomic lock-move commit: MSRV literals, lock, floor, ban, row deletions and harness re-point in one commit (D-13)"
    - "SQLite features chosen only on the root sqlx workspace line; the floor rides on every feature that builds sqlx-sqlite (D-15)"

key-files:
  created: []
  modified:
    - Cargo.toml
    - Cargo.lock
    - crates/paladin-storage/Cargo.toml
    - crates/paladin-memory/Cargo.toml
    - crates/paladin-storage/src/run/postgres.rs
    - crates/paladin-storage/src/treasury/sqlite.rs
    - crates/paladin-storage/src/treasury/postgres.rs
    - SECURITY-EXCEPTIONS.md
    - deny.toml
    - .cargo/audit.toml
    - tests/scripts/check-advisory-register_test.sh
    - .github/workflows/ci.yml
    - Dockerfile
    - Dockerfile.chef
    - Dockerfile.server

key-decisions:
  - "sqlx features per D-14: runtime-tokio, tls-rustls-ring-webpki, sqlite-bundled, sqlite-unlock-notify; no mysql-rsa, no aws-lc-rs, no umbrella sqlite"
  - "libsqlite3-sys floor declared once at the workspace root (default-features = false, no upper bound) and attached through dep:libsqlite3-sys to storage sqlite/mysql/postgres and memory sqlite"
  - "Build Dockerfiles move to rust:1.97.1-slim-bookworm (they were 1.93, below the new floor), matching rust-toolchain.toml"
  - "The pre-existing make test-shell-guards failure in check-migration-allowlist_test.sh is deferred, not folded into the atomic commit"

patterns-established:
  - "Harness cases that need a vulnerable-row lock edit use the lopdf row with an injected patched requirement, so they do not depend on a row a later phase retires"

requirements-completed: [SEC-11, SEC-12]
requirements-contributed: [SEC-10]

coverage:
  - id: D1
    description: "sqlx 0.9.1 locked with the D-14 feature set; no mysql-rsa, aws-lc-rs, load-extension, deserialize or umbrella sqlite feature"
    requirement: "SEC-11"
    verification:
      - kind: unit
        ref: "cargo tree -e features -i sqlx --all-features (rooted at sqlx v0.9.1; 0 forbidden features)"
        status: pass
    human_judgment: false
  - id: D2
    description: "libsqlite3-sys locked once at 0.40.0 (>= 0.39.0) with a deny.toml ban that evaluates green"
    requirement: "SEC-11"
    verification:
      - kind: unit
        ref: "cargo deny check bans (bans ok); grep of Cargo.lock"
        status: pass
    human_judgment: false
  - id: D3
    description: "RUSTSEC-2026-0459 and RUSTSEC-2023-0071 retired from the register, deny.toml and audit.toml; rsa out of the lock; make security green"
    requirement: "SEC-11"
    verification:
      - kind: unit
        ref: "scripts/check-advisory-register.sh (19/19/10); make security exit 0"
        status: pass
    human_judgment: false
  - id: D4
    description: "0.8.6 databases open under sqlx 0.9 through all ten SQLite constructors, no migration contiguity error at the 009 gap, fresh files migrate fully"
    requirement: "SEC-12"
    verification:
      - kind: unit
        ref: "cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade (12 passed); cargo test -p paladin-memory --features sqlite --test sqlx_08_upgrade (3 passed)"
        status: pass
    human_judgment: false
  - id: D5
    description: "Shared-cache sqlite::memory: and WAL writers pass the D-02 contract under sqlite-unlock-notify, three consecutive runs"
    requirement: "SEC-11"
    verification:
      - kind: unit
        ref: "cargo test -p paladin-storage --features sqlite --test sqlite_writer_contract (3 runs, 3 passed each)"
        status: pass
    human_judgment: false
  - id: D6
    description: "MSRV 1.94 across every GATE-09 literal and the workspace checks clean at the 1.94.0 floor"
    requirement: "SEC-10"
    verification:
      - kind: unit
        ref: "scripts/check-version-strings.sh (OK at rust-version 1.94); RUSTUP_TOOLCHAIN=1.94.0 cargo check --workspace --all-features --all-targets (exit 0)"
        status: pass
    human_judgment: false

duration: 75min
completed: 2026-12-08
status: complete
---

# Phase 63 Plan 03: sqlx 0.9 and MSRV 1.94 Atomic Move Summary

**One commit moves the workspace to sqlx 0.9.1 and MSRV 1.94, floors libsqlite3-sys at 0.39.0 (locked 0.40.0) behind a cargo-deny ban, retires the RUSTSEC-2026-0459 and RUSTSEC-2023-0071 rows and the rsa crate, and proves every committed sqlx 0.8.6 database still opens through all ten SQLite constructors with no edit to a test, fixture or migration.**

Task commit: 5484bfc1dbaf7f500777cf1a49a77995ba79cb4b

## Resolved versions

| Package | Before (parent) | After |
|---------|-----------------|-------|
| sqlx, sqlx-core, sqlx-macros, sqlx-macros-core, sqlx-sqlite, sqlx-mysql, sqlx-postgres | 0.8.6 | 0.9.1 |
| libsqlite3-sys | 0.30.1 | 0.40.0 (one package) |
| rsa | 0.9.10 | absent |

## FIXTURE_BLOBS (equal at TASK_COMMIT to the ids recorded before Step 1)

| Fixture | Blob id |
|---------|---------|
| `crates/paladin-memory/tests/fixtures/sqlx-0.8.6/memory_sqlite_0.8.6.db` | `eda6b8e824b3ee5f16d90ea723ad5cc696833ad9` |
| `crates/paladin-storage/tests/fixtures/sqlx-0.8.6/storage_sqlite_0.8.6.db` | `1da2d89d85fcb8d2e031f9e4d6895d52a8e01b6f` |
| `crates/paladin-storage/tests/fixtures/sqlx-0.8.6/storage_inline_ddl_0.8.6.db` | `09bf07bb88d8ae3f91a732857ec66e4b3d6cc602` |

`git diff 03a9053 5484bfc -- crates/*/tests crates/*/migrations scripts/check-version-strings.sh` is empty: the upgrade tests, fixtures, migrations and GATE-09 script ran unchanged.

## Lock delta (`git diff TASK_COMMIT^ TASK_COMMIT -- Cargo.lock`, by package name and version)

cargo's own re-resolve ("Locking 19 packages to latest Rust 1.94 compatible versions"); no bare `cargo update`.

- **Added (4):** `cmov` 0.5.4, `ctutils` 0.4.9, `objc2-core-foundation` 0.3.2, `objc2-system-configuration` 0.3.2.
- **Removed (12):** `rsa` 0.9.10, `num-bigint-dig` 0.8.6, `num-iter` 0.1.45, `libm` 0.2.16, `pkcs1` 0.7.5, `pkcs8` 0.10.2, `spki` 0.7.3, `der` 0.7.10, `pem-rfc7468` 0.7.0, `signature` 2.2.0, `plain` 0.2.3, `wasite` 0.1.0.
- **Changed, single version moved:** `sqlx` family 0.8.6 to 0.9.1 (7 packages), `libsqlite3-sys` 0.30.1 to 0.40.0, `flume` 0.11.1 to 0.12.0, `hkdf` 0.12.4 to 0.13.0, `sha1` 0.10.6 to 0.11.0, `whoami` 1.6.1 to 2.1.3.
- **Changed, a duplicate version dropped or added:** `etcetera` gains 0.11.0 (alongside 0.10.0), `md-5` gains 0.11.0 (alongside 0.10.6), `hmac` gains 0.13.0 (alongside 0.12.1); `const-oid` 0.9.6, `hashlink` 0.10.0, `webpki-roots` 0.26.11, `redox_syscall` 0.8.0, `windows-sys` 0.48.0 and the 0.48.5 `windows_*` target crates drop out.
- **Phase 64 packages unchanged:** `rustix` 1.1.4, `event-listener` 5.4.1, `serial_test` 3.4.0, `scc` 2.4.0 are identical at TASK_COMMIT^ and TASK_COMMIT.

## The 1.94.0 floor (SEC-10)

`RUSTUP_TOOLCHAIN=1.94.0 rustc --version` printed `rustc 1.94.0 (4a4ef493e 2026-03-02)`. `RUSTUP_TOOLCHAIN=1.94.0 CARGO_TARGET_DIR=<scratch> cargo check --workspace --all-features --all-targets` exited 0 (3m07s). The scratch target directory was removed afterwards. The same check also passes on the pinned 1.97.1.

## Verification results

| Check | Result |
|-------|--------|
| `cargo check --workspace --all-features --all-targets` (1.97.1 and 1.94.0) | exit 0 |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | clean |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps` | clean |
| `cargo fmt --all` | no change |
| `cargo test` (workspace default) | 3241 passed, 0 failed |
| storage `--lib` / memory `--lib` (sqlite) | 531 / 150 passed |
| storage `sqlx_08_upgrade` | 12 passed, 2 ignored generators |
| memory `sqlx_08_upgrade` | 3 passed, 1 ignored generator |
| `sqlite_writer_contract`, three consecutive runs | 3 passed each |
| `scripts/check-version-strings.sh` | OK at rust-version '1.94' (classes 5-8 all matched) |
| `scripts/check-advisory-register.sh` | 19 register rows checked against 19 deny.toml and 10 audit.toml entries |
| `check-advisory-register_test.sh` / `check-version-strings_test.sh` | 27 / 67 assertions passed |
| `cargo deny check bans` | bans ok |
| `make security` | exit 0 (advisories, bans, licenses, sources ok; RustSec DB reachable, 1629 advisories; informational unmaintained/unsound warnings are Phase 64's surface) |
| `make check-gates` | exit 0 |
| `make api-surface` | unchanged (4331 items); no `.project/current-exports.txt` edit |
| `AssertSqlSafe` occurrences in `crates/` and `src/` | 0 |

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Build Dockerfiles were on rust:1.93, not 1.88**
- **Found during:** Step 6
- **Issue:** The plan lists the `FROM` lines as changing to `rust:1.97.1-slim-bookworm`; the existing literal was `rust:1.93-slim-bookworm`, which is below the new 1.94 floor and so would not build the workspace.
- **Fix:** Replaced the three `FROM rust:1.93-slim-bookworm` lines with `FROM rust:1.97.1-slim-bookworm` (same edit the plan prescribes; only the old literal differed).
- **Files modified:** Dockerfile, Dockerfile.chef, Dockerfile.server
- **Commit:** 5484bfc

No further GATE-09 site and no compile error beyond the five planned Rust edits turned up; Step 9 (D-09 contingency) was not needed.

### Deferred (out of scope, pre-existing)

**`make test-shell-guards` is not green, for a reason this plan did not cause.** `tests/scripts/check-migration-allowlist_test.sh` fails 2 of 51 assertions on the real tree (the real-tree "section 12.2 and allowlist are both empty" assertions are stale after Phase 62-06 registered 11 base-layer breaks in MIGRATION 12.2; the guard reports 22 pair lines). I reproduced the identical 2/51 failure on a clean `git archive` of the pre-plan commit 03a9053, so it predates this commit, and it touches neither sqlx nor the MSRV. `make test-shell-guards` stops at the first failing file, so I also ran every `tests/scripts/*_test.sh` individually: all others pass. `check-workflow-suppressions_test.sh` and `check-workflow-triggers_test.sh` failed only while ci.yml was uncommitted (their no-mutation check) and pass after the commit (21 and 11 assertions). Logged in `deferred-items.md`. The plan's acceptance line "make test-shell-guards exits 0" is therefore not met; the owner decides whether the stale test is fixed in plan 63-04 or its own change.

## Issues Encountered

Disk fell to 3.5 GB free after the workspace test build; I removed `target/debug/incremental` and `target/debug/examples` (regenerable build output) before the 1.94.0 floor check. No source or fixture was affected.

## Known Stubs

None.

## Threat Flags

None. No new endpoint, auth path or file-access surface beyond the dependency move already covered by T-63-09 to T-63-14 and T-63-SC. T-63-12 note: with `mysql-rsa` off, MySQL accounts on `caching_sha2_password` or `sha256_password` must connect over TLS; the consumer statement lands in plan 63-04.

## Next Phase Readiness

- 63-04 can copy the lock delta above into MIGRATION 12.3 and write the CHANGELOG entry (the commit is breaking: MSRV 1.94, sqlx 0.9 pool types in `SqliteStore::from_pool` and `MySqlContentRepository::from_pool`).
- 63-05 records the negative runs for the ban and the writer contract (no `sqlite-unlock-notify`, regressed floor).
- 63-06 records the Docker builds and the Postgres docker-gated suites (no Docker daemon here).
- SEC-10 stays Pending in REQUIREMENTS.md until the MIGRATION consumer note (63-04) and the Docker build evidence (63-06) land.

## Self-Check: PASSED

- FOUND: commit 5484bfc1dbaf7f500777cf1a49a77995ba79cb4b (26 files, `build(63-03)!: move to sqlx 0.9 and MSRV 1.94, floor libsqlite3-sys, retire two advisory rows`)
- FOUND: Cargo.lock locks sqlx 0.9.1 and libsqlite3-sys 0.40.0, no rsa package
- FOUND: fixture blob ids at TASK_COMMIT equal the ids recorded before Step 1
- FOUND: empty diff for crates/*/tests, crates/*/migrations and scripts/check-version-strings.sh against the pre-plan commit
