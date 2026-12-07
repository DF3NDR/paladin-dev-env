# Phase 63: sqlx 0.9 & MSRV 1.94 - Research

**Researched:** 2026-12-07
**Domain:** Rust dependency major (`sqlx` 0.8.6 -> 0.9.1), SQLite bundling and `libsqlite3-sys` floor, MSRV raise 1.88 -> 1.94, advisory-register deletion, 0.8 -> 0.9 on-disk upgrade proof
**Confidence:** HIGH (every verdict below was run or read from the registry source in this session; the unmeasured gaps are listed in Open Questions and the Assumptions Log)

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

**Carried forward (locked before this discussion)**
- **D-00a:** MSRV is exactly 1.94 (ADR-0064 decision 1). Every literal in the ADR-0064 decision 3 inventory moves. Non-MSRV `1.88` strings (`async-trait = "0.1.88"`, the fixture `"req": "^0.1.88"`, sample `rustc 1.88.0` output) do not move. — **Reversibility:** one-way — a published minimum toolchain is a consumer contract stated in `MIGRATION.md`.
- **D-00b:** `sqlx` features `runtime-tokio` + `tls-rustls-ring-webpki`. `mysql-rsa` stays off. `tls-rustls-aws-lc-rs` is not added (SEC-11, research SUMMARY "Do not add").
- **D-00c:** Register rows are deleted from `SECURITY-EXCEPTIONS.md`, `deny.toml` and `.cargo/audit.toml` in the same change that moves the lock. GATE-06 (`scripts/check-advisory-register.sh`) enforces this, following the Phase 60 D-04 pattern.
- **D-00d:** `from_pool(SqlitePool)` (and `from_pool(MySqlPool)`) is a public signature that carries a dependency major and is invisible to every gate. It gets a hand-written `MIGRATION.md` §12.2 row here; Phase 64 (SEC-19) verifies completeness.

**SQLite feature choice**
- **D-01:** Default to the lowest-surface explicit SQLite feature set: bundled and statically linked, with no load-extension. Use the umbrella `sqlite` feature only if the D-02 contract test fails without unlock-notify (or whatever 0.9 feature restores the waiting behaviour). Research confirms the exact 0.9 feature names and what the umbrella `sqlite` feature pulls in. The sqlx 0.9.0 README describes `sqlite` as "bundled and statically-linked" and does not say whether it implies load-extension or unlock-notify. Record the outcome either way.
- **D-02:** A concurrent-writer contract test is added and kept as a permanent regression guard. N tasks write through one pool to a file-backed WAL database. It passes when every write commits and no `database is locked` / `SQLITE_BUSY` reaches the caller within the configured busy timeout.
- **D-03:** The SQLite feature selection lives on the root `[workspace.dependencies] sqlx` line only. `paladin-storage` and `paladin-memory` keep `dep:sqlx`, plus `sqlx/mysql` and `sqlx/postgres` for those backends. One place to audit.

**libsqlite3-sys floor**
- **D-04:** Two independent layers: (1) A direct `libsqlite3-sys` dependency with a `>= 0.39` version floor (no features of its own) in `paladin-storage` and `paladin-memory`. It stops resolution regressing. (2) A `cargo-deny` version-ranged ban on `libsqlite3-sys < 0.39.0` turns `make deny` red if the lock regresses anyway. The `cargo-deny` syntax for a version-ranged ban is unverified; research confirms it. — **Reversibility:** costly — the direct dependency is a published manifest line in two crates.
- **D-05:** Prove the check goes red with a recorded negative run. In a scratch tree, drop the floor or downgrade the lock, capture the failing `make deny` (and resolution) output in phase evidence, then restore. This matches how GATE-09 and GATE-06 were proven in Phase 59. No permanent self-test fixture.
- **D-06:** Frame the floor dependency as a security floor. Comment it as a RUSTSEC-2026-0459 floor that code never uses directly. Gate it behind each crate's `sqlite` feature (`dep:libsqlite3-sys`), so consumers who disable `sqlite` do not pull in libsqlite3.

