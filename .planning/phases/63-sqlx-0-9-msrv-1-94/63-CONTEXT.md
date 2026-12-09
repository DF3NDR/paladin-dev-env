# Phase 63: sqlx 0.9 & MSRV 1.94 - Context

**Gathered:** 2026-12-07
**Status:** Ready for planning

<domain>
## Phase Boundary

The workspace builds, ships and documents on Rust 1.94 and `sqlx` 0.9 as one step (SEC-10,
SEC-11, SEC-12):

- The MSRV literal reads 1.94 at every site in the ADR-0064 inventory. GATE-09 fails any literal
  left behind, the Docker images build, and `MIGRATION.md` tells a consumer on 1.88 what changes.
- `sqlx` locks at 0.9.x with `runtime-tokio` + `tls-rustls-ring-webpki`, without `mysql-rsa`.
  The locked `libsqlite3-sys` is >= 0.39.0, and a floor turns a check red if it regresses. The
  RUSTSEC-2026-0459 row, and the RUSTSEC-2023-0071 `rsa` row if `rsa` leaves the lockfile, are
  deleted from all three mirrored files with `make security` passing.
- A SQLite database created by Paladin on `sqlx` 0.8.6 opens and migrates cleanly under 0.9 for
  every SQLite migrator, proven by a test.

Out of scope: the `rustix` / `event-listener` / `serial_test` lockfile bumps found by the research
trial (Phase 64), the `utoipa` trio and the register close-out (Phase 64), and the PR #68
`fastembed`/`ort` pins (Phase 68).

</domain>

<decisions>
## Implementation Decisions

The IDs below are Phase 63's own. ADR-0064 decisions are cited as "ADR-0064 decision N".

### Carried forward (locked before this discussion)
- **D-00a:** MSRV is exactly 1.94 (ADR-0064 decision 1). Every literal in the ADR-0064 decision 3
  inventory moves. Non-MSRV `1.88` strings (`async-trait = "0.1.88"`, the fixture
  `"req": "^0.1.88"`, sample `rustc 1.88.0` output) do not move. — **Reversibility:** one-way —
  a published minimum toolchain is a consumer contract stated in `MIGRATION.md`.
- **D-00b:** `sqlx` features `runtime-tokio` + `tls-rustls-ring-webpki`. `mysql-rsa` stays off.
  `tls-rustls-aws-lc-rs` is not added (SEC-11, research SUMMARY "Do not add").
- **D-00c:** Register rows are deleted from `SECURITY-EXCEPTIONS.md`, `deny.toml` and
  `.cargo/audit.toml` in the same change that moves the lock. GATE-06
  (`scripts/check-advisory-register.sh`) enforces this, following the Phase 60 D-04 pattern.
- **D-00d:** `from_pool(SqlitePool)` (and `from_pool(MySqlPool)`) is a public signature that
  carries a dependency major and is invisible to every gate. It gets a hand-written
  `MIGRATION.md` §12.2 row here; Phase 64 (SEC-19) verifies completeness.

### SQLite feature choice
- **D-01:** Default to the lowest-surface explicit SQLite feature set: bundled and statically
  linked, with no load-extension. Use the umbrella `sqlite` feature only if the D-02 contract
  test fails without unlock-notify (or whatever 0.9 feature restores the waiting behaviour).
  Research confirms the exact 0.9 feature names and what the umbrella `sqlite` feature pulls in.
  The sqlx 0.9.0 README describes `sqlite` as "bundled and statically-linked" and does not say
  whether it implies load-extension or unlock-notify. Record the outcome either way.
- **D-02:** A concurrent-writer contract test is added and kept as a permanent regression guard.
  N tasks write through one pool to a file-backed WAL database. It passes when every write
  commits and no `database is locked` / `SQLITE_BUSY` reaches the caller within the configured
  busy timeout.
- **D-03:** The SQLite feature selection lives on the root `[workspace.dependencies] sqlx` line
  only. `paladin-storage` and `paladin-memory` keep `dep:sqlx`, plus `sqlx/mysql` and
  `sqlx/postgres` for those backends. One place to audit.

### libsqlite3-sys floor
- **D-04:** Two independent layers:
  1. A direct `libsqlite3-sys` dependency with a `>= 0.39` version floor (no features of its
     own) in `paladin-storage` and `paladin-memory`. It stops resolution regressing.
  2. A `cargo-deny` version-ranged ban on `libsqlite3-sys < 0.39.0` turns `make deny` red if
     the lock regresses anyway.

  The `cargo-deny` syntax for a version-ranged ban is unverified; research confirms it.
  — **Reversibility:** costly — the direct dependency is a published manifest line in two crates.
