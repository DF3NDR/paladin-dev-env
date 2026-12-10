---
phase: 66-openai-responses-wire
plan: 08
subsystem: llm-adapter
tags: [openai, responses-wire, resp-06, resp-07, resp-03, vision, wire-error, golden]
status: complete

requires:
  - phase: 66-openai-responses-wire
    provides: "plan 66-02 `http.rs` and the chat golden table; plan 66-05 `responses::send_buffered` and `finish`; plan 66-07 the outcome table and usage reconciliation `finish` delegates to"
provides:
  - "`http::signals_responses_only` and `http::map_chat_status_error`: a chat-wire 404 carrying one of the two measured Responses-only phrases is `LlmError::UnsupportedParameter { param: wire, value: chat, provider: openai, model, reason }` naming `llm.openai.models.<id>.wire: responses`"
  - "`generate_with_vision` and `analyze_image` dispatch on `wire_for`: a Responses-wire model gets one POST to `/responses` with `input_text` and `input_image` parts, `detail` always sent, `store: false`"
  - "The Responses vision answer is settled by `responses::finish`, so reconciliation, the unreconciled flag and the refusal and empty-answer bill match `generate`"
  - "Golden file `vision.gpt-4o.buffered.json` pinning the chat vision request bytes"
affects: [66-09, 66-10 streaming, 66-11 conformance (billed vision refusal test), 66-12 MIGRATION 12.1 row, 66-15 probe P-15 phrase re-measure]

tech-stack:
  added: []
  patterns:
    - "Pin the old bytes in their own commit before editing the file that produces them"
    - "A typed after-HTTP refusal is excluded from the chat retry predicate, so it is sent once"
    - "Share the Responses sender by making it generic over the serializable body, not by widening the text request type"

key-files:
  created:
    - crates/paladin-llm/tests/golden/openai_chat_requests/vision.gpt-4o.buffered.json
  modified:
    - crates/paladin-llm/src/openai/http.rs
    - crates/paladin-llm/src/openai/adapter.rs
    - crates/paladin-llm/src/openai/vision.rs
    - crates/paladin-llm/src/openai/responses/mod.rs
    - crates/paladin-llm/src/openai/responses/request.rs

key-decisions:
  - "D-17 over D-11's literal text: an explicit `wire: chat` is never refused before HTTP. Only the chat vision builder refuses before HTTP, and only for a model whose resolved wire is Responses (the one path that could reach chat unasked)."
  - "The 404 match is a byte-exact substring of the parsed `error.message`; the typed error's reason is built from the model id and fixed text and never echoes vendor text."
  - "The typed `wire` refusal is added to the chat retry loop's never-retry set. Without it a forced-chat 404 was re-sent `max_retries` times with back-off, which contradicts a typed, permanent refusal."
  - "`send_once`, `send_buffered` and `send_buffered_with_summary` take `&(impl Serialize + Sync)` so the vision body (which has `input_image` parts) can use the shared sender; `ResponsesRequest` and every existing caller are unchanged."
  - "`VisionPort::is_vision_model` (and the static `OpenAIAdapter::is_vision_model`) is left as it was: it still answers for the chat allowlist. Whether a pro model accepts images is unmeasured, so the trait query does not start claiming it."

patterns-established:
  - "`VisionError` has no field for a bill, so `analyze_image` names a billed failure's prompt and completion counts in the error text"

requirements-completed: [RESP-06]  # RESP-03 and RESP-07 advanced, not complete: see "Requirements"

