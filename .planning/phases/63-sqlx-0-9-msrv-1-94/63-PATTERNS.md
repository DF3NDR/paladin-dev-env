# Phase 63: sqlx 0.9 & MSRV 1.94 - Pattern Map

**Mapped:** 2026-12-07
**Files analyzed:** 24 (new or modified, grouped where the pattern is identical)
**Analogs found:** 22 / 24 (two have only a partial analog)

Line numbers are HEAD. RESEARCH.md measured the manifest and Rust edits; this file only adds the
in-repo analogs the planner should copy shape from.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `crates/paladin-storage/tests/sqlx_08_upgrade.rs` (new) | test (integration) | file-I/O | `webhook/sqlite.rs:430-455` (tempdir file store) plus `sqlite_garrison.rs:655-695` (older-shape DB upgrade) | role-match |
| `crates/paladin-memory/tests/sqlx_08_upgrade.rs` (new) | test (integration) | file-I/O | `sqlite_garrison.rs::existing_v0_9_database_migrates_forward` | role-match |
| `crates/*/tests/fixtures/sqlx-0.8.6/*.db` + `README.md` (new) | fixture | file-I/O | `crates/paladin-core/tests/fixtures/`, `crates/paladin-web/tests/fixtures/` (README convention only; no binary-DB analog) | partial |
| concurrent-writer WAL test (new, beside `assistant/sqlite.rs`) | test (unit) | request-response (concurrent) | `assistant/sqlite.rs:665` and `assistant/contract_tests.rs:338` | role-match |
| `deny.toml` `[bans]` entry | config | n/a | `deny.toml:99-103` actix-web ban | exact |
| `deny.toml` / `.cargo/audit.toml` / `SECURITY-EXCEPTIONS.md` row deletions | config | n/a | Phase 60 rmcp deletions (`60-PATTERNS.md`) | exact |
| `tests/scripts/check-advisory-register_test.sh` re-point | test (shell) | transform | Phase 60 plan retarget (`60-PATTERNS.md:179-192`) | exact |
| root `Cargo.toml` (`rust-version`, `sqlx`, floor) | config | n/a | itself (`Cargo.toml:44`) | exact |
| `crates/paladin-storage/Cargo.toml`, `crates/paladin-memory/Cargo.toml` | config | n/a | themselves (`:20-24`, `:66`; memory `:20`, `:44`) | exact |
| 5 Rust compile-fix edits | service | n/a | RESEARCH.md "five Rust edits" | exact |
| MSRV literals (ci.yml, Dockerfiles, README, docs) | config/doc | n/a | GATE-09 finding list in RESEARCH.md section 5 | exact |
| `.devcontainer/Dockerfile`, `Dockerfile.dev` | config | n/a | existing `cargo install sqlx-cli` lines (`:105`, `:155`) | exact |
| `MIGRATION.md` 12.1 / 12.2 / 12.3 / 12.4 rows | doc | n/a | Phase 60 12.3 rmcp bullet; 12.4 `FieldVersion` bullet | exact |
| `CHANGELOG.md` + two crate CHANGELOGs | doc | n/a | existing `## [Unreleased]` Keep-a-Changelog bullets | exact |
| Phase evidence file (negative runs) | doc | n/a | `59-CI-EVIDENCE.md` | role-match |

## Pattern Assignments

### Concurrent-writer WAL test (D-02), new test in `crates/paladin-storage/src/**/sqlite.rs`

**Analog:** `crates/paladin-storage/src/assistant/sqlite.rs:665-668` plus the shared-file builder in `webhook/sqlite.rs:434-452`.

The in-memory guard stays untouched. It is the live regression for the missing `sqlite-unlock-notify` (Pitfall 1):
```rust
#[tokio::test(flavor = "multi_thread")]
async fn concurrent_append_admits_exactly_one_per_version() {
    let repo: Arc<dyn AssistantRepositoryPort> = Arc::new(fresh_store().await);
    contract_tests::concurrent_append_admits_exactly_one_per_version(repo).await;
}
```
Task fan-out, timeout wrapper and join pattern (`assistant/contract_tests.rs:338-372`): `tokio::spawn` per task, `Arc::clone` of the port, `tokio::time::timeout(Duration::from_secs(20), ...)` around the joins, `.expect("task must not panic")`.