- **D-05:** Prove the check goes red with a recorded negative run. In a scratch tree, drop the
  floor or downgrade the lock, capture the failing `make deny` (and resolution) output in phase
  evidence, then restore. This matches how GATE-09 and GATE-06 were proven in Phase 59. No
  permanent self-test fixture.
- **D-06:** Frame the floor dependency as a security floor. Comment it as a RUSTSEC-2026-0459
  floor that code never uses directly. Gate it behind each crate's `sqlite` feature
  (`dep:libsqlite3-sys`), so consumers who disable `sqlite` do not pull in libsqlite3.

### 0.8 → 0.9 upgrade proof (SEC-12)
- **D-07:** Use committed `.db` fixtures that are genuine 0.8.6 output. Before the bump, while the
  tree is still on `sqlx` 0.8.6, run each SQLite migrator against a seeded database and commit
  the resulting files. A provenance README names the commit and the sqlx version that produced
  them. The 0.9 test copies each fixture to a temp dir, opens it through the real store
  constructor, and asserts that migrate succeeds, the `_sqlx_migrations` history is intact and
  the seeded rows survive. Ordering constraint: the fixtures must be created on 0.8.6, before
  the lock moves. — **Reversibility:** reversible.
- **D-08:** "Every migrator" means both SQLite migrators:
  - the `paladin-storage` `migrations/sqlite` migrator. All seven store constructors share it:
    waypoint, run, assistant, run_schedule, webhook, run_trace and treasury. Each constructor
    opens the 0.8 database.
  - the `paladin-memory` migrator, used by `SqliteGarrison` and `SqliteVault`.

  Postgres is outside SEC-12's SQLite wording and gets no 0.8-era fixture, but its existing
  docker-gated tests must stay green on 0.9.
- **D-09:** If 0.9 rejects a 0.8 database (checksum drift, the sqlx #4367 filename rule, the
  `009` gap in the storage sequence, the `no_tx` marker), fix it in Paladin and never edit
  history. Shipped migration files are never edited or renamed. Handle the problem in code (for
  example with migrator options). If that is impossible, stop and escalate to the owner. A
  consumer's existing database must open with no manual operator step. — **Reversibility:**
  one-way — editing a shipped migration changes its checksum for every deployed database.

### Toolchain & image pins
- **D-10:** The three build Dockerfiles (`Dockerfile`, `Dockerfile.chef`, `Dockerfile.server`)
  move from `rust:1.93-slim-bookworm` to `rust:1.97.1-slim-bookworm`, matching
  `rust-toolchain.toml`. The `msrv` CI job alone proves the 1.94 floor. This satisfies GATE-09's
  floor rule (ADR-0064 decision 3).
- **D-11:** `sqlx-cli` in `.devcontainer/Dockerfile` and `.devcontainer/Dockerfile.dev` is pinned
  to the 0.9.x patch that matches the lock, keeping `--locked --no-default-features` with sqlite
  + mysql + rustls features, so the CLI and the library agree on the migration-table format.
  Research confirms the exact sqlx-cli 0.9 feature names.
- **D-12:** With `mysql-rsa` off, MySQL connections must use TLS (`ssl-mode=REQUIRED` or
  stronger) when the server authenticates with `caching_sha2_password` / `sha256_password`.
  Document this in `MIGRATION.md` §12 and the storage docs. Research verifies the claim against
  a TLS MySQL container, rather than trusting the upstream docs alone. The sqlx 0.9 sqlx-cli
  README says `mysql-rsa` is needed only for non-TLS connections with those plugins.
- **D-13:** One atomic commit carries the MSRV literal move, the `sqlx` / `libsqlite3-sys` lock
  move, the floor and the register-row deletions (ADR-0064 decision 2; sqlx 0.9 cannot compile
  at 1.88). Fixtures (D-07, which must land first), tests, docs, MIGRATION and CHANGELOG may be
  separate commits around it.

### Post-research amendments (owner answers, 2026-12-07)
Research (`63-RESEARCH.md`) measured facts that contradict or sharpen the decisions above. The
owner answered each; these supersede the earlier wording where they conflict.

