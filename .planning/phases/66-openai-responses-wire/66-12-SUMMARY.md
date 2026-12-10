---
phase: 66-openai-responses-wire
plan: 12
subsystem: docs
tags: [openai, responses-wire, docs, migration, changelog, resp-10, resp-09, pricing, store-false, timeout]
status: complete

requires:
  - phase: 66-openai-responses-wire
    provides: "plans 66-03 to 66-11: `LlmError::PostSendFailure`, the per-model keys, the Responses send, request, outcome, vision and stream paths, the pricing proofs and the conformance suite, which the docs describe"
provides:
  - "`## OpenAI Responses wire` in `docs/src/user-guides/switching-providers.md` (one heading; the existing `## Responses` heading and its anchor are unchanged)"
  - "`reasoning-effort.md` describing `reasoning.effort` on the Responses wire, the `reasoning_summary` opt-in and the 1800 s placeholder; the stale 'Responses API is not used' bullet is gone"
  - "`configuration.md` `### Treasurer pricing` stating who is and is not refused for an unpriced pro id"
  - "A commented `llm.openai.models` example (`timeout_seconds`, `wire`) in `config.example.yml`, mirrored uncommented in `tests/fixtures/config/config.example.full.yml`"
  - "MIGRATION 12.1 M-B-67 to M-B-70, three 12.2 `N` rows, one 12.5 bullet, four 12.8 checklist items; `CHANGELOG.md` and `crates/paladin-llm/CHANGELOG.md` entries"
affects: [66-13 to 66-16 (the probe plans update the measured parts of these docs), Phase 67 (the graph-node pricing statement names it)]

tech-stack:
  added: []
  patterns:
    - "Document pre-probe values as 'unmeasured placeholder' in the same sentence that states them, so a later plan edits a labelled sentence rather than finding a silent assumption"
    - "Prose, not table rows, on pages whose tables a drift test derives from the registry"

key-files:
  created: []
  modified:
    - docs/src/user-guides/switching-providers.md
    - docs/src/user-guides/reasoning-effort.md
    - docs/src/getting-started/configuration.md
    - config.example.yml
    - tests/fixtures/config/config.example.full.yml
    - MIGRATION.md
    - CHANGELOG.md
    - crates/paladin-llm/CHANGELOG.md

key-decisions:
  - "Every behavioural sentence was checked against the code at HEAD, not the plan text. Where they differed the docs follow the code (see 'Plan versus code')."
  - "The pricing statement is written once in `configuration.md` and once in `switching-providers.md`, in the plan's wording, and never says the adapter fails closed: the refusal is at Treasurer admission, keyed on the model id."
  - "RESP-10 is marked complete (the docs cover the wire, its `store` default and its timeout behaviour, truthfully before the probe); RESP-09 stays Pending (the probe, rows and prices are plans 66-13 to 66-16)."

patterns-established:
  - "Open owner items are named as open in the docs, never as decided: absent `usage` on a completed body is not documented at all; the default `max_output_tokens` of 1000 is documented as 'an open decision'; the 1800 s timeout, the 32 MiB line cap and the cache-write placement are 'unmeasured'; prices are 'attested by the project owner' and none is invented"

requirements-completed: [RESP-10]  # RESP-09 advanced (the docs say what fails closed and what does not, and that no price ships) but not complete: the dated probe, the pro model rows and the owner-attested price rows are plans 66-13 to 66-16

