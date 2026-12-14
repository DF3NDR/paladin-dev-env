---
completed: 2026-12-14
created: 2026-12-10T23:10:00Z
title: Decide whether the default max_tokens 1000 starves reasoning calls on the OpenAI pro tier
area: llm-adapters
severity: minor
files:
  - crates/paladin-llm/src/openai/responses/request.rs
  - docs/src/user-guides/reasoning-effort.md
owner: repo maintainer
resolves_phase: 67
---

## Problem

A default `PromptParameters` carries `max_tokens` 1000. On the Responses wire that becomes `max_output_tokens`, which
counts reasoning tokens as well as the visible answer. The Phase 66 probe (`66-SEED-PROBE.md`, run of 2026-12-10, item
P-18) neither confirms nor refutes that 1000 starves a harder call on `gpt-5.5-pro`, `gpt-5.4-pro` or `gpt-5.2-pro`:

- every forced-incomplete call (cap 16) spent the whole cap on reasoning (`reasoning_share_pct=100`, no visible text);
- the answers to trivial prompts used 23 to 58 output tokens in total, so no call in the run came near 1000.

## Owner ruling (2026-12-10, item 16 of the 66-14 checkpoint)

The owner approved "open a Phase 67 follow-up" for this: it is tracked, and no code changes in Phase 66. The default is
left at 1000 for now.

## What to do (Phase 67)

Take it with the REASON-08 to REASON-10 reasoning-budget policy (`ignore`, `warn`, `refuse`, opt-in `raise`): decide
whether the Responses wire needs a different default or only the policy and a docs note, using a captured
`status=incomplete` / `max_output_tokens` body from a harder prompt if one is available. An explicit caller `max_tokens`
is never silently raised.

## Source

- `.planning/phases/66-openai-responses-wire/66-SEED-PROBE.md` `## Intake notes` (P-18) and `## Owner rulings` (item 16)
- Related: `2026-11-04-reasoning-budget-hint-for-deepseek-empty-completion.md`

## Resolution

No code change; documented; the operator floor and policy are the protection (Phase 67 D-06, D-07; plan 67-18). `PromptParameters::default()` keeps `max_tokens` 1000 and the OpenAI chat wire keeps its compiled 4096. No captured body shows a call starved by 1000 (66-SEED-PROBE P-18); the budgeting section of `docs/src/user-guides/reasoning-effort.md` states the facts. Closed by Phase 67 plan 67-18 on 2026-12-14.
