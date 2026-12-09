---
phase: 65-z-ai-full-provider
plan: 10
subsystem: llm
tags: [zai, seed-probe, registry, adr-0061, owner-rulings, checkpoint-decision]

requires:
  - phase: 65-z-ai-full-provider
    provides: "the dated raw live transcript (65-09), the 65-SEED-PROBE.md template and the z.ai adapter (65-01 to 65-08)"
provides:
  - "65-SEED-PROBE.md: curated provenance, scrub-check result, intake notes and the scrubbed --probe/--usage transcript verbatim"
  - "65-EFFORT-PROBE.md: the scrubbed --effort transcript in the same shape"
  - "seeded::ZAI: five evidence-backed rows (glm-5 to glm-5.4), each with a `// Source: 65-SEED-PROBE.md` comment and verified_on 2026-12-09"
  - "zai_seed_matches_the_transcript and the widened probe-date pin (every_entry_carries_a_recorded_probe_date, PROBE_DATES [&str;3])"
  - "Owner rulings on default model, stop cap, effort wire, quota mapping, regain_hint and two extras, recorded verbatim"
affects: [65-11, 65-12]

tech-stack:
  added: []
  patterns:
    - "Seed rows cite the transcript section and probe row in a `// Source:` comment and are pinned to the transcript by a test"
    - "Owner decision recorded verbatim in the evidence file before any plan applies it"

key-files:
  created:
    - .planning/phases/65-z-ai-full-provider/65-EFFORT-PROBE.md
  modified:
    - .planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md
    - crates/paladin-llm/src/registry/seeded.rs
    - crates/paladin-llm/src/registry/mod.rs
    - docs/src/user-guides/switching-providers.md
    - docs/src/user-guides/reasoning-effort.md

key-decisions:
  - "Default model switches to glm-5.4 (owner's own choice, against the recommendation to keep glm-5.3); plan 65-11 applies it"
  - "Stop cap for glm-5.3 and glm-5.4 stays at the conservative floor of 1; a different-prompt re-probe is a possible later follow-up"
  - "Effort wire option B: TopLevelEffort with the measured levels plus auto, off stays refused; gap items C and D deferred"
  - "Quota mapping stays owner-accepted unverified; regain_hint stays None; temperature stays Range(0.0, 1.0) for glm-5.3/5.4; penalties stay NotSent"

requirements-completed: []  # ZAI-05 and ZAI-04 are not ticked: plans 65-11 and 65-12 deliver the rest

coverage:
  - id: D1
    description: "Raw live transcripts scrubbed, curated and committed as 65-SEED-PROBE.md and 65-EFFORT-PROBE.md; the raw file was never committed"
    requirement: "ZAI-05"
    verification:
      - kind: other
        ref: "./scripts/check-key-shapes.sh (OK: 5227 files scanned, 0 credential key shapes)"
        status: pass
    human_judgment: false
  - id: D2
    description: "seeded::ZAI five rows pinned to the transcript, probe-date pin widened"
    requirement: "ZAI-05"
    verification:
      - kind: unit
        ref: "crates/paladin-llm/src/registry/mod.rs#zai_seed_matches_the_transcript"
        status: pass
      - kind: unit
        ref: "crates/paladin-llm/src/registry/mod.rs#every_entry_carries_a_recorded_probe_date"
        status: pass
    human_judgment: false
  - id: D3
    description: "Owner rulings recorded verbatim under ## Owner rulings before 65-11 applies them"
    requirement: "ZAI-05"
    verification: []
    human_judgment: true
    rationale: "The rulings are the owner's decisions; their fidelity to the verbatim reply is a reading, not a computation"

duration: 1h 2m
completed: 2026-12-09
status: complete
---

# Phase 65 Plan 10: Seed z.ai from the Live Probe Summary

**Five z.ai model rows (glm-5 to glm-5.4) seeded from the dated 2026-12-09 live probe, pinned to the scrubbed transcript by test, with the owner's rulings (default model to glm-5.4, effort wire option B) recorded verbatim for plan 65-11 to apply.**

## Performance