coverage:
  - id: D1
    description: "`switching-providers.md` has exactly one `## OpenAI Responses wire` and exactly one `## Responses`; the stale 'which this adapter does not call' sentence is rewritten to link the new section"
    requirement: RESP-10
    verification:
      - kind: grep
        ref: "grep -c '^## OpenAI Responses wire$' = 1; grep -c '^## Responses$' = 1; grep -c 'which this adapter does not call' = 0; grep -c 'Phase 67' = 2; grep -c 'store: false' = 1; grep -c 'timeout_seconds' = 10"
        status: pass
    human_judgment: false
  - id: D2
    description: "The section states the default ids and why, exact matching and the snapshot override, `wire: chat` honoured with the typed error naming the fix, `store: false` and no chaining, the timeout rule with the unmeasured 1800 s placeholder, the interrupted-call guarantee, how an answer ends, the pricing statement, tools and the output cap, and sampling on an unprofiled pro id"
    requirement: RESP-10
    verification:
      - kind: other
        ref: "each statement read back against wire.rs, responses/mod.rs, parse.rs, request.rs and the 66-03/04/08/09/11 summaries; one YAML fence parsed by `make check-doc-config` (162 blocks, 0 failed)"
        status: pass
    human_judgment: true
  - id: D3
    description: "The pricing statement never says the adapter fails closed and names who is not refused (adapter-direct callers, principals without a ceiling, workflow-graph nodes until Phase 67)"
    requirement: RESP-09
    verification:
      - kind: grep
        ref: "grep -rn 'fail.* closed' on switching-providers.md and configuration.md: only a pre-existing unrelated line at configuration.md:697 (ledger currency migration)"
        status: pass
    human_judgment: true
  - id: D4
    description: "The example config shows the new keys and every config gate loads them; neither file sets `reasoning_summary`"
    requirement: RESP-10
    verification:
      - kind: unit
        ref: "cargo test -p paladin-ai --test config_example_roundtrip: 16 passed, 0 failed (run after Task 1 and unchanged since); make check-doc-config exit 0"
        status: pass
    human_judgment: false
  - id: D5
    description: "The page drift tests still agree with the registry after the prose edits"
    requirement: RESP-10
    verification:
      - kind: unit
        ref: "cargo test -p paladin-llm --all-features --lib registry::switching_page_tests: 15 passed; registry::reasoning_page_tests: 15 passed"
        status: pass
    human_judgment: false
  - id: D6
    description: "MIGRATION 12.1, 12.2, 12.5 and both CHANGELOGs record the Phase 66 behaviour and surface changes; the register gates pass; the public surface is unchanged"
    requirement: RESP-10
    verification:
      - kind: other
        ref: "./scripts/check-migration-allowlist.sh exit 0; make check-changelogs exit 0 (11 crates); make check-doc-models OK (184 files, 0 deprecated literals); make check-key-shapes OK; make api-surface 'API surface unchanged' (4331 items), exit 0; grep -c PostSendFailure: MIGRATION.md 3, CHANGELOG.md 1, crates/paladin-llm/CHANGELOG.md 1; grep -cE 'llm\\.openai\\.models\\.<id>\\.(wire|timeout_seconds|reasoning_summary)' MIGRATION.md = 5"
        status: pass
    human_judgment: false

duration: about 30min (start time not captured at the top of the run; first read to second commit, 19:32Z and 19:38Z for the two commits)
completed: 2026-12-10
---

# Phase 66 Plan 12: The Responses wire in the docs and the registers Summary

**An operator can now read how the four pro-tier ids are served over `/responses`, what `store: false` and the never-re-sent rule guarantee, which timeout applies (and that 1800 s is an unmeasured placeholder), and exactly who is and is not refused for an unpriced pro id, then configure it from the shipped example; MIGRATION and both CHANGELOGs register every behaviour and surface change as M-B-67 to M-B-70.**

## Accomplishments

