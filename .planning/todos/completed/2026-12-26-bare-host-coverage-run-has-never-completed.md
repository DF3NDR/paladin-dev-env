---
created: 2026-12-26T22:00:00Z
title: "No bare-host coverage run has completed: two sqlite_writer_contract tests fail with database is locked"
area: coverage
severity: major
files:
  - crates/paladin-storage/tests/sqlite_writer_contract.rs
  - scripts/coverage.sh
  - docs/src/contributing/testing-guide.md
owner: repo maintainer
dispositioned_by: phase 70 plan 70-11 (CIREL-12)
---

## Problem

The one recorded bare-host walk (2026-12-26, commit `c3621020`) got `make coverage` to run against the test
stack and then failed, so a contributor without the devcontainer has not yet been shown able to reproduce
CI's figure.

## Evidence

`70-CI-EVIDENCE.md`, "Bare-host coverage walk (CIREL-12)".

- `wal_file_autocommit_writers_all_commit` failed 11 of 3200 writes, and
  `wal_file_begin_immediate_writers_all_commit` failed 3 of 3200, with SQLite code 5, "database is locked".
  Both wait at most 5 seconds (`BUSY_TIMEOUT`). CI's `Coverage` job passes them.
- Whether this is deterministic on that host, or depends on instrumentation or load, is unknown. The re-run
  that was tried omitted `--features sqlite` and ran no test.
- `cargo test` stopped at that target, so later targets did not run and may hold more failures.
- Before that, `target/llvm-cov-target` could not be created (permission denied) until ownership of `target/`
  was changed. Who owned it, and why, is not on record.
- The host had `cargo-llvm-cov` 0.7.1, not the pinned 0.8.7, and no `redis-cli`.

## What to do

On that host, at the current head, with the test stack up and `cargo-llvm-cov` 0.8.7:

1. `cargo test -p paladin-storage --features sqlite --test sqlite_writer_contract -- --test-threads=1`, a few
   times.
2. `cargo llvm-cov -p paladin-storage --features sqlite --test sqlite_writer_contract -- --test-threads=1`, the
   same under instrumentation.
3. `make coverage`, and if it completes record the `Lines:` figure and update the testing guide.

Then decide whether the contract's timeout is too tight for a slow disk or the failure shows a real defect. Do
not loosen the test before knowing which.

## Resolution (2027-01-01, plan 70.1-10)

The cause is established and the maintainer has decided. **The plain `make coverage` still does not complete on
that host.**

- Walk of 2026-12-31, commit `24730593eea221bf2f85a39eb29a41d3354c6d3e`, `cargo-llvm-cov` 0.8.7: on disk the two
  tests failed in every run; with `TMPDIR=/dev/shm` they passed in every run.
- `TMPDIR=/dev/shm make coverage` measured `Lines: 188590/201775 = 93.47%`.
- Cause: slow disk commits. Decision: option (b), set SQLite `synchronous` to normal in the test's pool.
- The change is not made. It is filed as
  `.planning/todos/pending/2027-01-01-sqlite-writer-contract-synchronous-normal.md`.
- Record: `.planning/phases/70.1-pre-release-gap-closure-onboarding-merge-config-docs-k8s-man/70.1-BARE-HOST-EVIDENCE.md`.