**0.8 -> 0.9 upgrade proof (SEC-12)**
- **D-07:** Use committed `.db` fixtures that are genuine 0.8.6 output. Before the bump, while the tree is still on `sqlx` 0.8.6, run each SQLite migrator against a seeded database and commit the resulting files. A provenance README names the commit and the sqlx version that produced them. The 0.9 test copies each fixture to a temp dir, opens it through the real store constructor, and asserts that migrate succeeds, the `_sqlx_migrations` history is intact and the seeded rows survive. Ordering constraint: the fixtures must be created on 0.8.6, before the lock moves. — **Reversibility:** reversible.
- **D-08:** "Every migrator" means both SQLite migrators: the `paladin-storage` `migrations/sqlite` migrator (all seven store constructors share it: waypoint, run, assistant, run_schedule, webhook, run_trace and treasury; each constructor opens the 0.8 database), and the `paladin-memory` migrator, used by `SqliteGarrison` and `SqliteVault`. Postgres is outside SEC-12's SQLite wording and gets no 0.8-era fixture, but its existing docker-gated tests must stay green on 0.9.
- **D-09:** If 0.9 rejects a 0.8 database (checksum drift, the sqlx #4367 filename rule, the `009` gap in the storage sequence, the `no_tx` marker), fix it in Paladin and never edit history. Shipped migration files are never edited or renamed. Handle the problem in code (for example with migrator options). If that is impossible, stop and escalate to the owner. A consumer's existing database must open with no manual operator step. — **Reversibility:** one-way — editing a shipped migration changes its checksum for every deployed database.

**Toolchain & image pins**
- **D-10:** The three build Dockerfiles (`Dockerfile`, `Dockerfile.chef`, `Dockerfile.server`) move from `rust:1.93-slim-bookworm` to `rust:1.97.1-slim-bookworm`, matching `rust-toolchain.toml`. The `msrv` CI job alone proves the 1.94 floor. This satisfies GATE-09's floor rule (ADR-0064 decision 3).
- **D-11:** `sqlx-cli` in `.devcontainer/Dockerfile` and `.devcontainer/Dockerfile.dev` is pinned to the 0.9.x patch that matches the lock, keeping `--locked --no-default-features` with sqlite + mysql + rustls features, so the CLI and the library agree on the migration-table format. Research confirms the exact sqlx-cli 0.9 feature names.
- **D-12:** With `mysql-rsa` off, MySQL connections must use TLS (`ssl-mode=REQUIRED` or stronger) when the server authenticates with `caching_sha2_password` / `sha256_password`. Document this in `MIGRATION.md` §12 and the storage docs. Research verifies the claim against a TLS MySQL container, rather than trusting the upstream docs alone. The sqlx 0.9 sqlx-cli README says `mysql-rsa` is needed only for non-TLS connections with those plugins.
- **D-13:** One atomic commit carries the MSRV literal move, the `sqlx` / `libsqlite3-sys` lock move, the floor and the register-row deletions (ADR-0064 decision 2; sqlx 0.9 cannot compile at 1.88). Fixtures (D-07, which must land first), tests, docs, MIGRATION and CHANGELOG may be separate commits around it.

### Claude's Discretion
- The complete compile-fix edit list. The research trial found three `QueryBuilder<'_, X>` lifetime edits and two test `.sql().as_str()` edits, and the `runtime-tokio-rustls` feature rename. `SqlSafeStr` is a no-op because every call site is a literal. The list may be incomplete for tests and examples.
- The exact 0.9.x patch and `libsqlite3-sys` version the lock resolves to.
- The concurrent-writer test's N, busy timeout and file layout, within D-02.
- Fixture seeding contents and the test file layout, within D-07.
- Whether the `rsa` row (RUSTSEC-2023-0071) is deleted. This is decided mechanically by whether `rsa` leaves the lockfile under `--all-features`.
- Wording and placement of the `MIGRATION.md` §12.2 / §12.3 / §12.4 rows and the CHANGELOG entry.
- Plan and wave decomposition.

### Deferred Ideas (OUT OF SCOPE)
None. The discussion stayed within phase scope.

Reviewed todos (not folded): `2026-11-18-security-advisory-upgrade.md` (spans Phases 60, 63, 64; Phase 63 delivers its sqlx part and the todo closes with Phase 64's register close-out). The other 39 keyword matches are already homed to Phases 64–71. Out of scope for this phase: the `rustix` / `event-listener` / `serial_test` lockfile bumps (Phase 64), the `utoipa` trio and register close-out (Phase 64), the PR #68 `fastembed`/`ort` pins (Phase 68).
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| SEC-10 | Workspace MSRV reads 1.94 at every ADR-0064 site; GATE-09 fails a reverted literal; Docker images build; `MIGRATION.md` tells a 1.88 consumer what changes | Toolchain Sites table (22 GATE-09 findings enumerated by running the script against a 1.94 manifest, plus the non-gated sites); `cargo check --workspace --all-features --all-targets` is clean on rustc 1.94.0 with the planned edits; `rust:1.97.1-slim-bookworm` tag exists |
| SEC-11 | `sqlx` locks 0.9.x with `runtime-tokio` + `tls-rustls-ring-webpki`, no `mysql-rsa`; `libsqlite3-sys` >= 0.39.0 with a floor; RUSTSEC-2026-0459 (and `rsa`) rows deleted with `make security` passing | Exact manifest lines, measured lock delta (sqlx 0.9.1, libsqlite3-sys 0.40.0, `rsa` leaves the lock), `cargo-deny` 0.22.3 ban syntax proven red/green, GATE-06 and `cargo audit` / `cargo deny check` pass after deleting both rows |
| SEC-12 | A SQLite database created on `sqlx` 0.8.6 opens and migrates cleanly under 0.9 for every migrator, proven by a test | Source diff of the 0.8.6 vs 0.9.1 migrators, measured run of the 0.9.1 migrator and of all nine real constructors against 0.8.6-written files, fixture-generation traps (WAL sidecars), test placement and constructor signatures |
</phase_requirements>

## Summary

The phase is small in code and large in blast radius. Measured on a scratch copy of HEAD: the Rust edits are exactly five (three `QueryBuilder<'_, X>` lifetime removals, two test `.sql().as_str()` edits) plus manifest edits. `cargo check --workspace --all-features --all-targets` is clean on rustc 1.97.1 and on rustc 1.94.0, `cargo clippy --workspace --all-targets --all-features -- -D warnings` is clean, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps` is clean, and `cargo test -p paladin-storage --features sqlite --lib` (531 tests) and `-p paladin-memory --features sqlite --lib` (150 tests) pass. The lock moves cleanly: `sqlx` family 0.8.6 -> 0.9.1, `libsqlite3-sys` 0.30.1 -> 0.40.0 (automatically, the moment the floor is in a manifest; no `cargo update -p` is needed), and `rsa` leaves `Cargo.lock` together with its RustCrypto dependency tail. `rustix`, `event-listener` and `serial_test`/`scc` do not move, so Phase 64 stays untouched.

**Three CONTEXT assumptions turned out wrong and change the plan.** (1) D-01/D-02: bare `sqlite-bundled` is NOT enough. `sqlx` maps `sqlite::memory:` to a shared-cache in-memory database, and concurrent pooled writers there get `SQLITE_LOCKED_SHAREDCACHE` (`code: 262 database table is locked`) unless `sqlite-unlock-notify` is on. The existing test `assistant::sqlite::tests::concurrent_append_admits_exactly_one_per_version` fails 6/6 on `sqlite-bundled` alone and passes 6/6 with `sqlite-bundled` + `sqlite-unlock-notify`. 0.8.6 had unlock-notify unconditionally on (verified in its manifest). The lowest-surface passing set is therefore `sqlite-bundled` + `sqlite-unlock-notify`, not the umbrella `sqlite` (which also adds `sqlite-deserialize` and `sqlite-load-extension`, neither of which any code uses). File-backed WAL pools pass under both sets, so the D-02 contract test must include a multi-connection `sqlite::memory:` case, not only the file-backed one. (2) D-06: gating the floor behind each crate's `sqlite` feature does not keep libsqlite3 away from `mysql`-only or `postgres`-only consumers, because the root workspace `sqlx` line (D-03) makes `sqlx-sqlite` unconditional (`cargo tree -p paladin-storage --no-default-features --features mysql -i libsqlite3-sys` still resolves 0.40.0). (3) The ADR-0064 inventory is incomplete against HEAD: GATE-09 flags four lines it does not list, and `docs/src/appendix/branch-protection.md` carries no MSRV string at all.

The 0.8 -> 0.9 upgrade is clean. The `_sqlx_migrations` DDL is byte-identical, the checksum is the same SHA-384 over the file text, `-- no-transaction` is a 0.8.6 marker too and no shipped migration carries it, the #4367 filename rule only rejects `.sql` files that do not match `<VERSION>_<DESC>.sql` (all 13 + 3 shipped files conform), and the 0.9 migrator has no contiguity check, so the missing `009` is inert. All seven storage constructors and both memory constructors open 0.8.6-written files under 0.9.1 and leave the history rows (version, description, success, checksum, execution_time) untouched. No migrator option is needed, so D-09's escalation path is not triggered.

**Primary recommendation:** Root line `sqlx = { version = "0.9", default-features = false, features = ["runtime-tokio", "tls-rustls-ring-webpki", "sqlite-bundled", "sqlite-unlock-notify", "chrono", "uuid", "json", "migrate", "macros"] }`; declare `libsqlite3-sys = { version = ">=0.39.0", default-features = false }` once in `[workspace.dependencies]` and reference it `{ workspace = true, optional = true }` from both crates (attached to every feature that enables `dep:sqlx`); ban `libsqlite3-sys:<0.39.0` in `deny.toml`; generate the 0.8.6 fixtures first (default journal mode, verify no sidecar), then land the single atomic bump commit with the five Rust edits, and re-point `tests/scripts/check-advisory-register_test.sh` (it hard-depends on the `rsa` row) in the same commit.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| SQLite engine selection (bundled, unlock-notify, floor) | Build / dependency manifest (root `[workspace.dependencies]`) | Infrastructure adapters (`paladin-storage`, `paladin-memory`) | Feature choice is a dependency-graph property; adapters only name `dep:sqlx` (D-03) |
| Migration application and history | Infrastructure adapters (`sqlx::migrate!` statics, run at store construction) | Database file (`_sqlx_migrations`) | The embedded migrator owns the table; the database is the persisted state the upgrade must preserve |
| 0.8 -> 0.9 upgrade proof | Test harness (integration tests + committed fixtures) | Adapters (real constructors under test) | Proof must go through the public constructors, not a private migrator |
| Advisory governance | Repository policy files (`SECURITY-EXCEPTIONS.md`, `deny.toml`, `.cargo/audit.toml`) | CI scripts (GATE-06) | Three mirrored files plus a guard; no runtime tier |
| MSRV declaration and enforcement | Workspace manifest + CI (`msrv` job) + GATE-09 script | Docker images, devcontainers, docs | One source (`rust-version`), many literals checked by a script |
| MySQL authentication transport (TLS vs RSA) | Infrastructure adapter (`sqlx-mysql` driver) | Operator configuration (`ssl-mode`) | Behaviour is a driver property; the operator controls TLS |
| Consumer-facing change record | Documentation (`MIGRATION.md`, `CHANGELOG.md`) | — | `from_pool(SqlitePool)` carries the sqlx major and no gate sees it |

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `sqlx` | `0.9` (lock 0.9.1; rust-version 1.94.0; published 2026-11-18) | SQLite/MySQL/Postgres driver and embedded migrator | Locked by SEC-11; 0.9.1 is the first line with `libsqlite3-sys` range `>=0.30.1, <0.41.0` [VERIFIED: crates.io index + sqlx-sqlite-0.9.1/Cargo.toml.orig] |
| `libsqlite3-sys` | floor `>=0.39.0` (lock 0.40.0; bundles SQLite 3.54.1; rust-version 1.88.0) | Bundled SQLite C library | RUSTSEC-2026-0459 patched `>= 0.39.0`, unaffected `< 0.6.0` [VERIFIED: ~/.cargo/advisory-db, libsqlite3-sys-0.40.0/sqlite3/sqlite3.h] |

### Supporting
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `sqlx-cli` | `=0.9.1` | Devcontainer migration tool | Pin to the lock's patch (D-11); measured install below |
| `cargo-deny` | 0.22.3 (installed) | Version-ranged ban | Package-spec syntax `name:<req>` [CITED: raw.githubusercontent.com/EmbarkStudios/cargo-deny/main/docs/src/checks/cfg.md] |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| `sqlite-bundled` + `sqlite-unlock-notify` | Umbrella `sqlite` | Adds `sqlite-deserialize` (`serialize()/deserialize()` API) and `sqlite-load-extension` (`unsafe fn extension()` API). Both are Rust-API-surface gates only; the bundled C build compiles with `-DSQLITE_ENABLE_LOAD_EXTENSION=1` either way, so "no load-extension" reduces API surface, not the C library [VERIFIED: libsqlite3-sys-0.40.0/build.rs:179]. No code needs either. |
| `sqlite-bundled` alone | — | Fails the shared-cache in-memory pool (see Pitfall 1). Not viable without changing every `sqlite::memory:` store to a single connection. |
| Floor declared in each crate | Floor declared once in `[workspace.dependencies]` | Measured: `{ workspace = true, optional = true }` in both crates resolves the identical lock and passes `cargo metadata --locked` and `cargo deny check bans`. One value to audit, matches D-03's intent. |

**Installation (manifest edits; no `cargo install` needed for the workspace):**
```toml
# Cargo.toml  [workspace.package]
rust-version = "1.94"

# Cargo.toml  [workspace.dependencies]
sqlx = { version = "0.9", default-features = false, features = ["runtime-tokio", "tls-rustls-ring-webpki", "sqlite-bundled", "sqlite-unlock-notify", "chrono", "uuid", "json", "migrate", "macros"] }
# RUSTSEC-2026-0459 floor: code never names this crate; it stops resolution regressing below the patched bundled SQLite.
libsqlite3-sys = { version = ">=0.39.0", default-features = false }
```
```toml
# crates/paladin-storage/Cargo.toml
[features]
sqlite   = ["dep:sqlx", "dep:libsqlite3-sys"]               # was ["dep:sqlx", "sqlx/sqlite"]; "sqlx/sqlite" MUST go, it re-enables the umbrella
mysql    = ["dep:sqlx", "sqlx/mysql", "dep:libsqlite3-sys"]  # see Open Question 1
postgres = ["dep:sqlx", "sqlx/postgres", "dep:libsqlite3-sys"]
[dependencies]
libsqlite3-sys = { workspace = true, optional = true }

# crates/paladin-memory/Cargo.toml
[features]
sqlite = ["dep:sqlx", "dep:libsqlite3-sys"]
[dependencies]
libsqlite3-sys = { workspace = true, optional = true }
```
```toml
# deny.toml  [bans] deny = [ ... ]   (measured: red at libsqlite3-sys 0.30.1, "bans ok" at 0.40.0)
{ crate = "libsqlite3-sys:<0.39.0", reason = "RUSTSEC-2026-0459: libsqlite3-sys < 0.39.0 bundles SQLite < 3.54.0" },
```
```bash
# .devcontainer/Dockerfile:105 and .devcontainer/Dockerfile.dev:155  (measured: installs and runs, `sqlx --version` = 0.9.1)
RUN cargo install --locked --version 0.9.1 sqlx-cli --no-default-features --features sqlite,mysql,rustls
```

**Version verification:** `sqlx` 0.9.0/0.9.1 `rust_version = 1.94.0`; `libsqlite3-sys` 0.39.0/0.39.1/0.40.0 `rust_version = 1.88.0`; `sqlx-cli` 0.9.1 `rust_version = 1.94.0` [VERIFIED: index.crates.io + crates.io API 2026-12-07]. Provenance: package names confirmed from the registry source tree already used by this repo and from `gsd-tools query package-legitimacy check` (OK for all three).

## Package Legitimacy Audit

| Package | Registry | Age | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----|-----------|-------------|---------|-------------|
| `sqlx` | crates.io | 7 yrs | ~5.3M/wk | github.com/launchbadge/sqlx (now transferred to transact-rs/sqlx per its 0.9.0 changelog) | OK | Approved (already a workspace dependency) |
| `libsqlite3-sys` | crates.io | 11 yrs | ~10.6M/wk | github.com/rusqlite/rusqlite | OK | Approved (already in the lock at 0.30.1) |
| `sqlx-cli` | crates.io | 6 yrs | ~147K/wk | github.com/launchbadge/sqlx | OK | Approved (already installed in devcontainers) |

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none
No new crate name enters the graph except through the `sqlx` 0.9 transitive set (`cmov`, `ctutils`, `hmac 0.13`, `md-5 0.11`, `objc2-core-foundation`, `objc2-system-configuration`; all pulled by `sqlx-mysql`/`sqlx-postgres`/`whoami 2`, none direct). `postinstall` is not applicable to crates.

## Architecture Patterns

### System Architecture Diagram

```
 root Cargo.toml [workspace.dependencies]
   sqlx 0.9 (features: runtime-tokio, tls-rustls-ring-webpki, sqlite-bundled, sqlite-unlock-notify, ...)
   libsqlite3-sys >=0.39.0 (floor, no features)
        |                                   |
        v                                   v
 paladin-storage (sqlite|mysql|postgres)   paladin-memory (sqlite)
   dep:sqlx + dep:libsqlite3-sys             dep:sqlx + dep:libsqlite3-sys
        |                                   |
        |  sqlx-sqlite 0.9.1 --requires--> libsqlite3-sys >=0.30.1,<0.41.0   (range admits the regressed 0.30.1)
        v
 Cargo.lock  --[cargo update / minimal re-resolve]--> libsqlite3-sys 0.40.0 (SQLite 3.54.1)
        |
        +--> cargo deny check bans   (libsqlite3-sys:<0.39.0 ban)      => red if lock regresses
        +--> cargo audit / cargo deny check advisories                 => RUSTSEC-2026-0459 no longer matches
        +--> scripts/check-advisory-register.sh (GATE-06)              => forces row deletion (CLAUSE3/CLAUSE4)

 Upgrade proof (SEC-12):
   [0.8.6 tree] generate fixtures -> crates/*/tests/fixtures/*.db (+ README provenance)
        |
   [0.9 tree]  test: copy fixture -> tempdir -> real constructor (7 storage, SqliteGarrison, SqliteVault)
        |            -> snapshot _sqlx_migrations before / after -> equal; seeded rows readable

 MSRV literal move (one commit): Cargo.toml rust-version -> ci.yml msrv job -> README/docs -> Dockerfiles (floor) 
        -> scripts/check-version-strings.sh (GATE-09) is the guard
```

### Recommended Project Structure
```
crates/paladin-storage/tests/
├── sqlx_08_upgrade.rs          # SEC-12: 7 constructors x one 0.8.6 fixture (feature "sqlite")
└── fixtures/sqlx-0.8.6/
    ├── storage_sqlite_0.8.6.db
    └── README.md               # provenance: commit hash, sqlx 0.8.6, generator command, journal mode, sha256
crates/paladin-memory/tests/
├── sqlx_08_upgrade.rs          # SEC-12: SqliteGarrison::connect + SqliteVault::new
└── fixtures/sqlx-0.8.6/{memory_sqlite_0.8.6.db, README.md}
```
Integration tests under `tests/` can reach every needed type: all seven stores are `pub struct` in public modules (`paladin_storage::waypoint::sqlite::SqliteWaypointStore`, `run::sqlite::SqliteRunRepository`, `assistant::sqlite::SqliteAssistantRepository`, `run_schedule::sqlite::SqliteRunScheduleRepository`, `webhook::sqlite::SqliteWebhookDeliveryRepository`, `run_trace::sqlite::SqliteRunTraceStore`, `treasury::sqlite::SqliteTreasuryLedger`), `paladin_memory::garrison::SqliteGarrison`, `paladin_memory::vault::SqliteVault`. A scratch prototype of exactly this layout ran green: 7 + 2 tests, history snapshots equal before and after [VERIFIED: ran in scratch copy].

### Pattern 1: Constructor-level upgrade test
**What:** copy a committed 0.8.6 file into a `tempfile::tempdir()`, snapshot `_sqlx_migrations` through an independent single-connection pool, open through the real constructor, drop it, snapshot again, assert equality, then read the seeded rows.
**When to use:** every SQLite store (one test per constructor, via a `macro_rules!` or a table of closures).
**Constructor signatures (all verified at HEAD):**
- `pub async fn new(database_url: &str) -> Result<Self, <StoreError>>` on all seven storage stores (`waypoint/sqlite.rs:115`, `run/sqlite.rs:130`, `assistant/sqlite.rs:126`, `run_schedule/sqlite.rs:98`, `webhook/sqlite.rs:115`, `run_trace/sqlite.rs:87`, `treasury/sqlite.rs:208`). Each calls `SqliteConnectOptions::from_str(url)?.create_if_missing(true)`, a default `SqlitePoolOptions` (waypoint and run_trace add `.max_connections(1)`), then its own `static MIGRATOR = sqlx::migrate!("migrations/sqlite")`. Use `format!("sqlite://{}", path.display())`.
- `SqliteGarrison::connect(path: impl AsRef<Path>, config: GarrisonConfig, paladin_id: impl Into<String>)` (`sqlite_garrison.rs:73`; WAL, `busy_timeout` 30 s, `max_connections(5)`), `SqliteVault::new(path: impl AsRef<Path>)` (`vault/sqlite.rs:84`; WAL, 30 s, 5). Both call `crate::migrations::run_migrations` over the one `MIGRATOR` in `crates/paladin-memory/src/migrations.rs`. `GarrisonConfig::default()` exists.
**Comparable existing tests:** `existing_v0_9_database_migrates_forward` (`crates/paladin-memory/src/garrison/sqlite_garrison.rs`, builds a v0.9-shaped DB from raw SQL, not from a genuine older sqlx); `tempfile::tempdir()` on-disk WAL tests at `webhook/sqlite.rs:439` and `run_schedule/sqlite.rs:570`. `paladin-storage` already has `tempfile` as a dev-dependency; there is no `tests/` directory in either crate today.

### Anti-Patterns to Avoid
- **Wrapping `format!` output in `AssertSqlSafe`:** the five edits need none. `AssertSqlSafe` is the audit speed bump 0.9 introduced; adding it to silence a compile error defeats the injection guard.
- **Keeping `sqlx/sqlite` in `paladin-storage`'s `sqlite` feature:** it re-enables the umbrella and silently undoes D-01/D-03.
- **Committing a WAL-mode database without checking for sidecars:** see Pitfall 3.
- **Regenerating fixtures after the lock moves:** fixtures written by 0.9 prove nothing.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Version-ranged crate ban | A grep over `Cargo.lock` | `cargo-deny` `bans.deny = [{ crate = "libsqlite3-sys:<0.39.0" }]` | Measured: `error[banned]: crate 'libsqlite3-sys = 0.30.1' is explicitly banned`, exit 2 |
| Floor on resolution | A `build.rs` version assert | A direct `libsqlite3-sys = ">=0.39.0"` dependency | Cargo re-resolves the lock itself and refuses a downgrade (`failed to select a version for the requirement`) |
| Waiting on shared-cache locks | A retry loop around `database table is locked` | `sqlite-unlock-notify` | SQLite's own `sqlite3_unlock_notify` path; sqlx 0.9 only calls it behind that feature |
| 0.8 database compatibility | An in-tree migration shim or checksum rewrite | Nothing (no code needed) | Measured: checksums, table DDL and gap handling are unchanged; D-09's "handle it in code" is not triggered |
| Fixture seeding via private pool access | Reaching into a store's private `pool` | Raw SQL through an independent pool on the generator side, store API reads on the test side | Pools are private fields |

**Key insight:** every guard this phase needs already exists (GATE-06, GATE-09, `cargo deny`, `cargo audit`); the work is feeding them correct inputs and re-pointing the one test that hard-codes the `rsa` row.

## Runtime State Inventory

> Dependency/toolchain migration, not a rename. The relevant "stored data" question is whether on-disk SQLite files written by 0.8.6 stay readable; that is the SEC-12 proof. Categories answered explicitly:

| Category | Items Found | Action Required |
|----------|-------------|------------------|
| Stored data | SQLite files written by 0.8.6 stores: `_sqlx_migrations` rows keyed by version with SHA-384 checksum. Measured identical table DDL and checksums under 0.9.1; opening does not rewrite history | Code edit: none. Verification: the SEC-12 test. No data migration |
| Live service config | None — no external service stores the sqlx version | None (verified by grep of `.github`, `k8s`, `docker`) |
| OS-registered state | None | None |
| Secrets/env vars | MySQL connection strings: with `mysql-rsa` off, a non-TLS connection to a `caching_sha2_password` / `sha256_password` account fails; sqlx's default `ssl-mode` is `Preferred`, so servers with TLS keep working | Document in `MIGRATION.md`; operators with `ssl-mode=disabled` or a server without TLS must change one of the two |
| Build artifacts / installed packages | `.devcontainer` images carry `sqlx-cli` (0.8.x) built with no TLS feature; `Cargo.lock` entries for `rsa`, `num-bigint-dig` etc. disappear; `fixtures/codeql-probe/Cargo.lock` is an excluded independent workspace and stays on sqlx 0.8 | Re-pin `sqlx-cli` (D-11); leave the probe |

## Common Pitfalls

### Pitfall 1: `sqlx` `sqlite::memory:` is a shared-cache database; bare `sqlite-bundled` loses lock waiting
**What goes wrong:** pooled writers on a `sqlite::memory:` store fail with `error returned from database: (code: 262) database table is locked`.
**Why it happens:** `sqlx-sqlite` parses `sqlite::memory:` into `file:sqlx-in-memory-N` with `shared_cache = true` (`options/parse.rs:20-24`). In shared-cache mode a conflicting statement returns `SQLITE_LOCKED_SHAREDCACHE` (262), which sqlx waits out only when compiled with `unlock-notify` (`statement/handle.rs`, `connection/handle.rs`). 0.8.6 enabled `libsqlite3-sys/unlock_notify` unconditionally; 0.9 made it opt-in.
**How to avoid:** `sqlite-unlock-notify` on the root line. Measured: `assistant::sqlite::tests::concurrent_append_admits_exactly_one_per_version` 6/6 fail without it, 6/6 pass with it; whole storage lib suite 531/531 with it.
**Warning signs:** `code: 262`; failures only in tests built on `sqlite::memory:` with default (10-connection) pools. File-backed WAL stores are unaffected (Pitfall 2).

### Pitfall 2: A "concurrent writer" test that uses read-then-write deferred transactions proves nothing about sqlx
**What goes wrong:** a contract test written as `pool.begin()` + `SELECT` + `UPDATE` fails with `SQLITE_BUSY` (code 5) and `SQLITE_BUSY_SNAPSHOT` (code 517) regardless of sqlx version or unlock-notify.
**Why it happens:** a deferred transaction that reads then upgrades to a write cannot wait on the busy handler in WAL mode. Measured identical on 0.8.6 and 0.9.1 (220/3200 and 212/3200 writes succeeded at a 5 s busy timeout).
**How to avoid:** the D-02 file-backed test must write with single autocommit statements or `begin_with("BEGIN IMMEDIATE")`. Measured on both versions (debug build, WAL file, `max_connections(10)`, default 5 s busy timeout, 32 tasks x 100 inserts): autocommit 3200/3200, `BEGIN IMMEDIATE` 3200/3200, no error. With `busy_timeout` 1 ms the same workload fails with `(code: 5) database is locked` on both, which proves the test can go red.
**Warning signs:** `code: 517`.

### Pitfall 3: A WAL-mode fixture can be (nearly) empty without its sidecar
**What goes wrong:** the committed `.db` is 4096-8192 bytes and the data lives in an uncommitted `-wal`, so the fixture "opens" but holds no migrations.
**Why it happens:** measured on 0.8.6 with `journal_mode(Wal)` and `pool.close().await` immediately before process exit: 2 of 6 runs left `s.db-wal` + `s.db-shm` and a 4096-byte `.db`. The storage stores default to DELETE mode (sqlx does not set a journal mode unless asked: `options/mod.rs:180-184`) and left no sidecar in 7 of 7 runs; `SqliteGarrison`/`SqliteVault` set WAL.
**How to avoid:** generate storage fixtures through the default (DELETE) path; for the memory fixtures run `PRAGMA wal_checkpoint(TRUNCATE)` on a second connection after the store is dropped; then assert with an independent reader (`python3 -I -c "import sqlite3..."`, SQLite 3.53.1 here) that `count(*) FROM _sqlx_migrations` is 13 (storage) / 3 (memory) from the `.db` alone, and that the directory contains only the `.db`. Add `*.db-wal`/`*.db-shm` under the fixtures path to `.gitignore`.
**Warning signs:** fixture size under 20 KB (measured good sizes: storage 167,936 bytes, memory 94,208 bytes).

### Pitfall 4: `tests/scripts/check-advisory-register_test.sh` hard-depends on the `rsa` row
**What goes wrong:** after the `rsa` row is deleted the shell-guard regression test reports `1/27 assertion(s) failed` (measured), and CI's "Run shell-guard regression tests" step goes red.
**Why it happens:** the `prerelease-release` case does `set_lock rsa 0.10.0` and expects `CLAUSE4_PATCHED RUSTSEC-2023-0071` (test lines 288-292), and the `prerelease` case does `set_lock rsa 0.10.0-rc.18` (lines 324-327). The harness copies the real `SECURITY-EXCEPTIONS.md`.
**How to avoid:** re-point both cases to a surviving row with a prerelease boundary, in the same commit. Surviving candidates: the `zip` rows (`patched = [">= 9.0.0"]`; Phase 64 deletes them next, so prefer a row Phase 64 keeps, or make the case inject its own row through `set_field` instead of a real one).

### Pitfall 5: The ADR-0064 inventory is not the GATE-09 set
**What goes wrong:** a plan built from the ADR list misses lines and GATE-09 stays red; conversely a plan edits `docs/src/appendix/branch-protection.md`, which has no MSRV string.
**How to avoid:** use the measured list in "Toolchain Sites" below (produced by running the script, not by grep).

### Pitfall 6: D-06's premise (gating the floor behind `sqlite`) is false
See Open Question 1. Measured: with `--no-default-features --features mysql` (or `postgres`) `libsqlite3-sys 0.40.0` still resolves through `sqlx-sqlite`, because the root `sqlx` line enables `sqlite-bundled` for every dependent.

### Pitfall 7: Removing the manifest floor alone is not red in `make deny`
Measured: with the floor removed and the lock at 0.40.0, `cargo deny check bans` stays green (the ban only sees the lock). The floor's removal is red only under `--locked` (the lock still lists `libsqlite3-sys` as a `paladin-storage` dependency, so `cargo metadata --locked` fails with `cannot update the lock file ... because --locked was passed`), and CI uses `--locked` only in `cargo fetch --locked` (ci.yml:537). Without `--locked`, cargo silently rewrites the lock and keeps 0.40.0. See "D-05 negative run" for the evidence that does exist.

### Pitfall 8: The `libsqlite3-sys` bundled build flags
`-DSQLITE_ENABLE_LOAD_EXTENSION=1` and `-DSQLITE_DEFAULT_FOREIGN_KEYS=1` are compiled into the bundled C library in both 0.30.1 and 0.40.0 regardless of any sqlx feature, so "no load-extension" is an API-surface statement. The direct floor dependency must use `default-features = false`: the default feature `min_sqlite_version_3_45_3 = ["pkg-config","vcpkg"]` is a no-op for the bundled build but would add features to the crate that the sqlx feature choice left off [VERIFIED: libsqlite3-sys-0.40.0 Cargo.toml + build.rs; features unify].

## Code Examples

### The five Rust edits (HEAD line numbers; all measured to compile on 1.94.0 and 1.97.1)
```rust
// crates/paladin-storage/src/run/postgres.rs:369   (return type)
-fn list_query(query: &RunQuery, fetch_limit: i64) -> sqlx::QueryBuilder<'_, sqlx::Postgres> {
+fn list_query(query: &RunQuery, fetch_limit: i64) -> sqlx::QueryBuilder<sqlx::Postgres> {
// crates/paladin-storage/src/treasury/sqlite.rs:170
-fn push_balance_scope(builder: &mut QueryBuilder<'_, Sqlite>, query: &BalanceQuery) {
+fn push_balance_scope(builder: &mut QueryBuilder<Sqlite>, query: &BalanceQuery) {
// crates/paladin-storage/src/treasury/postgres.rs:105
-fn push_balance_scope(builder: &mut QueryBuilder<'_, Postgres>, query: &BalanceQuery) {
+fn push_balance_scope(builder: &mut QueryBuilder<Postgres>, query: &BalanceQuery) {
// crates/paladin-storage/src/run/postgres.rs:1463 and :1485 (#[cfg(test)], postgres feature)
-let sql = list_query(&scoped, 3).sql().to_string();
+let sql = list_query(&scoped, 3).sql().as_str().to_string();     // `SqlStr` has no Display
```
`QueryBuilder<'_, DB>` loses its lifetime parameter in 0.9 (`error[E0107]: struct takes 0 lifetime arguments`). The other `QueryBuilder<Sqlite>` / `<Postgres>` sites CONTEXT lists (`webhook/sqlite.rs:309,352`, `webhook/postgres.rs:292,336`, `waypoint/sqlite.rs:492`, `run_schedule`, `assistant`, `treasury` bodies) already omit the lifetime and compile unchanged. Manifest-side compile edits: `Cargo.toml:44` (feature rename `runtime-tokio-rustls` -> `runtime-tokio` + `tls-rustls-ring-webpki`; `runtime-tokio-rustls` is deleted in 0.9), `crates/paladin-storage/Cargo.toml:20` (`sqlx/sqlite` removal), and the stale comment at `:24` ("already-pinned `sqlx 0.8`").

### Concurrency contract (D-02) — shape that is measured to pass on the chosen feature set
```rust
// file-backed WAL, default busy_timeout (5 s), pool of 10, N = 32 tasks x 100 single-statement inserts
let opts = SqliteConnectOptions::from_str(&url)?.create_if_missing(true).journal_mode(SqliteJournalMode::Wal);
let pool = SqlitePoolOptions::new().max_connections(10).connect_with(opts).await?;
// every task: sqlx::query("INSERT INTO t(task,n) VALUES (?1,?2)").bind(..).bind(..).execute(&pool)  // or pool.begin_with("BEGIN IMMEDIATE")
// assert ok == 3200 and COUNT(*) == 3200 and no error text containing "database is locked"
```
Plus the shared-cache half: a `sqlite::memory:` store built through its real constructor, 10 concurrent writers, which is what `assistant/contract_tests.rs::concurrent_append_admits_exactly_one_per_version` already is. The plan should keep that test (it is the live regression guard for Pitfall 1) and add the file-backed one beside it.

### Negative run (D-05), copy-paste evidence
```bash
# (a) floor present: refuses the downgrade at resolution
cargo update -p libsqlite3-sys --precise 0.30.1
# error: failed to select a version for the requirement `libsqlite3-sys = ">=0.39.0"`
# candidate versions found which didn't match: 0.30.1 ... required by package `paladin-storage v0.11.1`
# (b) floor removed from both manifests, lock held at 0.30.1 (sqlx 0.9.1 accepts it): resolution is silent, the ban is red
cargo deny --locked check bans
# error[banned]: crate 'libsqlite3-sys = 0.30.1' is explicitly banned   ... bans FAILED   (exit 2)
# (c) same manifests with the floor, lock at 0.40.0
cargo deny check bans   # bans ok
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| `sqlx` feature `runtime-tokio-rustls` | `runtime-tokio` + `tls-rustls-ring-webpki` (`tls-rustls` and `tls-rustls-ring` remain as aliases) | sqlx 0.9.0 (2026-05-06) | Combined runtime+TLS features deleted |
| `libsqlite3-sys` pinned `^0.30.1`, unlock-notify always on | range `>=0.30.1, <0.41.0`; `sqlite-unlock-notify`, `sqlite-deserialize`, `sqlite-load-extension` opt-in | sqlx 0.9.0 (#3928) | Floor must be declared by the consumer; lock-wait is a feature |
| `query*()` accepts any `Into<Cow<str>>` | accepts `impl SqlSafeStr` (`&'static str` or `AssertSqlSafe`) | sqlx 0.9.0 (#3723) | No-op here: every call site is a literal; five edits come from `QueryBuilder` and `SqlStr` instead |
| `rsa` always compiled for `sqlx-mysql` | `rsa` only under `mysql-rsa`; non-TLS RSA auth errors at runtime without it | sqlx 0.9.0 (#4142) | `rsa 0.9.10` and its dependent tail (about fifteen packages) leave `Cargo.lock` |
| `.sql` files with bad names silently skipped | error by default (`UnrecognizedSqlFiles::Error`) | sqlx 0.9.1 (#4367) | No shipped file trips it |
| Upstream repo `launchbadge/sqlx` | `transact-rs/sqlx` | after 0.9.0 | Update any link in docs |

**Deprecated/outdated:**
- The sqlx 0.9.0 changelog says `cargo install --locked sqlx-cli` no longer works because `Cargo.lock` left Git. Measured false for the published crate: `sqlx-cli-0.9.1.crate` contains a `Cargo.lock` and `cargo install --locked --version 0.9.1 sqlx-cli --no-default-features --features sqlite,mysql,rustls` succeeded here.
- The existing devcontainer line `--features sqlite,mysql` builds the CLI with no TLS feature at all; add `rustls` (measured) so the CLI can reach a TLS MySQL server.

## Verdicts for the items CONTEXT hands to research

### 1. SQLite feature set (D-01, D-03)
| Item | Verdict | Provenance |
|---|---|---|
| `sqlx` 0.9.1 features | `sqlite` = `["sqlite-bundled","sqlite-deserialize","sqlite-load-extension","sqlite-unlock-notify"]`; `sqlite-bundled` = `["_sqlite","sqlx-sqlite/bundled","sqlx-macros?/sqlite"]`; `sqlite-unbundled`; `sqlite-preupdate-hook`; `sqlite-deserialize`; `sqlite-load-extension`; `sqlite-unlock-notify` | VERIFIED: `sqlx-0.9.1/Cargo.toml.orig` |
| `sqlx-sqlite` 0.9.1 features | `bundled`, `unbundled`, `deserialize`, `load-extension`, `unlock-notify` (`= ["libsqlite3-sys/unlock_notify"]`), `preupdate-hook`, `regexp`, `any`, `json`, `migrate`, `offline`, `chrono`, `time`, `uuid`, `sqlx-toml` | VERIFIED: `sqlx-sqlite-0.9.1/Cargo.toml.orig` |
| 0.8.6 unlock-notify | Always on: `[dependencies.libsqlite3-sys] features = ["pkg-config","vcpkg","unlock_notify"]`, and `unlock_notify::wait` called unconditionally (resolves ARCHITECTURE's UNVERIFIED flag) | VERIFIED: `sqlx-sqlite-0.8.6/Cargo.toml.orig:58-65`, `src/connection/handle.rs:80` |
| What unlock-notify does | Only reacts to `SQLITE_LOCKED_SHAREDCACHE`; no effect on WAL file `SQLITE_BUSY` (that is `busy_timeout`) | VERIFIED: `sqlx-sqlite-0.9.1/src/statement/handle.rs:435`, `connection/handle.rs:128` |
| Does Paladin use shared cache? | Yes, implicitly: `sqlite::memory:` -> shared cache (`options/parse.rs:20-24`). No code or doc sets `shared_cache`/`cache=shared` explicitly | VERIFIED: source + grep |
| Lowest-surface default | `sqlite-bundled` alone FAILS the existing assistant concurrency contract (6/6). The D-01 fallback is not the umbrella: it is `sqlite-bundled` + `sqlite-unlock-notify` (6/6 pass, 531 storage + 150 memory lib tests pass) | VERIFIED: ran |
| Root line (chosen) | `sqlx = { version = "0.9", default-features = false, features = ["runtime-tokio", "tls-rustls-ring-webpki", "sqlite-bundled", "sqlite-unlock-notify", "chrono", "uuid", "json", "migrate", "macros"] }` | VERIFIED: compiled |
| Root line (umbrella fallback, not needed) | same with `"sqlite"` in place of `"sqlite-bundled", "sqlite-unlock-notify"` | derived from the feature table |

### 2. Concurrent-writer contract (D-02) — current pool configuration
| Store | Journal | busy_timeout | max_connections | Opened |
|---|---|---|---|---|
| `SqliteWaypointStore::new`, `SqliteRunTraceStore::new` | default (DELETE) | sqlx default 5 s | 1 | `from_str(url).create_if_missing(true)` |
| `SqliteRunRepository`, `SqliteAssistantRepository`, `SqliteRunScheduleRepository`, `SqliteWebhookDeliveryRepository`, `SqliteTreasuryLedger` `::new` | default (DELETE) | 5 s | sqlx default 10 | same |
| their test-only `new_shared_file` / inline WAL constructors | WAL | 5 s | 10 | file in a tempdir |
| `SqliteGarrison::connect`, `SqliteVault::new` | WAL | 30 s | 5 | `sqlite://{path}`, `create_if_missing(true)` |
| `SqliteWorkflowRepository` | default | 5 s | 10 | `SqlitePoolOptions::new().max_connections(10)` |
Recommended N: 32 tasks x 100 writes through one pool of 10, 5 s busy timeout, WAL file in a `tempfile::tempdir()`; autocommit or `BEGIN IMMEDIATE` writes (Pitfall 2). Provisional measurement (scratch, debug build): 0.8.6 autocommit 3200/3200 in 5.6 s, 0.9.1 `sqlite-bundled` 3200/3200 in 3.6 s; `BEGIN IMMEDIATE` 3200/3200 on both. The in-repo test is the real evidence.

### 3. The floor (D-04, D-05, D-06)
- **Can the lock regress?** Yes. `sqlx-sqlite` 0.9.1 declares `libsqlite3-sys = ">=0.30.1, <0.41.0"`, so a lock at 0.30.1 satisfies it (measured: after only the sqlx bump the lock stays on 0.30.1 and RUSTSEC-2026-0459 stays open). Cargo never raises an already-satisfied locked version by itself.
- **Manifest form:** workspace-level `libsqlite3-sys = { version = ">=0.39.0", default-features = false }`, referenced `{ workspace = true, optional = true }` and attached to the sqlx-activating features (see Standard Stack). No upper bound: sqlx-sqlite's own `<0.41.0` already caps it, and adding a cap here would block a later sqlx patch that widens it. `default-features = false` adds no feature (Pitfall 8).
- **Does adding it re-resolve the lock by itself?** Yes: `Locking 1 package ... Updating libsqlite3-sys v0.30.1 -> v0.40.0`. `cargo update -p libsqlite3-sys` is unnecessary.
- **Gates that might object:** none. No `unused_crate_dependencies`, `cargo-machete`, `cargo-udeps` or `cargo-shear` anywhere (grep of manifests, CI, Makefile, scripts); no `[workspace.lints]`; cargo-deny `bans.workspace-dependencies` is not configured and `cargo deny check bans` printed "bans ok" with the dependency declared in two crates and at the workspace level.
- **`cargo-deny` 0.22.3 syntax (proven):** `{ crate = "libsqlite3-sys:<0.39.0", reason = "..." }` (package spec `name:<req>`; `name@x.y.z` is exact only). Red on a 0.30.1 lock: `error[banned]: crate 'libsqlite3-sys = 0.30.1' is explicitly banned ... bans FAILED`, exit 2. Green at 0.40.0.
- **D-05 negative run, exactly (all measured):** (a) floor present, `cargo update -p libsqlite3-sys --precise 0.30.1` fails at resolution; (b) floor removed + lock at 0.30.1 resolves silently and `cargo deny --locked check bans` is red; (c) floor removed with the lock untouched: green under `cargo deny`, red only under `--locked` because the lock is stale (`cannot update the lock file ... because --locked was passed`); without `--locked` cargo silently rewrites it and keeps 0.40.0. Success criterion 2's "a manifest floor whose removal turns a check red" therefore holds literally only via (b) (drop the floor AND let the lock regress) or (c) under `--locked`. If the owner wants floor removal alone to be red, a small manifest guard is needed (e.g. a `cargo metadata --no-deps` assertion in a script); that is beyond D-05 ("no permanent self-test fixture") and is raised as Open Question 2.
- **D-06 premise:** see Pitfall 6 / Open Question 1.

### 4. In-place 0.8 -> 0.9 upgrade (D-07, D-08, D-09) — measured
| Question | Verdict |
|---|---|
| Table schema | `CREATE TABLE IF NOT EXISTS _sqlx_migrations (version BIGINT PRIMARY KEY, description TEXT, installed_on, success, checksum BLOB, execution_time)` identical text in 0.8.6 and 0.9.1 (`sqlx-sqlite/src/migrate.rs` diff shows only table-name parameterisation) |
| Checksum | SHA-384 over the file text in both (`Sha384::digest(sql)`); 0.9 adds `checksum_with(ignored_chars)` but the default set is empty. Measured: the 16 history rows written by 0.8.6 compare equal under 0.9.1 and no row is rewritten (`execution_time` preserved) |
| #4367 filename rule | `.sql` file whose name does not split into `<int>_<name>.sql` is `ResolveError` by default (`source.rs:222-246`). All 13 storage-sqlite and 3 memory files conform; non-`.sql` files stay ignored. `009` is Postgres-only and is irrelevant here |
| `009` gap | No contiguity check exists in 0.9.1 `run_direct` (applied versions are matched by number; the only set check is `VersionMissing` for an applied version absent from the source, unchanged from 0.8.6). Measured: 0.9.1 opens a 0.8.6 DB with versions `1-8,10-14` and applies nothing |
| `no_tx` marker | `sql.starts_with("-- no-transaction")` exists in 0.8.6 `source.rs:127` too; 0.8.6's SQLite `apply` ignored it (always a transaction), 0.9.1 honours it. grep: none of the 16 shipped files contains `no-transaction` (nor any `PRAGMA`) |
| Compile-time validation | `migrate!` in 0.9.1 reads `sqlx.toml` only with feature `sqlx-toml` (off); both directories compile (`cargo check --all-features` clean). No new validation fails |
| Edited-migration detection | Unchanged: appending one line to a copy of `003_...sql` and running 0.9.1 gives `VersionMismatch(3)` (measured red) — this is the negative run for the SEC-12 test |
| Migrator options 0.9 offers (none needed) | `Migrator::set_ignore_missing(bool)` / `set_locking(bool)` (now `-> &mut Self`), `dangerous_set_table_name`, `create_schema` (SQLite: errors), `run_to(target, db)`, `skip(db, target)`, `ResolveWith(path, ResolveConfig)` with `ignore_char(s)` (changes checksums, hazardous) and `unrecognized_sql_files(Error\|Warn\|Ignore)`; and `sqlx.toml` keys for the same (feature `sqlx-toml`). D-09's escalation path is not triggered |
| sqlx-cli | `sqlx migrate info --source <dir>` (CLI 0.9.1) lists all 13 versions as `installed` on a 0.8.6 DB and `migrate run` is a no-op |
| Real constructors | Scratch run on the unmodified workspace code under 0.9.1: seven storage stores + `SqliteGarrison` + `SqliteVault` opened 0.8.6-written files, history equal before and after |
| Binary fixtures: repo rules | `.gitignore` has no `*.db` or `-wal`/`-shm` rule (checked with `git check-ignore`); there is no `.gitattributes` (add `*.db binary`); `check-added-large-files --maxkb=1024` (fixtures are 94-168 KB); `end-of-file-fixer`/`trailing-whitespace` skip binary files (assumed, `pre-commit` not installed here); `check-key-shapes.sh` (GATE-08) skips non-UTF-8 files but seed text must still avoid key shapes (`sk-`, `AKIA...`); `gitleaks` could not be run here |
| Do fixtures ship in the crate? | Yes by default: neither `paladin-storage` nor `paladin-memory` has `include`/`exclude`, so `tests/fixtures/**` is packaged (only the facade has an `include` list, Cargo.toml:74). Size is small; add `exclude = ["tests/fixtures/"]` to each crate if the owner does not want 0.26 MB published |
| Generator | Must run on the 0.8.6 tree (before the bump commit). Keep it out of the repo (a scratch `main.rs` over the shipped migration directories is enough; the one used here produced storage 13 rows / memory 3 rows). Record commit, sqlx 0.8.6, journal mode and sha256 in the fixtures README |

### 5. Toolchain sites (D-10, D-11)

**GATE-09 findings against `rust-version = "1.94"` (measured by running `scripts/check-version-strings.sh`; 22 lines):**
| File:line | Edit |
|---|---|
| `.github/workflows/ci.yml:373,376,381,382,387` | `name: MSRV (Rust 1.94)`, `RUSTUP_TOOLCHAIN: "1.94"`, step name `Install Rust 1.94 toolchain`, `uses: dtolnay/rust-toolchain@1.94` (ref exists, HTTP 200), cache key `msrv-1.94` |
| `Dockerfile:10`, `Dockerfile.chef:10`, `Dockerfile.server:19` | `FROM rust:1.93-slim-bookworm` -> `rust:1.97.1-slim-bookworm` (tag exists on Docker Hub, pushed 2026-08-11; `1.94-slim-bookworm` also exists). GATE-09 reports `MSRV_BELOW_FLOOR` (floor rule), so equality is not required |
| `README.md:8` (badge `rust-1.88%2B`), `:101` (`Rust ≥ 1.88`) | 1.94 |
| `docs/src/api-reference/stable-api.md:142` and **`:458`** | 1.94 (`:458` is NOT in the ADR list) |
| **`docs/src/appendix/battalion-benchmarks.md:11`** | `Rust Version: 1.88+` (NOT in the ADR list) |
| `docs/src/appendix/contributing-legacy.md:30`, `minio-file-repository-setup.md:29`, `redis-queue-adapter-setup.md:11` | 1.94 |
| `docs/src/architecture/overview.md:272`, `contributing/development-setup.md:28`, `deployment/cicd.md:64` | 1.94 (`cicd.md:64` also holds the check name `MSRV (Rust 1.88)`; it says "Advisory", i.e. not a required check) |
| `docs/src/getting-started/installation.md:12` (**table row, not in ADR**), `:17`, `:19` (**not in ADR**) | 1.94; the sentence "Why Rust >= 1.88? Paladin uses edition 2024 features" is also factually stale (the floor is now set by `sqlx` 0.9) |
| `examples/README.md:40` | 1.94 |

**Not gated, still must move for coherence:** `Cargo.toml:14-17` comment block (rewrite: the floor is now `sqlx` 0.9's `rust-version = 1.94.0`) and `:18`; `Cargo.toml:52` ("MSRV-verified at 1.88" for `chrono-tz`); `.github/workflows/ci.yml:355-370` rationale comment; `MIGRATION.md` §12.3 first-bullet text "MSRV is unchanged at 1.88" (now false; rewrite); `crates/paladin-llm/Cargo.toml:61` ("MSRV 1.88", belongs to the PR #68 pins, Phase 68 — leave).
**Must not move:** `Cargo.toml:27` `async-trait = "0.1.88"`, sample `rustc 1.88.0 (...)` output in `docs/src/appendix/cli-setup-check.md` and `cli-usage.md`, fixtures in `tests/scripts/` (self-contained), historical `MIGRATION.md` §9 and per-crate `CHANGELOG.md` entries, `docs/src/api-reference/migration-guide.md` (script EXEMPT).
**ADR items that do not match HEAD:** `docs/src/appendix/branch-protection.md` has no MSRV string and `.github/rulesets/*.json` list no `MSRV` context, so renaming the job breaks no required check. `.devcontainer/CI-CD.md`, `REBUILD_INSTRUCTIONS.md`, `SETUP_COMPLETE.md` mention `rust:1.93-slim-bullseye` as stale examples; not scanned by GATE-09 and not build inputs.
**Proof status:** `cargo +1.94.0 check --workspace --all-features --all-targets` is clean on the planned tree (rustc 1.94.0 installed with `rustup toolchain install 1.94.0 --profile minimal`, 3 min). No locked package declares a `rust-version` above 1.94 (591 packages inspected). Docker image builds were NOT run (no daemon): the CI docker jobs are the evidence; the toolchain change is a base-image tag only.

### 6. MySQL without `mysql-rsa` (D-12) — measured
Server: MySQL 8.0.46 (Ubuntu 24.04 apt build, same 8.0 series as the repo's `.devcontainer/docker-compose.yml:118` `mysql:8.0`), TLS auto-enabled, accounts created `WITH caching_sha2_password`, `sha256_password`, `mysql_native_password`. Client: `sqlx` 0.9.1 `mysql` + `tls-rustls-ring-webpki`, no `mysql-rsa`. Cache flushed with `FLUSH PRIVILEGES` before each full-authentication attempt.
| Attempt | Result |
|---|---|
| `caching_sha2`, `ssl-mode=required` (cache cold) | OK, `TLS_AES_256_GCM_SHA384` |
| `caching_sha2`, `verify_ca` with server `ca.pem` (cold) | OK (rustls + ring + webpki verified the CA) |
| `caching_sha2`, default `preferred` (cold) | OK, negotiates TLS |
| `caching_sha2`, `disabled` (cold, full-auth path) | ERR `error with configuration: RSA auth backend disabled; enable feature `mysql-rsa` (or `rsa` if using sqlx-mysql directly) or use TLS.` |
| **Validity trap:** `caching_sha2`, `disabled` right after a successful login (cache warm) | OK via fast-auth, no RSA — would wrongly read as "works without TLS" |
| `sha256_password`, `required` / `disabled` | OK / same RSA-backend error |
| `mysql_native_password`, `disabled` / `required` | OK / OK (no RSA path) |
| Same `caching_sha2` cold + `disabled` with a `mysql-rsa` build | OK (control: the error is caused by the feature being off) |
| Server started `--skip-ssl`, client `preferred` (no `mysql-rsa`) | same RSA error; client `required` -> `error occurred while attempting to establish a TLS connection: server does not support TLS` |
Default sqlx `ssl-mode` is `Preferred` (`sqlx-mysql-0.9.1/src/options/mod.rs:118`), so a deployment with a TLS-capable server and no explicit `ssl-mode` keeps working. Docs wording: with `mysql-rsa` off, an account on `caching_sha2_password` or `sha256_password` needs a TLS connection (`ssl-mode=required` or stronger) unless the server already holds a cached credential; otherwise the connection fails with the error above. Unmeasured: the `mysql:8.0` container image itself, MySQL 9.x, MariaDB, `sha256_password` removal in later majors (do not claim). `mysqld` (8.0.46 core) was installed with apt in this sandbox and stopped; no repository file changed.

### 7. Compile-fix list and lock delta
**Complete edit list** (workspace `--all-features --all-targets` on 1.97.1 and 1.94.0, plus `cargo check` of `-p paladin-storage` default, `--no-default-features`, `--no-default-features --features mysql|postgres`, `-p paladin-memory` default and `--no-default-features`, and default `--workspace`): the five Rust edits above, `Cargo.toml:44`, `Cargo.toml:18`, `crates/paladin-storage/Cargo.toml:20` (+ comment `:24`, + floor dependency near `:66`), `crates/paladin-memory/Cargo.toml:20` (+ floor near `:44`). No test, example, bench or doc-test edit beyond the two in `run/postgres.rs`. `doctest = false` for both crates. clippy `-D warnings` and `RUSTDOCFLAGS=-D warnings cargo doc` clean. Zero `query!`-family macros and no `sqlx.toml` or `.sqlx/` directory in the tree.
**Lock delta (measured; manifest edits only, no `cargo update`):** `sqlx`, `sqlx-core`, `sqlx-macros`, `sqlx-macros-core`, `sqlx-mysql`, `sqlx-postgres`, `sqlx-sqlite` 0.8.6 -> 0.9.1; `libsqlite3-sys` 0.30.1 -> 0.40.0; `flume` 0.11.1 -> 0.12.0; `hkdf` 0.12.4 -> 0.13.0; `sha1` 0.10.6 -> 0.11.0; `whoami` 1.6.1 -> 2.1.3; `etcetera` +0.11.0 (0.10.0 stays); `hmac` +0.13.0 and `md-5` +0.11.0 (old versions stay); added `cmov` 0.5.4, `ctutils` 0.4.9, `objc2-core-foundation` 0.3.2, `objc2-system-configuration` 0.3.2; removed `rsa` 0.9.10, `num-bigint-dig`, `num-iter`, `libm` 0.2.16, `pkcs1`, `pkcs8`, `spki`, `der` 0.7.10, `signature`, `pem-rfc7468`, `plain`, `wasite`, `const-oid` 0.9.6, `hashlink` 0.10.0, `redox_syscall` 0.8.0, `webpki-roots` 0.26.11 and the Windows 0.48 target crates. `rustix`, `event-listener`, `scc`/`serial_test`, `pin-project-lite` do not appear in the delta, so the minimal re-resolve keeps Phase 64 out. Cargo's MSRV-aware resolver ("Locking N packages to latest Rust 1.94 compatible versions") only affects newly added packages.
**`rsa`:** leaves `Cargo.lock` entirely (the lock is feature-independent), so the RUSTSEC-2023-0071 row is deleted. `cargo audit` and `cargo deny check` pass with both rows gone (below).
**Keeping Phase 64 out:** do not run `cargo update` without `-p`; make the manifest edits and let cargo's minimal re-resolve write the lock, then `git diff --stat Cargo.lock` must show no `rustix`/`event-listener`/`serial_test`/`scc`.

### 8. Register and `make security`
**Rows to delete (HEAD):** `SECURITY-EXCEPTIONS.md` lines 112-126 (`RUSTSEC-2023-0071`, `id` at 113) and 247-261 (`RUSTSEC-2026-0459`, `id` at 248); `deny.toml:118` and `:127`; `.cargo/audit.toml:61` and `:70`, and their comment blocks at `:12-15` and `:52-54` (the surrounding blank `#` lines tidy up). Prose to update in `SECURITY-EXCEPTIONS.md`: line 16 ("exactly the twelve ... rows"), line 27 area (counts of fields stay), the heading at line 48 ("twenty-one live suppressions") and line 50 ("Twelve vulnerability-class ... nine unmaintained-class"), and a new dated "Rows retired ... Phase 63" note in the existing italic-note style (after the Phase 60 note). After deletion: 19 register rows, 19 `deny.toml` entries, 10 `.cargo/audit.toml` entries. Also `docs/src/appendix/security-scanning.md:83-84` lists `RUSTSEC-2023-0071` as a current exception; update.
**GATE-06 mechanics:** clause 3 (crate liveness) fails the `rsa` row once the crate is out of `Cargo.lock`; clause 4 fails the `libsqlite3-sys` row once every locked version (0.40.0) is inside `patched`/`unaffected` (measured: `CLAUSE4_PATCHED: row RUSTSEC-2026-0459 ... locked ['0.40.0'] is inside patched/unaffected ['>= 0.39.0', '< 0.6.0']; delete the row in the commit that moves the lock`). Prose counts are never read. After deletion (measured): `✅ 19 register row(s) checked against 19 deny.toml and 10 .cargo/audit.toml ignore entries; all clauses satisfied`.
**`make security` today (HEAD):** `cargo audit` exit 0 with 12 allowed warnings (`chrono`, `chrono-tz`, `dotenv`, `fxhash`, `number_prefix`, `paste`, `rustls-pemfile`, `unsafe-libyaml` unmaintained; `event-listener` RUSTSEC-2026-0221, `rustix` RUSTSEC-2026-0486, `scc` RUSTSEC-2026-0205 unsound; `pin-project-lite` yanked) and `cargo deny check` exit 0 (duplicate/wildcard/advisory-not-detected warnings only). **After this phase (measured on the scratch tree with rows deleted, ban added):** `cargo audit` exit 0 with the same 12 warnings, `cargo deny check`: `advisories ok, bans ok, licenses ok, sources ok`, exit 0. So "make security passing" at the end of Phase 63 means exit 0 for both tools with the two rows gone and no new row added; the 12 informational warnings are the Phase 64 close-out surface and are not failures. The todo's "interim exception" language does not apply: nothing new needs an exception.

### 9. Consumer docs and API surface
- **MIGRATION.md** (about 540 KB; do not read whole). Part 12 starts at line 7; §12.1 line 11 (last ID `M-B-59`, so the MySQL TLS behaviour is `M-B-60`), §12.2 line 23 (table header `Crate | Type / Trait | Change | Mitigation | Deliberate-breaking? | Req`; only `Y` rows are compared with `.cargo/semver-checks-allowlist.toml` by `scripts/check-migration-allowlist.sh`; the heading order and header row are checked), §12.3 line 47 (bullets), §12.4 line 55 (bullets), §12.5 line 60, §12.8 checklist line 72 (numbered). Add: §12.2 rows for `paladin-storage` `SqliteStore::from_pool(SqlitePool)` (`sqlite_content_repository.rs:61`) and `MySqlContentRepository::from_pool(MySqlPool)` (`mysql_content_repository.rs:65`), deliberate-breaking `N` with the reason "dependency major in a public signature; invisible to cargo-semver-checks because the module is behind a feature that is off under `--default-features`" (same wording style as the existing `SqliteStore` row); consider one row for the `Backend { source }` errors that box `sqlx::Error` (a consumer downcasting to `sqlx::Error` sees 0.9's type). §12.3: replace the "MSRV is unchanged at 1.88" bullet; add MSRV 1.94 (consumer on 1.88-1.93 must upgrade), sqlx 0.9 feature rename and the lock delta, the `libsqlite3-sys >=0.39.0` floor (a consumer whose graph pins `libsqlite3-sys` below 0.39, e.g. through an old `rusqlite`, now fails to resolve because the crate has `links = "sqlite3"`), `rsa` and its tail leave the lock, `sqlx-cli` re-pin. §12.4: 0.8.6 databases open unchanged, no schema change, history table identical. §12.1: `M-B-60` MySQL TLS requirement with the exact error text. §12.8: checklist items.
- **CHANGELOG.md:** `## [Unreleased]` has `### Added / Changed / Removed` (Keep a Changelog, one bullet per item with a MIGRATION cross-reference and requirement ID in parentheses). Add `### Changed` bullets (MSRV 1.94; sqlx 0.9; `libsqlite3-sys` floor; `mysql-rsa` off) and update `crates/paladin-storage/CHANGELOG.md` and `crates/paladin-memory/CHANGELOG.md` (`## [Unreleased]`; `check-changelogs.sh` only asserts the files exist).
- **`docs/src/api-reference/stable-api.md`:** `:142` and `:458` (the latter says "MSRV increases require a minor version bump", satisfied by 0.12.0).
- **API surface / semver:** `.project/current-exports.txt` and `api_surface_current.txt` contain no `sqlx` or `from_pool` item (grep; only `pub use ... SqliteGarrison` re-export lines), so `make api-surface` is expected unchanged and `cargo-semver-checks` cannot see a dependency major. `make api-surface` and `cargo semver-checks` were NOT run here (rustdoc-JSON of the facade; ~GBs of disk). Plan should run `make api-surface` as the CLAUDE.md pre-commit step and treat any diff as a surprise.
- **Docs that mention sqlx behaviour to refresh:** `docs/src/api-reference/crate-map.md:153` (`sqlx/sqlite` feature wording), `docs/src/user-guides/tool-integration.md:654` (a `rust,ignore` snippet runs `sqlx::query(query)` on a runtime `&str`, which no longer compiles on 0.9 and also teaches model-supplied SQL; wrap or remove).

## Architecture note: other SQLite stores
`SqliteStore` (`sqlite_content_repository.rs`, inline `CREATE TABLE IF NOT EXISTS`), `SqliteWorkflowRepository` and `SqliteUserRepository` (inline DDL plus `ALTER TABLE users ADD COLUMN role` guarded in code) do not use `_sqlx_migrations`, so they are not "migrators" under D-08 and nothing in 0.9 changes how they open. Whether to add a 0.8-era smoke case for them is Open Question 4.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| rustc / cargo | all builds | ✓ | 1.97.1 (pinned) | — |
| rustc 1.94.0 | MSRV proof | ✓ (installed this session, `--profile minimal`) | 1.94.0 | CI `msrv` job |
| `cargo-deny` | ban proof, `make deny` | ✓ | 0.22.3 | — |
| `cargo-audit` + advisory DB | `make audit` | ✓ | 0.23.0 | — |
| `sqlx-cli` (built in scratch) | D-11 proof | ✓ built here | 0.9.1 | — |
| MySQL server | D-12 | ✓ apt `mysql-server-core-8.0` 8.0.46 (installed here) | 8.0.46 | `docker-compose.yml` `mysql:8.0` in CI |
| Docker daemon | image builds, Postgres docker tests | ✗ (client only) | — | CI `docker` jobs; Postgres tests compiled but not executed |
| Python 3 with `sqlite3` (3.53.1) | independent fixture inspection | ✓ | 3.13 | — |
| `gitleaks`, `pre-commit` | binary-fixture rule check | ✗ | — | Assumed behaviour; run `pre-commit run --all-files` at execution |
| `sqlite3` CLI | — | ✗ | — | Python `sqlite3` |

**Missing dependencies with no fallback:** none.
**Missing with fallback:** Docker daemon (use CI), `pre-commit`/`gitleaks` (run at execution).

## Validation Architecture

> `workflow.nyquist_validation` is `true`.

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust libtest via `cargo test` (tokio `#[tokio::test]`), plus bash/python shell guards under `tests/scripts/*_test.sh` |
| Config file | none per-crate; coverage floor 82% workspace lines (`cargo llvm-cov --fail-under-lines`, ADR-0006) |
| Quick run command | `cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade && cargo test -p paladin-memory --features sqlite --test sqlx_08_upgrade` |
| Full suite command | `cargo test -p paladin-storage --features sqlite --lib` (531 tests, ~4 s after compile) and `cargo test -p paladin-memory --features sqlite --lib` (150), then CLAUDE.md's `cargo test`, `cargo fmt --check`, `cargo clippy -- -D warnings`, `make api-surface`, `make security` |

### Phase Requirements -> Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| SEC-10 | Every MSRV literal is 1.94; a reverted literal fails | script | `./scripts/check-version-strings.sh` (exit 0) and `bash tests/scripts/check-version-strings_test.sh` | ✅ both |
| SEC-10 | Workspace compiles at the floor | CI-equivalent | `RUSTUP_TOOLCHAIN=1.94.0 cargo check --workspace --all-features --all-targets` | ✅ (CI `msrv` job after rename) |
| SEC-10 | Negative: revert one literal, script red | manual negative run | edit `README.md:8` back to `1.88` in a scratch tree -> `MSRV_MISMATCH: README.md:8` | ✅ script |
| SEC-10 | Docker images build | CI | CI `docker` jobs; locally `docker build -f Dockerfile .` (not run here) | ❌ not measured |
| SEC-11 | `sqlx` 0.9.x, features exact | command | `cargo tree -e features -i sqlx` shows `runtime-tokio`, `tls-rustls-ring-webpki`, `sqlite-bundled`, `sqlite-unlock-notify`, no `mysql-rsa` | ✅ |
| SEC-11 | `libsqlite3-sys` >= 0.39.0 and `rsa` gone | command | `cargo tree -i libsqlite3-sys` (0.40.0); `cargo tree -i rsa` -> `package ID specification 'rsa' did not match any packages` | ✅ |
| SEC-11 | Ban turns red if the lock regresses | command | `cargo deny check bans` green; scratch negative run (b) red, exit 2 | ✅ (ban added in the phase) |
| SEC-11 | Register rows deleted, guard and scanners green | command | `./scripts/check-advisory-register.sh` (19/19/10), `bash tests/scripts/check-advisory-register_test.sh` (27/27 after re-pointing), `make security` | ✅ (test needs re-pointing, Pitfall 4) |
| SEC-11 | In-memory shared-cache pool still waits on locks | unit | `cargo test -p paladin-storage --features sqlite --lib assistant::sqlite::tests::concurrent_append_admits_exactly_one_per_version` | ✅ existing |
| SEC-11 / D-02 | File-backed WAL concurrent writers all commit | new unit | `cargo test -p paladin-storage --features sqlite --lib concurrent_writers_wal_file` (name for the new test) | ❌ Wave 0 |
| SEC-12 | 7 storage constructors open a 0.8.6 file; history equal; seeded rows readable | integration | `cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade` | ❌ Wave 0 |
| SEC-12 | `SqliteGarrison::connect` and `SqliteVault::new` open a 0.8.6 file | integration | `cargo test -p paladin-memory --features sqlite --test sqlx_08_upgrade` | ❌ Wave 0 |
| SEC-12 | Negative: a changed shipped migration is detected | scratch run | append a line to a copy of `003_...sql` -> `VersionMismatch(3)` (measured) | ✅ |
| D-08 | Postgres docker-gated tests green on 0.9 | docker-gated | existing `#[ignore]` Postgres suites in CI | ❌ not run here (compiled only) |

### Sampling Rate
- **Per task commit:** the quick run command plus `cargo check -p paladin-storage -p paladin-memory --all-targets --all-features`.
- **Per wave merge:** storage and memory `--lib` suites, `./scripts/check-version-strings.sh`, `./scripts/check-advisory-register.sh`, `cargo deny check bans`.
- **Phase gate:** `cargo check --workspace --all-features --all-targets` on 1.94.0 and 1.97.1, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps`, `make security`, `make api-surface`, all `tests/scripts/*_test.sh`.

### Wave 0 Gaps
- [ ] `crates/paladin-storage/tests/sqlx_08_upgrade.rs`, `crates/paladin-memory/tests/sqlx_08_upgrade.rs` — SEC-12
- [ ] `tests/fixtures/sqlx-0.8.6/*.db` + README in each crate — must be generated on the 0.8.6 tree before the bump commit (Pitfall 3)
- [ ] A file-backed WAL concurrent-writer test (D-02) next to the existing in-memory one
- [ ] `.gitattributes` (`*.db binary`) and `.gitignore` lines for `*.db-wal`, `*.db-shm`
- [ ] Re-point `tests/scripts/check-advisory-register_test.sh` cases `prerelease-release` and `prerelease` (Pitfall 4)
- [ ] Framework install: none

## Security Domain

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | yes (MySQL account auth) | `caching_sha2_password`/`sha256_password` over TLS; no RSA path (`mysql-rsa` off) |
| V3 Session Management | no | — |
| V4 Access Control | no | — |
| V5 Input Validation | yes | `sqlx` 0.9 `SqlSafeStr`: only `&'static str` or `AssertSqlSafe`; bind parameters for all values; never `AssertSqlSafe(format!(..))` |
| V6 Cryptography | yes | `rustls` + `ring` + webpki roots via `tls-rustls-ring-webpki`; no `aws-lc-rs`; never hand-rolled |
| V9 Communications | yes | MySQL `ssl-mode=required` or stronger for password plugins; sqlx default `Preferred` |
| V14 Configuration / dependencies | yes | `cargo audit`, `cargo deny` (+ ban), GATE-06 register, pinned `sqlx-cli` |

### Known Threat Patterns for this stack

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Crafted SQLite db + `-wal` pair returns uninitialised memory (RUSTSEC-2026-0459, local) | Information disclosure | `libsqlite3-sys >= 0.39.0` (SQLite 3.54.x), floor + ban; Paladin only opens operator-configured paths |
| Plaintext MySQL password exposure after dropping RSA | Information disclosure | TLS required for `caching_sha2_password`/`sha256_password`; sqlx errors rather than downgrading |
| SQL injection through runtime-built strings | Tampering | `SqlSafeStr` compile-time speed bump; keep all call sites literal; review any `AssertSqlSafe` |
| Supply-chain regression of the SQLite library | Tampering | Direct floor + `cargo-deny` ban + `Cargo.lock` review in the atomic commit |
| Committed binary fixture carries a secret | Information disclosure | Seed benign values only; GATE-08 skips non-UTF-8 files, so rely on review, not the scanner |
| Webhook / credential-handling review (project policy) | — | Not touched by this phase; manual review of `security.instructions.md` items still applies to any new code |

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | The `mysql:8.0` container image behaves like the Ubuntu 8.0.46 build used for D-12 | Verdicts 6 | Docs wording for MIGRATION would still hold for the 8.0 series; low |
| A2 | MySQL 9.x and MariaDB behave the same way | Verdicts 6 | Do not publish a claim beyond "MySQL 8.0 (measured)"; low if worded narrowly |
| A3 | `make api-surface` is unchanged by the bump | Verdicts 9 | A diff would need `make api-surface-update` plus a CHANGELOG entry; low, run it at execution |
| A4 | The three Dockerfiles build on `rust:1.97.1-slim-bookworm` | Verdicts 5 | CI docker job red; low (tag exists, apt deps unchanged), run `docker build` or watch CI |
| A5 | pre-commit's `end-of-file-fixer`/`trailing-whitespace` and `gitleaks` leave a binary `.db` alone | Verdicts 4 | A hook rewriting the fixture would change its bytes; check with `pre-commit run --files <db>` before committing |
| A6 | Phase 64 will re-home the `check-advisory-register_test.sh` zip-row cases itself if the planner re-points them to `zip` rows | Pitfall 4 | Test red in Phase 64; prefer a self-contained injected row |

## Open Questions

1. **D-06 gating (decision needed).** The root `sqlx` line makes `sqlx-sqlite` and libsqlite3 part of every build that enables `dep:sqlx`, including `mysql`-only and `postgres`-only consumers (measured). Gating the floor behind `sqlite` alone leaves those consumers unfloored.
   - What we know: attaching `dep:libsqlite3-sys` to `sqlite`, `mysql` and `postgres` in `paladin-storage` (and `sqlite` in `paladin-memory`) resolves identically and keeps the floor wherever sqlx-sqlite is compiled.
   - What's unclear: whether the owner wants the narrative "consumers who disable `sqlite` do not pull in libsqlite3" kept (it cannot be, under D-03) or the floor attached to all three features.
   - Recommendation: attach to all three, and reword D-06's comment to "floor wherever `sqlx-sqlite` is built".
2. **Floor removal as a red check.** Success criterion 2 literally wants the floor's removal to turn a check red. Measured: only `--locked` (stale lock) or a lock regression does. 
   - Recommendation: accept D-05's negative run (b) as the evidence, and say so in the verification note; add a manifest-assertion script only if the owner wants it.
3. **D-01/D-02 outcome sign-off.** Research found the lowest passing set is `sqlite-bundled` + `sqlite-unlock-notify`. D-01 allowed falling back "to whatever 0.9 feature restores the waiting behaviour", so no owner escalation is needed, but the plan must record the outcome (comment on the root line) and keep the `sqlite::memory:` multi-connection test.
4. **Other SQLite stores.** Should `SqliteStore`, `SqliteWorkflowRepository` and `SqliteUserRepository` (inline DDL, no `_sqlx_migrations`) get a 0.8-era smoke case? They are outside D-08's literal wording. Cheap: one extra fixture-free test that opens a DB with their old DDL.
5. **Docker image builds and Postgres docker-gated tests** could not be executed here. The plan should schedule them in CI (or locally with a daemon) and not mark SEC-10's "Docker images build" verified until a run exists.
6. **ADR-0064 amendment.** Its decision-3 list names `docs/src/appendix/branch-protection.md` (no MSRV string at HEAD) and omits `stable-api.md:458`, `battalion-benchmarks.md:11`, `installation.md:12/:19`. GATE-09 (the script) is the authority; consider a one-line note in the ADR or the phase summary.
7. **Per-crate fixture packaging.** Decide whether `tests/fixtures/` ships in the published `paladin-storage` / `paladin-memory` crates (default yes, 0.26 MB) or is excluded.

## Sources

### Primary (HIGH confidence)
- Registry source trees in `~/.cargo/registry/src` read directly: `sqlx` 0.8.6 and 0.9.1 (`Cargo.toml.orig`, `CHANGELOG.md`), `sqlx-core` (migrate), `sqlx-sqlite` (features, `migrate.rs`, `options`, unlock-notify), `sqlx-macros-core` (`migrate.rs`), `sqlx-mysql`, `libsqlite3-sys` 0.30.1 and 0.40.0 (`build.rs`, features, bundled `sqlite3.h`)
- `sqlx-cli-0.9.1.crate` (downloaded from static.crates.io; `Cargo.toml`, bundled `Cargo.lock`)
- `~/.cargo/advisory-db/crates/libsqlite3-sys/RUSTSEC-2026-0459.md`, `crates/rsa/RUSTSEC-2023-0071.md`
- index.crates.io and crates.io API (versions, `rust_version`, publish dates); `gsd-tools query package-legitimacy check` (all OK)
- The repository at HEAD (`d546415`): manifests, `deny.toml`, `.cargo/audit.toml`, `SECURITY-EXCEPTIONS.md`, scripts and CI, stores and migrations
- Runs in a scratch copy of HEAD (`git archive`, outside the repo): `cargo metadata`, `cargo check`/`clippy`/`doc`/`test`, `cargo deny`, `cargo audit`, `scripts/check-version-strings.sh`, `scripts/check-advisory-register.sh`, MySQL 8.0.46 matrix, concurrency program on 0.8.6 vs 0.9.1

### Secondary (MEDIUM confidence)
- `raw.githubusercontent.com/EmbarkStudios/cargo-deny/main/docs/src/checks/cfg.md` (package-spec syntax; behaviour then confirmed by running 0.22.3)
- Docker Hub tag API (`rust:1.97.1-slim-bookworm`, `1.94-slim-bookworm`, `1.93-slim-bookworm`)

### Tertiary (LOW confidence)
- None used as a basis for a recommendation; unmeasured items are in the Assumptions Log.

## Project Constraints (from CLAUDE.md)

- TDD (red-green-refactor); coverage floor 82% workspace line coverage (`cargo llvm-cov --fail-under-lines`); public APIs need doc tests (`doctest = false` crates are exempt by their own manifest).
- Dependencies flow inward only; new test files and fixtures live in adapter crates, nothing flows into core/ports (the ADR-0015 core/ports allowlist is untouched by this phase).
- Ubiquitous language (Medieval Military terms; `Entity<T>` generic; "node" only for WarGraph/Campaign vertices) in any new test, doc or comment.
- Before committing a parent task: `cargo test` -> `cargo fmt --check` -> `cargo clippy` -> `make api-surface` (intentional surface change: `make api-surface-update` plus CHANGELOG), conventional commit; stop after each major task and wait for go-ahead.
- Security: `make security` and `cargo clippy -- -D warnings`; manual credential-handling review per `security.instructions.md`; CodeQL is advisory-only, Snyk must not be reintroduced; never record a phase as blocked on Snyk.
- No `unwrap()`/`expect()`/`panic!` in library code (tests may); prefer borrowing; keep iterators lazy.
- Never edit a shipped migration file (D-09); register rows are deleted in the commit that moves the lock (D-00c).

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — features, versions and lock delta read from source and reproduced.
- Architecture / feature choice: HIGH — the unlock-notify finding was reproduced 6/6 both ways and explained from source.
- Upgrade proof: HIGH for SQLite (source diff + migrator run + nine real constructors); the fixtures themselves are not yet generated.
- Pitfalls: HIGH for 1-5, 7-8; MEDIUM for hook behaviour on binary files (A5).
- MySQL: HIGH for 8.0.46 apt; MEDIUM for the container image and other servers.

**Research date:** 2026-12-07
**Valid until:** 2026-12-21 (sqlx 0.9.x patch releases and `libsqlite3-sys` 0.40/0.41 can move the version numbers; re-check `index.crates.io` before the lock is cut)