- **`## OpenAI Responses wire`** (switching-providers.md), as bullets in the page's own style and no table rows (the `switching_page_tests` drift test derives the tables): the four default ids and the 2026-10-20 measurement they come from; exact matching and `wire: responses` for a dated snapshot; `wire: chat` honoured and the typed `UnsupportedParameter` naming the fix; `store: false` always (OpenAI's own default quoted as OpenAI's, not re-measured), no `previous_response_id`, `conversation` or `background`; the timeout rule (override wins outright, else the larger of the adapter-wide value and 1800 s, the placeholder labelled unmeasured, one warning per model per adapter); the interrupted-call guarantee; how an answer ends; the pricing statement; tools, the output cap and stop sequences; sampling and effort on an unprofiled pro id with `temperature: not_sent` as the remedy. One YAML example.
- **Stale sentences rewritten:** switching-providers.md no longer says the pro ids are served by an API the adapter does not call; reasoning-effort.md's `### Not covered` bullet now says Responses-wire models carry the level as `reasoning.effort`, `### Reasoning text is not requested` describes the `reasoning_summary` opt-in (text lands in `LlmResponse.reasoning` and the streamed fragments; an invalid-request refusal names the setting and is never re-sent; no level is accepted from configuration until the probe), and the timeout bullet states the 1800 s placeholder.
- **configuration.md `### Treasurer pricing`:** the plan's pricing sentence in full, plus that no price ships with Paladin and the shipped example has no row for the four ids.
- **Example config:** `config.example.yml` shows `gpt-5.5-pro: {timeout_seconds: 1800}` and `gpt-5.5-pro-2026-04-23: {wire: responses}` commented, each with a comment; the full fixture mirrors them uncommented. Neither sets `reasoning_summary`.
- **Registers:** 12.1 M-B-67 (pro ids over `/responses`, with the body and timeout facts and the cache-write finding), M-B-68 (never re-sent, `PostSendFailure`), M-B-69 (two 404 bodies now `UnsupportedParameter`), M-B-70 (vision on the Responses wire); 12.2 `N` rows for `LlmError::PostSendFailure`, the three `ModelOverride` fields and the two new enums (no allowlist entry; `check-migration-allowlist.sh` passes); 12.5 one bullet for the three keys; 12.8 checklist items 22 to 25.

## New `M-B-` ids

| ID | Subject |
| -- | ------- |
| M-B-67 | The four OpenAI pro-tier ids are served over the Responses wire (body shape, timeout placeholder, cache-write finding, Treasurer refusal until priced) |
| M-B-68 | A Responses-wire call that may have been sent is never sent again; new `LlmError::PostSendFailure` |
| M-B-69 | Chat-wire Responses-only 404 bodies: `ModelNotAvailable` becomes `UnsupportedParameter` (param `wire`), no longer retried |
| M-B-70 | Vision on a Responses-wire model goes to `/responses`; `OpenAI-Organization` on that request; `is_vision_model` unchanged |

## Task Commits

1. **Task 1 (tracer): the Responses-wire section, the example config and its fixture** - `73045d6` (docs)
2. **Task 2: reasoning-effort and configuration pages, MIGRATION and CHANGELOG rows** - `b290c03` (docs)

Tracer gate (autonomous form): the tracer's `<verify>` (`make check-doc-config`, `config_example_roundtrip`, `registry::switching_page_tests`, the two heading counts) was run on the Task 1 state and passed before Task 2 began.

## Plan versus code (discrepancies; the docs follow the code)

