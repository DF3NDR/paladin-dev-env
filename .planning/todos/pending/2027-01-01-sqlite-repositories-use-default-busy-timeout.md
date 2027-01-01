---
created: 2027-01-01T00:00:00Z
title: "Suggestion, not yet an owner decision: SQLite repositories use the 5 second default busy timeout"
area: storage
severity: minor
files:
  - crates/paladin-storage/src/run/sqlite.rs
  - crates/paladin-storage/src/run_schedule/sqlite.rs
  - crates/paladin-storage/src/webhook/sqlite.rs
  - crates/paladin-storage/src/treasury/sqlite.rs
  - crates/paladin-storage/src/assistant/sqlite.rs
owner: repo maintainer
dispositioned_by: phase 70.1 plan 70.1-10, suggested by the orchestrating session; the owner has not ruled on it
---

## Status

**This is the orchestrating session's suggestion. The owner has not decided that anything is to be done.** Their
decision of 2027-01-01 covers the test's pool only. Close this todo if it is not wanted.

## Problem

The run, schedule, webhook, treasury and assistant repositories set no busy timeout, so they use sqlx's default of
5 seconds. The garrison and vault adapters set 30 seconds. On a disk with slow commits, the contract test showed
writers failing with `database is locked` after that 5 second wait, so the product can be affected under heavy
concurrent writes.

**Not measured:** no product repository was exercised. The test uses a WAL database with 32 concurrent writers;
the journal mode and write load of these repositories in a deployment were not checked.

Seen in the tree on 2027-01-01 and not in the runbook's list: the waypoint, run-trace and workflow repositories
set no busy timeout either.

Evidence: `.planning/phases/70.1-pre-release-gap-closure-onboarding-merge-config-docs-k8s-man/70.1-BARE-HOST-EVIDENCE.md`.

## Options

Set a longer timeout in these repositories, make it configurable, or document the limit and close.
