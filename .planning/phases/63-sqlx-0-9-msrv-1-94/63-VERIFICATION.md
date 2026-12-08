---
phase: 63-sqlx-0-9-msrv-1-94
verified: 2026-12-08T20:00:00Z
status: passed
score: 7/7 must-haves verified
behavior_unverified: 0
overrides_applied: 1
overrides:
  - must_have: "libsqlite3-sys locked at 0.39.0 or newer with a manifest floor whose removal turns a check red (ROADMAP SC2)"
    reason: "Removing the floor alone is NOT red in unlocked `make deny` (cargo-deny reads the lock, which still holds 0.40.0). It is red once the lock regresses, because the `libsqlite3-sys:<0.39.0` ban fires (63-NEGATIVE-RUNS run b, deny exit 2 / full check exit 3), and red under `--locked` on a stale lock (run d). 63-CONTEXT D-05/D-16 recorded this reading in advance as the accepted proof for SC2 and ruled out a permanent guard script."
    accepted_by: "63-CONTEXT.md D-16 (discuss-phase decision); the orchestrator or owner should confirm this reading, see Gaps Summary"
    accepted_at: "2026-12-07"
gaps: []
deferred: []
human_verification: []
---

# Phase 63: sqlx 0.9 & MSRV 1.94 Verification Report

**Phase Goal:** The workspace builds, ships and documents on Rust 1.94 and `sqlx` 0.9 as one step, the locked SQLite library is out of the advisory range with a floor that stops it regressing, and every SQLite database an earlier release created still opens.
**Verified:** 2026-12-08
**Status:** passed (with warnings, none of which blocks the goal)
**Re-verification:** No, initial verification

I did not rely on the SUMMARY files. I re-checked the manifests, lock, deny/audit configuration, scripts and tests in the tree at HEAD `f74b8aa`. No non-`.planning` file has changed since `89efc5d`.

## Goal Achievement

### Observable Truths