File-backed WAL pool construction to copy (`webhook/sqlite.rs:434-452`):
```rust
let dir = tempfile::tempdir().unwrap();
let path = dir.path().join("webhook_delivery_claim_race.db");
let url = format!("sqlite://{}?mode=rwc", path.display());
let options = SqliteConnectOptions::from_str(&url)
    .unwrap()
    .create_if_missing(true)
    .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal);
let pool = SqlitePoolOptions::new().connect_with(options).await.unwrap();
MIGRATOR.run(&pool).await.unwrap();
```
Adapt: set `max_connections(10)`, keep the default 5 s busy timeout, spawn 32 tasks x 100 single-statement autocommit inserts (or `begin_with("BEGIN IMMEDIATE")`; never a deferred read-then-write, Pitfall 2), assert 3200 ok, `COUNT(*) == 3200`, no error text containing `database is locked`. Tests use `unwrap()` freely; library code does not.

---

### `crates/paladin-storage/tests/sqlx_08_upgrade.rs` (test, file-I/O)

**Analog:** `crates/paladin-memory/src/garrison/sqlite_garrison.rs:655-695` for open-an-older-DB shape, `webhook/sqlite.rs:430-455` for tempdir use. `paladin-storage` already has `tempfile` as a dev-dependency. No `tests/` directory exists in either crate, so this creates the first one. Other crates' `tests/*.rs` (for example `crates/paladin-core/tests/entity_serde_compat.rs`) set the integration-test file convention.

**Old-DB handling pattern** (`sqlite_garrison.rs:656-667`):
```rust
let temp_file = NamedTempFile::new().unwrap();
let url = format!("sqlite://{}", temp_file.path().display());
let options = SqliteConnectOptions::from_str(&url).unwrap().create_if_missing(true);
let pool = SqlitePoolOptions::new().max_connections(1).connect_with(options).await.unwrap();
```
Adapt: instead of building the schema from raw SQL, `std::fs::copy` the committed fixture into `tempfile::tempdir()`, snapshot `_sqlx_migrations` (version, description, success, checksum, execution_time) through an independent `max_connections(1)` pool, open through the real constructor with `format!("sqlite://{}", path.display())`, drop it, snapshot again, assert equal, then read the seeded rows through the store API. Constructors are `pub async fn new(database_url: &str)` on the seven stores (RESEARCH.md "Pattern 1" lists the paths). Use a `macro_rules!` or table of closures for the seven. The `existing_v0_9_database_migrates_forward` comparison is raw-SQL-built, which is why committed genuine 0.8.6 files are required (D-07).

Negative control to keep in the plan: append a line to a copy of `003_*.sql` and expect `VersionMismatch(3)`.

---

### `crates/paladin-memory/tests/sqlx_08_upgrade.rs` (test, file-I/O)

**Analog:** same function, `sqlite_garrison.rs:655-695` and its continuation (read past 695 for the post-migrate assertions). Entry points: `SqliteGarrison::connect(path, GarrisonConfig::default(), "paladin-id")` (`sqlite_garrison.rs:73`) and `SqliteVault::new(path)` (`vault/sqlite.rs:84`), both WAL with 30 s busy timeout. Fixture generation needs `PRAGMA wal_checkpoint(TRUNCATE)` on a second connection and a sidecar check (Pitfall 3).

---

### Fixtures and provenance README (D-07)

**Analog (convention only):** per-crate `tests/fixtures/` directories already exist in `paladin-core`, `paladin-web`, `paladin-battalion`. No committed binary SQLite file exists. The planner should treat this as no-analog for the binary and follow RESEARCH.md Pitfall 3 and the Runtime "Binary fixtures" row (add `*.db binary` to a new `.gitattributes`, ignore `*.db-wal`/`*.db-shm` under the fixtures path, keep each file under the 1024 KB large-file hook, keep seed text free of key shapes for GATE-08). README must name the commit, sqlx 0.8.6, generator command, journal mode and sha256. Generation runs first, on the 0.8.6 tree.

---

### `deny.toml` `[bans]` entry (D-04)

**Analog:** `deny.toml:99-103`
```toml
deny = [
    # paladin-web standardizes on axum; a second HTTP framework is not allowed
    # (Milestone 8 Epic 7). Reintroducing actix-web must be a deliberate, reviewed decision.
    { crate = "actix-web", reason = "paladin-web standardizes on axum; no second web framework" },
]
```
Add, in the same style (comment first, then entry):
```toml
{ crate = "libsqlite3-sys:<0.39.0", reason = "RUSTSEC-2026-0459: libsqlite3-sys < 0.39.0 bundles SQLite < 3.54.0" },
```

---

### Register row deletions (D-00c), three mirrored files

**Analog:** Phase 60 rmcp deletions (`.planning/phases/60-rmcp-3-migration/60-PATTERNS.md`, 60-01 PLAN/SUMMARY for the executed form). Same-commit rule, then `./scripts/check-advisory-register.sh` and `make security`.

