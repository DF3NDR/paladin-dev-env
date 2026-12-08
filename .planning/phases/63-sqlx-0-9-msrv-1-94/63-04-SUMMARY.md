---
phase: 63-sqlx-0-9-msrv-1-94
plan: 04
subsystem: docs
tags: [migration, changelog, sqlx, msrv, mysql-tls, sqlx-cli, devcontainer]

requires:
  - phase: 63-03
    provides: sqlx 0.9.1, MSRV 1.94, libsqlite3-sys floor and lock delta
provides:
  - MIGRATION.md section 12 consumer statement for MSRV 1.94, sqlx 0.9, from_pool, MySQL TLS and 0.8 database compatibility
  - CHANGELOG entries in the workspace, paladin-storage and paladin-memory changelogs
  - paladin-storage README MySQL TLS and SQLite engine sections
  - docs coherence with the sqlx 0.9 feature set and rust:1.97.1 base image
  - sqlx-cli 0.9.1 pinned with rustls in both devcontainers, proven by a scratch install
affects: [63-05, 63-06, 64]

tech-stack:
  added: [sqlx-cli 0.9.1 (devcontainer pin)]
  patterns:
    - "Dependency-major-in-a-public-signature changes are recorded as manual N rows in MIGRATION 12.2 because cargo-semver-checks cannot see feature-gated modules"

key-files:
  created: []
  modified:
    - MIGRATION.md
    - CHANGELOG.md
    - crates/paladin-storage/CHANGELOG.md
    - crates/paladin-memory/CHANGELOG.md
    - crates/paladin-storage/README.md
    - docs/src/api-reference/crate-map.md
    - docs/src/api-reference/feature-flags.md
    - docs/src/deployment/production.md
    - docs/src/deployment/docker.md
    - docs/src/user-guides/tool-integration.md
    - docs/src/appendix/security-scanning.md
    - .planning/decisions/0064-msrv-1-94.md
    - .devcontainer/Dockerfile
    - .devcontainer/Dockerfile.dev

key-decisions:
  - "MySQL TLS guidance names MySQL 8.0.46 only (2026-12-07); plan 63-06 adds the mysql:8.0 container run before any wider claim"
  - "The two from_pool rows are Deliberate-breaking N (manual rows); .cargo/semver-checks-allowlist.toml is untouched"

patterns-established:
  - "Docs examples teach fixed statements with bound parameters, never model-supplied SQL text"

requirements-completed: []
requirements-contributed: [SEC-10, SEC-11, SEC-12]

coverage:
  - id: D1
    description: "MIGRATION.md 12.1 M-B-60, 12.2 from_pool rows, 12.3 MSRV and sqlx bullets, 12.4 0.8 compatibility bullet, 12.8 items 9-13; CHANGELOG entries with requirement IDs"
    requirement: "SEC-10"
    verification:
      - kind: unit
        ref: "make check-migration-allowlist (exit 0); make check-gates (exit 0); make check-changelogs (OK for 11 crates)"
        status: pass
    human_judgment: false
  - id: D2
    description: "Storage README MySQL TLS and SQLite engine sections; crate-map, feature-flags, Dockerfile snippets, tool-integration example, security-scanning and ADR-0064 D-19 note"
    requirement: "SEC-11"
    verification:
      - kind: unit
        ref: "make check-gates (exit 0) after the Task 2 edits; grep acceptance checks (0 old Dockerfile tags, 0 sqlx::query(query), 0 RUSTSEC-2023-0071 in security-scanning.md)"
        status: pass
    human_judgment: false
  - id: D3
    description: "Both devcontainers install sqlx-cli 0.9.1 with sqlite,mysql,rustls; the command builds in a scratch root, reports 0.9.1 and reads the 0.8.6 fixture"
    requirement: "SEC-11"
    verification:
      - kind: unit
        ref: "cargo install --locked --version 0.9.1 sqlx-cli --no-default-features --features sqlite,mysql,rustls --root <scratch>; sqlx --version; sqlx migrate info on a fixture copy (13 installed, 0 pending)"
        status: pass
      - kind: unit
        ref: "scripts/check-version-strings.sh (OK, MSRV literals agree with 1.94)"
        status: pass
    human_judgment: false

duration: 70min
completed: 2026-12-08
status: complete
---

# Phase 63 Plan 04: Consumer Statement, Docs Coherence and sqlx-cli Pin Summary