| # | Truth (ROADMAP success criterion, split into checkable parts) | Status | Evidence |
|---|---------------------------------------------------------------|--------|----------|
| 1 | SC1: The MSRV reads 1.94 in the manifest, the `msrv` CI job, all three Dockerfiles, the devcontainers and the docs literals. The version-string check fails if any one is reverted. `MIGRATION.md` tells a 1.88 consumer what changes. | VERIFIED | `Cargo.toml:17` `rust-version = "1.94"`, inherited by all 10 crates. `ci.yml` `msrv` job: `RUSTUP_TOOLCHAIN: "1.94"`, `dtolnay/rust-toolchain@1.94`, cache key `msrv-1.94`. `Dockerfile:10`, `Dockerfile.chef:10` and `Dockerfile.server:19` are `FROM rust:1.97.1-slim-bookworm`. The devcontainers are `rust:1.97.1`. `scripts/check-version-strings.sh` prints OK at 1.94 across 128 files and 4 MSRV classes. I reverted a Dockerfile `FROM` and a `ci.yml` toolchain literal in a scratch export and the script exited non-zero both times. `MIGRATION.md:55` states the 1.88 to 1.94 raise and what a 1.88 to 1.93 consumer must do. Docker builds: owner-reported PASS for all three files at `c0551e8` (63-CI-EVIDENCE), not re-requested. |
| 2 | SC1 (compile floor): the workspace actually compiles on 1.94.0 | VERIFIED | I ran `RUSTUP_TOOLCHAIN=1.94.0 cargo check -p paladin-storage -p paladin-memory --all-features --all-targets` against a scratch target dir and it exited 0 (the two sqlx-bearing crates). 63-03 records the full-workspace check on 1.94.0 as exit 0. Orchestrator: `make build` OK, `make test` 5672 passed at `89efc5d`. I did not re-run the full suite. |
| 3 | SC2: `sqlx` locks at 0.9.x with `runtime-tokio` and `tls-rustls-ring-webpki`, without `mysql-rsa` | VERIFIED | `Cargo.lock`: `sqlx`, `sqlx-core`, `sqlx-macros`, `sqlx-mysql`, `sqlx-postgres` and `sqlx-sqlite` are all 0.9.1. `Cargo.toml:50` features are `runtime-tokio`, `tls-rustls-ring-webpki`, `sqlite-bundled`, `sqlite-unlock-notify` plus data features. `cargo tree -e features -i sqlx --all-features` shows no `mysql-rsa`, `aws-lc-rs`, `load-extension` or umbrella `sqlite` feature. |
| 4 | SC2: `cargo tree -i libsqlite3-sys` shows 0.39.0 or newer, with a manifest floor whose removal turns a check red | PASSED (override) | The lock holds one `libsqlite3-sys` at 0.40.0. The floor `libsqlite3-sys = ">=0.39.0"` is declared once at workspace level and attached via `dep:libsqlite3-sys` to storage `sqlite`/`mysql`/`postgres` and memory `sqlite`. `deny.toml:105` bans `libsqlite3-sys:<0.39.0`. `cargo deny check` and `cargo audit` both exit 0. The negative runs in `63-NEGATIVE-RUNS.md` show: `cargo update --precise 0.30.1` is refused with the floor present (run a); with the floor removed and the lock regressed, deny is red (runs b, exit 2 and 3). **Caveat:** removing the floor alone is not red in unlocked `make deny` (run d). That is the D-16 reading, see the override. |
| 5 | SC2: the RUSTSEC-2026-0459 row (and the `rsa` row if `rsa` leaves the lock) is deleted from the three mirrored files, with `make security` passing | VERIFIED | `rsa` is absent from `Cargo.lock` (0 package entries). `RUSTSEC-2026-0459` and `RUSTSEC-2023-0071` have no active row in `SECURITY-EXCEPTIONS.md`, `deny.toml` or `.cargo/audit.toml`. The only remaining mentions are historical count-note prose and the ban's reason string. `scripts/check-advisory-register.sh` reports 19 register rows against 19 `deny.toml` and 10 `audit.toml` entries. `make security` is `audit deny`, and I ran `cargo audit` (exit 0, 12 allowed warnings) and `cargo deny check` (exit 0). |
| 6 | SC3: a SQLite database created on sqlx 0.8.6 opens and migrates cleanly under 0.9 for every migrator, proven by a test that starts from a 0.8-era database | VERIFIED | I ran the tests on the 0.9.1 tree. `cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade`: 12 passed, 2 ignored generators. `cargo test -p paladin-memory --features sqlite --test sqlx_08_upgrade`: 3 passed, 1 ignored generator. They cover all 7 storage SQLite `sqlx::migrate!` migrators (waypoint, run, assistant, run_schedule, webhook, run_trace, treasury), the 3 inline-DDL stores (`SqliteStore`, workflow, user), `SqliteGarrison` and `SqliteVault`. The tests include the 009 gap (13 history rows) and a fresh-file case. **Fixtures are genuine 0.8.6 output:** the generating parent `6733c06` locks sqlx 0.8.6, and every committed `.db` carries SQLite header version 3046000 (libsqlite3-sys 0.30.1's bundled SQLite). No test, fixture or migration changed across the lock move (63-03 empty diff). The tests go red when a migration is edited (negative runs h and h': "migration 3 was previously applied but has been modified"). |
| 7 | Plan truth (SEC-11, D-02/D-14): SQLite writer behaviour is preserved under sqlx 0.9 (shared-cache `sqlite::memory:` writers wait on table locks; WAL writers do not hit BUSY) | VERIFIED | I ran `cargo test -p paladin-storage --features sqlite --test sqlite_writer_contract`: 3 passed. The negative runs show the contract goes red without `sqlite-unlock-notify` (`(code: 262) database table is locked`, 3 of 3 runs) and with a 1 ms busy timeout (`(code: 5) database is locked`, 3 of 3 runs). The code-review pass independently reproduced the unlock-notify red run. |

