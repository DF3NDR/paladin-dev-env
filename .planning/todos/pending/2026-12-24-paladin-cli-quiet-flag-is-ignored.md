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
