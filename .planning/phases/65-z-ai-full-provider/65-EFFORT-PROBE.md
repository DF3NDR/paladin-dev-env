# 65-EFFORT-PROBE: operator live reasoning-effort probe for Z.ai (Phase 65, ZAI-05, ADR-0061)

This file holds the `--effort` run of the z.ai operator probe, in the same shape as `65-SEED-PROBE.md`: a curated header,
then the `---` rule, then the scrubbed transcript verbatim. It is the sole source for any z.ai effort value. The
`--probe` and `--usage` runs are in `65-SEED-PROBE.md`; the plan, the owner's approvals and the call ceiling are in that
file's `## Planned runs` and `## Owner approvals`. Nothing below the `---` rule is edited, and nothing in this file's
header states a value the transcript does not show.

## Provenance

- Who ran it: the owner, on the owner's own machine, where `ZAI_API_KEY` resolves; no assistant ran it (65-09-SUMMARY.md).
  The owner's report, verbatim, on 2026-12-09: "probe done: ~/paladin-probe/65-zai-raw-transcript.md, all exits 0".
- Credential variable: names only, as printed on the transcript's credential-variables line: `ZAI_API_KEY`. Every other
  provider printed `SKIPPED`.
- Run: `date (UTC): 2026-12-09 21:55:19Z`, `commit: c2b4ad11` (a `.planning/`-only descendant of the code tree `3cf2364`;
  see `65-SEED-PROBE.md` `## Provenance`). Exit status 0 (owner's report). The harness mode is `--effort`, with
  `--models z.ai=glm-5.4,glm-5.3,glm-5.2,glm-5.1,glm-5`: 12 calls per model, 60 in all, each capped at 2048 output tokens.
- Retry notes: none; all 60 rows carry a vendor answer (HTTP 200 or a vendor 400).
- The raw transcript: `~/paladin-probe/65-zai-raw-transcript.md` on the owner's machine (untracked, outside the
  repository); a session copy outside the repository was read. This file's transcript is lines 236-392 of that copy.
  The `--probe` and `--usage` transcripts are lines 1-235, in `65-SEED-PROBE.md`.

## Scrub check

The same scan and result as `65-SEED-PROBE.md` `## Scrub check`: the session copy was scanned for every pattern the Rust
`redact_secret_patterns` function recognises, the other key shapes named there, the z.ai key shape of
`scripts/check-key-shapes.sh` and the literal value of every credential-named environment variable; the scanner was first
shown to fire on a planted sample. Nothing matched, so nothing was redacted or edited. `./scripts/check-key-shapes.sh` on
the committed file: exit 0.

## Intake notes

Row numbers are the `#` column of each model's effort table. "Accepted" is HTTP 200; "rejected" is HTTP 400, always with
business code `1210`. Reasoning tokens are single samples of one prompt, so a comparison across levels is anecdotal.

### The two forms the probe exercised

- `top_level_effort`: the request carries `"reasoning_effort": "<value>"` (rows 2-7, 10, 12). Levels probed:
  `minimal`, `low`, `medium`, `high`, `xhigh`, `max`, an invalid value `bogus-effort-51`, and `high` together with
  `temperature` 0.5.
- `thinking_object`: the request carries `"thinking": {"type": "<value>"}` with `type` `disabled` (row 8, role off),
  `enabled` (row 9, role auto) and an invalid `bogus-effort-51` (row 11). **The probe did not send an `effort` key
  inside the `thinking` object**, so `thinking.effort` is unmeasured for every model.
