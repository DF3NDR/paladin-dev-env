---
phase: 66-openai-responses-wire
plan: 15
subsystem: openai-responses-wire
tags: [openai, responses-wire, owner-rulings, seed-probe, resp-05, resp-08, resp-09, adr-0061]
status: complete

requires:
  - phase: 66-openai-responses-wire
    provides: "plan 66-14's seeded pro rows and the owner's 18 recorded rulings (66-SEED-PROBE.md `## Owner rulings`)"
provides:
  - "OPENAI_PROBED_SUMMARY_LEVELS = [auto, concise, detailed]: an operator can opt in to reasoning summaries from YAML and the level reaches the wire as reasoning.summary"
  - "auto effort seeded on gpt-5.5-pro, gpt-5.4-pro and gpt-5.2-pro (P-01 evidence), docs tables in step"
  - "A NotSent mask for temperature and top_p on an unprofiled Responses-wire id (P-08), overridable per field"
  - "The owner's rulings and their P-04, P-06, P-09, P-12, P-13 citations in the doc comments of the code they confirm"
  - "The deepseek-only dead-code clippy failure from plan 66-11 fixed and its deferred-items entry closed"
affects: [66-16 (docs and phase close; RESP-09 completes there)]

tech-stack:
  added: []
  patterns:
    - "A ruling that keeps a pre-probe reading adds the ruling, its date and the probe rows to the doc comment and changes no behaviour"

key-files:
  created: []
  modified:
    - crates/paladin-llm/src/registry/mod.rs
    - crates/paladin-llm/src/registry/seeded.rs
    - crates/paladin-llm/src/config/layers.rs
    - crates/paladin-llm/src/config/bridge.rs
    - crates/paladin-llm/src/openai/adapter.rs
    - crates/paladin-llm/src/openai/wire.rs
    - crates/paladin-llm/src/openai/responses/mod.rs
    - crates/paladin-llm/src/openai/responses/request.rs
    - crates/paladin-llm/src/openai/responses/parse.rs
    - crates/paladin-llm/src/openai/responses/stream.rs
    - crates/paladin-llm/src/sse.rs
    - config.example.yml
    - tests/fixtures/config/config.example.full.yml
    - docs/src/user-guides/reasoning-effort.md
    - docs/src/user-guides/switching-providers.md
    - .planning/phases/66-openai-responses-wire/deferred-items.md

key-decisions:
  - "Items 14 and 18 are owner rulings that 66-15-PLAN.md does not list; they were applied here as authorised scope additions (below)"
  - "Item 18 uses cfg_attr(not(feature = \"openai\"), allow(dead_code)), not a cfg gate, so the existing sse tests compile in every feature set"
  - "The switching-providers.md paragraph on unprofiled pro ids described the pre-mask behaviour; it was corrected in the item 8 commit rather than left false until 66-16"

requirements-completed: [RESP-05, RESP-08]  # RESP-09 completes in 66-16; RESP-04 is not in this plan's frontmatter, see Requirements

coverage:
  - id: D1
    description: "Each probe-accepted reasoning-summary level loads from YAML through openai_from_layers and is sent as reasoning.summary on /responses, buffered and streamed"
    requirement: RESP-08
    verification:
      - kind: unit
        ref: "cargo test -p paladin-llm --all-features --lib a_yaml_summary_level_loads_and_reaches_the_wire (red with the list empty, green with the three levels)"
        status: pass
    human_judgment: false
  - id: D2
    description: "auto effort is seeded on the three pro rows and the docs tables agree"
    requirement: RESP-09
    verification:
      - kind: unit
        ref: "openai_pro_seed_matches_the_transcript; reasoning_page_tests::the_reasoning_effort_page_agrees_with_the_adapters"
        status: pass
    human_judgment: false
  - id: D3
    description: "An unprofiled Responses id sends no temperature or top_p unless its override sets the field"
    verification:
      - kind: unit
        ref: "openai::responses::request::tests::unprofiled_responses_sampling_is_masked_unless_the_override_sets_it and the_reported_profile_of_an_unprofiled_responses_id_carries_the_mask"
        status: pass
    human_judgment: false
  - id: D4
    description: "paladin-llm is clippy-clean with -D warnings in the deepseek-only, no-feature, vision, all-feature and default sets"
    verification:
      - kind: other
        ref: "cargo clippy -p paladin-llm --all-targets <feature set> -- -D warnings"
        status: pass
    human_judgment: false