1. **`max_output_tokens`.** The plan's truth says it is sent "only when the request sets `max_tokens`". That is exactly what the adapter does, but `PromptParameters::default()` sets `max_tokens: Some(1000)`, so a request built with defaults sends `max_output_tokens: 1000` (the 66-11 golden shows it). The docs state both and call the default "an open decision"; MIGRATION M-B-67 says the same. Not decided here.
2. **"Only a failure to connect is retried."** The code retries a connection that could not be made and is not a timeout (`is_connect() && !is_timeout()`); a connect timeout is a `PostSendFailure`. A 429 is neither: it is surfaced once as `RateLimitExceeded`/`UsageLimitExceeded` (66-05), and the layers above treat it as on every adapter. The docs say so rather than imply a 429 is a `PostSendFailure`.
3. **"The pro ids have no price row in the shipped example."** The shipped example has no price rows at all (`pricing: {}`; no price ships with Paladin). The docs say that instead.
4. **"Until Phase 67".** The ROADMAP's Phase 67 criterion is a report of unpriced graph-node models at graph registration, not a run-time refusal. The docs say "planned to report ... a report, not a refusal".
5. **`ModelOverride` and `ReasoningSummary`/`OpenAiWire` in 12.2.** The plan lists "the two new enums" as one row; they are one row naming both. The `ModelOverride` row notes the struct was already `#[non_exhaustive]` (so new fields are additive).
6. **A stale CHANGELOG sentence.** `crates/paladin-llm/CHANGELOG.md` still said "Nothing reads the three fields yet" from plan 66-04; it was rewritten to point at the new entry (it was in this plan's files).
7. **Reasoning-summary refusal wording.** The plan says "a vendor refusal on an opted-in call is returned once, never re-sent, and names the setting". The code appends the naming sentence only to an `InvalidPrompt` (the 400-class refusal); a 401 or 429 keeps its own error without it (66-07 test). The docs say that.

## Deviations from Plan

None under Rules 1 to 4. Additions beyond the plan's list, all inside its files: four 12.8 checklist items (22 to 25), a closing paragraph in `configuration.md` rather than a bullet, and the one-line `reasoning-effort.md` timeout note.

## Requirements

- **RESP-10** marked complete: the switching-providers and reasoning-effort docs cover the wire, its `store` default and its timeout behaviour, truthfully before the probe. Plans 66-15 and 66-16 will replace the labelled pre-probe sentences with measured ones; that is a refresh of values, not undelivered coverage.
- **RESP-09** stays Pending: this plan documents what fails closed and what does not, but the dated live probe, the seeded pro rows and the owner-attested price rows are plans 66-13 to 66-16.

## Open items carried, not decided

Absent `usage` on a completed body (not documented); default `max_output_tokens` 1000 on pro calls (documented as open); the 1800 s default timeout and the 32 MiB stream line cap (the timeout is documented as unmeasured; the line cap is not user-facing); no `reasoning_summary` level accepted from YAML until the probe; no price value written anywhere; whether a pro model accepts `temperature`, `top_p` or images (documented as unmeasured).

## Verification Run

| Command | Result |
| ------- | ------ |
| `make check-doc-config` | 162 YAML blocks, 0 failed (after each task) |
| `cargo test -p paladin-ai --test config_example_roundtrip` | 16 passed, 0 failed |
| `cargo test -p paladin-llm --all-features --lib registry::switching_page_tests` | 15 passed (run after Task 1 and after Task 2) |
| `cargo test -p paladin-llm --all-features --lib registry::reasoning_page_tests` | 15 passed |
| `./scripts/check-migration-allowlist.sh` | exit 0, allowlist set-equal to the 12.2 register |
| `make check-changelogs` | exit 0 (11 crates) |
| `make check-doc-models` | OK, 184 files, 0 deprecated literals |
| `make check-key-shapes` | OK, 5319 files, 0 key shapes |
| `make api-surface` | 'API surface unchanged' (4331 items), exit 0; no baseline refresh and no CHANGELOG surface note needed |
| grep checks | one `## OpenAI Responses wire`, one `## Responses`, 0 'which this adapter does not call', 0 'Responses API\*\* is not used', `Phase 67` 2, `PostSendFailure` 3/1/1, wire/timeout/summary key refs in MIGRATION 5 |
| mdBook build or link check | not run: `mdbook` is not installed and the repo has no link-check script; the new intra-doc links were written against existing headings (`#treasurer-pricing`, `#reasoning-text-is-not-requested`, `#unmeasured-models-and-the-override`, `#openai-responses-wire`) |

No live vendor call was made and no OpenAI key was used.

## Known Stubs

None. No placeholder or empty-data text was added; the unmeasured values are labelled in the sentence that states them.

## Threat Flags

None. T-66-42 (the pricing statement) is mitigated by the exact who-is-and-is-not-refused sentence with no 'fails closed' wording and the Phase 67 gap named; T-66-43 by the `store: false` statement; T-66-44 by labelling the timeout, summary levels, cache-write placement and pro-model behaviour as unmeasured.

## Self-Check: PASSED

- FOUND: `docs/src/user-guides/switching-providers.md` (contains `## OpenAI Responses wire`)
- FOUND: `MIGRATION.md` (contains `PostSendFailure`, M-B-67 to M-B-70)
- FOUND commits: `73045d6`, `b290c03`