- `reasoning_effort: "none"` (the spelling the engine's `TopLevelEffort` wire sends for off) was **not probed**. The
  vendor's own rejection text for `glm-5.3` and `glm-5.2` lists `none` among the allowed values ("reasoning_effort must
  be one of: none, minimal, low, medium, high, xhigh, max"); that is vendor text in a 400 body, not an acceptance.

### `glm-5.4` and `glm-5.3`: three levels, no off

| Row | Form and value | `glm-5.4` | `glm-5.3` |
|-----|----------------|-----------|-----------|
| 1 | default | accepted, 27 reasoning tokens | accepted, 49 |
| 2, 4, 6 | `reasoning_effort` `minimal`, `medium`, `xhigh` | rejected: "This model always engages in thinking and cannot be disabled; please use low, high, or max" | same text |
| 3, 5, 7 | `reasoning_effort` `low`, `high`, `max` | accepted, 7 / 24 / 27 reasoning tokens | accepted, 8 / 22 / 234 |
| 8 | `thinking` `disabled` | rejected, same text | rejected, same text |
| 9 | `thinking` `enabled` | accepted, 26 reasoning tokens | accepted, 207 |
| 10 | `reasoning_effort` invalid | rejected, same "cannot be disabled" text | rejected: "reasoning_effort must be one of: none, minimal, low, medium, high, xhigh, max" |
| 11 | `thinking` type invalid | rejected, same "cannot be disabled" text | rejected, same "cannot be disabled" text |
| 12 | `reasoning_effort` `high` with `temperature` 0.5 | accepted | accepted |

Reading: for both models the accepted levels are **low, high, max**; **off is rejected** by both forms (the rejection
text says the model always thinks); the auto form (`thinking` `enabled`, and the default call) is accepted and reasons.
The harness verdict: `top_level_effort` "field parsed: yes", `thinking_object` "field parsed: yes", detector "field
parsed (rejected)".

### `glm-5.2`, `glm-5.1` and `glm-5`: six levels, off by the thinking object

| Row | Form and value | `glm-5.2` | `glm-5.1` | `glm-5` |
|-----|----------------|-----------|-----------|---------|
| 1 | default | accepted, 170 reasoning tokens | accepted, 101 | accepted, 95 |
| 2 | `reasoning_effort` `minimal` | accepted, no reasoning-token count, 2 completion tokens | same | same |
| 3-7 | `reasoning_effort` `low`, `medium`, `high`, `xhigh`, `max` | all accepted: 108, 262, 56, 93, 70 | all accepted: 103, 82, 284, 102, 453 | all accepted: 62, 60, 328, 94, 213 |
| 8 | `thinking` `disabled` | accepted, no reasoning-token count, 2 completion tokens | same | same |
| 9 | `thinking` `enabled` | accepted, 149 | accepted, 150 | accepted, 118 |
| 10 | `reasoning_effort` invalid | rejected: "reasoning_effort must be one of: none, minimal, low, medium, high, xhigh, max" | rejected: "Invalid API parameter, please check the documentation." | same as `glm-5.1` |
| 11 | `thinking` type invalid | rejected: "Invalid API parameter, ..." | same | same |
| 12 | `reasoning_effort` `high` with `temperature` 0.5 | accepted | accepted | accepted |

Reading: all six levels were accepted through the top-level field; the reasoning-token counts do **not** rise with the
level in these single samples (for `glm-5.2`, `high` 56 is below `low` 108; for `glm-5.1`, `medium` 82 is below `low`
103), so the probe shows the field is parsed and accepted, not that each level changes the depth in a measurable order.
`minimal` and `thinking` `disabled` both returned a 2-token answer with no reasoning-token count, which is what the
harness's "off" role looks for: on these three models, `minimal` behaves like off. The auto form (`thinking` `enabled`
and the default call) is accepted and reasons.

### Which existing `ReasoningWire` the probe fits

The four existing wires send these forms (engine `map_reasoning`): `TopLevelEffort` sends `reasoning_effort: "<level>"`
for a level, `reasoning_effort: "none"` for off, and nothing for auto; `ThinkingObject` sends `thinking: {type:
"enabled", effort: "<level>"}` for a level, `{type: "disabled"}` for off and `{type: "enabled"}` for auto; `EnableThinking`
sends `enable_thinking` and `thinking_budget`; `Unsupported` sends nothing.

- Levels: measured through `reasoning_effort` only. `TopLevelEffort` sends exactly that form for levels, so levels fit.
  `ThinkingObject` would send `thinking.effort`, which the probe did not exercise.
