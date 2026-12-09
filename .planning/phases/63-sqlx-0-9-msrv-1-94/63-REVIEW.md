---
phase: 63-sqlx-0-9-msrv-1-94
reviewed: 2026-12-08T00:00:00Z
depth: standard
files_reviewed: 31
files_reviewed_list:
  - .cargo/audit.toml
  - .devcontainer/Dockerfile
  - .devcontainer/Dockerfile.dev
  - .github/workflows/ci.yml
  - Cargo.toml
  - deny.toml
  - Dockerfile
  - Dockerfile.chef
  - Dockerfile.server
  - MIGRATION.md
  - crates/paladin-memory/CHANGELOG.md
  - crates/paladin-memory/Cargo.toml
  - crates/paladin-memory/tests/fixtures/sqlx-0.8.6/README.md
  - crates/paladin-memory/tests/sqlx_08_upgrade.rs
  - crates/paladin-storage/CHANGELOG.md
  - crates/paladin-storage/Cargo.toml
  - crates/paladin-storage/README.md
  - crates/paladin-storage/src/run/postgres.rs
  - crates/paladin-storage/src/treasury/postgres.rs
  - crates/paladin-storage/src/treasury/sqlite.rs
  - crates/paladin-storage/tests/fixtures/sqlx-0.8.6/README.md
  - crates/paladin-storage/tests/sqlite_writer_contract.rs
  - crates/paladin-storage/tests/sqlx_08_upgrade.rs
  - docs/src/api-reference/crate-map.md
  - docs/src/api-reference/feature-flags.md
  - docs/src/appendix/security-scanning.md
  - docs/src/deployment/docker.md
  - docs/src/deployment/production.md
  - docs/src/user-guides/tool-integration.md
  - tests/scripts/check-advisory-register_test.sh
findings:
  critical: 0
  warning: 4
  info: 4
  total: 8
status: issues_found
---

# Phase 63: Code Review Report

**Reviewed:** 2026-12-08
**Depth:** standard
**Files Reviewed:** 31 (the 3 binary `.db` fixtures were checked by hash and SQLite header, not read as text)
**Status:** issues_found

## Summary

The functional change is sound. I ran these checks and all passed:

- `cargo clippy -D warnings` on `paladin-storage` (sqlite, mysql, postgres) and `paladin-memory` (sqlite), all targets.
- `sqlite_writer_contract` (3 tests) and `sqlx_08_upgrade` (12 tests, 2 ignored generators).
- `cargo deny check bans` and `check advisories`.
- `scripts/check-advisory-register.sh`, `scripts/check-version-strings.sh` and `tests/scripts/check-advisory-register_test.sh`.
- `cargo package --list` for both crates: the fixtures and the upgrade tests are excluded as intended.

Spot checks that held up:

- **Ban syntax.** The `libsqlite3-sys:<0.39.0` ban syntax is valid. I changed the bound to `<0.41.0` in a scratch copy of `deny.toml` and it reported `crate 'libsqlite3-sys = 0.40.0' is explicitly banned`.
- **Writer contract.** `shared_cache_memory_writers_wait_for_table_locks` goes red without `sqlite-unlock-notify`. I built a scratch copy of the workspace with the feature removed and the test failed (2 passed, 1 failed). The guard works as documented.
- **Fixtures.** The sha256 values in the READMEs match the committed files. The SQLite header version number is 3046000, which is what libsqlite3-sys 0.30.1 bundles, so the fixtures are genuine 0.8.6 output.
- **Advisory floor.** The `libsqlite3-sys >= 0.39.0` floor matches the RUSTSEC-2026-0459 `patched` range. It is also load-bearing: sqlx-sqlite 0.9.1 itself accepts `>=0.30.1, <0.41.0`.
- **sqlx-cli.** `sqlx-cli` 0.9.1 exposes the `rustls`, `mysql` and `sqlite` features that the devcontainers now request.

I found no security vulnerability and no correctness bug in the Rust code. The findings below are one security-guidance defect and several inaccuracies in the shipped documentation.

## Warnings

### WR-01: MySQL TLS guidance names `ssl-mode=required` as a safe setting, but it does not authenticate the server