Lines to delete (HEAD):
- `deny.toml:118` (`RUSTSEC-2023-0071`, rsa) and `:127` (`RUSTSEC-2026-0459`, libsqlite3-sys).
- `.cargo/audit.toml:61` and `:70` entries, plus the comment blocks near `:12-15` and `:52-54`.
- `SECURITY-EXCEPTIONS.md` rows at 112-126 and 247-261, and the prose counts at lines 16, 48 and 50, plus a dated "Rows retired ... Phase 63" note.

The `rsa` row goes only if `rsa` is out of `Cargo.lock` (RESEARCH.md measured it is).

---

### `tests/scripts/check-advisory-register_test.sh` re-point (Pitfall 4)

**Analog:** the Phase 60 retarget described in `60-PATTERNS.md:179-192` (rmcp rows replaced by a surviving row; "inside unaffected" case injects the field itself). Current dependence (`check-advisory-register_test.sh:288-292` and `:324-327`):
```bash
fresh prerelease-release
set_lock rsa 0.10.0
assert_fire "${FX}" "${PINNED_TODAY}" "rsa 0.10.0 release is inside >= 0.10.0: red" \
    "CLAUSE4_PATCHED" "RUSTSEC-2023-0071"
...
fresh prerelease
set_lock rsa 0.10.0-rc.18
assert_silent "${FX}" "${PINNED_TODAY}" \
    "rsa 0.10.0-rc.18 sorts below >= 0.10.0: still vulnerable, green"
```
Retarget to a surviving row with a prerelease boundary. Because the `zip` rows disappear in Phase 64, prefer a Phase-64-surviving row (for example `lopdf` RUSTSEC-2026-0187, as Phase 60 used) and inject `set_field ... patched '[">= 0.10.0"]'` where the real row has no prerelease boundary. Target is 27/27 assertions.

---

### Manifest edits: root `Cargo.toml`, `paladin-storage`, `paladin-memory`

**Analog:** the files themselves. Root `Cargo.toml:44` is the sqlx line to replace. `crates/paladin-storage/Cargo.toml:20-24` is the feature block to edit:
```toml
sqlite = ["dep:sqlx", "sqlx/sqlite"]
mysql = ["dep:sqlx", "sqlx/mysql"]
postgres = ["dep:sqlx", "sqlx/postgres"]
```
`sqlx/sqlite` must go (it re-enables the umbrella). Optional dependency idiom to copy for the floor (`paladin-storage/Cargo.toml:66`, `paladin-memory/Cargo.toml:44`):
```toml
sqlx = { workspace = true, optional = true }
```
becomes a sibling `libsqlite3-sys = { workspace = true, optional = true }`, with the floor declared once in `[workspace.dependencies]` (RESEARCH.md "Installation"). Note the D-06 premise caveat (Pitfall 6): gating behind `sqlite` does not keep libsqlite3 out of `mysql`/`postgres`-only builds, so research recommends attaching `dep:libsqlite3-sys` to `mysql` and `postgres` too; the planner must resolve Open Question 1 with the owner before writing the feature lines.

---

### Five Rust compile-fix edits

**Analog:** the exact before/after list is in RESEARCH.md "Code Examples" (`run/postgres.rs:369,1463,1485`, `treasury/sqlite.rs:170`, `treasury/postgres.rs:105`). Existing call sites that already omit the lifetime and need no change: `webhook/sqlite.rs:309,352`, `webhook/postgres.rs:292,336`, `waypoint/sqlite.rs:492`. Do not wrap anything in `AssertSqlSafe`.

---

### MIGRATION.md rows (D-00d, D-12), CHANGELOG entries

**Analog:** Phase 60's 12.3 rmcp bullet (`MIGRATION.md` 12.3 begins at line 47; bullet style `- **`rmcp` moves from ... ** (SEC-07, ADR-0066, D-01). ...`) and the 12.4 `FieldVersion` bullet (line 55-57, ends with a requirement/ADR cross-reference). Locate sections with grep; the file is about 540 KB, never read it whole.

- 12.1 (line 11): next ID is `M-B-60`, for the MySQL TLS behaviour.
- 12.2 (line 23): add a table row in the existing column order `Crate | Type / Trait | Change | Mitigation | Deliberate-breaking? | Req`. Use `N` in the Deliberate-breaking column (the `Y` rows are the only ones checked against `.cargo/semver-checks-allowlist.toml`). Rows: `SqliteStore::from_pool(SqlitePool)` and `from_pool(MySqlPool)`. Format model: the row at `60-PATTERNS.md:219` (`... | N (#[doc(hidden)], invisible to cargo-semver-checks ...; manual row) | SEC-07 |`). Do not change the 12.2 heading or header row (`check-migration-allowlist.sh`).
- 12.3 (line 47): replace "MSRV is unchanged at 1.88" with the 1.94 statement, add sqlx 0.9, the `libsqlite3-sys` floor and `mysql-rsa` off.
- 12.4 (line 55): add the 0.8 database compatibility bullet (no manual operator step).

