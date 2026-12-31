---
created: 2026-12-31T18:31:17Z
title: "paladin-cli battalion run of a Maneuver needs a terminal for its input"
area: cli
severity: minor
files:
  - src/application/cli/commands/battalion.rs
  - src/application/cli/interactive/utils.rs
  - docs/src/appendix/cli-usage.md
owner: v0.12.0 Phase 71 (close or re-home)
resolves_phase: 71
dispositioned_by: phase 70.1 plan 70.1-14 (DOCS-18, FA-70.1-14-b)
---

## Problem

Formation, Phalanx and Conclave read one line from standard input, so a script can pipe the input
in. A Maneuver asks with an interactive prompt and stops when there is no terminal, so a script
cannot run one or capture its result.

## Evidence

- `src/application/cli/commands/battalion.rs`, `execute_maneuver`, lines 890-892 (at commit
  `b7fec10`): `prompt_for_input("Enter input for maneuver")`.
- `src/application/cli/interactive/utils.rs`, `ensure_tty`, lines 9-18: "Interactive prompts
  require a TTY environment (not supported in pipes or scripts)".
- `the_input_column_matches_the_binary` in `tests/cli/doc_yaml_load_test.rs` sees that error.

## What to do

This is FA-70.1-07-c, and the choice is the owner's, because it changes what the command accepts:
read one line from standard input when there is no terminal, as the three other types do, or keep
the command as it is and close this todo. After a change, update the table "What each type does" in
`docs/src/appendix/cli-usage.md`, and the two comments in
`docs/src/user-guides/maneuver-flow-dsl.md` and the note in `docs/src/appendix/flow-dsl-guide.md`.
