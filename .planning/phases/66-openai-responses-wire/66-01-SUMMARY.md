---
phase: 66-openai-responses-wire
plan: 01
subsystem: testing
tags: [openai, responses-api, live-probe, sse, live_vendor_smoke, resp-09]

requires:
  - phase: 65-z-ai-full-provider
    provides: the probe-first operator gate shape (65-SEED-PROBE.md) and the raw-wire harness modes
provides:
  - "`live_vendor_smoke --responses`: the offline-plannable, spend-bounded raw-wire probe of the OpenAI Responses endpoint (items P-01 to P-19)"
  - "`--responses --dry-run`: every planned call, count per item and total, no network and no credential"
  - "`--max-calls` ceiling checked before any client or credential"
  - "`StreamRecorder`: SSE frame-type, size and timing recorder that stores no content"
  - "66-SEED-PROBE.md: the record template and reading rules, written before any key is used"
affects: [66-13 operator gate, 66-14 tail (scrub, seed, owner rulings), 66-10 stream line cap]

tech-stack:
  added: []
  patterns:
    - "Raw-wire probe mode as a dedicated harness mode, not a provider row (RESEARCH Pitfall 16)"
    - "Redact-then-bound excerpts for every non-2xx body; whole-row credential redaction as a last guard"
    - "Content-marker tests: a marker planted in every text field must never reach a printed row"

key-files:
  created:
    - .planning/phases/66-openai-responses-wire/66-SEED-PROBE.md
  modified:
    - crates/paladin-llm/examples/live_vendor_smoke.rs

key-decisions:
  - "The plan builder proposes no model id; candidates are exactly `--models openai=` and the control model exactly `--control-model`"
  - "Body builder always forces `store: false` and strips `previous_response_id`, `conversation`, `tools`, `tool_choice` after merging an item's patch, in addition to the plan never asking for them"
  - "Ceiling is checked before the credential is read and before any HTTP client exists"
  - "Items left out of a plan (P-13 without a cap, P-16/P-17/P-19 without a control model, unselected optional items) and derived items (P-06, P-12, P-18) are listed in the dry-run rather than raising an error"

patterns-established:
  - "Row facts are numbers, lengths and short sanitised vendor tokens only; no response text is ever stored in a facts struct"
  - "A recorder takes caller-supplied timestamps so its gap and latency fields are deterministic in tests"

requirements-completed: []  # RESP-09 advanced (offline half) but not complete: the live probe and seeded rows are plans 66-13 to 66-16

coverage:
  - id: D1
    description: "`--responses --dry-run` prints every planned call and the count per item and in total with no network access or credential read"
    requirement: RESP-09
    verification:
      - kind: unit
        ref: "make test-llm-examples (the_dry_run_prints_every_call_and_the_counts_with_no_credential, the_full_dry_run_lists_every_item_and_the_long_call_is_left_out_without_its_cap)"
        status: pass
      - kind: other
        ref: "env -u OPENAI_API_KEY cargo run -q -p paladin-llm --example live_vendor_smoke --features <all ten> -- --responses --dry-run --models openai=gpt-5.5-pro (exit 0, total planned calls: 34)"
        status: pass
    human_judgment: false
  - id: D2
    description: "Every `/responses` body carries `store: false` and none of previous_response_id, conversation, tools, tool_choice"
    requirement: RESP-09
    verification:
      - kind: unit
        ref: "make test-llm-examples (every_responses_body_stores_nothing_and_chains_nothing, a_hostile_patch_cannot_switch_retention_on_or_chain_a_response)"
        status: pass
    human_judgment: false
  - id: D3
    description: "A live run refuses when planned calls exceed --max-calls (naming both numbers); equal runs; a live run without --max-calls is a usage error"
    requirement: RESP-09
    verification:
      - kind: unit
        ref: "make test-llm-examples (the_call_ceiling_runs_at_the_limit_and_refuses_one_over, a_live_responses_run_without_a_call_ceiling_is_a_usage_error)"
        status: pass
    human_judgment: false
  - id: D4
    description: "The streaming recorder reports event types and counts, terminal or none, null terminal usage, first-frame and first-delta latency, largest gap, largest and terminal data: line bytes, [DONE] and event: flags from raw bytes"
    requirement: RESP-09
    verification:
      - kind: unit
        ref: "make test-llm-examples (the_recorder_reads_split_reads_*, a_stream_with_no_terminal_event_*, a_five_mebibyte_data_line_*, a_terminal_larger_than_every_delta_*)"
        status: pass
    human_judgment: false
  - id: D5
    description: "No response text, reasoning summary text or encrypted_content value is ever printed"
    requirement: RESP-09
    verification:
      - kind: unit
        ref: "make test-llm-examples (the_p01_row_records_numbers_and_never_the_content, a_streamed_row_records_the_recorder_fields_and_never_the_content)"
        status: pass
    human_judgment: false
  - id: D6
    description: "66-SEED-PROBE.md exists with the ten required sections, the P-01 to P-19 table, the reading rules and the no-raw-transcript statement"
    requirement: RESP-09
    verification:
      - kind: other
        ref: "section-count grep = 10, P-row grep = 19, scripts/check-key-shapes.sh exit 0"
        status: pass
    human_judgment: false