coverage:
  - id: D1
    description: "`wire: chat` on the built-in Responses-only id `gpt-5.5-pro` is honoured: `generate` POSTs once to `/chat/completions` and never to `/responses`; the vendor's two measured Responses-only 404 bodies become `UnsupportedParameter` with param `wire`, value `chat`, provider `openai`, the request's model and a reason naming `llm.openai.models.<id>.wire: responses`, on `generate` and `generate_stream`, for a listed id and for the unlisted dated snapshot `gpt-5.5-pro-2026-04-23`, each sent exactly once under `max_retries: 2`"
    requirement: RESP-06
    verification:
      - kind: unit
        ref: "openai::adapter::tests::wire_chat_override: an_explicit_wire_chat_override_is_honoured_and_the_responses_only_404_names_the_fix, the_responses_only_404_names_the_fix_through_generate_stream, a_forced_chat_wire_on_a_pro_id_reaches_the_chat_endpoint (mockito `/chat/completions` expect(1), `/responses` expect(0)) ok"
        status: pass
    human_judgment: false
  - id: D2
    description: "A 404 with an empty body, a non-JSON body, a generic `model_not_found` message, the phrase only in `error.code`, or a different letter case stays `ModelNotAvailable`; the same signalling body on a non-404 status keeps the shared mapping"
    requirement: RESP-06
    verification:
      - kind: unit
        ref: "openai::http::tests::signals_responses_only_matches_only_the_measured_phrases_in_error_message (12 near-misses), map_chat_status_error_types_only_a_signalling_404; adapter a_404_without_the_measured_phrases_stays_model_not_available (generate and generate_stream) ok"
        status: pass
    human_judgment: false
  - id: D3
    description: "`generate_with_vision` and `analyze_image` on a Responses-wire model POST once to `/responses` with `input_text` and `input_image` parts (ImageUrl Auto, ImageBase64 High as a data URL), `detail` on every image, `store: false`, `max_output_tokens` only when the request sets one (refused below 16 before any request), never reach `/chat/completions`, and skip the chat vision allowlist; a model forced onto Responses by override takes the same path; full usage including cache-read and reasoning sub-counts maps through"
    requirement: RESP-07
    verification:
      - kind: unit
        ref: "openai::vision::tests: generate_with_vision_on_a_responses_model_posts_once_to_responses (whole-body equality), a_request_max_tokens_becomes_max_output_tokens_on_the_responses_vision_body, a_cap_below_the_responses_minimum_is_refused_before_any_request, analyze_image_on_a_responses_model_posts_once_to_responses, a_model_forced_onto_responses_skips_the_chat_vision_allowlist ok"
        status: pass
    human_judgment: false
  - id: D4
    description: "A Responses vision body is never retained (`store: false`) and never re-sent after it may have been sent: a 503 is `PostSendFailure` after exactly one request under `max_retries: 3`"
    requirement: RESP-03
    verification:
      - kind: unit
        ref: "a_responses_vision_503_is_a_post_send_failure_after_one_request (expect(1), `/chat/completions` expect(0)); `store: false` asserted by whole-body equality in D3 ok"
        status: pass
    human_judgment: false
  - id: D5
    description: "A Responses vision answer is settled by `responses::finish`: an answer with no text is `EmptyCompletion` whose `billed_usage()` equals the mapped usage, a disagreeing vendor total sets `paladin.usage_unreconciled` on the `Ok` response, and `analyze_image` surfaces a billed failure as a `VisionError` naming the billed counts"
    requirement: RESP-04
    verification:
      - kind: unit
        ref: "a_responses_vision_answer_with_no_text_is_a_billed_empty_completion, a_responses_vision_answer_with_a_disagreeing_total_is_flagged, analyze_image_maps_a_responses_failure_to_a_vision_error_with_its_bill ok; grep gate: `responses::finish(` 1 call, `parse::(outcome|map_usage)(` 0 in vision.rs"
        status: pass
    human_judgment: false
  - id: D6
    description: "The chat vision request for `gpt-4o` is byte-identical to the golden captured before `vision.rs` was edited, its retry loop is unchanged, and the chat vision builder refuses a Responses-wire model with the typed `wire` error before any request; an explicit `wire: chat` on the pro id keeps the chat path's own allowlist refusal"
    requirement: RESP-01
    verification:
      - kind: golden
        ref: "openai::vision::tests::chat_vision_request_bytes_match_the_golden_file (golden commit 5577594 precedes the dispatch commit 1f6f543); the_chat_vision_builder_refuses_a_responses_wire_model_before_any_request; a_forced_chat_wire_keeps_the_chat_allowlist_refusal ok"
        status: pass
    human_judgment: false

duration: 50min
completed: 2026-12-10
---

# Phase 66 Plan 08: Chat-wire refusal naming the fix, and vision over the Responses wire Summary