**Score:** 7/7 truths verified, one by recorded override. 0 are present-but-behavior-unverified: truths 6 and 7 are behavior-dependent and each has a passing behavioral test that I ran and a recorded red run.

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `Cargo.toml` | rust-version 1.94, sqlx 0.9 features, libsqlite3-sys floor | VERIFIED | Lines 17, 50 and 54 as above |
| `Cargo.lock` | sqlx 0.9.1, libsqlite3-sys 0.40.0, no rsa | VERIFIED | Greps above |
| `deny.toml`, `.cargo/audit.toml`, `SECURITY-EXCEPTIONS.md` | rows retired, ban added | VERIFIED | Register guard 19/19/10 |
| `crates/paladin-{storage,memory}/Cargo.toml` | floor wired through feature `dep:` edges; fixtures excluded from the package | VERIFIED | Lines read. `cargo tree -i libsqlite3-sys` lists both crates as direct edges. The review pass confirmed the `cargo package --list` exclusion. |
| `crates/paladin-{storage,memory}/tests/sqlx_08_upgrade.rs` and 3 fixtures | genuine 0.8.6 fixtures plus constructor-level tests | VERIFIED | Run green; headers checked |
| `crates/paladin-storage/tests/sqlite_writer_contract.rs` | D-02 contract | VERIFIED | Run green |
| `Dockerfile`, `Dockerfile.chef`, `Dockerfile.server`, `.devcontainer/Dockerfile*` | 1.97.1 toolchain; sqlx-cli 0.9.1 pinned | VERIFIED | Lines read |
| `MIGRATION.md` 12.1 M-B-60, 12.2 `from_pool` rows, 12.3, 12.4 | consumer statements | VERIFIED (accuracy warnings below) | Content present and substantive |
| `63-NEGATIVE-RUNS.md`, `63-CI-EVIDENCE.md` | recorded evidence | VERIFIED | Present, with SHAs and exit codes |

### Key Link Verification

| From | To | Via | Status | Details |
|------|----|-----|--------|---------|
| workspace `libsqlite3-sys` floor | storage and memory `sqlite` features | `dep:libsqlite3-sys` | WIRED | `cargo tree -i libsqlite3-sys` shows both as direct dependents |
| `deny.toml` ban | lock | `cargo deny check bans` | WIRED | Ban evaluates green at 0.40.0. The code-review pass showed a widened bound reports `libsqlite3-sys = 0.40.0 is explicitly banned`. |
| MSRV literals | `scripts/check-version-strings.sh` | classes 5-8 | WIRED | Revert of a Dockerfile literal and of a `ci.yml` toolchain literal both exit non-zero (scratch export) |
| register rows | `scripts/check-advisory-register.sh` | 3-file mirror | WIRED | Passes at 19/19/10 |

### Data-Flow Trace (Level 4)

Not applicable. The phase delivers dependency, toolchain and test infrastructure, not dynamic-data-rendering artifacts.

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| 0.8.6 storage DBs open under 0.9 | `cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade` | 12 passed, 2 ignored | PASS |
| 0.8.6 memory DBs open under 0.9 | `cargo test -p paladin-memory --features sqlite --test sqlx_08_upgrade` | 3 passed, 1 ignored | PASS |
| Writer contract under sqlx 0.9 | `cargo test -p paladin-storage --features sqlite --test sqlite_writer_contract` | 3 passed | PASS |
| Compile at the 1.94.0 floor | `RUSTUP_TOOLCHAIN=1.94.0 cargo check -p paladin-storage -p paladin-memory --all-features --all-targets` | exit 0 | PASS |
| Version-string gate, clean tree | `bash scripts/check-version-strings.sh` | OK at 1.94 | PASS |
| Version-string gate, reverted literal | scratch export with Dockerfile `FROM` reverted, then `ci.yml` toolchain reverted | failure report; exit 1 on the `ci.yml` case | PASS (gate bites) |
| Advisory register | `bash scripts/check-advisory-register.sh` | 19/19/10 | PASS |
| Security gates | `cargo deny check`; `cargo audit` | exit 0; exit 0 | PASS |
| Formatting | `cargo fmt --check` | exit 0 | PASS |

### Probe Execution

SKIPPED: the phase declares no `probe-*.sh` files.

### Requirements Coverage

