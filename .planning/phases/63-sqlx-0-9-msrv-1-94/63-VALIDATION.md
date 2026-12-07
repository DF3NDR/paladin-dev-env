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

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| TBD | TBD | TBD | SEC-10 | — | Every MSRV literal is 1.94; a reverted literal fails | script | `./scripts/check-version-strings.sh && bash tests/scripts/check-version-strings_test.sh` | ✅ | ⬜ pending |
| TBD | TBD | TBD | SEC-10 | — | Workspace compiles at the floor | command | `RUSTUP_TOOLCHAIN=1.94.0 cargo check --workspace --all-features --all-targets` | ✅ | ⬜ pending |
| TBD | TBD | TBD | SEC-11 | — | `sqlx` 0.9.x with the exact feature set, no `mysql-rsa` | command | `cargo tree -e features -i sqlx` | ✅ | ⬜ pending |
| TBD | TBD | TBD | SEC-11 | — | `libsqlite3-sys` >= 0.39.0 and `rsa` gone from the lock | command | `cargo tree -i libsqlite3-sys`; `cargo tree -i rsa` (no match) | ✅ | ⬜ pending |
| TBD | TBD | TBD | SEC-11 | — | Ban is red if the lock regresses | command | `cargo deny check bans` (green); scratch negative run (red, exit 2) | ❌ W0 (ban added in phase) | ⬜ pending |
| TBD | TBD | TBD | SEC-11 | — | Register rows deleted; guard and scanners green | script | `./scripts/check-advisory-register.sh && bash tests/scripts/check-advisory-register_test.sh && make security` | ✅ (test needs re-pointing) | ⬜ pending |
| TBD | TBD | TBD | SEC-11 | — | In-memory shared-cache pool still waits on locks | unit | `cargo test -p paladin-storage --features sqlite --lib assistant::sqlite::tests::concurrent_append_admits_exactly_one_per_version` | ✅ | ⬜ pending |
| TBD | TBD | TBD | SEC-11 (D-02) | — | File-backed WAL concurrent writers all commit | unit | `cargo test -p paladin-storage --features sqlite --lib concurrent_writers_wal_file` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | SEC-12 | — | Seven storage constructors open a 0.8.6 file; history equal; seeded rows readable | integration | `cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | SEC-12 | — | `SqliteGarrison::connect` and `SqliteVault::new` open a 0.8.6 file | integration | `cargo test -p paladin-memory --features sqlite --test sqlx_08_upgrade` | ❌ W0 | ⬜ pending |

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
