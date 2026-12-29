---
phase: 66-openai-responses-wire
plan: 11
subsystem: llm-adapter
tags: [openai, responses-wire, conformance, golden, post-send-failure, resp-02, resp-03, resp-04, resp-05, resp-08]
status: complete

requires:
  - phase: 66-openai-responses-wire
    provides: "plans 66-05 to 66-10: the Responses send, request builder, outcome table, vision path and stream state machine this plan measures"
provides:
  - "`Wire::OpenAiResponses` in the shared conformance suite: default empty, empty-stream, refusal and usage bodies and the expected usage for the Responses framing"
  - "`MalformedFrame::IgnoredAfterTerminal`, `ConformanceFixture::golden_name`, and public-to-the-crate `REQUEST_MODEL` / `UNPROFILED_MODEL` constants (all inside the private `#[cfg(test)]` `conformance` module)"
  - "`openai::adapter::tests::responses_conformance_suite`: the full 25-case suite run against `/responses` with every seeded OpenAI id, the suite's request model and its unprofiled id moved onto the Responses wire by a `wire: responses` override"
  - "`tests/golden/reasoning_unset/openai-responses.json`, the Responses wire's unset-effort body"
  - "Three composition tests: summary opt-in round trip (buffered and streamed), pro ids never reach chat, a billed vision refusal"
affects: [66-12 docs, 66-14 intake, 66-15 probe application]

tech-stack:
  added: []
  patterns:
    - "A per-wire expectation is a branch on `F::WIRE` inside the shared case, with the reason in a comment, never a skipped case"
    - "A provider that speaks two wires names the second wire's golden file with `golden_name()` and leaves the first wire's file untouched"

key-files:
  created:
    - crates/paladin-llm/tests/golden/reasoning_unset/openai-responses.json
  modified:
    - crates/paladin-llm/src/conformance.rs
    - crates/paladin-llm/src/openai/adapter.rs
    - crates/paladin-llm/src/openai/mod.rs

key-decisions:
  - "Per-wire expectations are stated, not skipped: on the Responses wire 408, 500, 502 and 503 are `PostSendFailure` and `Permanent` (D-03/D-04) and the case asserts the variant as well as the transience; a malformed frame appended after a complete stream is ignored, with no error and the terminal item seen; the effort level is read at `reasoning.effort`."
  - "The chat fixture's seeded-effort cases iterate only seeded ids whose built-in wire is chat (`seeded_models_on_wire`), so seeding pro rows later cannot route a chat case onto `/responses`."
  - "The suite's own request model and unprofiled id are overridden onto the Responses wire as well as the seeded ids. Without that, most cases send an unseeded id and would silently re-measure the chat wire."
  - "`mod wire` in `openai/mod.rs` became `pub(crate)` so the conformance module can call `wire_for`; nothing in it is public API (`make api-surface`: unchanged)."

patterns-established:
  - "Responses fixtures state `max_retries: 0` for classification cases; the composition tests use `max_retries: 3` with `expect(1)` mocks so a re-send shows"

requirements-completed: [RESP-03]  # RESP-02 already complete; RESP-04, RESP-05, RESP-08 advanced, not complete: see "Requirements"