**File:** `crates/paladin-storage/README.md:34`
**Also:** `MIGRATION.md:22` (M-B-60, in the Required action column), `crates/paladin-storage/CHANGELOG.md:26-28`
**Issue:** The README and CHANGELOG tell operators to use `ssl-mode=required` (or `verify_ca` / `verify_identity`). M-B-60 says: "Enable TLS on the MySQL server and connect with `ssl-mode=required` (or `verify_ca` / `verify_identity`)." In sqlx-mysql 0.9.1 (`src/connection/tls.rs:60-67`), `Required` and `Preferred` set `accept_invalid_certs = true` and `accept_invalid_hostnames = true`. Only `VerifyCa` and `VerifyIdentity` validate the server certificate.

This is the guidance for the change that disables the RSA exchange so that `caching_sha2_password` full authentication goes through TLS. On that path the client sends the password in cleartext inside the TLS channel. With `required`, an active man-in-the-middle can present any certificate and receive the plaintext password. The documents imply that `required` fixes the downgrade problem. It does not give the operator server authentication. `preferred` has the same property, but it is only mentioned as "also works".

**Fix:** State the difference in all three places and make the verifying modes the recommendation:
```text
Use `ssl-mode=verify_identity` (or `verify_ca` with a private CA) so the server certificate is checked.
`required` and the default `preferred` encrypt the connection but accept any certificate, so they
do not protect the password from an active man-in-the-middle.
```

### WR-02: MIGRATION 12.3 lock-delta claim does not match the `Cargo.lock` change

**File:** `MIGRATION.md:56` (the "sqlx moves from 0.8.6 to 0.9.1" bullet)
**Issue:** The bullet presents a complete "lock delta, by package". I diffed the package lists of `Cargo.lock` at `6733c06` and at the working tree. The bullet lists 12 removals, which are correct as far as they go. The lock also drops these 14 packages, none of which are listed:
- `etcetera 0.8.0` (replaced by 0.11.0)
- `const-oid 0.9.6`
- `hashlink 0.10.0`
- `redox_syscall 0.8.0`
- `webpki-roots 0.26.11`
- `windows-sys 0.48.0`
- `windows-targets 0.48.5`
- the seven `windows_*_0.48.5` packages

`webpki-roots` is the TLS trust-anchor store, so its removal is relevant to a reader auditing this change. This document is the register for the release, and `scripts/check-migration-allowlist.sh` does not check this prose.

**Fix:** Regenerate the delta from the two lockfiles and either list all removals or reword the sentence to "the packages that matter" and name the trust-store change explicitly.

### WR-03: Fixture READMEs promise reproduction from a commit that does not contain the generator

**File:** `crates/paladin-memory/tests/fixtures/sqlx-0.8.6/README.md:10-22`
**Also:** `crates/paladin-storage/tests/fixtures/sqlx-0.8.6/README.md:12-26` (the `storage_sqlite_0.8.6.db` table)
**Issue:** Both READMEs say "To reproduce the bytes, check out the generating commit below and run the generator command." That cannot work:
- `crates/paladin-memory/tests/sqlx_08_upgrade.rs` does not exist at the stated generating commit `6733c06` (`git cat-file -e 6733c06:crates/paladin-memory/tests/sqlx_08_upgrade.rs` fails).
- `crates/paladin-storage/tests/sqlx_08_upgrade.rs` does not exist at `d89a4aba`.

The generator is added in the same commit as the fixture. The inline-DDL section of the storage README already says this ("The generator function itself is added by the same commit as the fixture, so it is absent from the generating (parent) commit"). The other two provenance tables omit it, so the reproduction recipe is wrong for them. Separately, the generators are now unrunnable by design (`locked_sqlx_version()` asserts `0.8.6` and the lock is 0.9.1), and the READMEs do not say so.

**Fix:** Make the three provenance tables consistent. State that reproduction means checking out the parent commit, applying the test file from the adding commit, then running the generator. Add one sentence that the `#[ignore]` generator tests are inert on the current lock.

### WR-04: The rewritten DB tool example calls the panicking `Row::get` on model-reachable data

**File:** `docs/src/user-guides/tool-integration.md:657-659`
**Issue:** The security rewrite (fixed statement, bound parameter) is correct. But the new row-to-JSON mapping uses `row.get::<i64, _>("id")`, `row.get::<String, _>("status")` and `row.get::<f64, _>("total")`. `Row::get` panics on a missing column, a NULL, or a type mismatch. For example, a SQLite `total` stored as INTEGER or NULL will panic. This runs inside `ArsenalPort::invoke`, which is meant to return `Result<_, ArsenalError>`, so a data quirk would abort the task instead of returning a tool error. The project rules forbid panics in library code, and users copy this snippet. The previous version swallowed errors with `unwrap_or_else`, so this is a new failure mode.