- **D-14 (records the D-01 outcome):** The SQLite feature set is `sqlite-bundled` +
  `sqlite-unlock-notify`. Bare `sqlite-bundled` fails the existing shared-cache `sqlite::memory:`
  concurrency test 6/6, because sqlx 0.8.6 had unlock-notify always on. The umbrella `sqlite`
  feature is not used. `paladin-storage` must stop naming `sqlx/sqlite`, which would re-enable the
  umbrella. The D-02 contract keeps a multi-connection `sqlite::memory:` case next to the
  file-backed WAL case, and uses autocommit or `BEGIN IMMEDIATE` writes (deferred read-then-write
  transactions fail with BUSY on 0.8.6 and 0.9.1 alike, so they are not the contract).
- **D-15 (supersedes D-06's gating):** The `libsqlite3-sys` floor attaches to every feature that
  builds `sqlx-sqlite`: `sqlite`, `mysql` and `postgres` in `paladin-storage`, and `sqlite` in
  `paladin-memory`. D-06's premise was false: under D-03 a mysql-only or postgres-only build still
  compiles libsqlite3. The comment reads "RUSTSEC-2026-0459 floor wherever `sqlx-sqlite` is
  built; code never uses it directly". The dependency is declared once at workspace level with
  `default-features = false` and referenced as `{ workspace = true, optional = true }`.
- **D-16 (confirms D-05 as the proof for success criterion 2):** Removing the manifest floor alone
  is not red in `make deny`. The evidence for "a manifest floor whose removal turns a check red"
  is D-05's recorded negative run: drop the floor and downgrade the lock, then `make deny` is red.
  The verification note states this plainly. No permanent manifest-guard script is added.
- **D-17:** The committed 0.8.6 fixtures are excluded from the published `paladin-storage` and
  `paladin-memory` packages (a manifest `exclude` for the fixtures directory).
- **D-18 (extends D-08):** The three inline-DDL SQLite stores (`SqliteStore`,
  `SqliteWorkflowRepository`, `SqliteUserRepository`) each get a 0.8.6-era fixture and a smoke
  case that opens it through the real constructor under 0.9, so the phase goal holds for every
  SQLite store and not only the two sqlx migrators.
- **D-19 [informational]:** GATE-09 (`scripts/check-version-strings.sh`) is the authority for the
  MSRV literal set, not the ADR-0064 decision 3 list, which omits four lines and names one file
  with no MSRV string. Plan from the script's measured findings.

### Claude's Discretion
- The complete compile-fix edit list. The research trial found three `QueryBuilder<'_, X>`
  lifetime edits and two test `.sql().as_str()` edits, and the `runtime-tokio-rustls` feature
  rename. `SqlSafeStr` is a no-op because every call site is a literal. The list may be
  incomplete for tests and examples.
- The exact 0.9.x patch and `libsqlite3-sys` version the lock resolves to.
- The concurrent-writer test's N, busy timeout and file layout, within D-02.
- Fixture seeding contents and the test file layout, within D-07.
- Whether the `rsa` row (RUSTSEC-2023-0071) is deleted. This is decided mechanically by whether
  `rsa` leaves the lockfile under `--all-features`.
- Wording and placement of the `MIGRATION.md` §12.2 / §12.3 / §12.4 rows and the CHANGELOG entry.
- Plan and wave decomposition.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Decisions and requirements
- `.planning/decisions/0064-msrv-1-94.md` — MSRV 1.94 ADR. Decision 3 is the full verified
  literal inventory, including the Dockerfile floor rule and the devcontainer `sqlx-cli` review.
- `.planning/ROADMAP.md` § "Phase 63: sqlx 0.9 & MSRV 1.94" — success criteria and scope notes
  (discuss-phase flags a/b/c).
- `.planning/REQUIREMENTS.md` — SEC-10, SEC-11, SEC-12 (and SHIP-15 for the §12 consumer
  statement).

### Research
- `.planning/research/SUMMARY.md` — the sqlx 0.9 / MSRV findings, the `sqlite` vs
  `sqlite-bundled` disagreement (item 4), `mysql-rsa` (item 7), and research flags for
  in-place upgrade, unlock-notify and `caching_sha2_password`.
- `.planning/research/STACK.md`, `.planning/research/PITFALLS.md`,
  `.planning/research/ARCHITECTURE.md` — the source positions behind the SUMMARY disagreement
  on the SQLite feature and unlock-notify.

### Advisory register (mirrored files and guard)
- `SECURITY-EXCEPTIONS.md` — the governance register. The RUSTSEC-2026-0459 and
  RUSTSEC-2023-0071 rows live here.
- `deny.toml` — the advisory ignore mirror (lines ~118 and ~127) and `[bans]`, where the D-04
  version-ranged ban lands.
- `.cargo/audit.toml` — the advisory ignore mirror.
- `scripts/check-advisory-register.sh` — GATE-06 guard.
- `scripts/check-version-strings.sh` — GATE-09 MSRV class (floor rule for Dockerfiles).

### Consumer-facing docs
- `MIGRATION.md` §12.2 (Rust API: `from_pool` row), §12.3 (toolchain & dependencies: MSRV, sqlx,
  MySQL TLS), §12.4 (persistence: 0.8 database compatibility).
- `CHANGELOG.md` — MSRV raise and sqlx 0.9 entry.
- `docs/src/api-reference/stable-api.md` — states that an MSRV bump needs a minor version.

### Toolchain sites
- `Cargo.toml` (workspace `rust-version`, the comment block above it, `[workspace.dependencies]
  sqlx`), `.github/workflows/ci.yml` (job `msrv`), `Dockerfile`, `Dockerfile.chef`,
  `Dockerfile.server`, `.devcontainer/Dockerfile`, `.devcontainer/Dockerfile.dev`,
  `rust-toolchain.toml`.

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `crates/paladin-memory/src/migrations.rs` — the crate's single embedded `MIGRATOR`
  (`sqlx::migrate!("./migrations")`, files `001`–`003`) and `run_migrations()`. The D-07 test can
  drive it directly or go through `SqliteGarrison` / `SqliteVault`.
- `crates/paladin-storage/migrations/sqlite/` — `001`–`008`, `010`–`014` (**no `009`**). One
  shared sequence, embedded as `static MIGRATOR` in each of the seven `*/sqlite.rs` stores.
- `crates/paladin-storage/migrations/postgres/` — the Postgres sequence. It must stay green on
  0.9 (D-08).

### Established Patterns
- Embedded migrators (`sqlx::migrate!`) are run idempotently at construction. `_sqlx_migrations`
  is keyed by version and checksum, so D-09's never-edit rule is load-bearing.
- `QueryBuilder<Sqlite>` / `QueryBuilder<Postgres>` sites (e.g. `webhook/sqlite.rs:309,352`,
  `webhook/postgres.rs:292,336`, `waypoint/sqlite.rs:492`) are where the 0.9 lifetime edits land.
- The register discipline from Phase 60: delete rows in all three mirrored files in the lock-move
  change, and `make security` plus GATE-06 must pass.
- Negative-run evidence as proof (Phase 59 GATE-06 / GATE-09).

### Integration Points
- `crates/paladin-storage/src/sqlite_content_repository.rs:61` `from_pool(SqlitePool)` and
  `mysql_content_repository.rs:65` `from_pool(MySqlPool)`: public signatures that carry the sqlx
  major (D-00d).
- `paladin-storage` features `sqlite` / `mysql` / `postgres` and the `paladin-memory` feature
  `sqlite`: where D-06's `dep:libsqlite3-sys` gating attaches.

</code_context>

<specifics>
## Specific Ideas

- The 0.8.6 fixtures are generated before the lock moves. Plan them as the first wave so a real
  0.8 file exists to test against.
- The `009` gap in the storage SQLite sequence is a named risk for the sqlx #4367 filename rule.
  Research should test it specifically, not just the general upgrade path.
- The MySQL TLS claim must be measured (container), not taken from upstream docs, in line with
  the house "measured, not assumed" practice.

</specifics>

<deferred>
## Deferred Ideas

None. The discussion stayed within phase scope.

### Reviewed Todos (not folded)
- `2026-11-18-security-advisory-upgrade.md` — "`make security` is red: upgrade rmcp, sqlx, utoipa
  (zip) and disposition chrono". It spans Phases 60, 63 and 64. Phase 63 delivers its sqlx part,
  and the todo closes with Phase 64's register close-out (where `make security` goes green with no
  interim exception).
- The other 39 keyword matches (CLI, docs, CI, config, provider todos) are already homed to
  Phases 64–71 by the roadmap and were not related to sqlx or the MSRV.

</deferred>

---

*Phase: 63-sqlx-0-9-msrv-1-94*
*Context gathered: 2026-12-07*
