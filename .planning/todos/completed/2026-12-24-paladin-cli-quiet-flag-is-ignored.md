---
created: 2026-12-24T20:20:00Z
title: "paladin-cli accepts --quiet and ignores it"
area: cli
severity: minor
files:
  - src/bin/paladin-cli.rs
  - src/application/cli/formatters/output.rs
owner: unassigned
dispositioned_by: phase 70 plan 70-02 (D-23)
---

## Problem

`--quiet` is declared as a global flag, "Enable quiet mode (minimal output)", and every subcommand
shows it in `--help`. The binary reads it into an unused variable, so it changes nothing. A CI job
that passes it gets the full output and no warning.

## Evidence

- `src/bin/paladin-cli.rs:28-30` declares the flag; line 156 is `let _quiet = cli.quiet;` and the
  value is not used again. Line 157 does the same with the global `--verbose`.
- `paladin-cli setup-check` and `paladin-cli setup-check --quiet` print identical stdout (compared
  with `cmp` on 2026-12-24).
- `OutputFormatter::quiet()` and `set_quiet` exist in
  `src/application/cli/formatters/output.rs`, but the commands build `OutputFormatter::new()`.

## What to do

Either honour the flag (pass it to the commands and their formatters, and say which lines survive)
or remove it from the parser. Removing it makes `--quiet` a usage error for scripts that pass it,
so it needs a CHANGELOG and MIGRATION entry. Check the global `--verbose` at the same time.

## Resolution

Closed 2026-12-31 by Phase 70.1 (HYG-13). The flag is honoured, not removed, so no script that
passes it breaks.

The contract:

1. stdout carries the requested result and nothing else.
2. Errors and warnings go to stderr. Exit codes do not change.
3. JSON, Mermaid, DOT and YAML output is the same with and without the flag.
4. `--quiet` wins over `--verbose`.
5. Without a flag the output is unchanged.

- Plan 70.1-06: the binary sets one output mode from `--quiet` and the global `--verbose`;
  `setup-check`, `features`, `council`, `muster` and `onboarding` follow it. It also fixed
  `paladin-cli features` not printing its table, the one change to output without a flag.
- Plan 70.1-07: `agent`, `maneuver`, `battalion`, `arsenal` and the export confirmation of
  `graph` and `run` follow it, and `docs/src/appendix/cli-usage.md` states it under "Quiet and
  verbose output".

One thing stays outside the flag's reach: a Maneuver run asks for its input on a terminal, so its
output cannot be captured (todo `2026-12-31-maneuver-run-needs-a-terminal-for-its-input.md`).