- Off: measured through `thinking: {type: disabled}` (accepted on `glm-5.2`, `glm-5.1`, `glm-5`; rejected on `glm-5.3`,
  `glm-5.4`). `TopLevelEffort` would send `reasoning_effort: "none"`, which was not probed. `ThinkingObject` sends the
  probed `{type: disabled}`, but only with its levels as `thinking.effort`, which was not probed.
- Auto: measured through `thinking: {type: enabled}` and the default call, both accepted. Both `TopLevelEffort` (sends
  nothing, the default call) and `ThinkingObject` (sends `{type: enabled}`) can express it with a measured form.
- `EnableThinking`: never exercised; no fit.

**No existing wire matches every form the probe exercised**: the measured shape is "levels in `reasoning_effort`, off and
auto in a `thinking` object that carries a type and no effort", which is a mix of the two. Task 1 therefore seeds no
effort data and leaves every z.ai effort `Unmeasured` (the adapter's wire stays `Unsupported`); the choice is the
owner's item 3.

---

# Live vendor effort probe

- date (UTC): 2026-12-09 21:55:19Z
- commit: c2b4ad11
- credential variables found (names only, never values): ZAI_API_KEY
- prompt: "What is 17 multiplied by 23? Work it out, then answer with the number only."; every call capped at 2048 output tokens (numbers and verdicts are recorded; response content is never printed)

## OpenAI

SKIPPED (OPENAI_API_KEY not set)

## Anthropic

SKIPPED (ANTHROPIC_API_KEY not set)

## DeepSeek

SKIPPED (DEEPSEEK_API_KEY not set)

## Kimi

SKIPPED (MOONSHOT_API_KEY not set)

## Qwen

SKIPPED (DASHSCOPE_API_KEY not set)

## Grok

SKIPPED (XAI_API_KEY not set)

## Gemini

SKIPPED (GEMINI_API_KEY not set)

## Z.ai

- base URL: `https://api.z.ai/api/paas/v4`
- chat endpoint: `POST https://api.z.ai/api/paas/v4/chat/completions`; credential header `Authorization` (name only, value never printed)
- every call carries `max_tokens` = 2048, a 120 s timeout, no acceptance extra; redirects are never followed

### glm-5.4

| # | form | value | status | finish | reasoning tokens | completion tokens | ms | verdict | detail |
|---|------|-------|--------|--------|------------------|-------------------|----|---------|--------|
| 1 | default | - | 200 | stop | 27 | 65 | 1669 | accepted | - |
| 2 | top_level_effort | minimal | 400 | - | - | - | 320 | rejected | {"error":{"code":"1210","message":"This model always engages in thinking and cannot be disabled; please use low, high, or max"}} |
| 3 | top_level_effort | low | 200 | stop | 7 | 10 | 1064 | accepted | - |
| 4 | top_level_effort | medium | 400 | - | - | - | 306 | rejected | {"error":{"code":"1210","message":"This model always engages in thinking and cannot be disabled; please use low, high, or max"}} |
| 5 | top_level_effort | high | 200 | stop | 24 | 61 | 1416 | accepted | - |
| 6 | top_level_effort | xhigh | 400 | - | - | - | 286 | rejected | {"error":{"code":"1210","message":"This model always engages in thinking and cannot be disabled; please use low, high, or max"}} |
| 7 | top_level_effort | max | 200 | stop | 27 | 60 | 1156 | accepted | - |
| 8 | thinking_object | off | 400 | - | - | - | 309 | rejected | {"error":{"code":"1210","message":"This model always engages in thinking and cannot be disabled; please use low, high, or max"}} |
| 9 | thinking_object | auto | 200 | stop | 26 | 30 | 1056 | accepted | - |
| 10 | top_level_effort | bogus-effort-51 | 400 | - | - | - | 282 | rejected | {"error":{"code":"1210","message":"This model always engages in thinking and cannot be disabled; please use low, high, or max"}} |
| 11 | thinking_object | bogus-effort-51 | 400 | - | - | - | 286 | rejected | {"error":{"code":"1210","message":"This model always engages in thinking and cannot be disabled; please use low, high, or max"}} |
| 12 | top_level_effort | high+temperature=0.5 | 200 | stop | 9 | 45 | 1341 | accepted | - |

- `top_level_effort`: field parsed: yes; effect: low=7 max=27
- `thinking_object`: field parsed: yes
- detector: field parsed (rejected)

### glm-5.3

| # | form | value | status | finish | reasoning tokens | completion tokens | ms | verdict | detail |
|---|------|-------|--------|--------|------------------|-------------------|----|---------|--------|
| 1 | default | - | 200 | stop | 49 | 52 | 1408 | accepted | - |
| 2 | top_level_effort | minimal | 400 | - | - | - | 286 | rejected | {"error":{"code":"1210","message":"This model always engages in thinking and cannot be disabled; please use low, high, or max"}} |
| 3 | top_level_effort | low | 200 | stop | 8 | 11 | 1081 | accepted | - |
| 4 | top_level_effort | medium | 400 | - | - | - | 281 | rejected | {"error":{"code":"1210","message":"This model always engages in thinking and cannot be disabled; please use low, high, or max"}} |
| 5 | top_level_effort | high | 200 | stop | 22 | 52 | 1470 | accepted | - |
| 6 | top_level_effort | xhigh | 400 | - | - | - | 273 | rejected | {"error":{"code":"1210","message":"This model always engages in thinking and cannot be disabled; please use low, high, or max"}} |
| 7 | top_level_effort | max | 200 | stop | 234 | 237 | 3432 | accepted | - |
| 8 | thinking_object | off | 400 | - | - | - | 354 | rejected | {"error":{"code":"1210","message":"This model always engages in thinking and cannot be disabled; please use low, high, or max"}} |
| 9 | thinking_object | auto | 200 | stop | 207 | 233 | 2956 | accepted | - |
| 10 | top_level_effort | bogus-effort-51 | 400 | - | - | - | 273 | rejected | {"error":{"code":"1210","message":"reasoning_effort must be one of: none, minimal, low, medium, high, xhigh, max"}} |
| 11 | thinking_object | bogus-effort-51 | 400 | - | - | - | 310 | rejected | {"error":{"code":"1210","message":"This model always engages in thinking and cannot be disabled; please use low, high, or max"}} |
| 12 | top_level_effort | high+temperature=0.5 | 200 | stop | 26 | 29 | 1159 | accepted | - |

- `top_level_effort`: field parsed: yes; effect: low=8 max=234
- `thinking_object`: field parsed: yes
- detector: field parsed (rejected)

### glm-5.2

| # | form | value | status | finish | reasoning tokens | completion tokens | ms | verdict | detail |
|---|------|-------|--------|--------|------------------|-------------------|----|---------|--------|
| 1 | default | - | 200 | stop | 170 | 173 | 3487 | accepted | - |
| 2 | top_level_effort | minimal | 200 | stop | - | 2 | 1067 | accepted | - |
| 3 | top_level_effort | low | 200 | stop | 108 | 111 | 2513 | accepted | - |
| 4 | top_level_effort | medium | 200 | stop | 262 | 265 | 3959 | accepted | - |
| 5 | top_level_effort | high | 200 | stop | 56 | 59 | 1914 | accepted | - |
| 6 | top_level_effort | xhigh | 200 | stop | 93 | 96 | 2093 | accepted | - |
| 7 | top_level_effort | max | 200 | stop | 70 | 73 | 1752 | accepted | - |
| 8 | thinking_object | off | 200 | stop | - | 2 | 1095 | accepted | - |
| 9 | thinking_object | auto | 200 | stop | 149 | 152 | 2778 | accepted | - |
| 10 | top_level_effort | bogus-effort-51 | 400 | - | - | - | 531 | rejected | {"error":{"code":"1210","message":"reasoning_effort must be one of: none, minimal, low, medium, high, xhigh, max"}} |
| 11 | thinking_object | bogus-effort-51 | 400 | - | - | - | 871 | rejected | {"error":{"code":"1210","message":"Invalid API parameter, please check the documentation."}} |
| 12 | top_level_effort | high+temperature=0.5 | 200 | stop | 60 | 63 | 2062 | accepted | - |

- `top_level_effort`: field parsed: yes; effect: low=108 max=70
- `thinking_object`: field parsed: yes
- detector: field parsed (rejected)

### glm-5.1

| # | form | value | status | finish | reasoning tokens | completion tokens | ms | verdict | detail |
|---|------|-------|--------|--------|------------------|-------------------|----|---------|--------|
| 1 | default | - | 200 | stop | 101 | 104 | 2281 | accepted | - |
| 2 | top_level_effort | minimal | 200 | stop | - | 2 | 1198 | accepted | - |
| 3 | top_level_effort | low | 200 | stop | 103 | 106 | 2484 | accepted | - |
| 4 | top_level_effort | medium | 200 | stop | 82 | 85 | 2218 | accepted | - |
| 5 | top_level_effort | high | 200 | stop | 284 | 287 | 4801 | accepted | - |
| 6 | top_level_effort | xhigh | 200 | stop | 102 | 105 | 2437 | accepted | - |
| 7 | top_level_effort | max | 200 | stop | 453 | 456 | 7382 | accepted | - |
| 8 | thinking_object | off | 200 | stop | - | 2 | 1309 | accepted | - |
| 9 | thinking_object | auto | 200 | stop | 150 | 198 | 3976 | accepted | - |
| 10 | top_level_effort | bogus-effort-51 | 400 | - | - | - | 679 | rejected | {"error":{"code":"1210","message":"Invalid API parameter, please check the documentation."}} |
| 11 | thinking_object | bogus-effort-51 | 400 | - | - | - | 858 | rejected | {"error":{"code":"1210","message":"Invalid API parameter, please check the documentation."}} |
| 12 | top_level_effort | high+temperature=0.5 | 200 | stop | 60 | 63 | 1925 | accepted | - |

- `top_level_effort`: field parsed: yes; effect: low=103 max=453
- `thinking_object`: field parsed: yes
- detector: field parsed (rejected)

### glm-5

| # | form | value | status | finish | reasoning tokens | completion tokens | ms | verdict | detail |
|---|------|-------|--------|--------|------------------|-------------------|----|---------|--------|
| 1 | default | - | 200 | stop | 95 | 98 | 2416 | accepted | - |
| 2 | top_level_effort | minimal | 200 | stop | - | 2 | 1298 | accepted | - |
| 3 | top_level_effort | low | 200 | stop | 62 | 65 | 1838 | accepted | - |
| 4 | top_level_effort | medium | 200 | stop | 60 | 63 | 1937 | accepted | - |
| 5 | top_level_effort | high | 200 | stop | 328 | 331 | 6137 | accepted | - |
| 6 | top_level_effort | xhigh | 200 | stop | 94 | 97 | 2865 | accepted | - |
| 7 | top_level_effort | max | 200 | stop | 213 | 216 | 4381 | accepted | - |
| 8 | thinking_object | off | 200 | stop | - | 2 | 1256 | accepted | - |
| 9 | thinking_object | auto | 200 | stop | 118 | 122 | 1898 | accepted | - |
| 10 | top_level_effort | bogus-effort-51 | 400 | - | - | - | 819 | rejected | {"error":{"code":"1210","message":"Invalid API parameter, please check the documentation."}} |
| 11 | thinking_object | bogus-effort-51 | 400 | - | - | - | 797 | rejected | {"error":{"code":"1210","message":"Invalid API parameter, please check the documentation."}} |
| 12 | top_level_effort | high+temperature=0.5 | 200 | stop | 60 | 63 | 2002 | accepted | - |

- `top_level_effort`: field parsed: yes; effect: low=62 max=213
- `thinking_object`: field parsed: yes
- detector: field parsed (rejected)

## Ollama

SKIPPED (OLLAMA_BASE_URL not set)

## OpenAI-compatible

SKIPPED (OPENAI_COMPATIBLE_API_KEY not set)

---

1 of 10 providers probed (9 not configured or without candidates); 0 unreachable or not buildable