duration: 17min
completed: 2026-12-10
status: complete
---

# Phase 66 Plan 01: Responses-wire probe harness and seed-probe template Summary

**`live_vendor_smoke --responses`: a call-ceilinged, content-free raw-wire probe of the OpenAI Responses endpoint with an offline `--dry-run` plan and an SSE recorder, plus the 66-SEED-PROBE.md template written before any key is used.**

## Performance

- **Duration:** about 17 min (the start time was not captured at the top of the run; the figure is first task commit to final task commit plus reading time)
- **Started:** 2026-12-10T14:40Z (phase execution start commit)
- **Completed:** 2026-12-10T14:58Z
- **Tasks:** 3 of 3
- **Files modified:** 2 (1 created, 1 modified)

## Accomplishments

- A `--responses` mode that plans P-01 to P-19, prints every planned call with `--dry-run`, enforces `--max-calls` before a client or credential exists, and sends the plan over the raw wire with `store: false` on every body.
- Dry-run counts for four candidate ids (any four, the plan proposes none): **136 planned calls without a control model, 137 with one**. One candidate alone is 34. Adding `--long-call-cap` adds 1 per candidate (P-13), `--optional P-14` 1 per candidate, and with a control model `P-17` adds 2 and `P-19` 1 (four candidates with every option and a control model: 148). The owner's ceiling at plan 66-13 decides what is affordable.
- A `StreamRecorder` that mirrors `sse.rs` line reassembly but measures instead of bounding (an over-long line is counted by size), recording the terminal event's own `data:` line size that plan 66-10's line cap must hold.
- `66-SEED-PROBE.md` with the ten sections, the P-01 to P-19 table and the reading rules that turn rows into rulings (D-02, D-14, D-11, D-15, RESP-04, cache-write placement, stream line cap, sampling, `phase` filter, 16-token floor, effort levels, D-10).

New flags: `--responses`, `--control-model <id>`, `--max-calls <n>`, `--long-call-cap <n>`, `--optional <P-14,P-17,P-19>`, `--abort-after-seconds <s>` (default 20); `--timeout-seconds` is now also accepted with `--responses` (default `RESPONSES_PROBE_TIMEOUT_SECS` = 1800, independent of `PROBE_TIMEOUT_SECS`).

## Task Commits

1. **Task 1: `--responses` end to end for one item (tracer)** - `8c62d0c` (feat)
2. **Task 2: streaming recorder and probe items P-02 to P-19** - `e3032fb` (feat)
3. **Task 3: the 66-SEED-PROBE.md template** - `9ed54d1` (docs)

**Plan metadata:** committed separately with this summary (docs: complete plan).

## Files Created/Modified

- `crates/paladin-llm/examples/live_vendor_smoke.rs` - the `--responses` mode: argument parsing and cross-flag rules, `responses_plan`, `responses_body`, `check_ceiling`, dry-run renderer, `ResponseFacts` / `StreamRecorder` / `StreamRecord`, buffered and streamed row runners, 27 new tests (103 in the example in total)
- `.planning/phases/66-openai-responses-wire/66-SEED-PROBE.md` - the probe record template and reading rules

## Decisions Made

- A patch can never re-enable retention or chain a response: `responses_body` forces `store: false` and removes the four forbidden keys after merging, and a separate test asserts the plan's own patches never contain them (so the strip is a guard, not a cover for a plan bug). `background` appears only on the optional P-19 call.
- The ceiling check runs before the credential is read. A refused plan therefore fails without a key, which is also what makes it testable.
- Left-out and derived items are reported in the dry-run (`## Items with no call in this plan`) instead of being an error, so a plan without `--long-call-cap` says P-13 is left out on exactly one line.
- `--optional` accepts lower-case ids and de-duplicates them.

## Deviations from Plan

### Interpretation notes (no code defect fixed under Rules 1-3)

