---
phase: 66-openai-responses-wire
plan: 14
subsystem: seed-evidence
tags: [openai, responses-wire, seed-probe, owner-rulings, resp-09, adr-0061]
status: complete

requires:
  - phase: 66-openai-responses-wire
    provides: "plan 66-13's owner-run transcript (105 of 105 planned calls) and the live run record"
provides:
  - "66-SEED-PROBE.md as the committed seed source: provenance, scrub check (zero hits), intake notes, prices section, owner rulings, and the scrubbed transcript verbatim"
  - "Seeded `gpt-5.5-pro`, `gpt-5.4-pro` and `gpt-5.2-pro` rows in `seeded::OPENAI` (verified_on 2026-12-10), pinned by `openai_pro_seed_matches_the_transcript`; `PROBE_DATES` gains 2026-12-10"
  - "The owner's reply, quoted and dated, adopting 18 recommended answers, each mapped to the plan that applies it"
  - "A Phase 67 todo for the default max_tokens 1000 question (item 16)"
affects: [66-15 (applies the code-bearing rulings, including two it does not list), 66-16 (docs and price rows: none)]

tech-stack:
  added: []
  patterns:
    - "Mechanical seeding from the transcript in Task 1, owner judgement recorded separately in Task 2, as in Phase 65's 65-10"

key-files:
  created:
    - .planning/todos/pending/2026-12-10-default-max-tokens-1000-vs-pro-tier-reasoning.md
  modified:
    - .planning/phases/66-openai-responses-wire/66-SEED-PROBE.md
    - crates/paladin-llm/src/registry/seeded.rs
    - crates/paladin-llm/src/registry/mod.rs
    - crates/paladin-llm/src/openai/wire.rs
    - crates/paladin-llm/src/openai/responses/request.rs
    - crates/paladin-llm/tests/golden/reasoning_unset/openai-responses.json
    - docs/src/user-guides/switching-providers.md
    - docs/src/user-guides/reasoning-effort.md

key-decisions:
  - "The owner replied 'approve recommendations' on 2026-12-10; that adopts the orchestrator's recommended answers to all 18 items. The owner named no value of their own, and the record says so"
  - "No price was supplied: the three pro ids stay unpriced (refused under a Treasurer ceiling, `cost: None` adapter-direct)"
  - "Items 14 (seed `auto` effort) and 18 (`sse.rs` dead-code gate) are owner rulings for plan 66-15 even though 66-15-PLAN.md lists neither"

requirements-completed: []  # RESP-09 stays Pending until plan 66-16: 66-15 applies the rulings in code and 66-16 closes the docs and gates

coverage:
  - id: D1
    description: "66-SEED-PROBE.md holds provenance, scrub check, intake notes, prices, owner rulings and the verbatim scrubbed transcript; the raw file was never committed"
    requirement: RESP-09
    verification:
      - kind: other
        ref: "grep -cE '^## (Provenance|Scrub check|Intake notes)$' prints 3; grep -c '^## Owner rulings$' prints 1; ./scripts/check-key-shapes.sh exits 0 (5321 files, 0 shapes); git log --all --name-only --format= | grep -c 'raw-transcript' prints 0"
        status: pass
    human_judgment: false
  - id: D2
    description: "Each pro id that answered P-01 over /responses has a row built only from measured values, pinned to the transcript, with the docs tables matching"
    requirement: RESP-09
    verification:
      - kind: test
        ref: "task 1 commit 086774b: registry::, openai:: and conformance suites, openai_pro_seed_matches_the_transcript, every_entry_carries_a_recorded_probe_date, the two docs drift tests"
        status: pass
    human_judgment: false
  - id: D3
    description: "The owner's rulings are quoted verbatim and dated before any is applied; prices are recorded as none supplied"
    requirement: RESP-09
    verification: []
    human_judgment: true
    rationale: "The owner's approval is evidence only the owner gives; a reader checks the quote against the table of adopted answers"

duration: owner-gated (Task 1 earlier in the session; this continuation about 30 min)
completed: 2026-12-10
---

# Phase 66 Plan 14: Seed Evidence and Owner Rulings Summary

The owner-run Responses-wire transcript is now the committed seed source for three pro-tier OpenAI rows, and the owner's
post-probe rulings are recorded (quote, date and the 18 adopted answers) for plan 66-15 to apply in code.

## Performance

- **Duration:** owner-gated; Task 1 earlier in the session, this continuation (Task 2) about 30 min
- **Completed:** 2026-12-10
- **Tasks:** 2 of 2 (Task 1 tracer, Task 2 checkpoint:decision, now answered)
- **Files modified:** 8 in Task 1, plus 66-SEED-PROBE.md and one todo in Task 2

## Accomplishments

