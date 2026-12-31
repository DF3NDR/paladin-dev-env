---
created: 2026-12-31T16:10:00Z
title: "paladin-cli muster has no LLM analysis and no --execute"
area: cli
severity: minor
files:
  - src/application/cli/commands/muster.rs
  - src/bin/paladin-cli.rs
  - docs/src/appendix/cli-muster.md
owner: v0.12.0 Phase 71 (close or re-home)
resolves_phase: 71
dispositioned_by: phase 70.1 plan 70.1-12 (DOCS-18, FA-70.1-12-c)
---

## Problem

Two functions behind documented flags are stubs. `analyze_task_with_llm` calls no provider, so
`--provider` and `--model` change nothing and the pattern comes from keywords in the task text.
`execute_battalion` runs nothing, so `--execute` saves the file and then ends with exit code 2.

## Evidence

- `analyze_task_with_llm` in `src/application/cli/commands/muster.rs` always returns an error, and
  `run_muster` then calls `analyze_task_with_template`. `build_analysis_prompt` is used by its own
  test only.
- `execute_battalion` in the same file always returns an error.
- `paladin-cli muster --task "Process this generic task" --no-review --execute --output e.yaml`
  writes `e.yaml`, prints "Immediate battalion execution - use 'paladin-cli battalion run'
  manually" and exits with code 2 (run on 2026-12-31).
- `muster --help` still says "LLM provider to use", "Model to use" and "Execute immediately after
  generation".

## What to do

Either implement both (the analysis needs a configured provider, and `--execute` can call what
`battalion run` calls, with an input), or remove the three flags and the two stubs. Removing a flag
makes it a usage error for scripts that pass it, so it needs a CHANGELOG and MIGRATION entry.

An analysis by an LLM would also send text the model chose to `generate_battalion_yaml`. That
function pastes agent names and the reasoning into the file without escaping them, and it relies on
a prompt's first line not starting with a space. Both hold for the fixed texts of today; handle
them before a model's answer reaches the function.