duration: about 25 min
completed: 2026-12-10
---

# Phase 66 Plan 15: Apply the probe rulings Summary

The owner's post-probe rulings are now in code: all three reasoning-summary levels load from YAML and reach the wire, `auto` effort is seeded on the three pro rows, an unprofiled Responses id no longer sends the `temperature` and `top_p` the vendor refused, and every ruling that keeps a pre-probe reading is recorded on the code it confirms.

## Tasks and commits

| Task | Commit | Content |
|------|--------|---------|
| 1 (tracer) | `bd0de1d` | Items 1 and 2: timeout comment, `OPENAI_PROBED_SUMMARY_LEVELS`, YAML-to-wire test, config example |
| 2 | `4d7b1d3` | Item 14 (scope addition): `auto` on the three pro rows, docs tables. Items 4, 5, 6: no change |
| 3 | `75d1b11` | Item 8 (sampling mask) and the comment-only items 7, 9, 10, 11, 13 |
| added | `8c06128` | Item 18 (scope addition): `sse.rs` dead code in a deepseek-only build |

The tracer's verify command (`openai::wire`, `config::`, the round-trip test, `make check-doc-config`, `cargo fmt --all --check`) was re-run green before Task 2 started; no pause was taken between tasks, as the session instructions require.

## Rulings applied

All 18 items, one line each (ruling source: 66-SEED-PROBE.md `## Owner rulings`, owner reply "approve recommendations", 2026-12-10).