**MIGRATION.md section 12 and three CHANGELOGs now tell a v0.11.1 consumer about the MSRV raise to 1.94, sqlx 0.9, the two `from_pool` pool-type changes, the MySQL TLS requirement and unchanged 0.8.6 SQLite databases; the docs match the new feature set, and both devcontainers pin sqlx-cli 0.9.1 with rustls.**

## Commits

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | MIGRATION.md section 12 consumer statement and CHANGELOG entries | 1c271e6 |
| 2 | Storage README, docs coherence edits and ADR-0064 D-19 note | a2fa19d |
| 3 | sqlx-cli 0.9.1 with rustls in both devcontainers | 8a5cad0 |

## Task 1 findings and gate results

**Public sqlx-typed signatures.** A grep of `crates/` and `src/` found no public sqlx-typed signature beyond `SqliteStore::from_pool(SqlitePool)` and `MySqlContentRepository::from_pool(MySqlPool)`, and no `pub` item exposes `sqlx::Error`. Only those two rows were added to 12.2.

| Gate | Result |
|------|--------|
| `make check-migration-allowlist` | exit 0 |
| `make check-gates` | exit 0 |
| `make check-changelogs` | OK for 11 crates |
| `tests/scripts/check-migration-allowlist_test.sh` | 2 of 51 assertions fail, the pre-existing failure from 63-03 (stale real-tree "12.2 and allowlist both empty" assertions); identical before and after this plan |

The tracer gate was approved by the user before Task 2 started.

## Task 3: sqlx-cli proof (scratch root, no Docker available)

Command: `cargo install --locked --version 0.9.1 sqlx-cli --no-default-features --features sqlite,mysql,rustls --root <scratch>/sqlx-cli` with a scratch `CARGO_TARGET_DIR` (release build 1m15s, exit 0, target dir deleted afterwards).

`sqlx --version`:

```text
sqlx-cli 0.9.1
```

`sqlx migrate info --source crates/paladin-storage/migrations/sqlite --database-url sqlite://<scratch>/cli.db` on a copy of `storage_sqlite_0.8.6.db` (exit 0, 13 installed, 0 pending):

```text
1/installed create waypoints table
2/installed create runs table
3/installed create assistants tables
4/installed create run schedules table
5/installed create webhook deliveries table
6/installed create run traces table
7/installed create treasury ledger table
8/installed add run attribution columns
10/installed add run schedule created by
11/installed create treasury notices
12/installed add treasury ledger tenant index
13/installed add run halt reason
14/installed add treasury notice kind
```

The missing 009 is expected (the SQLite sequence has no 009). The scratch binary is kept at `/tmp/claude-0/s/254557093672/scratchpad/sqlx-cli/bin/sqlx` for plan 63-06; the committed fixture was copied, not opened in place.

## Final verification

`cargo fmt --check` clean; `make api-surface` unchanged (4331 items); `make check-gates` exit 0; `make check-migration-allowlist` exit 0; `scripts/check-version-strings.sh` OK. No Rust code changed in this plan, so `cargo test` was not rerun.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Coherence] security-scanning.md example text still tied to the retired rsa advisory**
- **Found during:** Task 2
- **Issue:** After the advisory ID example moved to RUSTSEC-2026-0187, items 2 and 4 of the same list still used "transitive dev dependency of sqlx-mysql" and "revisit when sqlx upgrades rsa" as examples, which describe the retired row.
- **Fix:** Changed the two examples to the `pdf-extract` path that the remaining RUSTSEC-2026-0187 row actually uses.
- **Files modified:** docs/src/appendix/security-scanning.md
- **Commit:** a2fa19d

The ADR-0064 D-19 note cites commit 5484bfc (the 63-03 task commit) and is dated 2026-12-08, the execution date.

## Requirements

`requirements-completed` is empty on purpose. SEC-11 and SEC-12 were already marked Complete by 63-03. SEC-10 stays Pending in REQUIREMENTS.md until plan 63-06 lands the Docker build evidence; this plan contributes its MIGRATION consumer note.

## Known Stubs

None.

## Threat Flags

None. The tool-integration rewrite removes model-supplied SQL from the docs (T-63-15), the MySQL TLS wording names only the measured MySQL 8.0.46 (T-63-16, T-63-18), and the sqlx-cli install is pinned, locked and proven in a scratch root (T-63-17, T-63-SC).

## Self-Check: PASSED

- FOUND: commits 1c271e6, a2fa19d, 8a5cad0 in `git log`
- FOUND: both devcontainer Dockerfiles carry exactly one sqlx-cli install line, the pinned 0.9.1 form
- FOUND: `## MySQL connections and TLS` in crates/paladin-storage/README.md; `plan 63-04, D-19` in ADR-0064
