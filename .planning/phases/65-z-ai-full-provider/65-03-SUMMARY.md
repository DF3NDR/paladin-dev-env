---
phase: 65-z-ai-full-provider
plan: 03
subsystem: llm-live-probe-harness
tags: [paladin-llm, z-ai, live-vendor-smoke, stop-sequences, error-shape, operator-gate]

requires:
  - phase: 65-z-ai-full-provider
    provides: "z.ai provider registered and probeable (plan 65-01)"
provides:
  - "ProbeKind::StopTwo and ProbeKind::StopFour on every wire, with an END-last stop array and a stop prompt that elicits END"
  - "StopCheck (honoured / ignored / inconclusive) computed from the reply text and rendered without echoing it"
  - "error_shape reads the flat top-level business code as well as the nested error.code"
  - "65-SEED-PROBE.md header template with the owner-gated quota-body capture procedure and the stop-cap reading rule"
affects: [65-09, 65-10, "phase 66 (extends this harness)"]

tech-stack:
  added: []
  patterns:
    - "A behavioural stop check: the last stop word is the one the prompt elicits, so accept-but-ignore is visible"
    - "Only an enum survives the parse of a probe response; the text it came from is dropped"

key-files:
  created:
    - .planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md
  modified:
    - crates/paladin-llm/examples/live_vendor_smoke.rs

key-decisions:
  - "New stop kinds are added to every provider's probe plan, not z.ai only: the 1-versus-N question is generic and one ordered plan keeps the transcript uniform (reversible: an example binary)"
  - "No burst mode for provoking a 429; the procedure names a bounded burst as an owner-approved option only"
  - "The stop-check word lands in the first (status) cell of the probe table row, appended after any note; no new column"
  - "A top-level code is read only when the body has no error object; an error object without a code does not fall back to it"
  - "quota_shaped is unchanged (broad net); code classification is left to plan 65-10 intake"

patterns-established:
  - "Evidence templates carry procedure and placeholders only; the single-source rule is written into the file"

requirements-completed: [ZAI-05]

duration: 22min
completed: 2026-12-09
status: complete
---

# Phase 65 Plan 03: Stop-Cap and Error-Shape Probe Harness Summary

**The `--probe` harness now measures 1, 2, 4 and 5 stop sequences with an honoured-or-ignored check, reads both documented z.ai error shapes' business codes, and the `65-SEED-PROBE.md` operator-gate template exists, all verified offline.**

## Performance

- **Duration:** about 22 min (two executor sessions split by the tracer checkpoint)
- **Completed:** 2026-12-09
- **Tasks:** 2 (1 tracer, 1 TDD auto)
- **Files modified:** 2 (1 created)

## Accomplishments