**A forced `wire: chat` on a pro id reaches `/chat/completions` and OpenAI's Responses-only 404 comes back as a typed `UnsupportedParameter` naming `llm.openai.models.<id>.wire: responses`; vision calls to a Responses-wire model go once to `/responses` with `detail` on every image, `store: false`, and are settled by the same `finish` as `generate`.**

## What was built

- **Responses-only 404 (RESP-06, `http.rs`, `adapter.rs`).** `signals_responses_only` parses the body and tests the string `error.message` for the two phrases the 50.1 probe measured on 2026-10-20 (`not a chat model`, `only supported in v1/responses`), byte-exact. `map_chat_status_error` turns a signalling 404 into `UnsupportedParameter` and defers every other case to `map_status_error`. The two chat request paths (`make_single_request`, `make_streaming_request`) map through it with the request's model; `map_error_with_hints` and its tests are unchanged.
- **Vision dispatch (RESP-07, `vision.rs`).** `wire_for` is consulted first in `generate_with_vision` and `analyze_image`. The Responses branch builds a private `ResponsesVisionRequest` (model, one user turn of `input_text` and `input_image` parts, `store: false`, optional `max_output_tokens`), sends it with `responses::send_buffered`, and settles it with `responses::finish`. `ImageFile` images are read and inlined as data URLs, as on chat. The chat builder `build_vision_messages` refuses a Responses-wire model by name before any HTTP; the chat path is otherwise untouched.
- **Golden (RESP-01 on vision).** `vision.gpt-4o.buffered.json` was captured from the unmodified chat vision path and committed alone before the dispatch commit. The test body that produces it is in `vision.rs`'s `#[cfg(test)]` module; the first commit's diff touches only lines after the `#[cfg(test)]`.

## Error-type change for MIGRATION 12.1 (input for plan 66-12)

| Request | Chat-wire answer | Error before this plan | Error now |
| ------- | ---------------- | ---------------------- | --------- |
| any model | 404, `error.message` contains `not a chat model` ("This is not a chat model and thus not supported in the v1/chat/completions endpoint. Did you mean to use v1/completions?") | `LlmError::ModelNotAvailable(<body>)` | `LlmError::UnsupportedParameter { param: "wire", value: "chat", provider: "openai", model: <request model>, reason: "OpenAI serves this model only on the Responses wire; set llm.openai.models.<model>.wire: responses" }` |
| any model | 404, `error.message` contains `only supported in v1/responses` ("This model is only supported in v1/responses and not in v1/chat/completions.") | `LlmError::ModelNotAvailable(<body>)` | the same `UnsupportedParameter` |

Every other 404 (empty body, non-JSON, `model_not_found`, a phrase only in `error.code`, different case) is still `ModelNotAvailable`. Consequences for callers: the error is `Permanent` and is no longer retried by the chat loop (previously a `ModelNotAvailable` 404 was re-sent `max_retries` times). Code matching `ModelNotAvailable` for "wrong model id" will not see it for these two bodies; it should match `UnsupportedParameter { param, .. }` with `param == "wire"`. Plan 66-15 updates the two phrases if probe P-15 measures different wording.

Also behaviour-visible and new on the vision surface: `generate_with_vision` and `analyze_image` for a Responses-wire model used to fail the chat allowlist with `ModelNotAvailable`/`ModelNotSupported`; they now succeed over `/responses`. The Responses vision request carries `OpenAI-Organization` when configured (the shared `authed_post` sets it); the chat vision request still does not, and was left as is so its bytes do not change.

## Task commits

| Task | Commit | Subject |
| ---- | ------ | ------- |
| 1 (tracer) | `e34a6e1` | feat(66-08): name the Responses-wire fix when OpenAI refuses a chat request |
| 2a (golden first) | `5577594` | test(66-08): pin the chat vision request body |
| 2b | `1f6f543` | feat(66-08): send vision inputs to Responses-wire models over /responses |

Tracer gate (autonomous form): the tracer's `<verify>` (`cargo test -p paladin-llm --lib openai::` plus the golden test and `cargo fmt --all --check`) was run after the tracer commit's final state, 213 passed, 0 failed, and expansion proceeded.

## Golden-file change

