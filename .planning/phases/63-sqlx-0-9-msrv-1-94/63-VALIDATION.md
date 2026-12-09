---
phase: 63
slug: sqlx-0-9-msrv-1-94
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
# audit-milestone §5.5 distinguishes NOT-VALIDATED (draft) from PARTIAL (validated + nyquist_compliant: false) (#2117)
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-12-07
---

# Phase 63 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.
> Seeded from `63-RESEARCH.md` § Validation Architecture.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust libtest via `cargo test` (tokio `#[tokio::test]`), plus shell guards under `tests/scripts/*_test.sh` |
| **Config file** | none per-crate; coverage floor 82% workspace lines (`cargo llvm-cov --fail-under-lines`, ADR-0006) |
| **Quick run command** | `cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade && cargo test -p paladin-memory --features sqlite --test sqlx_08_upgrade` |
| **Full suite command** | `cargo test -p paladin-storage --features sqlite --lib && cargo test -p paladin-memory --features sqlite --lib` |
| **Estimated runtime** | ~10 seconds after compile (531 + 150 lib tests measured at ~4 s) |

---

## Sampling Rate

- **After every task commit:** Run the quick run command plus `cargo check -p paladin-storage -p paladin-memory --all-targets --all-features`
- **After every plan wave:** Run the full suite command, `./scripts/check-version-strings.sh`, `./scripts/check-advisory-register.sh`, `cargo deny check bans`
- **Before `/gsd-verify-work`:** `cargo check --workspace --all-features --all-targets` on 1.94.0 and 1.97.1, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps`, `make security`, `make api-surface`, all `tests/scripts/*_test.sh` must be green
- **Max feedback latency:** 120 seconds (incremental compile of the two adapter crates plus the quick run)

---

## Per-Task Verification Map

Task IDs are assigned by the planner; the requirement-level map below is the contract each task row must trace to.

> The plans carry guarded forms of the expect-zero checks below (the command must exit 0 and show an
> `sqlx v0.9.` root line before a zero feature count is trusted; Cargo.lock must exist before a zero `rsa`
> count is trusted). Where this table and a PLAN.md differ, the PLAN.md command is the one to run.

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 63-01-T1 | 63-01 | 1 | SEC-12 | T-63-01, T-63-02, T-63-03 | Genuine 0.8.6 Garrison/Vault fixture (3 history rows, no sidecar, sha256 = README); both memory constructors open it with history unchanged (baseline on 0.8.6) | integration | `cargo test -p paladin-memory --features sqlite --test sqlx_08_upgrade` | ❌ W0 (created by this task) | ⬜ pending |
| 63-01-T2 | 63-01 | 1 | SEC-11 (D-02, D-14) | T-63-04 | WAL autocommit and BEGIN IMMEDIATE writers all commit; shared-cache `sqlite::memory:` writers wait (green on 0.8.6) | integration | `for i in 1 2 3; do cargo test -p paladin-storage --features sqlite --test sqlite_writer_contract \|\| exit 1; done` | ❌ W0 (created by this task) | ⬜ pending |
| 63-02-T1 | 63-02 | 1 | SEC-12 | T-63-06, T-63-08 | Genuine 0.8.6 migrator fixture (versions 1-8, 10-14); waypoint constructor, 009-gap and fresh-file cases pass | integration | `cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade` | ❌ W0 (created by this task) | ⬜ pending |
| 63-02-T2 | 63-02 | 1 | SEC-12 | T-63-07 | All seven migrator constructors open the 0.8.6 file, read their seed, history equal | integration | `cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade` | ❌ W0 | ⬜ pending |
| 63-02-T3 | 63-02 | 1 | SEC-12 (D-18, D-17) | T-63-05 | Three inline-DDL stores open a 0.8.6 file; fixtures excluded from the package | integration | `cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade && cargo package --list -p paladin-storage --allow-dirty` | ❌ W0 | ⬜ pending |
| 63-03-T1 | 63-03 | 2 | SEC-10 | T-63-10 | Every MSRV literal is 1.94 (GATE-09 OK); msrv job at 1.94; Dockerfiles at rust:1.97.1 | script | `./scripts/check-version-strings.sh && bash tests/scripts/check-version-strings_test.sh` | ✅ | ⬜ pending |
| 63-03-T1 | 63-03 | 2 | SEC-10 | — | Workspace compiles at the floor | command | `RUSTUP_TOOLCHAIN=1.94.0 CARGO_TARGET_DIR="$SCRATCH/target-msrv-194" cargo check --workspace --all-features --all-targets` | ✅ | ⬜ pending |
| 63-03-T1 | 63-03 | 2 | SEC-11 (D-00b, D-14) | T-63-12, T-63-14 | `sqlx` 0.9.x with runtime-tokio, tls-rustls-ring-webpki, sqlite-bundled, sqlite-unlock-notify; no mysql-rsa, aws-lc-rs, load-extension, deserialize or umbrella sqlite | command | `cargo tree -e features -i sqlx --all-features` (guarded form in the plan) | ✅ | ⬜ pending |
| 63-03-T1 | 63-03 | 2 | SEC-11 (D-04, D-15) | T-63-09 | `libsqlite3-sys` >= 0.39.0 locked and floored; ban present and `bans ok`; `rsa` gone from the lock | command | `cargo deny check bans`; `grep -A1 '^name = "libsqlite3-sys"$' Cargo.lock`; `grep -c '^name = "rsa"$' Cargo.lock` = 0 | ✅ | ⬜ pending |
| 63-03-T1 | 63-03 | 2 | SEC-11 (D-00c) | T-63-10 | Register rows deleted (19/19/10); re-pointed harness 27 passed; scanners green | script | `./scripts/check-advisory-register.sh && bash tests/scripts/check-advisory-register_test.sh && make security` | ✅ (re-pointed in this task) | ⬜ pending |
| 63-03-T1 | 63-03 | 2 | SEC-11 (D-14) | T-63-14 | In-memory shared-cache pool still waits on locks under 0.9 | integration | `cargo test -p paladin-storage --features sqlite --test sqlite_writer_contract` (3 runs) and `cargo test -p paladin-storage --features sqlite --lib assistant::sqlite::tests::concurrent_append_admits_exactly_one_per_version` | ✅ (after 63-01) | ⬜ pending |
| 63-03-T1 | 63-03 | 2 | SEC-12 | T-63-07 | 0.8.6 fixtures open under 0.9 through all ten storage constructors and both memory constructors with history equal (12 + 3 passed) | integration | `cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade && cargo test -p paladin-memory --features sqlite --test sqlx_08_upgrade` | ✅ (after 63-01/63-02) | ⬜ pending |
| 63-04-T1 | 63-04 | 3 | SEC-10, SEC-11, SEC-12 (D-00d, D-12) | T-63-16 | MIGRATION 12.1 M-B-60, 12.2 from_pool rows, 12.3, 12.4, 12.8; CHANGELOGs | script | `make check-migration-allowlist && make check-gates` | ✅ | ⬜ pending |
| 63-04-T2 | 63-04 | 3 | SEC-11 (D-12, D-19) | T-63-15 | Storage README TLS section; docs coherent; tool example binds parameters | script | `make check-gates` | ✅ | ⬜ pending |
| 63-04-T3 | 63-04 | 3 | SEC-11 (D-11) | T-63-17 | Devcontainers pin sqlx-cli 0.9.1 with rustls; scratch install reads the 0.8.6 fixture (13 installed) | command | `grep -c 'cargo install --locked --version 0.9.1 sqlx-cli' .devcontainer/Dockerfile .devcontainer/Dockerfile.dev` | ✅ | ⬜ pending |
| 63-05-T1 | 63-05 | 3 | SEC-10, SEC-11 (D-05, D-16) | T-63-19 | Floor/ban red on a regressed lock; GATE-09 red on a reverted literal and below the floor, green at the floor | scratch negative run | recorded in `63-NEGATIVE-RUNS.md` (plan verify greps the evidence) | ❌ (created by this task) | ⬜ pending |
| 63-05-T2 | 63-05 | 3 | SEC-12, SEC-11 (D-02, D-14) | T-63-19 | Edited 003 migration turns the upgrade tests red; no unlock-notify turns the shared-cache case red; 1 ms busy timeout turns a WAL case red | scratch negative run | recorded in `63-NEGATIVE-RUNS.md` | ❌ (created by Task 1) | ⬜ pending |
| 63-06-T1/T3 | 63-06 | 4 | SEC-10 (D-10), SEC-11 (D-08, D-12) | T-63-22, T-63-24 | Three Dockerfiles build; Postgres suites green with no SKIP; mysql:8.0 matrix matches M-B-60 | docker / human-verify | recorded in `63-CI-EVIDENCE.md`; checkpoint 63-06-T2 for items the environment cannot run | ❌ (created by Task 1) | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `crates/paladin-storage/tests/sqlx_08_upgrade.rs` and `crates/paladin-memory/tests/sqlx_08_upgrade.rs` — SEC-12
- [ ] `tests/fixtures/sqlx-0.8.6/*.db` plus a provenance README in each crate — generated on the 0.8.6 tree before the bump commit, checkpointed and verified with an independent reader
- [ ] A file-backed WAL concurrent-writer test (D-02) next to the existing in-memory one
- [ ] `.gitattributes` (`*.db binary`) and `.gitignore` lines for `*.db-wal`, `*.db-shm`
- [ ] Re-point `tests/scripts/check-advisory-register_test.sh` cases that depend on the `rsa` row
- [ ] Framework install: none

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Docker images build on `rust:1.97.1-slim-bookworm` | SEC-10 | No Docker daemon in the planning environment | `docker build -f Dockerfile .`, `-f Dockerfile.chef`, `-f Dockerfile.server`, or the CI docker jobs |
| Postgres docker-gated suites stay green on 0.9 | SEC-11 (D-08) | Needs a Postgres container | Run the existing `#[ignore]` Postgres suites in CI or with `make test-integration-docker` |
| Negative run: reverted MSRV literal turns GATE-09 red | SEC-10 | Scratch-tree evidence, restored afterwards | Revert `README.md:8` to `1.88` in a scratch tree, expect `MSRV_MISMATCH` |
| Negative run: dropped floor plus downgraded lock turns `make deny` red | SEC-11 (D-05) | Scratch-tree evidence, restored afterwards | Drop the floor, `cargo update -p libsqlite3-sys --precise 0.30.1`, expect `error[banned]` |
| Negative run: an edited shipped migration is detected | SEC-12 | Scratch-tree evidence | Append a line to a copy of `003_*.sql`, expect `VersionMismatch(3)` |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 120s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
