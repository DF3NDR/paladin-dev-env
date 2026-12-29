# Phase 66: OpenAI Responses Wire - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-10
**Phase:** 66-openai-responses-wire
**Areas discussed:** Pro timeout and no-retry, Fail-closed pricing, Wire override and id list, Reasoning summaries opt-in

---

## Pro timeout and no-retry

### Where the longer timeout comes from

| Option | Description | Selected |
|--------|-------------|----------|
| Built-in default + per-model override (Recommended) | Built-in longer default for every Responses-wire call, plus a per-model timeout on `ModelOverride` | ✓ |
| Per-model override only | Adapter-wide 300 s unless the operator sets a per-model value | |
| One wire-level setting | A single `llm.openai.responses_timeout_seconds` | |

### Built-in default before the probe

| Option | Description | Selected |
|--------|-------------|----------|
| Placeholder now, probe settles it (Recommended) | Conservative placeholder (e.g. 900 s), recorded as unmeasured, re-ruled at the post-probe owner checkpoint | ✓ |
| Fixed 900 s | Decided now, not revisited | |
| Fixed 1800 s | Decided now, more headroom | |
| You decide | Planner and researcher pick | |

### What the adapter's retry loop must not retry

| Option | Description | Selected |
|--------|-------------|----------|
| Anything after the request was sent (Recommended) | Timeout, mid-response drop, 5xx and dead stream return on the first attempt; only pre-send failures retried | ✓ |
| Timeouts only | Exactly RESP-05; 5xx and drops still retried | |
| No retries at all on this wire | `max_retries` ignored, including connect failures | |

### What the fallback chain and Aegis RetryPolicy may do

| Option | Description | Selected |
|--------|-------------|----------|
| Typed non-retryable error, no hop, no retry (Recommended) | Distinct typed error, permanent for RetryPolicy, no fallback hop; attempt flagged as unreconciled usage | ✓ |
| No retry of the same model, hop allowed | Fallback chain may hop to the next provider | |
| Adapter only; upper layers unchanged | Documented as the operator's responsibility | |

**Notes:** None.

---

## Fail-closed pricing

### Unpriced pro call

| Option | Description | Selected |
|--------|-------------|----------|
| Refuse before HTTP with a typed error (Recommended) | Adapter-level refusal, with or without the Treasurer | |
| Refuse only when the Treasurer is active | Direct library callers get `cost: None` and a warning; governed deployments refuse at admission | ✓ |
| Refuse at boot / config load | Startup fails for a configured unpriced pro id | |

### Which models the rule covers

| Option | Description | Selected |
|--------|-------------|----------|
| Every model on the Responses wire (Recommended) | Built-in ids and operator-overridden models | ✓ |
| Only the built-in pro id list | Overridden models keep warn-only | |
| Any unpriced model, any provider | General Treasurer rule; overlaps Phase 67 | |

### Where the seeded price rows live

| Option | Description | Selected |
|--------|-------------|----------|
| Dated rows in config.example.yml and docs (Recommended) | Copy-paste rows plus the probe evidence file; nothing compiled in | ✓ |
| Compiled-in default price rows | Bundled prices, operator rows override | |
| Evidence file only | No example-config rows | |

### Where the price numbers come from

| Option | Description | Selected |
|--------|-------------|----------|
| Owner supplies them at the post-probe checkpoint (Recommended) | Owner-attested, with source and date | ✓ |
| Derive from the probe's billed cost | Dashboard arithmetic | |
| Researcher fetches the pricing page | OpenAI hosts were unreachable in research | |

**Notes:** The first answer departs from the recommendation; recorded as D-05 with the resulting tension against the roadmap wording.

---

## Wire override and id list

### Reach of the override

| Option | Description | Selected |
|--------|-------------|----------|
| Either direction, any model (Recommended) | `wire: responses` and `wire: chat` on any model | ✓ |
| Onto Responses only | A listed id can never be forced to chat | |
| Only for ids not in the registry | Seeded chat models can never move | |

### Built-in Responses-only list

| Option | Description | Selected |
|--------|-------------|----------|
| The four measured pro ids, then what the probe proves (Recommended) | `gpt-5.5-pro`, `gpt-5.4-pro`, `gpt-5.2-pro`, `gpt-5-pro`; probe may add ids it measures | ✓ |
| The four pro ids only, frozen for this phase | No additions from the probe | |
| Also probe codex / o-series candidates | Wider candidate set and spend | |

**Notes:** The user said the first selection was accidental and asked for the question again; on the re-ask the same option was chosen.

### When the typed wire error fires (RESP-06)

| Option | Description | Selected |
|--------|-------------|----------|
| Both: before HTTP for known ids, and on the vendor 404 for unknown ones (Recommended) | Message names `llm.openai.models.<id>.wire: responses` | ✓ |
| Only on the vendor 404 | One code path, one wasted round trip | |
| Only before HTTP for listed ids | Unlisted ids surface as model-not-found | |

### Requests carrying tools

| Option | Description | Selected |
|--------|-------------|----------|
| Refuse before HTTP with a typed error (Recommended) | Capability flags report no tool support | ✓ |
| Drop the tools and warn | Call succeeds without tools | |
| You decide | Planner picks | |

---

## Reasoning summaries opt-in

### Where the opt-in lives

| Option | Description | Selected |
|--------|-------------|----------|
| Per model in operator config (Recommended) | `llm.openai.models.<id>.reasoning_summary` on `ModelOverride` | ✓ |
| Per request on LlmRequest | `paladin-ports` surface change | |
| Adapter-wide OpenAI setting | One switch for the wire | |

### Value shape

| Option | Description | Selected |
|--------|-------------|----------|
| Vendor levels passed through, probe-verified (Recommended) | Only levels the probe saw accepted are valid config values | ✓ |
| On / off only | Boolean, vendor automatic level | |
| You decide | Planner picks after the probe | |

### Vendor refuses summaries

| Option | Description | Selected |
|--------|-------------|----------|
| Fail loud with a typed error (Recommended) | Names the setting to turn off; nothing re-sent | ✓ |
| Re-send without summaries and warn | Automatic second request | |
| You decide after the probe | Rule at the post-probe checkpoint | |

### Where the text lands

| Option | Description | Selected |
|--------|-------------|----------|
| The existing typed reasoning field, streamed as it arrives (Recommended) | `LlmResponse.reasoning` / `StreamingResponse.reasoning` | ✓ |
| Existing field, only on the final chunk when streaming | Held back to the terminal chunk | |
| You decide | Planner follows precedent | |

---

## Claude's Discretion

- The placeholder timeout number (recorded as unmeasured, re-ruled after the probe)
- Typed error names, `ModelOverride` field names beyond the fixed YAML keys, the timeout key name
- How `incomplete` and `failed` surface to the caller within the locked settlement rule
- Stream timeout mechanics (idle versus total)
- How the application layer learns a model's resolved wire
- The module split in the no-behaviour extraction commit

## Deferred Ideas

- Background mode (RESP-11) and wire-level tool calling (RESP-12)
- Probing codex / o-series ids as Responses-only candidates
- Per-request reasoning-summary opt-in on `LlmRequest`
- Compiled-in default price rows