**Fix:**
```rust
.map(|row| -> Result<serde_json::Value, sqlx::Error> {
    Ok(serde_json::json!({
        "id": row.try_get::<i64, _>("id")?,
        "status": row.try_get::<String, _>("status")?,
        "total": row.try_get::<f64, _>("total")?,
    }))
})
.collect::<Result<Vec<_>, _>>()
.map_err(|e| ArsenalError::TransportError(e.to_string()))
```

## Info

### IN-01: MSRV-related stale literals survive outside the guarded set

**File:** `crates/paladin-llm/Cargo.toml:61`
**Also:** `docs/src/appendix/cli-setup-check.md:58,72,219,259`, `docs/src/appendix/cli-usage.md:227`, `.devcontainer/FILES.md:31`, `.devcontainer/REBUILD_INSTRUCTIONS.md:15`, `.devcontainer/CI-CD.md`, `.devcontainer/SETUP_COMPLETE.md`, `docs/src/getting-started/installation.md` ("Latest stable (1.95+)")
**Issue:** The paladin-llm comment still says "builds at Paladin's MSRV 1.88". `scripts/check-version-strings.sh` passes, so its patterns do not cover manifest comments. MIGRATION 12.3 says "every docs literal moved together". The 1.88 literals in `cli-setup-check.md` and `cli-usage.md` are sample tool output, so they are lower priority. The `.devcontainer/*.md` files still say Rust 1.93 where the pinned toolchain is 1.97.1.
**Fix:** Update the paladin-llm comment (the fastembed pin rationale is now "MSRV 1.94"). Decide whether the sample-output and devcontainer docs are in scope, and either update them or narrow the MIGRATION sentence.

### IN-02: `fixtures/codeql-probe` claims to mirror the root sqlx declaration, which is no longer true

**File:** `fixtures/codeql-probe/Cargo.toml:43-47`
**Issue:** The comment says the probe uses the "same crate, version line and backend the root workspace manifest already declares", but the root now declares sqlx 0.9 with `runtime-tokio`. The probe pins 0.8 with the removed feature name `runtime-tokio-rustls`. The probe is an independent, excluded workspace, so nothing breaks. The probe's `query_as(&String)` would also stop compiling on 0.9, which matters for the "re-run the fixture on a newer CodeQL" plan in `security.instructions.md`.
**Fix:** Reword the comment to say the probe is frozen at sqlx 0.8 on purpose. The 0.9 string-literal API already forbids the vulnerable shape the probe relies on, so note that too.

### IN-03: M-B-60 suggests `mysql_native_password` as a workaround without noting its status

**File:** `MIGRATION.md:22`
**Issue:** "Moving the account to `mysql_native_password` also avoids the RSA path" is offered as a fallback. That plugin is deprecated and disabled by default from MySQL 8.4 and removed in 9.0, so for newer servers the advice does not work.
**Fix:** Add "(not available by default on MySQL 8.4 and removed in 9.0)", or drop the suggestion.

### IN-04: The sqlx-cli version pin is a hand-copied literal with no drift guard, and the tests use arbitrary sleeps

**File:** `.devcontainer/Dockerfile:106` and `.devcontainer/Dockerfile.dev:156` (also `crates/paladin-memory/tests/sqlx_08_upgrade.rs:170,183,197,232,258,274`, `crates/paladin-storage/tests/sqlx_08_upgrade.rs:199,771`)
**Issue:**
- The comment says the CLI is "pinned to the sqlx version in Cargo.lock", but `--version 0.9.1` is a literal in two files, and nothing fails when the lock moves to 0.9.2.
- The upgrade tests use `sleep(Duration::from_millis(250))` after `drop(store)` to let pool connections close. The assertions do not depend on the sleep, because the readers are read-only. It is arbitrary and adds 250 ms per call, and it could mask a real close-ordering problem if one appears.

**Fix:** Add the Dockerfile pin to the version-string script, or reword the comment to "pinned to the version current at Phase 63". In the tests, replace the sleeps with `pool.close().await` where a handle is available.

---

_Reviewed: 2026-12-08_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
