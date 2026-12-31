---
created: 2026-12-31T18:31:17Z
title: "paladin-cli battalion run supports only OpenAI: it refuses other providers instead of routing to them"
area: cli
severity: minor
files:
  - src/application/cli/commands/battalion.rs
  - tests/cli/battalion_provider_test.rs
  - docs/src/appendix/cli-muster.md
  - docs/src/appendix/cli-usage.md
  - tests/cli/doc_yaml_load_test.rs
owner: v0.12.0 Phase 71 (close or re-home)
resolves_phase: 71
dispositioned_by: phase 70.1 plan 70.1-14 (DOCS-18, found while executing, not in the plan)
---

## Status (2026-12-31)

**Done (owner ruling "Refuse other providers", 2026-12-31):** a Formation, Phalanx, Conclave or
Maneuver with an entry whose `provider.type` is not `openai` is refused with exit code 1, before
any API key check and without a request. The message names the entry and the provider. Held by
`tests/cli/battalion_provider_test.rs`; `cli-usage.md` and `cli-muster.md` say it. No prompt can
now reach a vendor the file did not name, so the severity is lowered from major to minor.

**Open:** real multi-provider support. `battalion run` still builds one execution service on the
OpenAI port for the whole run.

## Problem (as found, before the refusal)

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

Give each Paladin the port of its own provider (one execution service per provider, or a port that
routes), then drop:

- `require_run_provider`, `require_run_providers` and `RUN_PROVIDER` in
  `src/application/cli/commands/battalion.rs`, and `tests/cli/battalion_provider_test.rs`;
- `RUN_PROVIDER`, `REFUSED_PROVIDERS` and `planted_other_provider_is_refused` in
  `tests/cli/doc_yaml_load_test.rs`;
- the section "The provider `battalion run` supports" and the two links to it in
  `docs/src/appendix/cli-usage.md`, and the two statements in `docs/src/appendix/cli-muster.md`
  under "Provider Selection" and "LLM provider errors".