**1. Tracer feedback gate run as the autonomous branch.** The plan's Task 1 is `type="tracer"`. Auto mode is not active in `.planning/config.json`, which would make the interactive branch a `checkpoint:human-verify`. The orchestrator's instruction for this run is not to stop except at a checkpoint task the plan itself declares, so the gate was run in its autonomous form: the tracer's `<verify>` (`make test-llm-examples`, the `--responses --dry-run` grep for `total`, `cargo fmt --all --check`) was re-run end to end after the commit and passed before Task 2 began. The tracer gate is a human-verify of an offline, deterministic slice, and every item of it is covered by the scripted tests.

**2. `record_stream` signature.** The plan gives `record_stream(chunks, started_at)`. The recorder takes caller-supplied millisecond timestamps per read (`StreamRecorder::push(chunk, at_ms)`), so gap and latency fields are deterministic in tests and the live path passes `Instant::elapsed`. `record_stream` is a `#[cfg(test)]` convenience over `(at_ms, bytes)` pairs. The type is example-private, so nothing outside the example sees the difference.

**3. Task 1's live path covered P-01 only, by design.** As the plan describes, Task 1 sent only the P-01 rows; Task 2 removed that restriction and added the streamed runner, so the intermediate commit carried two never-read-field warnings that Task 2 resolved. `cargo clippy -p paladin-llm --all-features --examples -- -D warnings` is clean at the final commit.

**4. P-17 and P-19 without `--control-model` are reported as left out rather than rejected.** Per the plan's builder contract (control items only with a control model), the dry-run lists them under "needs `--control-model`".

**5. RESP-09 left Pending.** `requirements mark-complete RESP-09` was run as the plan frontmatter directs and then reverted: RESP-09 is the dated live probe plus seeded rows, and this plan delivers only its offline half. It stays Pending in REQUIREMENTS.md until plans 66-13 to 66-16 record the probe and seed the rows.

**Total deviations:** 0 auto-fixed (Rules 1-3), 5 interpretation notes above. **Impact on plan:** none.

## Issues Encountered

- A first cut of the recorder test expected the first-frame time to be that of the first byte read; the frame is recorded when its line completes, so the expectation was corrected to the second read. A dry-run test also over-matched `P-13` in the descriptions of P-06 and P-18, so those descriptions were reworded to avoid naming it (a plan without `--long-call-cap` now mentions P-13 on exactly one line).

## Authentication Gates

None. No live call was made; the environment has no OpenAI key and the plan is offline by design.

## Verification Run

- `make test-llm-examples`: `test result: ok. 103 passed; 0 failed` (includes the ceiling boundary, body-key, content-marker, recorder and dry-run tests)
- `env -u OPENAI_API_KEY cargo run -q -p paladin-llm --example live_vendor_smoke --features openai,anthropic,deepseek,kimi,qwen,grok,ollama,gemini,zai,openai-compatible -- --responses --dry-run --models openai=gpt-5.5-pro`: exit 0, `- total planned calls: 34`; with `--probe` added: exit 2, `` `--probe` and `--responses` are mutually exclusive ``
- Full-option dry-run (two candidates, control model, `--long-call-cap 4096`, `--optional P-14,P-17,P-19`): `grep -oE 'P-(0[1-9]|1[0-9])' | sort -u | wc -l` prints 19
- `cargo fmt --all --check`: clean
- `cargo clippy -p paladin-llm --all-features --examples -- -D warnings`: clean
- `make api-surface`: API surface unchanged
- `./scripts/check-key-shapes.sh`: `STATUS: OK`, 0 credential key shapes
- `grep -c RESPONSES_PROBE_TIMEOUT_SECS crates/paladin-llm/examples/live_vendor_smoke.rs`: 5

## Known Stubs

None. The template's `_to be filled_` placeholders in 66-SEED-PROBE.md are intentional and are filled by plans 66-13 and 66-14 (named in each section).

## Threat Flags

None beyond the plan's threat model: T-66-01 (ceiling, tested), T-66-02 (rows are numbers only, content-marker tests), T-66-03 (client built with `redirect::Policy::none()`), T-66-04 (`store: false` on every body, tested) are all mitigated as planned.

## Next Phase Readiness

Plan 66-13 can paste `--responses --dry-run` output and the call counts above into `## Planned runs`, take the owner's approval, and have the owner run the live probe. Plan 66-14 reads the transcript against `## Reading rules`.

## Self-Check: PASSED

- FOUND: crates/paladin-llm/examples/live_vendor_smoke.rs
- FOUND: .planning/phases/66-openai-responses-wire/66-SEED-PROBE.md
- FOUND commits: 8c62d0c, e3032fb, 9ed54d1
