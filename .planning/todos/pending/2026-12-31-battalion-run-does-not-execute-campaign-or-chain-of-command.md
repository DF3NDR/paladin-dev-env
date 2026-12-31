---
created: 2026-12-31T18:31:17Z
title: "paladin-cli battalion run does not execute a Campaign or a Chain of Command"
area: cli
severity: minor
files:
  - src/application/cli/commands/battalion.rs
  - docs/src/appendix/cli-usage.md
  - tests/cli/doc_yaml_load_test.rs
owner: v0.12.0 Phase 71 (close or re-home)
resolves_phase: 71
dispositioned_by: phase 70.1 plan 70.1-14 (DOCS-18, FA-70.1-14-a)
---

## Problem

`battalion run` loads a `campaign` or `chain-of-command` file, checks it, and stops with an error.
`battalion new` writes templates for both, so the CLI produces files it cannot run.

## Evidence

- `src/application/cli/commands/battalion.rs`, `handle_battalion_run`, lines 196-207 (at commit
  `b7fec10`): both match arms discard the loaded configuration and return
  "Campaign execution not yet implemented in CLI. See Task 7.0" or
  "Chain of Command execution not yet implemented in CLI. See Task 7.0".
- "See Task 7.0" points at an internal task list and means nothing to a user.
- The library runs both: `CampaignExecutionService` and `ChainOfCommandExecutionService` in
  `crates/paladin-battalion/src/`.

## What to do

Decide whether the CLI is to run these two types. If it is, wire them to the two services, as
`execute_formation` is wired. If it is not, say so in the error in words a user can act on, and
drop the pointer to Task 7.0. Either way update the table "What each type does" in
`docs/src/appendix/cli-usage.md`; `the_type_table_matches_the_binary` fails until it agrees.