One file **added**, none changed: `crates/paladin-llm/tests/golden/openai_chat_requests/vision.gpt-4o.buffered.json`, as the plan directs (`files_modified`). It was blessed with `UPDATE_OPENAI_CHAT_GOLDEN=1` against the unmodified vision path and contains `{"model":"gpt-4o","messages":[{"role":"user","content":[{"type":"text",...},{"type":"image_url","image_url":{"url":...,"detail":"low"}}]}],"max_completion_tokens":4096}`. `git diff db54525 HEAD --name-status -- crates/paladin-llm/tests/golden` lists only that `A` line; the 42 chat goldens are untouched and `openai::adapter::tests::golden` passes.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] `send_buffered` could not take the vision body**
- **Found during:** Task 2
- **Issue:** The plan says to call `responses::send_buffered` "unchanged", but its parameter is `&ResponsesRequest`, whose `input` is plain-string turns and cannot carry `input_image` parts.
- **Fix:** `send_once`, `send_buffered` and `send_buffered_with_summary` take `body: &(impl Serialize + Sync)`. Every existing call site compiles unchanged and `ResponsesRequest` was not widened. `request::MIN_OUTPUT_TOKENS` became `pub(crate)` so the vision cap check uses the same constant.
- **Files modified:** `responses/mod.rs`, `responses/request.rs`
- **Commit:** `1f6f543`

