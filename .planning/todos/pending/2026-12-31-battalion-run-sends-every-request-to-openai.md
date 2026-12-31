---
created: 2026-12-31T18:31:17Z
title: "paladin-cli battalion run sends every request to OpenAI, whatever provider an entry names"
area: cli
severity: major
files:
  - src/application/cli/commands/battalion.rs
  - docs/src/appendix/cli-muster.md
  - docs/src/appendix/cli-usage.md
  - tests/cli/doc_yaml_load_test.rs
owner: v0.12.0 Phase 71 (close or re-home)
resolves_phase: 71
dispositioned_by: phase 70.1 plan 70.1-14 (DOCS-18, found while executing, not in the plan)
---

## Problem

A battalion entry with `provider.type: anthropic` or `deepseek` has its requests sent to OpenAI,
with the OpenAI key and the entry's model name. Prompts and input reach a vendor the operator did
not choose, and nothing says so. A run with only the chosen provider's key fails and asks for
`OPENAI_API_KEY`.

## Evidence

- `src/application/cli/commands/battalion.rs` (at commit `b7fec10`): `execute_formation` (lines
  305-311), `execute_phalanx` (469-475), `execute_conclave` (655-661) and `execute_maneuver`
  (868-874) build the execution service from `factory.create("openai")`. The comment "each Paladin
  already has its own configured" is wrong.
- `build_paladin_from_reference` (lines 1019-1021) builds a port for the entry's provider and gives
  it to `PaladinBuilder`, but a built `Paladin` is `Entity<PaladinData>` and holds no port.
- Seen on 2026-12-31 against a local stand-in server, with dummy keys: a Formation whose one entry
  said `provider.type: anthropic`, model `claude-sonnet-4-6`, sent `POST /v1/chat/completions` to
  `OPENAI_BASE_URL` with `Authorization: Bearer <OpenAI key>`. No request reached
  `ANTHROPIC_BASE_URL`.
- `agent run` is not affected: `handle_agent_run` builds its service from the configured provider.

## What to do

Owner decision, and worth taking before the next release: give each Paladin the port of its own
provider (one execution service per provider, or a port that routes), or refuse a provider other
than `openai` with an error until that exists. A fix changes:

- the paragraph on `provider.type` in `docs/src/appendix/cli-usage.md`, and the sentence above the
  Battalion schema blocks there;
- `APPLIED_PROVIDER`, `UNAPPLIED_PROVIDERS` and `an_anthropic_entry_still_needs_the_openai_key` in
  `tests/cli/doc_yaml_load_test.rs`.

`docs/src/appendix/cli-muster.md` (about line 237) tells the reader to edit `provider.type` to use
another provider. That is wrong today and was outside the files of plan 70.1-14.