- **Duration:** about 1h 2m across the tracer task and the continuation (tracer commit 22:15:12Z, rulings commit 22:46:21Z; the owner's reply arrived between)
- **Completed:** 2026-12-09
- **Tasks:** 2 (Task 1 tracer, Task 2 owner decision)
- **Files modified:** 6 (plus this SUMMARY)

## Accomplishments

- Scrubbed, curated and committed the raw transcripts: `--probe` and `--usage` in 65-SEED-PROBE.md (raw lines 1-235), `--effort` in the new 65-EFFORT-PROBE.md (raw lines 236-392), byte-identical to the session copy. Runs 2026-12-09 21:44:57Z, 21:52:15Z and 21:55:19Z at commit c2b4ad11.
- Seeded `seeded::ZAI` with five rows, each carrying `// Source: 65-SEED-PROBE.md` and `verified_on` 2026-12-09. Added `zai_seed_matches_the_transcript` and widened the probe-date pin (`PROBE_DATES` is now `[&str; 3]`; the test is renamed `every_entry_carries_a_recorded_probe_date`). Eight listed-but-unprobed ids were added to the unseeded-id test.
- Brought the switching-providers z.ai rows and footnote [j] in line with the seed in the same commit as the seeding, keeping the drift test green.
- Recorded the owner's rulings verbatim under `## Owner rulings` in 65-SEED-PROBE.md, with items 2-5, A and B marked as adopted from the executor's recommendation.

## Scrub check

The scrub found 0 hits. The scanner was shown to fire on a planted sample first, so the zero is a real negative. After the final edit, `./scripts/check-key-shapes.sh` reports `OK: 5227 file(s) scanned, 0 credential key shape(s) (allowlisted: 9)`. The raw file was never added to git.

## Rows seeded

| Value | glm-5 / glm-5.1 / glm-5.2 | glm-5.3 / glm-5.4 |
|-------|---------------------------|-------------------|
| stop | `Supported { max: Some(4) }` (4 accepted and honoured, 5 rejected with code 1214) | `Supported { max: Some(1) }`, a conservative floor: rows 10 and 11 returned EMPTY content, so the cap is not measured |
| temperature | `Range(0.0, 1.0)` (1.01 rejected, code 1210) | `Range(0.0, 1.0)` (1.01 was accepted; the upper bound is not placed by the transcript) |
| top_p | `Range(0.0, 1.0)`, contract-derived (0.5 accepted, edge not measured) | same |
| frequency/presence penalty | `NotSent` (the adapter's request type carries neither field) | same |
| reasoning, json_object, json_schema | true | true |
| context window, max output | not seeded (not observed) | not seeded |
| effort | `Unmeasured` until 65-11 applies ruling 3 | same |

Usage accounting (`--usage`): reasoning tokens are inside completion tokens for all five, with vendor total equal to prompt plus completion. This agrees with the engine's default reading, so no usage setting changes.

## 429 re-verification

No call returned 429 and no quota-class body was captured (quota-capture method (a), none, was approved). `ZAI_QUOTA_CODES` is neither confirmed nor contradicted and stays owner-accepted unverified (precedent R-2). All 26 non-200 answers were 400s with business code 1214 (row 12, five models) or 1210 (row 5 on three models and the 18 effort rejections). Neither code is on `ZAI_QUOTA_CODES`, and `zai_error_override` acts only on status 429, so none would be classified as a usage limit; this agrees with what the captures mean. The 400 body shape `{"error":{"code":"<string>","message":"..."}}` is one `zai_business_code` reads; the 429 body shape stays unmeasured. `regain_hint` stays `None`.

## Owner rulings

Recorded 2026-12-09 in 65-SEED-PROBE.md under `## Owner rulings`. Owner's reply, verbatim:

> 1. glm-5.4
> accept recommendations for the rest

Resolved terms (nothing is applied in this plan; 65-11 applies them, 65-12 the docs and CHANGELOG):

1. **Default model: switch to `glm-5.4`** (the owner's own choice, against the recommendation to keep `glm-5.3`). 65-11 changes `ZAI_DEFAULT_MODEL`, the head of the fallback list, and the `config.example.yml`, fixture and docs default; a MIGRATION 12.1 behavioural row and CHANGELOG entries follow in 65-11/65-12 per their file lists.
2. **Stop cap for glm-5.3 and glm-5.4** (adopted): (a) keep the floor of 1 as seeded; (b) a re-probe with a different stop prompt is a possible later follow-up, not commissioned now.
3. **Effort wire: option B** (adopted): `TopLevelEffort` with the measured levels plus `auto`; `off` stays refused. glm-5.3/glm-5.4: low, high, max, auto. glm-5/5.1/5.2: minimal, low, medium, high, xhigh, max, auto. Requests with no effort stay byte-identical. Gap items C (an additive `ReasoningWire` variant to recover `off`) and D (re-probe `reasoning_effort: "none"`) are follow-ups, not this phase.
4. **Quota mapping** (adopted): owner-accepted unverified, unchanged.
5. **`regain_hint`** (adopted): keep `None`.
- **A.** Temperature upper bound for glm-5.3/glm-5.4 (adopted): keep `Range(0.0, 1.0)`.
- **B.** Penalties (adopted): keep `NotSent`.

## Task Commits

1. **Task 1 (tracer): Scrub, curate and seed the z.ai rows end to end** - `7423d32` (feat)
2. **Task 2 (checkpoint:decision): Owner rulings** - `38763ad` (docs; records the rulings in 65-SEED-PROBE.md)

**Plan metadata:** the SUMMARY, STATE and ROADMAP commit follows this file.

## Files Created/Modified

- `.planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md` - curated provenance, intake notes, scrubbed `--probe`/`--usage` transcript, owner rulings
- `.planning/phases/65-z-ai-full-provider/65-EFFORT-PROBE.md` - scrubbed `--effort` transcript (new)
- `crates/paladin-llm/src/registry/seeded.rs` - the five `ZAI` rows with `// Source:` comments
- `crates/paladin-llm/src/registry/mod.rs` - `zai_seed_matches_the_transcript`, `PROBE_DATES [&str; 3]`, renamed pin test, eight unseeded ids
- `docs/src/user-guides/switching-providers.md` - z.ai behaviour rows and footnote [j]
- `docs/src/user-guides/reasoning-effort.md` - five refused/unverified per-model rows (see Deviations)

## Decisions Made

See `key-decisions` in the frontmatter and the Owner rulings section above.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] reasoning-effort.md rows added outside the plan's file list**
- **Found during:** Task 1
- **Issue:** Seeding the z.ai rows made `reasoning_page_tests` fail unless the reasoning-effort page listed the per-model rows.
- **Fix:** Added five refused/unverified per-model rows to `docs/src/user-guides/reasoning-effort.md` (effort stays `Unmeasured` until 65-11).
- **Files modified:** `docs/src/user-guides/reasoning-effort.md`
- **Commit:** `7423d32`

### Process notes

- The executor stopped for the Task 2 decision without a separate tracer `checkpoint:human-verify`, because the decision covered the same evidence (the seeded slice and the transcript it rests on).

## Known Issues and Deferred Items

- **Known red test:** `zai::adapter::tests::zai_default_model_is_unprofiled_and_the_response_says_so` asserts `seeded::ZAI` is empty and now fails (lib run: 1641 passed, 1 failed). It pins the pre-probe state and is fixed by 65-11 Task 1, which also applies the default-model ruling. It is a direct consequence of seeding, not a regression.
- **Stale prose left for 65-11/65-12:** the switching-providers statement "Every model is unprofiled", the reasoning-effort Z.ai bullet, the `zai/adapter.rs` module docs, and the adapter and docs statements "not live-measured: no usage probe has been run against z.ai".
- **Follow-up gap items (not this phase):** C (additive `ReasoningWire` variant to recover `off`), D (re-probe `reasoning_effort: "none"`), and a different-prompt stop re-probe for glm-5.3/glm-5.4.

## Known Stubs

None. Context window and max output are deliberately unseeded (not observed), not placeholders.

## Threat Flags

None. No new endpoint, auth path or trust-boundary surface; the credential scrub was verified with a firing scanner.

## Issues Encountered

None beyond the known red test above.

## Next Phase Readiness

Plan 65-11 can apply the rulings: default model to glm-5.4, `TopLevelEffort` with the measured levels plus `auto`, and the fix for the known red test. ZAI-05 and ZAI-06 stay open (not ticked) until 65-11 and 65-12 deliver the rest.

## Self-Check: PASSED

- FOUND: 65-SEED-PROBE.md, 65-EFFORT-PROBE.md, seeded.rs, registry/mod.rs, switching-providers.md
- FOUND commits: 7423d32, 38763ad
- `zai_seed_matches_the_transcript` passes with `--features zai`; `./scripts/check-key-shapes.sh` reports 0 key shapes
