# Phase 63: sqlx 0.9 & MSRV 1.94 - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md. This log preserves the alternatives considered.

**Date:** 2026-12-07
**Phase:** 63-sqlx-0-9-msrv-1-94
**Areas discussed:** SQLite feature choice, libsqlite3-sys floor, 0.8→0.9 upgrade proof, Toolchain & image pins

---

## SQLite feature choice

| Option | Description | Selected |
|--------|-------------|----------|
| Default bundled, flip on red | Lowest-surface explicit set; switch to umbrella `sqlite` only if a concurrent-writer test fails | ✓ |
| Keep umbrella `sqlite` | Mirror today's manifest; may carry load-extension; lock-wait behaviour unmeasured | |
| Explicit bundled, no test | Choose on the security argument alone | |

| Option (writer test criterion) | Description | Selected |
|--------|-------------|----------|
| No SQLITE_BUSY surfaced | Every write commits; no `database is locked` reaches the caller within busy timeout | ✓ |
| Same as 0.8 baseline | Measure 0.8.6 first, require 0.9 no worse | |
| You decide | Leave to research/planning | |

| Option (feature home) | Description | Selected |
|--------|-------------|----------|
| Workspace root only | Root `sqlx` line carries the SQLite feature set | ✓ |
| Per crate | SQLite features in each crate's `sqlite` feature | |

**User's choice:** Recommended options on all three.

---

## libsqlite3-sys floor

| Option | Description | Selected |
|--------|-------------|----------|
| Manifest floor + deny ban | Direct `>=0.39` dep plus a cargo-deny version-ranged ban | ✓ |
| Manifest floor + guard script | Red check as a guard-script class | |
| Manifest floor only | Cargo resolution is the only check | |

| Option (prove red) | Description | Selected |
|--------|-------------|----------|
| Recorded negative run | Scratch-tree regression, captured output, restore | ✓ |
| Permanent self-test | CI fixture feeding a regressed lockfile | |

| Option (dep framing) | Description | Selected |
|--------|-------------|----------|
| Security floor, documented | Commented RUSTSEC floor, gated behind each crate's `sqlite` feature | ✓ |
| Unconditional | Always present | |

**User's choice:** Recommended options on all three.

---

## 0.8→0.9 upgrade proof

| Option | Description | Selected |
|--------|-------------|----------|
| Committed .db fixtures | Genuine 0.8.6 output committed with a provenance README | ✓ |
| SQL-dump fixtures | Text dump rebuilt at test time | |
| Generator script only | Pinned 0.8.6 helper crate generates on demand | |

| Option (scope) | Description | Selected |
|--------|-------------|----------|
| Both SQLite migrators | paladin-storage SQLite (all seven constructors) and paladin-memory; Postgres tests stay green | ✓ |
| SQLite + Postgres upgrade | Also a docker-gated 0.8-era Postgres fixture | |

| Option (on mismatch) | Description | Selected |
|--------|-------------|----------|
| Fix in Paladin, never edit history | Never edit/rename shipped migrations; code workaround or escalate; no manual operator step | ✓ |
| Documented manual step allowed | MIGRATION.md recipe operators run once | |

**User's choice:** Recommended options on all three.

---

## Toolchain & image pins

| Option (image tag) | Description | Selected |
|--------|-------------|----------|
| Match rust-toolchain.toml | `rust:1.97.1-slim-bookworm` | ✓ |
| Exact MSRV rust:1.94 | Images build on the minimum | |

| Option (sqlx-cli) | Description | Selected |
|--------|-------------|----------|
| Pin to 0.9.x, matching lib | Exact patch matching the lock | ✓ |
| Leave unpinned | `--locked`, no version | |

| Option (MySQL auth) | Description | Selected |
|--------|-------------|----------|
| Require TLS, document it | MIGRATION + storage docs; research verifies against a TLS MySQL container | ✓ |
| Docs note only, no verification | Document without a container check | |

| Option (commits) | Description | Selected |
|--------|-------------|----------|
| One atomic commit | MSRV literals + lock move + floor + register rows together | ✓ |
| MSRV first, then sqlx | Two commits | |

**User's choice:** Recommended options on all four.

---

## Claude's Discretion

- Compile-fix edit list; exact 0.9.x / libsqlite3-sys patch; writer-test N and timeout; fixture
  seed contents and layout; whether the `rsa` row is deleted (mechanical); MIGRATION/CHANGELOG
  wording; plan and wave decomposition.

## Deferred Ideas

None.
