---
created: 2026-12-31T18:31:17Z
title: "paladin-cli battalion run loads settings it does not apply, without a warning"
area: cli
severity: minor
files:
  - src/application/cli/commands/battalion.rs
  - src/application/services/paladin/paladin_builder.rs
  - src/application/services/paladin/paladin_execution_service.rs
  - src/application/cli/commands/agent.rs
  - docs/src/appendix/cli-usage.md
  - docs/src/appendix/cli-muster.md
  - tests/cli/doc_yaml_load_test.rs
owner: v0.12.0 Phase 71 (close or re-home)
resolves_phase: 71
dispositioned_by: phase 70.1 plan 70.1-14 (DOCS-18, FA-70.1-14-c)
---

## Problem

A battalion file can hold settings that load without an error and then do nothing. An operator can
believe that memory, tools or a time limit are in force when they are not. `provider.type` was the
most serious of these; since 2026-12-31 another provider than `openai` is refused, and what is
left of it has its own todo, `2026-12-31-battalion-run-sends-every-request-to-openai.md`.

## Evidence

Line numbers are at commit `b7fec10`, in `src/application/cli/commands/battalion.rs` unless a
path is given.

| Setting | What drops it |
|---------|---------------|
| `inputs` (Phalanx) | `execute_phalanx` (from line 423) never reads it |
| `pass_output_to_next: false` (Formation) | `execute_formation` (from line 261) never reads it |
| entry `garrison`, `arsenal`, `autonomous`, `vision_enabled`, `images`, `documents` | `build_paladin_from_reference` (lines 965-1052) does not pass them to the builder |
| entry `timeout_seconds` | `build_paladin_from_reference` passes it to `PaladinBuilder::timeout_seconds`, and `PaladinBuilder::build` (`paladin_builder.rs`, from line 1504) returns a `PaladinData`, which has no field for it. `PaladinExecutionService` (`paladin_execution_service.rs`, line 1529) bounds an attempt by `max_loops` times 60 seconds |
| `observability_level` (Conclave) | `execute_conclave` passes it on; it drives `log` messages only, and `paladin-cli` installs no logger |

`timeout_seconds` was seen on 2026-12-31 against a local stand-in server: with `timeout_seconds: 1`
and an answer after 4 seconds, both `battalion run` and `agent run` succeeded. So `agent run` drops
it too. `agent run` (`agent.rs`, `handle_agent_run`) also reads images and documents from its flags
only, not from `images`, `documents` or `vision_enabled` of the file.

`timeout_seconds` is in every shipped battalion file, in the templates of `battalion new`, in the
output of `muster`, and in the sample of that output in `docs/src/appendix/cli-muster.md`. The
documentation guard therefore does not refuse it.

## What to do

For each row, either apply the setting or have `battalion run` say that it is ignored. Start with
`timeout_seconds`: the generated files invite the operator to rely on it. Then take the row off
"Settings that `battalion run` does not apply" in `docs/src/appendix/cli-usage.md` and out of
`UNAPPLIED_ENTRY_KEYS` or `check_battalion_settings` in `tests/cli/doc_yaml_load_test.rs`.
