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
settle_before: phase 71 (maintainer ruling in 70-UAT.md test 3, 2026-12-29)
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