coverage:
  - id: C1
    description: "The shared adapter conformance suite (25 cases) runs against the OpenAI adapter on the Responses wire and every case passes; the chat fixture's 25 cases still pass unchanged"
    requirement: RESP-02
    verification:
      - kind: unit
        ref: "cargo test -p paladin-llm --all-features --lib conformance: 287 passed, 0 failed; `responses_conformance_suite` 28 ok without features (the 25 cases, the golden pin and two composition tests), 29 ok with `--all-features`"
        status: pass
    human_judgment: false
  - id: C2
    description: "On the Responses wire an HTTP 408, 500, 502 or 503 is `LlmError::PostSendFailure` with `Transience::Permanent`; 429 stays `Transient`, 403 and 422 stay `Permanent`; the chat fixture's rows are unchanged"
    requirement: RESP-05
    verification:
      - kind: unit
        ref: "conformance::cases::transience_by_value on OpenAiResponsesFixture ok (asserts the variant for the four post-send statuses); OpenAiFixture ok"
        status: pass
    human_judgment: false
  - id: C3
    description: "The credential-redaction case and the no-redirect case pass for the Responses wire: no rendered error carries the key (or an 8-character prefix of a boundary-straddling token) and a 307 is never followed to a second host over POST or GET"
    requirement: RESP-04
    verification:
      - kind: unit
        ref: "credential_never_appears_in_a_rendered_error, redirect_is_not_followed_with_a_credential_header on OpenAiResponsesFixture ok"
        status: pass
    human_judgment: false
  - id: C4
    description: "The Responses wire's unset-effort body is pinned in `reasoning_unset/openai-responses.json`: it contains `\"store\":false`, no `reasoning` key, and the request's own `max_output_tokens` of 1000 (not the adapter-wide 4096, not the chat name)"
    requirement: RESP-03
    verification:
      - kind: unit
        ref: "unset_reasoning_leaves_the_wire_body_unchanged on OpenAiResponsesFixture ok; the_unset_golden_carries_store_false_the_requests_cap_and_no_reasoning ok; grep -c '\"store\":false' = 1"
        status: pass
    human_judgment: false
  - id: C5
    description: "A summary opt-in sends `reasoning.summary` on a buffered and a streamed call and returns the summary in `LlmResponse.reasoning` and as ordered `StreamingResponse.reasoning` fragments, end to end through `generate` and `generate_stream`"
    requirement: RESP-08
    verification:
      - kind: unit
        ref: "a_summary_opt_in_round_trips_buffered_and_streamed ok (`/responses` expect(1) each, `/chat/completions` expect(0))"
        status: pass
    human_judgment: false
  - id: C6
    description: "The four measured pro ids reach `/responses` once and `/chat/completions` never, buffered and streamed, with no override"
    requirement: RESP-02
    verification:
      - kind: unit
        ref: "the_pro_ids_never_reach_chat_without_an_override ok"
        status: pass
    human_judgment: false
  - id: C7
    description: "With feature `vision`, a Responses-wire vision answer whose content is a `refusal` part is `LlmError::Refusal` whose `billed_usage()` equals the mapped usage (81 in, 40 cached, 20 out, 12 reasoning) and the served model"
    requirement: RESP-04
    verification:
      - kind: unit
        ref: "a_responses_vision_refusal_carries_its_bill ok under --all-features"
        status: pass
    human_judgment: false
  - id: C8
    description: "The chat wire is unchanged: the chat golden files pass unmodified and no existing golden file was touched"
    requirement: RESP-01
    verification:
      - kind: golden
        ref: "chat_request_bytes_match_the_pre_phase_66_golden_files ok inside the 1824-test all-features run; git diff --name-only HEAD~1 -- crates/paladin-llm/tests/golden/ after the Task 1 commit prints only openai-responses.json"
        status: pass
    human_judgment: false

duration: 40min
completed: 2026-12-10
---

# Phase 66 Plan 11: The Responses wire against the shared conformance suite Summary

**The Responses wire now passes the same 25-case conformance suite as every other adapter, with the four places its correct behaviour differs stated as per-wire expectations, and three composition tests prove the request, response, stream and vision plans work together.**

## What was built

- **Suite plumbing (`conformance.rs`, test-only).** `Wire::OpenAiResponses` with Responses-shaped default bodies (an empty `completed` message, a `response.created` then `response.completed` stream with no delta, a typed `refusal` content part carrying the planted key, a usage body whose input, cached, output, reasoning and total figures all differ and which carries no `cache_write_tokens`, because a reported count is flagged unreconciled before the probe (66-07, FA-08) and the agreeing-usage case requires no finding). `ConformanceFixture::golden_name()` defaults to `provider_name()`. `MalformedFrame::IgnoredAfterTerminal`. `REQUEST_MODEL` and `UNPROFILED_MODEL` are named constants.
- **The fixture (`adapter.rs`, test-only).** `OpenAiResponsesFixture`: default model `gpt-5.5-pro`, provider `openai`, golden `openai-responses`, effort read at `reasoning.effort`, every seeded OpenAI id plus the suite's request model and unprofiled id overridden onto `wire: responses`, success and stream bodies carrying identical 5/3/8 usage (D-19 of plan 31-04).
- **Golden.** `tests/golden/reasoning_unset/openai-responses.json`.
- **Composition tests** in the same module.

## Task commits

| Task | Commit | Subject |
| ---- | ------ | ------- |
| 1 (tracer) | `582dcc6` | test(66-11): run the adapter conformance suite on the Responses wire |
| 2 | `d3a9960` | test(66-11): prove the Responses request, response and stream plans compose |

Tracer gate (autonomous form): the tracer's `<verify>` (`cargo test -p paladin-llm --lib conformance`, the same with `--all-features`, and `cargo fmt --all --check`) was run on the committed Task 1 state, passed, and expansion proceeded.