CHANGELOG: `## [Unreleased]` / `### Changed` bullets, one per item, with MIGRATION cross-reference and requirement ID in parentheses (SEC-10, SEC-11, SEC-12). Also `crates/paladin-storage/CHANGELOG.md` and `crates/paladin-memory/CHANGELOG.md`.

---

### Phase evidence for recorded negative runs (D-05)

**Analog:** `.planning/phases/59-owner-decisions-gate-repair/59-CI-EVIDENCE.md`. House form: a header block (phase, plan, branch, written date), a "Local sweep" table with columns `Command | Exit | Result`, then per-event sections where "Every figure is the output of a command run beside the SHA it ran on." Copy that: record HEAD SHA, then rows for RESEARCH.md negative runs (a) `cargo update -p libsqlite3-sys --precise 0.30.1` resolution failure, (b) `cargo deny --locked check bans` red with `error[banned]: crate 'libsqlite3-sys = 0.30.1' is explicitly banned` (exit 2), (c) green control. Add a GATE-09 negative (revert `README.md:8` to `1.88`, expect `MSRV_MISMATCH: README.md:8`) and the `VersionMismatch(3)` migration negative. Name the file `63-NEGATIVE-RUNS.md` or similar in the phase directory.

---

### MSRV literals and devcontainer pins

**Analog:** the 22-line GATE-09 finding table in RESEARCH.md section 5 is authoritative (it was produced by running `scripts/check-version-strings.sh`, not by the ADR-0064 list). The script is the guard; re-run `./scripts/check-version-strings.sh` and `bash tests/scripts/check-version-strings_test.sh` after the edit. Devcontainer line to copy and change (`.devcontainer/Dockerfile:105`, `Dockerfile.dev:155`):
```bash
RUN cargo install --locked --version 0.9.1 sqlx-cli --no-default-features --features sqlite,mysql,rustls
```

## Shared Patterns

### Atomic lock-move commit (D-13)
**Source:** Phase 60 plan sequencing (`60-01-PLAN.md`).
**Apply to:** one commit carrying `rust-version`, root `sqlx` line, floor, five Rust edits, three register files and the `check-advisory-register_test.sh` re-point. Fixtures land first on the 0.8.6 tree; docs, tests and CHANGELOG may follow. `git diff --stat Cargo.lock` must show no `rustix`, `event-listener`, `serial_test` or `scc` (Phase 64 stays untouched); do not run bare `cargo update`.

### Same-commit register discipline
**Source:** `scripts/check-advisory-register.sh` (GATE-06) clauses 3 and 4.
**Apply to:** every row deletion. Expected after deletion: "19 register row(s) checked against 19 deny.toml and 10 .cargo/audit.toml ignore entries".

### Per-parent-task protocol
**Source:** CLAUDE.md.
**Apply to:** every plan. `cargo test`, `cargo fmt --check`, `cargo clippy -- -D warnings`, `make api-surface` (expected unchanged), `make security`.

### Test hygiene
**Source:** `webhook/sqlite.rs:434-452`, `sqlite_garrison.rs:656-667`.
**Apply to:** all new tests. `tempfile` directories, `sqlite://{path.display()}` URLs, `#[tokio::test(flavor = "multi_thread")]` for any real concurrency, `unwrap()` allowed in tests only.

## No Analog Found

| File | Role | Data Flow | Reason |
|------|------|-----------|--------|
| Binary `.db` fixtures | fixture | file-I/O | No committed binary SQLite file exists; follow RESEARCH.md Pitfall 3 and the binary-fixture row |
| `.gitattributes` (`*.db binary`) | config | n/a | No `.gitattributes` exists in the repo |
| Cross-crate `libsqlite3-sys` workspace floor dependency | config | n/a | No existing "floor-only, code never uses it" dependency; use RESEARCH.md Installation block |

## Metadata

**Analog search scope:** `crates/paladin-storage/src`, `crates/paladin-memory/src`, `crates/*/tests`, `deny.toml`, `.cargo/audit.toml`, `tests/scripts/check-advisory-register_test.sh`, `.planning/phases/59-*`, `.planning/phases/60-*`, `MIGRATION.md` (section heads only).
**Files scanned:** about 20 read or excerpted.
**Pattern extraction date:** 2026-12-07