- A vendor that accepts a stop array but applies only its first word is now recorded `stop ignored` rather than looking like it accepted the array. The 2-word and 4-word arrays end in `END`, which the prompt "Reply with exactly these three words: ping END pong" elicits.
- The 1-versus-4 conflict (z.ai's prose limit versus its schema `maxItems: 4`) can be read from the transcript one step either side of each threshold.
- `error_shape` records the code of the flat shape `{"code":1113,..}` (string or number) alongside the nested `{"error":{"code":"1113"}}`; nested wins when both exist.
- `65-SEED-PROBE.md` names every owner approval the operator gate needs, including the four quota-capture options (none, no-balance key, out-of-plan model, bounded burst), each code marked `[ASSUMED]`.

## Task Commits

1. **Task 1 (tracer): two- and four-stop probes, end to end from the plan to the --dry-run output** - `b139b73` (feat)
2. **Task 2: honoured-or-ignored stop check, flat error code capture, probe template** - `035f253` (feat)

## RED evidence

**Task 1.** The first `make test-llm-examples` run after the two new tests were written failed to compile: E0425 for `STOP_PROBE_PROMPT`, E0599 for `ProbeKind::StopTwo` and `ProbeKind::StopFour`. Tests: `probe_plan_lists_stop_counts_one_two_four_five_in_order`, `request_bodies_carry_two_and_four_stop_sequences_on_each_wire`. GREEN: 71 passed, 0 failed.

**Task 2.** The first `make test-llm-examples` run after the tests were written failed to compile, 23 errors: 7 E0425 `stop_check`, 4 E0425 `response_text`, 3 E0425 `stop_check_cell`, 8 E0433 `StopCheck`, 1 E0560 `Parsed` has no field `stop_check`. GREEN: 76 passed, 0 failed. Tests that went red-to-green:
`stop_check_classifies_honoured_ignored_and_inconclusive`, `stop_check_cell_never_echoes_response_text`, `error_shape_reads_a_top_level_code_as_string_or_number`, `error_shape_prefers_the_nested_error_code`, plus an added `response_text_is_read_from_each_wire_without_reasoning_parts` (the helper that feeds `stop_check`, excluding reasoning parts on all three wires).

## Dry-run tracer output (Z.ai section)

`env -u ZAI_API_KEY cargo run -p paladin-llm --example live_vendor_smoke --features openai,anthropic,deepseek,kimi,qwen,grok,ollama,gemini,zai,openai-compatible -- --probe --dry-run --models z.ai=glm-5.3` exits 0 with no key set. The Z.ai section lists, in order:

| # | Probe | Result |
|---|-------|--------|
| 9 | stop sequences: 1 | planned |
| 10 | stop sequences: 2 | planned |
| 11 | stop sequences: 4 | planned |
| 12 | stop sequences: 5 | planned |

Call count: 15 probes per candidate. With Z.ai's default four candidates (glm-5.3, glm-5.2, glm-5.1, glm-5) that is 60 calls; plan 65-09 takes the exact count from `--dry-run` before any spend. Each re-probe of any provider now makes two more calls per candidate than before this plan.

## Tests whose expected plan changed

None. No existing test asserted the plan's length or exact label list, so no existing expectation was edited; the new `probe_plan_lists_stop_counts_one_two_four_five_in_order` covers the new order. `StopOne`'s body is untouched (`grep -c 'json!(\["END"\])'` is 2, as at the planning base `aa8e21c`).

## Files Created/Modified

- `crates/paladin-llm/examples/live_vendor_smoke.rs` - `StopTwo`/`StopFour`, `STOP_PROBE_PROMPT`, `StopCheck`, `stop_check`, `stop_check_cell`, `response_text`, `Parsed::stop_check`, flat-code reading in `error_shape`, module docs and `--probe` USAGE text, six new tests
- `.planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md` - header template only

## Decisions Made

See `key-decisions` above. The stop-check cell goes in the first cell (`ACCEPTED (200); stop honoured`) rather than a new column so every existing column and consumer of the table is unchanged.

## Deviations from Plan

None - plan executed exactly as written. The extra `response_text` test is added coverage for a helper the plan required, not a deviation from its scope.

## Threat model

- T-65-09 (stop-check cell): only the enum is carried past the parse; `stop_check_cell_never_echoes_response_text` pins the cell and the whole rendered outcome cell.
- T-65-10 (flat error code): the code is rendered through the existing `excerpt(.., &built.api_key)` path in the quota observation, like the nested one. The observation label now reads `error.code (or top-level code)`.
- T-65-11: call count recorded above; the ceiling is the owner's approval in plan 65-09.
- T-65-12: template carries no values (acceptance grep returns 0).

## Known Stubs

None. The angle-bracket placeholders in `65-SEED-PROBE.md` are the intended template content, filled by plans 65-09 and 65-10; not recorded in the broken-windows ledger.

## Issues Encountered

None.

## Verification

- `make test-llm-examples`: 76 passed, 0 failed (the six plan tests listed `ok`)
- `cargo clippy -p paladin-llm --example live_vendor_smoke --features <all ten> -- -D warnings`: clean
- `cargo fmt --all --check`: clean
- `./scripts/check-key-shapes.sh`: exit 0 (5219 files, 0 shapes)
- Template greps: 7 required headings present; 0 seeded-value matches
- No live vendor call was made and no key was read.

## Self-Check: PASSED

Files found: the harness, `65-SEED-PROBE.md`. Commits `b139b73` and `035f253` found in `git log`.
