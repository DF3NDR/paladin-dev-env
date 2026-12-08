---
phase: 63-sqlx-0-9-msrv-1-94
fixed_at: 2026-12-08T00:00:00Z
review_path: /home/user/paladin-dev-env/.planning/phases/63-sqlx-0-9-msrv-1-94/63-REVIEW.md
iteration: 1
findings_in_scope: 4
fixed: 4
skipped: 0
status: all_fixed
---

# Phase 63: Code Review Fix Report

**Fixed at:** 2026-12-08
**Source review:** /home/user/paladin-dev-env/.planning/phases/63-sqlx-0-9-msrv-1-94/63-REVIEW.md
**Iteration:** 1

**Summary:**
- Findings in scope: 4
- Fixed: 4
- Skipped: 0

## Fixed Issues

### WR-01: MySQL TLS guidance names `ssl-mode=required` as a safe setting, but it does not authenticate the server

**Files modified:** `MIGRATION.md`, `CHANGELOG.md`, `crates/paladin-storage/README.md`, `crates/paladin-storage/CHANGELOG.md`
**Commit:** 5391857
**Applied fix:** Confirmed against sqlx-mysql 0.9.1 (`connection/tls.rs`): `accept_invalid_certs` is true for every mode except `verify_ca` and `verify_identity`, and `accept_invalid_hostnames` is true for every mode except `verify_identity`. The accepted spellings come from `MySqlSslMode::from_str` (case-insensitive `verify_ca`, `verify_identity`) and the URL keys `ssl-mode` / `sslmode`, `ssl-ca` / `sslca`. M-B-60's Required action column and checklist item 11 now recommend `ssl-mode=verify_identity`, or `verify_ca` with `ssl-ca` where the host name cannot be verified. They say plainly that `required` and `preferred` encrypt but accept any server certificate, so they do not protect the password from an active man-in-the-middle. The storage README and the storage and root CHANGELOGs got the same change. The root CHANGELOG line also named `required`, so it was fixed too. The M-B-60 measurement sentence now records the 2026-12-08 `mysql:8.0` container result (8.0.45, cold cache) for `required`, `preferred` and `disabled`. It does not claim `verify_ca` was repeated, because the container matrix did not cover it. The 12.2 register table and the allowlist are untouched.

### WR-02: MIGRATION 12.3 lock-delta claim does not match the `Cargo.lock` change

**Files modified:** `MIGRATION.md`
**Commit:** 89f4831
**Applied fix:** Computed the delta by `(name, version)` from `git show 6733c06:Cargo.lock` against the current `Cargo.lock`: 38 entries leave and 19 enter. The bullet now lists, in addition to the original 4 added, 12 removed and 12 version moves: `etcetera` 0.11.0, `md-5` 0.11.0 and `hmac` 0.13.0 added beside retained versions, and 14 older versions dropped while a newer one stays locked. Those 14 are `const-oid` 0.9.6, `hashlink` 0.10.0, `redox_syscall` 0.8.0, `etcetera` 0.8.0, `webpki-roots` 0.26.11, `windows-sys` 0.48.0, `windows-targets` 0.48.5 and the seven `windows_*` 0.48.5 packages. It also states the trust-store fact. `webpki-roots` 0.26.11 was a wrapper whose only dependency was 1.0.10, and `sqlx-core` 0.9.1 depends on 1.0.10 directly. The counts reconcile: 12 + 14 + 12 = 38 removed and 4 + 12 + 3 = 19 added.

### WR-03: Fixture READMEs promise reproduction from a commit that does not contain the generator

**Files modified:** `crates/paladin-memory/tests/fixtures/sqlx-0.8.6/README.md`, `crates/paladin-storage/tests/fixtures/sqlx-0.8.6/README.md`
**Commit:** 327ede3
**Applied fix:** Both READMEs now have a "Reproducing the bytes" section: check out the generating (parent) commit in a scratch worktree, run `git checkout <adding commit> -- <test file>`, then run the generator command. Each provenance table gained a row naming the adding commit (memory `313581bb`, storage migrator `1a338b16`, inline-DDL `64d05251`; I verified each contains the generator function and does not change `Cargo.lock`). Both READMEs now say the `#[ignore]` generators are inert on a sqlx 0.9 lock because they assert the lock reads `0.8.6` and the fixture does not exist. The `.db` fixtures and all sha256 values are unchanged (re-checked after the edit).

### WR-04: The rewritten DB tool example calls the panicking `Row::get` on model-reachable data

**Files modified:** `docs/src/user-guides/tool-integration.md`
**Commit:** 62fbc58
**Applied fix:** Replaced the three `row.get` calls with `row.try_get`, collected into `Result<Vec<_>, _>`, with the error mapped to `ArsenalError::TransportError`. That variant exists in `crates/paladin-core/src/platform/container/arsenal/core.rs`, and the snippet already used it for the query error. The block is `rust,ignore` and is not compiled by any crate or mdBook test, so I compiled the same code in a scratch crate against sqlx 0.9.1 (`cargo check --offline`), and it passes.

## Verification

All of these ran after the last commit:
- `make check-migration-allowlist`: exit 0
- `make check-gates`: exit 0
- `make check-changelogs`: exit 0
- `scripts/check-version-strings.sh`: exit 0
- `tests/scripts/check-migration-allowlist_test.sh`: 2/51 failed, the same as before the edits and none new.

No Rust source file was modified, so `cargo fmt` and the crate tests were not re-run.

## Notes for the orchestrator

- I worked directly on `claude/inspiring-rubin-pf3kvg` and did not create the agent's usual temporary worktree or branch, following your instruction not to create branches. No sentinel was written.
- Commit trailers use `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`, which is the attribution my session's system reminder specifies and the model I am. Your message asked for `Claude Opus 5.5`. I did not use that name because it would misattribute the commits. Amend the trailers if you want a different name.

---

_Fixed: 2026-12-08_
_Fixer: Claude (gsd-code-fixer)_
_Iteration: 1_