Every requirement ID found in the PLAN frontmatter appears in `REQUIREMENTS.md`. Cross-reference: plan 01 lists SEC-11 and SEC-12; plan 02 SEC-12; plans 03, 04 and 05 SEC-10, SEC-11 and SEC-12; plan 06 SEC-10 and SEC-11. `REQUIREMENTS.md` maps exactly SEC-10, SEC-11 and SEC-12 to Phase 63, so there are no orphaned requirements.

| Requirement | Source Plans | Description | Status | Evidence |
|-------------|--------------|-------------|--------|----------|
| SEC-10 | 63-03, 63-04, 63-05, 63-06 | MSRV 1.94 in manifest, `msrv` job, all three Dockerfiles, devcontainers, every docs literal, with a MIGRATION note | SATISFIED | Truths 1 and 2. Residual stale literals are non-guarded prose, see Anti-Patterns (IN-01). |
| SEC-11 | 63-01, 63-03, 63-04, 63-05, 63-06 | sqlx 0.9.x with `runtime-tokio` + `tls-rustls-ring-webpki`, `mysql-rsa` off, `libsqlite3-sys` >= 0.39.0 with a floor, rows deleted | SATISFIED | Truths 3, 4, 5 and 7 |
| SEC-12 | 63-01, 63-02, 63-03, 63-04, 63-05 | A 0.8.6 SQLite database opens and migrates under 0.9 for every migrator, proven by a test | SATISFIED | Truth 6 |

### Anti-Patterns Found

No `TBD`, `FIXME` or `XXX` was added in any non-`.planning` file changed since `03a9053`. I found no `AssertSqlSafe`, no stub and no hollow wiring.

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| `crates/paladin-llm/Cargo.toml` | 61 | Comment still says "MSRV 1.88" | Info | Stale comment; the version-string gate does not cover manifest comments |
| `.devcontainer/FILES.md`, `SETUP_COMPLETE.md`, `REBUILD_INSTRUCTIONS.md`, `CI-CD.md` | various | Name Rust 1.93 | Info | Predate the phase; descriptive docs rather than MSRV literals; unguarded |
| `docs/src/appendix/cli-setup-check.md`, `cli-usage.md` | 58, 72, 219, 259, 227 | `rustc 1.88.0` in sample CLI output | Info | Sample tool output, not an MSRV claim |
| `fixtures/codeql-probe/Cargo.toml` | 43-47 | Comment says it mirrors the root sqlx line, but it is frozen at 0.8 | Info | Independent excluded workspace; no build impact (review IN-02) |

### Warnings (follow-ups; none fails a must-have)

**W1. WR-01 (confirmed). The MySQL TLS guidance recommends `ssl-mode=required`, which does not authenticate the server.**
- I read `sqlx-mysql-0.9.1/src/connection/tls.rs:60-67`. `accept_invalid_certs` is true unless the mode is `VerifyCa` or `VerifyIdentity`, and `accept_invalid_hostnames` is true unless it is `VerifyIdentity`. So `required` and the default `preferred` encrypt but accept any certificate.
- `crates/paladin-storage/README.md:34` and `MIGRATION.md` M-B-60 and checklist item 11 say "`ssl-mode=required` or stronger" and "(or `verify_ca` / `verify_identity`)". The wording is not false, since it does list the verifying modes. It lists `required` first, and it implies `required` is sufficient for the full-authentication password exchange that TLS now carries.
- **It does not change goal achievement.** SC1 asks that `MIGRATION.md` tell a consumer what changes. It does, and the underlying fact (no RSA backend, so TLS is needed) is correct and was measured on `mysql:8.0`. The shipped code and config have no defect here.
- It is a security-guidance defect in a document users follow, so I recommend a docs fix before release rather than leaving it to an unrelated phase. The change is to recommend `verify_ca` or `verify_identity` and to state that `required` and `preferred` accept any certificate. It touches `README.md` (storage), `MIGRATION.md` and the storage `CHANGELOG.md`.

