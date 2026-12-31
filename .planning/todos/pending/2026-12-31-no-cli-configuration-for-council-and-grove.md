---
created: 2026-12-31T16:15:00Z
title: "paladin-cli has no configuration file for Council and Grove"
area: cli
severity: minor
files:
  - src/application/cli/config/battalion_config.rs
  - src/application/cli/commands/battalion.rs
  - docs/src/appendix/council.md
  - docs/src/appendix/grove.md
owner: v0.12.0 Phase 71 (close or re-home)
resolves_phase: 71
dispositioned_by: phase 70.1 plan 70.1-12 (DOCS-18, FA-70.1-12-b)
---

## Problem

`BattalionYamlConfig` has no `council` and no `grove` type, so `paladin-cli battalion run` cannot
read a configuration of either pattern. Both patterns exist in the library. `paladin-cli council`
runs a discussion, but it takes flags and reads no file, and no command routes through a Grove.

## Evidence

- `src/application/cli/config/battalion_config.rs`: the variants are Formation, Phalanx, Campaign,
  Chain of Command, Conclave and Maneuver.
- Five files in `examples/cli_configs/` had those types and told the reader to run them with
  `battalion run`. Plan 70.1-12 removed them:
  `council_basic.yaml`, `council_moderated.yaml`, `grove_keyword.yaml`, `grove_llm.yaml`,
  `grove_semantic.yaml`.
- Commit `00f181f97837b899fab03751db2e498822c26cd3`, the parent of the removal, still holds them. To read one:
  `git show 00f181f97837b899fab03751db2e498822c26cd3:examples/cli_configs/council_basic.yaml`.

## What to do

Decide whether the CLI is to run these patterns. If it is, add the two types to the loader and to
`battalion run`, restore the files from that commit, and check each against the new schema: they
were never loaded by any code, and their usage lines pass flags the command does not have (`-i`,
`--format`). If it is not, close this todo.