- Task 1 (commit `086774b`): scrubbed and curated the transcript, seeded the three pro rows, pinned them, updated both docs tables.
- Task 2 (commit `5d99f49`): recorded the owner's reply and the adopted answers under `## Owner rulings`, recorded "none supplied" under `## Prices (owner-attested, D-08)`, and opened the Phase 67 follow-up.

## Task Commits

1. **Task 1: Scrub and curate the transcript, and seed the pro rows it backs** - `086774b` (feat)
2. **Task 2: Owner rules on the evidence-dependent choices** - `5d99f49` (docs)

## Scrub check

Zero hits in every class on a scratch copy of the transcript: `redact_secret_patterns` markers (`Bearer `, `sk-`, `AKIA`,
`key=`, `token=`, JWT-shaped runs), every `scripts/check-key-shapes.sh` shape, authorization-style header lines, and the
value of each of the 11 credential-named environment variables. The scanner was first shown to fire on a planted sample.
Nothing was redacted and nothing was asked of the owner. `./scripts/check-key-shapes.sh` exits 0 after this plan's
commits (5321 files scanned, 0 shapes, 9 allowlisted). The raw transcript was never added to git
(`git log --all --name-only --format= | grep -c 'raw-transcript'` prints 0). Full table: `## Scrub check` in 66-SEED-PROBE.md.

## Rows seeded

`gpt-5.5-pro`, `gpt-5.4-pro` and `gpt-5.2-pro`, all answering P-01 over `/responses` with HTTP 200; `gpt-5-pro` was not run
and stays unseeded. Each row, from P-01, P-05, P-08 and P-10 only, `verified_on` 2026-12-10:

- `temperature` `Fixed(1.0)` (only 1.00 answered 200), `top_p` `NotSent`, penalties and `stop` `NotSent`
- `json_object` and `json_schema` on, `with_reasoning(false)` (the default call returned no reasoning text)
- effort levels `medium, high, xhigh`, off refused (`none` drew 400), `with_effort_verified_on("2026-12-10")`
- no window, no maximum output, no price

`auto` effort is not on these rows yet; that is owner ruling 14, applied by plan 66-15.

## Intake summary

Per item, the measured result and the ruling it fed (full notes in `## Intake notes`):

- P-13 (D-02): longest call anywhere 30.3 s; the long streamed call produced 24 to 44 output tokens, so no long-call evidence
- P-09 (D-14, D-15): `auto`, `concise`, `detailed` accepted on all three ids; no valid level refused, so the real refusal shape is unverified
- P-15 (D-10, D-11): chat answered 404 on all three; "not a chat model" appears, "only supported in v1/responses" does not
- P-04 (RESP-04, FA-08): usage populated on `incomplete` (buffered all three, streamed two); `cache_write_tokens` 0 on every row
- P-06 (FA-03): largest `data:` line 4,806 bytes
- P-07 (D-20): floor of 16 confirmed
- P-08 (FA-02): `temperature` 1.00 only, `top_p` refused, on all three ids
- P-12 (FA-07): `final_answer` on two ids, no `phase` on `gpt-5.2-pro`
- P-14: not run. P-16, P-17, P-19: not run, as approved
- `gpt-5.2-pro` streamed P-04 ended with `response.failed` and no usage (one example on one id)

## Owner rulings

The owner's reply to the 18 items, verbatim, on 2026-12-10:

> approve recommendations

That adopts the orchestrator's recommended answers below. These are the recommendations the owner approved; the owner named
no value of their own on any item. The owner also accepted the change to
`crates/paladin-llm/tests/golden/reasoning_unset/openai-responses.json` made in `086774b`.

| # | Item | Adopted answer | Who applies it |
|---|------|----------------|----------------|
| 1 | D-02 timeout | Keep 1800 s; documented as not measured by a long call | 66-15 Task 1 (comment only) |
| 2 | D-14 summary levels | All three: `auto`, `concise`, `detailed` | 66-15 Task 1 (code) |
| 3 | D-08 prices | None supplied on 2026-12-10; the three pro ids stay unpriced | 66-16 (none) |
| 4 | Window, maximum output | Leave unset for all three ids | 66-15 Task 2 (no change) |
| 5 | D-10 list | Keep all four ids | 66-15 Task 2 (no change) |
| 6 | D-11 phrases | Keep both phrases | 66-15 Task 2 (no change) |
| 7 | D-15 summary refusal | Owner-accepted unverified; keep the generic mapping and the setting sentence | 66-15 Task 3 (comment only) |
| 8 | FA-02 sampling | Add a `NotSent` mask for `temperature` and `top_p` on unprofiled Responses-wire ids | 66-15 Task 3 (code) |
| 9 | FA-03 line cap | Keep 32 MiB | 66-15 Task 3 (comment only) |
| 10 | FA-07 message phases | Keep returning every message's text | 66-15 Task 3 (comment only) |
| 11 | RESP-04 usage on `incomplete` | Confirm the mapping | 66-15 Task 3 (comment only) |
| 12 | P-14 wording | Owner-accepted unverified; keep "possibly billed" | 66-16 docs (unchanged wording) |
| 13 | FA-08 cache-write | Owner-accepted unverified; keep the unplaced count and its finding | 66-15 Task 3 (comment only) |
| 14 | Seed `auto` effort on the three pro rows | Seed it (P-01 no-effort 200 on all three) | **66-15, not listed in its plan** |
| 15 | Absent usage on `completed` | Keep unflagged | none |
| 16 | Default `max_tokens` 1000 | Open a Phase 67 follow-up; no code now | todo recorded (below) |
| 17 | `gpt-5.2-pro` failed stream | Keep the current mapping (non-retried `PostSendFailure`, possibly-billed detail when usage is absent) | none |
| 18 | `sse.rs` dead code in a `deepseek`-only build | Fix in plan 66-15 | **66-15, not listed in its plan** |