## Cases that needed a per-wire branch, and why

| Case | Branch on the Responses wire | Why |
| ---- | ---------------------------- | --- |
| `transience_by_value` | 408, 500, 502, 503 expect `Permanent` and a `PostSendFailure` variant; 429 `Transient`; 403 and 422 `Permanent` | A request that reached the vendor and then timed out or failed may already be billed and is never re-sent (D-03, D-04). The chat fixture's rows are unchanged. |
| `stream_error_after_the_first_chunk` | `IgnoredAfterTerminal`: no error, a terminal item seen, `"Hello world"` assembled | The parser stops at the terminal event (66-10), so a frame appended to a complete stream is past the end, not malformed input. |
| `wire_param` | Same sampling key names as chat; `stop` is never present | The Responses profile marks stop sequences `NotSent`. `max_tokens` is not a `SamplingParam`, so the case does not place it; its Responses name (`max_output_tokens`) is asserted by the golden pin instead. |
| `response_format_reaches_the_wire` | Reads the flat `text.format.type` | RESP-07's wire shape. |
| `without_effort_fields` (helper of the seeded-effort case) | Also strips `reasoning.effort`, and the `reasoning` object when it was the only member | The level is nested on this wire; the helper previously knew only top-level keys. |
| `unset_reasoning_leaves_the_wire_body_unchanged` | Golden file named by `golden_name()` | `openai.json` pins the chat wire and is never touched. |
| `seeded_effort_levels_reach_the_wire`, `every_seeded_effort_level_round_trips_to_its_wire_body` | A chat fixture keeps only ids whose built-in wire is chat | So seeding pro rows later cannot route a chat case onto `/responses`. |
| `empty_stop_*`, `refusal_is_typed_and_permanent`, `usage_*`, `billed_failures_*` | Responses-shaped default bodies | Wire-default bodies, not a changed expectation. |

## Golden provenance

`reasoning_unset/openai-responses.json` was blessed once, with `UPDATE_REASONING_GOLDEN=1` filtered to `responses_conformance_suite::unset_reasoning_leaves_the_wire_body_unchanged` only, from the Responses request builder as committed at `5f5d123` (plans 66-05, 66-06 and 66-08 code; this plan changed no production code), then re-run without the switch. Its content:

```json
{"model":"gpt-5.5-pro","input":[{"role":"user","content":"Hello"}],"store":false,"stream":false,"max_output_tokens":1000,"temperature":0.7,"top_p":1.0}
```

No existing golden file was re-blessed or touched (the diff after the Task 1 commit lists only the new file).

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] The suite's request model is not on the Responses wire**
- **Found during:** Task 1
- **Issue:** The plan overrides "every seeded OpenAI id", but 18 of the suite's cases send `conformance-test-model` (and two send `conformance-unprofiled-model`), neither of which is seeded. Without an override they would route to `/chat/completions` and re-measure the chat wire while reporting a Responses pass.
- **Fix:** both ids are overridden onto the Responses wire in the fixture, named through the new `REQUEST_MODEL` and `UNPROFILED_MODEL` constants (the latter made `pub`, both inside the private test module).
- **Commit:** `582dcc6`

**2. [Rule 3 - Blocking] `mod wire` was private to `openai`**
- **Issue:** the chat fixture's seeded-id filter calls `crate::openai::wire::wire_for` from `conformance.rs`.
- **Fix:** `pub(crate) mod wire;`. No public item changed (`make api-surface`: unchanged).
- **Commit:** `582dcc6`

**3. [Rule 1 - Bug in a test helper] `without_effort_fields` did not know `reasoning.effort`**
- **Issue:** `seeded_effort_levels_reach_the_wire` failed on the Responses wire because the helper strips only top-level effort keys, so the set body differed from the unset body by the nested `reasoning` object.
- **Fix:** the helper removes `reasoning.effort` and drops the object when empty. Chat bodies carry no `reasoning` key, so their comparison is unchanged.
- **Commit:** `582dcc6`