**2. [Rule 3 - Blocking] `finish` takes a request id**
- **Found during:** Task 2
- **Issue:** The plan writes `responses::finish(self, model, &raw, RequestNotes::default())`; the real signature is `finish(adapter, request_id, model, raw, notes)` (also noted in plan 66-07's summary).
- **Fix:** `generate_with_vision` passes `request.id`; `analyze_image` has no request, so it passes a fresh `Uuid::new_v4()` and uses only the content, model, usage and metadata of the result.
- **Commit:** `1f6f543`

**3. [Rule 1 - Bug] The typed `wire` refusal was retried by the chat loop**
- **Found during:** Task 1 (the `expect(1)` mock was hit three times under `max_retries: 2`)
- **Issue:** `make_request_with_retries` retries everything except authentication, rate-limit and quota errors, so a permanent typed refusal was re-sent with 1 s and 2 s back-off.
- **Fix:** `LlmError::UnsupportedParameter { .. }` added to the never-retry set (and the doc comment). No chat path could produce that variant before this plan, so no other behaviour changes.
- **Commit:** `e34a6e1`

**4. [Rule 2 - Missing critical functionality] Minimum output cap on the vision body**
- **Found during:** Task 2
- **Issue:** A caller's `max_tokens` below 16 would have been sent as `max_output_tokens` and either rejected or billed for nothing (RESEARCH R-03, D-20), unlike the text path, which refuses it before HTTP.
- **Fix:** `responses_vision` refuses a cap below 16 with `UnsupportedParameter { param: "max_output_tokens" }` before any request, test `a_cap_below_the_responses_minimum_is_refused_before_any_request`.
- **Commit:** `1f6f543`

**5. [Rule 2 - Missing critical functionality] `analyze_image` would have dropped the bill**
- **Found during:** Task 2
- **Issue:** `VisionError` has no bill field, so mapping a billed `EmptyCompletion`, `Refusal` or `PostSendFailure` into it would hide that the call cost money.
- **Fix:** `vision_error_from` appends the billed prompt and completion counts and model to the error text; `AuthenticationError`, `RateLimitExceeded`, `NetworkError` and `InvalidPrompt` map to their `VisionError` counterparts. The count text is numeric only.
- **Commit:** `1f6f543`

**6. Test ordering.** Both tasks' behaviour tests were written and seen failing before the implementation (Task 1: the two `wire_chat_override` tests failed on `ModelNotAvailable`; Task 2: 10 of 17 vision tests failed). The `http.rs` unit tests were written before `signals_responses_only` existed and failed to compile, which is a weaker red than a failing assertion.

Otherwise the plan was executed as written.

## dead_code allows left for plan 66-10

Plan 66-07 left `#[allow(dead_code)]` on `send_buffered`, `finish` and `outcome`. This plan's vision branch now calls `send_buffered` and `finish`, so their allows were replaced by `#[cfg_attr(not(feature = "vision"), allow(dead_code))]`: without the `vision` feature nothing in the crate calls them (clippy is clean with no features, `--features vision` and `--all-features`). `parse::outcome` keeps its `#[allow(dead_code)]` for plan 66-10; the vision path deliberately does not call it (grep gate: 0 calls to `parse::outcome` or `parse::map_usage` in `vision.rs`).

## Requirements

- **RESP-06** is marked complete: the typed, fix-naming error is delivered and tested on `generate`, `generate_stream`, a listed forced-chat id and an unlisted id. Plan 66-15 may adjust the two phrase strings after probe P-15; that is a re-measure of a premise, not undelivered behaviour.
- **RESP-07** stays Pending: vision (this plan) and the structured `response_format` request side (66-06) are delivered, but the billed vision refusal test lives in plan 66-11 Task 2 and streaming structured output is not yet on the Responses wire (66-10).
- **RESP-03** stays Pending: `store: false` holds on every buffered text and vision body and no body can carry `previous_response_id`, but the streaming path (66-10) and conformance (66-11) are not built.

## Verification run

| Command | Result |
| ------- | ------ |
| `cargo test -p paladin-llm --lib openai::` | 213 passed, 0 failed (after the tracer) |
| `cargo test -p paladin-llm --features vision --lib openai::vision` | 17 passed, 0 failed |
| `cargo test -p paladin-llm --all-features --lib openai::` | 232 passed, 0 failed |
| `cargo test -p paladin-llm --all-features` (full crate) | lib 1762 passed, 0 failed; integration targets passed |
| `cargo test -p paladin-llm --all-features --doc` | 38 passed, 0 failed |
| chat golden pin (`openai::adapter::tests::golden`; `git diff db54525 HEAD --name-status -- crates/paladin-llm/tests/golden`) | 1 passed over the 42 chat files; only `A vision.gpt-4o.buffered.json` added |
| `cargo clippy -p paladin-llm --all-targets -- -D warnings` (no features, `--features vision`, `--all-features`) | clean for all three |
| `cargo fmt --all --check` | clean |
| `make api-surface` | API surface unchanged (4331 items) |
| `./scripts/check-semver.sh --package paladin-llm` | 222 checks pass, 0 failures |
| `cargo check --workspace` | builds |
| `grep -c 'input_image' vision.rs` / `grep -v '^\s*//' vision.rs \| grep -c 'responses::finish('` / `... \| grep -cE 'parse::(outcome\|map_usage)\('` | 6 / 1 / 0 |

`make security` was not run: this plan adds no dependency. `cargo doc` with `-D warnings --document-private-items` reports unresolved links in files this plan did not touch (`ModelProfile::new`, `AnthropicAdapter::map_error`, ...); a normal `cargo doc --all-features --no-deps` reports none in the touched files. No live vendor call was made; every test uses a scripted mockito vendor.

## Credential-handling review (manual)

- **404 mapping:** the typed error's reason is the model id plus fixed text; the vendor body is parsed only to compare a string and is never rendered into the reason. Near-miss bodies fall through to the shared mapper, which already redacts against the key where it embeds a body.
- **Responses vision send:** uses `authed_post` on the adapter's own client (`redirect::Policy::none()`), and `send_once` maps a 3xx through the shared redirect mapper, so the `Authorization` header cannot be forwarded. A 408 or 5xx body is passed through `diagnostic_excerpt` (redact, then bound) before it reaches a `PostSendFailure`.
- **`vision_error_from`:** the added text is the error's own `Display` plus numeric token counts and the model id; no request body, image data or key is formatted. Image data URLs are in the request only, never in an error.
- No log line was added. The `Debug` derive on `ResponsesVisionRequest` can print base64 image data, but the type is private, is never logged and is not in any error.

## Known Stubs

None.

## Threat Flags

None. The new surface is the existing `/responses` call with an image body, covered by T-66-27 to T-66-30 and T-66-58.

## Self-Check: PASSED

- Created/modified files exist: `crates/paladin-llm/src/openai/http.rs`, `adapter.rs`, `vision.rs`, `responses/mod.rs`, `responses/request.rs`, `crates/paladin-llm/tests/golden/openai_chat_requests/vision.gpt-4o.buffered.json`.
- Commits `e34a6e1`, `5577594`, `1f6f543` are in `git log` on `claude/inspiring-rubin-pf3kvg`, the golden commit before the dispatch commit.