### What plan 66-15 must apply, and what its plan text covers

Code-bearing rulings: items 2, 8, 14, 18. Comment-only: 1, 7, 9, 10, 11, 13. No change in 66-15: 3, 4, 5, 6, 12, 15, 16, 17.

66-15-PLAN.md covers items 1, 2 (Task 1) and 4 to 11 and 13 (Tasks 2 and 3). It does **not** list:

- **Item 14.** Add `.with_auto(true)` to the `EffortLevels` of `gpt_5_5_pro`, `gpt_5_4_pro` and `gpt_5_2_pro` in
  `crates/paladin-llm/src/registry/seeded.rs`, replace their "Auto: not seeded" comments with the P-01 evidence, and extend
  `openai_pro_seed_matches_the_transcript`. The two docs tables derive from the seeded rows, so
  `docs/src/user-guides/switching-providers.md` and `docs/src/user-guides/reasoning-effort.md` (neither is in 66-15's
  `files_modified`) must change in the same commit to keep the drift tests green.
- **Item 18.** Gate `LineTooLong`, `SseLines.max_line_bytes`, `with_max_line_bytes` and `push_checked` in
  `crates/paladin-llm/src/sse.rs` (not in 66-15's `files_modified`) with `#[cfg(feature = "openai")]` or
  `cfg_attr(not(feature = "openai"), allow(dead_code))`; verify with
  `cargo clippy -p paladin-llm --all-targets --no-default-features --features deepseek -- -D warnings`. Source:
  `deferred-items.md`, found by plan 66-11.

Both are recorded as explicit owner rulings for 66-15 in 66-SEED-PROBE.md `## Owner rulings`. Neither adds a public item,
an `LlmError` variant or a `ReasoningSummary` variant, so no 66-15 prohibition is touched. No ruling needs a gap plan.

### Follow-up recorded

Item 16: `.planning/todos/pending/2026-12-10-default-max-tokens-1000-vs-pro-tier-reasoning.md` (`resolves_phase: 67`).

## Deviations from Plan

### Auto-fixed issues

**1. [Rule 1 - Bug] A scripted edit overwrote the wrong span of 66-SEED-PROBE.md**
- **Found during:** Task 2
- **Issue:** The first edit anchored on a heading string that also appears in running text near the top of the file, so it replaced a large span (including the intake notes and the transcript) with the new sections.
- **Fix:** Restored the file from the committed copy (`git checkout -- <that file>`, a single file this task had modified), then redid the edit with a line-anchored match. The diff against `086774b` now removes only the two placeholder blocks; the transcript and intake notes are byte-identical.
- **Files modified:** `.planning/phases/66-openai-responses-wire/66-SEED-PROBE.md`
- **Commit:** `5d99f49` (never committed in the clobbered state)

Otherwise: none beyond Task 1's own record (the chat golden fixture `reasoning_unset/openai-responses.json` lost the refused `temperature` 0.7 and `top_p` 1.0 in `086774b`; the owner accepted it).

## Auth gates

None.

## Known Stubs

None added. The pro rows carry no window, maximum output or price by owner ruling (items 3 and 4), not as a stub.

## Threat Flags

None.

## Issues Encountered

None beyond the deviation above. No live vendor call was made in this continuation.

## Self-Check: PASSED

- `.planning/phases/66-openai-responses-wire/66-SEED-PROBE.md` exists; `## Owner rulings` count 1, `## Prices (owner-attested, D-08)` count 1
- `.planning/todos/pending/2026-12-10-default-max-tokens-1000-vs-pro-tier-reasoning.md` exists
- Commits `086774b` and `5d99f49` exist
- `./scripts/check-key-shapes.sh` exits 0