**W2. WR-02 (confirmed). The MIGRATION 12.3 lock delta is not complete.** I diffed the package lists of `Cargo.lock` at `03a9053` and at HEAD. The lock also drops `etcetera 0.8.0`, `const-oid 0.9.6`, `hashlink 0.10.0` and `webpki-roots 0.26.11` (among others) that the bullet does not list. This is accuracy of prose only. Either regenerate the list or reword it as "the notable packages".

**W3. WR-03 (reported by the review, not re-checked by me). The fixture READMEs give a reproduction recipe that cannot work.** They say to check out the generating commit and run the generator, but the generator test file is added by the fixture commit, not the generating parent. The generators are also inert on the current lock by design. The fixtures themselves are verified genuine (above).

**W4. WR-04 (reported by the review, not re-checked by me). A docs snippet uses the panicking `Row::get`.** The rewritten DB tool example in `docs/src/user-guides/tool-integration.md:657-659` calls `Row::get` on data that can be NULL or mismatched. It is example code that users copy. Switch it to `try_get` and propagate the error.

**W5. Pre-existing carry-over, not a Phase 63 gap: `tests/scripts/check-migration-allowlist_test.sh` fails 2 of 51.**
- I reproduced this at HEAD: "2/51 assertion(s) failed". The cause is that the real-tree assertions still expect an empty MIGRATION 12.2 register and empty semver allowlist, which Phase 62-06 (`49abe51`) stopped being true by registering 11 rows. `git log` shows the test file was last touched by earlier phases (`336c320` is the latest, a Phase 60 docs commit), and 63-03 reproduced the identical 2/51 on a clean export of the pre-phase commit.
- Judgement: it is a carry-over from Phase 62, not caused by Phase 63 and not part of the Phase 63 goal or success criteria. One 63-03 verify line (`make test-shell-guards` exits 0) was therefore unmeetable. The executor was right to leave it out of the single atomic lock-move commit and to log it in `deferred-items.md`.
- It is still a live problem. `ci.yml:256` runs `make test-shell-guards`, so that CI step will fail on this branch until the test is updated. No later roadmap phase claims it (I did not find it in the Phase 64 to 71 entries). The owner should fix it before merging or opening the milestone PR.

**W6. Bookkeeping for the orchestrator.** `ROADMAP.md` line 286 still shows `- [ ] **Phase 63 ...`, and the progress table line 735 reads `0/TBD | Not started`. `REQUIREMENTS.md` already marks SEC-10, SEC-11 and SEC-12 Complete. The six plan checkboxes are `[x]`.

**W7. Evidence strength.** The Docker builds (3), the 182-test Postgres contract suite on `postgres:16-alpine`, and the `mysql:8.0` TLS matrix are owner-reported local runs at `c0551e8`. They are not executor-observed, and there is no CI run URL. I accepted them and did not request them again. The CI `Docker Build` and `Postgres Storage Contract Suites (live server)` jobs remain the real merge gates on the pull request.

## Human Verification Required

None. The owner-reported Docker, Postgres and `mysql:8.0` results are already recorded in `63-CI-EVIDENCE.md`. No behavior-dependent truth is left without behavioral evidence.

## Gaps Summary

No gaps. All three ROADMAP success criteria and all plan truths are achieved in the code at HEAD.

One item needs an owner or orchestrator nod and is recorded as an override. Success criterion 2 reads "a manifest floor whose removal turns a check red". Taken literally and in isolation, removing the floor is not red in unlocked `make deny`, because the lock still holds 0.40.0. The check goes red when the lock regresses (the ban), and under `--locked` on a stale lock. `63-CONTEXT.md` D-05 and D-16 decided up front that the recorded negative run is the proof for this criterion, and the executor flagged it again in `63-NEGATIVE-RUNS.md`. I accepted that reading. If the owner wants floor removal alone to be red, that needs a new guard script, which is outside this phase's plan.

Weighing WR-01 to WR-04: none of them breaks a must-have, and WR-01 is the one worth fixing before release. The carry-over test failure (W5) is a Phase 62 leftover that should be closed before the CI run for this branch can be green.

---

_Verified: 2026-12-08_
_Verifier: Claude (gsd-verifier)_
