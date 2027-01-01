---
created: 2027-01-01T00:00:00Z
title: "Set SQLite synchronous to normal in the sqlite_writer_contract pool, so make coverage completes on a slow disk"
area: coverage
severity: major
files:
  - crates/paladin-storage/tests/sqlite_writer_contract.rs
  - docs/src/contributing/testing-guide.md
  - .planning/codebase/CONCERNS.md
owner: repo maintainer
dispositioned_by: phase 70.1 plan 70.1-10 (CIREL-13), maintainer's decision (b) of 2027-01-01
---

## Problem

On the maintainer's host the plain `make coverage` stops at `wal_file_autocommit_writers_all_commit` and
`wal_file_begin_immediate_writers_all_commit` with `database is locked`. Both pass with the database on
memory-backed storage. The cause is slow disk commits: one synchronous 4 KiB write took 13.45 ms, and the tests
wait at most 5 seconds.

Evidence: `.planning/phases/70.1-pre-release-gap-closure-onboarding-merge-config-docs-k8s-man/70.1-BARE-HOST-EVIDENCE.md`.

## Decision

The maintainer chose option (b) on 2027-01-01: set SQLite's `synchronous` to normal in the test's pool, because
the contract is about waiting and not about durability. No reason beyond the option's own wording was given.

## Solution

In `wal_pool`, set `synchronous` to normal on the connect options. SQLite documents that in WAL mode this setting
does not sync on each commit, so it is expected to remove the cost measured above. That has **not** been tried on
the maintainer's host or anywhere else. Leave the 5 second busy timeout and the workload as they are.

## Done when

- The change is in and CI's `Coverage` job passes.
- The maintainer's plain `make coverage` completes on the same host, without `TMPDIR`. An agent run does not
  stand in for this.
- The testing guide's `database is locked` entry and the `CONCERNS.md` entry say what that run showed.