1. D-02 timeout: no change to the value, comment only: `RESPONSES_DEFAULT_TIMEOUT_SECONDS` stays 1800, its doc comment cites the P-13 rows (longest call 30,275 ms, long streamed calls 5.0 to 7.5 s on 24 to 44 output tokens) and the ruling. The placeholder label and `responses_default_timeout_is_the_unmeasured_d02_placeholder` are unchanged, as the plan says for a kept placeholder. Files: `openai/wire.rs`.
2. D-14 levels: applied: `OPENAI_PROBED_SUMMARY_LEVELS` is `[Auto, Concise, Detailed]`; `a_yaml_summary_level_loads_and_reaches_the_wire` (new, adapter.rs) covers each level buffered and streamed against a `mockito` `/responses`; `an_unprobed_reasoning_summary_level_is_refused_at_load` replaced by `a_probe_accepted_reasoning_summary_level_loads` and `a_reasoning_summary_level_outside_the_accepted_set_is_refused_at_load`; commented `reasoning_summary: auto` example in `config.example.yml` mirrored (uncommented) in the full fixture. Files: `registry/mod.rs`, `config/layers.rs`, `config/bridge.rs` (comment), `openai/adapter.rs`, `config.example.yml`, `tests/fixtures/config/config.example.full.yml`.
3. D-08 prices: no change: none supplied; no price value anywhere.
4. Window and maximum output: no change: owner left them unset; `git diff` of the pro rows shows no `with_context_window` or `with_max_output_tokens`, and `openai_pro_seed_matches_the_transcript` still pins `None`.
5. D-10 list: no change: `RESPONSES_ONLY_MODELS` has no non-comment diff against `592b344`.
6. D-11 phrases: no change: `git diff 592b344 HEAD -- crates/paladin-llm/src/openai/http.rs` prints nothing.
7. D-15 summary refusal: no change, comment only: ruling and date added to `send_buffered_with_summary`'s doc comment. Files: `openai/responses/mod.rs`.
8. FA-02 sampling: applied: `responses_profile` sets `temperature` and `top_p` to `NotSent` for an id `seeded::OPENAI` has no row for, per field, unless the override sets that field. Tests: `unprofiled_responses_sampling_is_masked_unless_the_override_sets_it` (replaces `unprofiled_responses_sampling_follows_the_adapter_fallback`; explicit values omitted and listed in `paladin.params_omitted`, per-field override lifts the mask, an override naming another field leaves both masked) and `the_reported_profile_of_an_unprofiled_responses_id_carries_the_mask`. The mask is in the profile, so it applies to the buffered and streamed paths and to `model_profile()` alike. Files: `openai/responses/request.rs`, plus the paragraph in `switching-providers.md` (see Deviations).
9. FA-03 line cap: no change, comment only: `RESPONSES_MAX_LINE_BYTES` stays 32 MiB with its UNMEASURED label and `responses_max_line_bytes_is_the_unmeasured_placeholder`; the ruling and P-06 sizes (4,806 / 4,652 / 3,649 bytes) are in the doc comment. Files: `openai/responses/stream.rs`.
10. FA-07 message phases: no change, comment only: every message's text is still returned (buffered and streamed); the P-12 citation and the `gpt-5.2-pro` reason are in `collect_text`'s doc comment. Files: `openai/responses/parse.rs`.
11. RESP-04 usage on `incomplete`: no change, comment only: the P-04 citation is on `terminal`'s doc comment. Files: `openai/responses/parse.rs`.
12. P-14 wording: no change in this plan (docs wording, plan 66-16).
13. FA-08 cache-write: no change, comment only: the unplaced count and its `cache_write` finding stay; the P-04 citation (0 on 65 of 66 usage rows) is on `map_usage`. Files: `openai/responses/parse.rs`.
14. Seed `auto` (scope addition, not in 66-15-PLAN.md): applied: `.with_auto(true)` on the `EffortLevels` of `gpt_5_5_pro`, `gpt_5_4_pro` and `gpt_5_2_pro` (levels stay `medium, high, xhigh`, off stays refused); the "Auto: not seeded" comments now cite P-01 (no effort sent, 200 on all three, 27, 18 and 24 reasoning tokens); `openai_pro_seed_matches_the_transcript` pins it; the Auto column of `reasoning-effort.md` and the pro-id paragraph of `switching-providers.md` follow. Files: `registry/seeded.rs`, `registry/mod.rs`, `docs/src/user-guides/reasoning-effort.md`, `docs/src/user-guides/switching-providers.md`.
15. Absent usage on `completed`: no change (none planned).
16. Default `max_tokens` 1000 (P-18): no change; the Phase 67 todo already exists.
17. `gpt-5.2-pro` failed stream: no change (none planned).
18. `sse.rs` dead code (scope addition, not in 66-15-PLAN.md): applied: see Deviations. Files: `sse.rs`, `deferred-items.md` (entry marked resolved).

## Gap-plan items

None. No ruling needed a new public item, an `LlmError` variant or a `ReasoningSummary` variant.

## Requirements

- RESP-05 (longer pro timeout, never re-sent): complete. The D-02 ruling is the last open item; the timeout, the no-retry rule and the override were delivered by plans 66-03, 66-05, 66-08 and 66-11.
- RESP-08 (opt in to reasoning summaries): complete. Before this plan every level was refused at load, so the opt-in could not be used from configuration; it now loads and reaches the wire, and the request, response and stream halves were delivered by plans 66-06, 66-07 and 66-10.
- RESP-04 (usage settled once): its last probe-dependent reading (item 11, usage on `incomplete`) is confirmed here, but RESP-04 is not in this plan's requirements, so it is left for the phase verifier rather than marked here.
- RESP-09: stays Pending; completes in plan 66-16 (docs and gates).