**4. [Plan claim not matched by the code] The golden carries `max_output_tokens`**
- **Issue:** the plan's truth says the unset-effort body "has no `max_output_tokens`". The shared suite request is built with the default `PromptParameters`, which carry `max_tokens` 1000, and the Responses builder sends the request's own cap (D-20), so the body has `"max_output_tokens":1000`. The code is behaving as designed: it is the request's cap, not the adapter-wide 4096 default, and not the chat name.
- **Fix:** none to production. The shared request was not changed (it would change every other adapter's golden). A test, `the_unset_golden_carries_store_false_the_requests_cap_and_no_reasoning`, now pins what is true: `store:false` once, no `reasoning` key, `max_output_tokens` 1000, no `max_completion_tokens` or `max_tokens`. The plan's acceptance criteria (the `"store":false` count and the golden-directory diff) are satisfied as written.
- **Commit:** `582dcc6`

**5. Test ordering.** The two failing runs (the golden absent and the seeded-effort helper) were seen red before the fixes. The remaining 23 conformance cases and the three composition tests passed on their first run: they exercise behaviour built and tested in plans 66-05 to 66-10, and they assert exact values. They were not observed red, and no earlier plan's code needed a fix.

**No defect was found in any earlier plan's code.** Every shared case, including credential redaction, redirect refusal, streaming usage parity, billed failures and the parameter policy, passed against the Responses wire without a production change.

Otherwise the plan was executed as written.

## Observations for later plans (not decided here)

- `temperature` 0.7 and `top_p` 1.0 reach the Responses body for an unseeded pro id, because the adapter-wide fallback profile admits them. Whether a pro model accepts them is unmeasured; it belongs to the probe-driven rows of plans 66-14 and 66-15.
- The pre-existing single-feature clippy failure in `sse.rs` (see `deferred-items.md`) is plan 66-10's, out of this plan's scope.

## Credential-handling review (manual)

This plan adds no production code and no log line. The shared redaction case plants a synthetic `sk-` token across the 4000-character bound of a 500 body and the redirect case asserts no second host is contacted with the credential header, both against `/responses`; both passed unchanged. The refusal case plants the adapter's own key in the vendor's refusal text and the detail never carries it.

## Requirements

- **RESP-03 complete** (marked in REQUIREMENTS.md): `store: false` and no `previous_response_id` now hold and are pinned for every Responses body: buffered text (66-05, 66-06), vision (66-08), streaming (66-10), and the unset golden (this plan).
- **RESP-02** was already complete; this plan adds conformance coverage that lists it (C1, C6).
- **RESP-04 stays Pending.** Conformance is delivered (C3, C7), but the absent-`usage`-on-a-completed-body decision is open for plan 66-14.
- **RESP-05 stays Pending.** No automatic retry after a post-send failure is now measured by the shared suite (C2), but the 1800 s timeout is an unmeasured placeholder re-ruled by plan 66-15, which lists RESP-05.
- **RESP-08 stays Pending.** The opt-in round-trips end to end (C5), but no level is configurable from YAML until the probe fills the probed list (plan 66-15).

## Verification run

| Command | Result |
| ------- | ------ |
| `cargo test -p paladin-llm --lib conformance` | 62 passed, 0 failed |
| `cargo test -p paladin-llm --all-features --lib conformance` | 287 passed, 0 failed |
| `cargo test -p paladin-llm --lib responses_conformance_suite` | 28 passed (no features), 0 failed |
| `cargo test -p paladin-llm --all-features --lib responses_conformance_suite` | 29 passed, 0 failed |
| `cargo test -p paladin-llm --all-features --lib` | 1824 passed, 0 failed (includes the chat golden test) |
| `cargo clippy -p paladin-llm --all-targets -- -D warnings` (no features, `--features vision`, `--all-features`) | clean |
| `cargo fmt --all --check` | clean |
| `make api-surface` | API surface unchanged |
| `./scripts/check-semver.sh --package paladin-llm` | 222 checks pass, 0 failures |
| `grep -c '"store":false' crates/paladin-llm/tests/golden/reasoning_unset/openai-responses.json` | 1 |
| `cargo clippy -p paladin-llm --all-targets --no-default-features --features deepseek -- -D warnings` | fails on `sse.rs` dead code from plan 66-10 (deferred); `cargo check --tests` on that feature set is warning-free |

`make security` was not run: this plan adds no dependency. No live vendor call was made; every test uses a scripted mockito vendor.

## Known Stubs

None.

## Threat Flags

None. Test-only changes plus a `pub(crate)` module visibility; T-66-39 to T-66-41 are mitigated by the shared cases running on the Responses wire, and no expectation was weakened (the only branches are those D-03/D-04 and the terminal-event rule define).

## Self-Check: PASSED

- Created and modified files exist: `crates/paladin-llm/tests/golden/reasoning_unset/openai-responses.json`, `conformance.rs`, `openai/adapter.rs`, `openai/mod.rs`.
- Commits `582dcc6` and `d3a9960` are in `git log` on `claude/inspiring-rubin-pf3kvg`.