## Deviations from Plan

### Authorised scope additions (owner-ruled, not in 66-15-PLAN.md)

**1. Item 14: `auto` effort on the three pro rows.** Applied as described above, in commit `4d7b1d3`. `registry/seeded.rs`, `registry/mod.rs` and the two docs pages were not in the plan's `files_modified`.

**2. Item 18: `sse.rs` dead code.** `cargo clippy -p paladin-llm --all-targets --no-default-features --features deepseek -- -D warnings` failed with three errors (red confirmed first). `LineTooLong`, `SseLines.max_line_bytes`, `with_max_line_bytes` and `push_checked` now carry `#[cfg_attr(not(feature = "openai"), allow(dead_code))]`. The attribute was chosen over a `#[cfg(feature = "openai")]` gate because a gate would remove items the `sse` unit tests use, breaking test compilation in non-openai feature sets. Commit `8c06128`.

### Auto-fixed issues

**3. [Rule 1 - Bug] The unprofiled-id paragraph in `switching-providers.md` would have been false.** It said an unprofiled pro id sends `temperature` 0.7 and `top_p` 1.0 and told the operator to set `not_sent` to omit them; after item 8 the opposite is true. Corrected in the same commit (`75d1b11`) so the page is not wrong in between; plan 66-16 still owns the rest of the docs.

### Plan text that could not be followed literally

**4. The "refused level" test.** The plan says `an_unprobed_reasoning_summary_level_is_refused_at_load` should use "a level outside the accepted set". With all three enum levels accepted, no `ReasoningSummary` value is outside the set, and adding a variant is prohibited. The test was replaced by two: one that each accepted level loads and the list equals the three, and one that a level outside the closed enum (`bogus-summary-66`, the probe's own invalid value) is refused with the accepted spellings named. The `config::layers` branch that refuses a level absent from the list is kept as a guard for a future variant but is no longer reachable by a test.

**5. The timeout test name.** `responses_default_timeout_is_the_probe_ruled_value` was not created: the plan keeps the existing name `responses_default_timeout_is_the_unmeasured_d02_placeholder` when the owner kept 1800 without measured support, which is this case.

## Golden changes

None. `git diff 592b344 HEAD --stat -- crates/paladin-llm/tests` prints nothing: the 42 chat goldens and the Responses golden are untouched.

## Verification

All run from `/home/user/paladin-dev-env` after the last commit:

- `cargo fmt --all --check`: clean
- `cargo clippy -p paladin-llm --all-targets -- -D warnings` for `--no-default-features --features deepseek`, `--no-default-features`, default, `--features vision`, `--all-features`: all Finished with no warning
- `cargo test -p paladin-llm --all-features --lib`: 1830 passed, 0 failed (also `--tests`: 1830 + 1 passed, 0 failed)
- `cargo test -p paladin-ai --test config_example_roundtrip`: 16 passed
- `make check-doc-config`: 162 blocks, 0 failed; `make check-doc-models`: 0 deprecated literals
- `make api-surface`: unchanged (4331 items); `git diff` of `crates/paladin-ports` empty
- `./scripts/check-semver.sh --package paladin-llm`: STATUS OK; `./scripts/check-key-shapes.sh`: 0 shapes
- `cargo build --workspace`: succeeds

## Known Stubs

None. No new public item, no placeholder text beyond the existing, owner-kept UNMEASURED labels on the 1800 s timeout and the 32 MiB line cap.

## Threat Flags

None. No new endpoint, auth path or trust boundary. T-66-52: each change cites its transcript row and ruling, and every "no change" item's diff printed nothing. T-66-53: the timeout stays 1800 s and a timed-out call is still never re-sent.

## Self-Check: PASSED

Commits `bd0de1d`, `4d7b1d3`, `75d1b11` and `8c06128` exist; every file under key-files was modified in them.
