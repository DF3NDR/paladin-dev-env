---
phase: 66-openai-responses-wire
plan: 06
subsystem: llm-adapter
tags: [openai, responses-wire, request-shaping, structured-output, reasoning-summary, output-budget, resp-03, resp-07, resp-08]

requires:
  - phase: 66-openai-responses-wire
    provides: "plan 66-05 `openai/responses/{mod,request,parse}.rs` (`build`, `responses_profile`, `ResponsesRequest`); plan 66-04 `ModelOverride.reasoning_summary` and `ReasoningSummary`"
provides:
  - "`ResponsesText` / `ResponsesFormat` (crate-private): the flat `text.format` (`json_schema` with `name`, `schema`, `strict`; `json_object`)"
  - "`ResponsesReasoning.summary` filled from `config.model_overrides[model].reasoning_summary`; `reasoning` emitted only when effort or summary is set"
  - "The 16-token `max_output_tokens` floor (D-20), refused before HTTP with `UnsupportedParameter`"
  - "Function-role turns refused before HTTP with `InvalidPrompt` naming the role"
  - "Forbidden-keys tests pinning that no Responses body carries tools, chaining, background, stream options or stop"
affects: [66-07 outcomes and summary parse, 66-08 wire errors and vision, 66-10 streaming, 66-11 conformance, 66-12 docs, 66-14 seed rows, 66-15 sampling mask ruling]

tech-stack:
  added: []
  patterns:
    - "Reuse the chat profile decision (`sampling::apply_response_format`, `check_max_tokens`, `sampling::apply`) and reshape only the wire spelling"
    - "A request type with no field for what must never be sent, proven by a serialized-key test over every body the builder makes"

key-files:
  created: []
  modified:
    - crates/paladin-llm/src/openai/responses/request.rs
    - crates/paladin-llm/src/openai/adapter.rs

key-decisions:
  - "No Responses-specific sampling mask before the probe (FA-02): `temperature` and `top_p` follow the chat profile chain; documented on `responses_profile` with the operator's `not_sent` route"
  - "The output-budget refusal reuses `LlmError::UnsupportedParameter` (FA-11), so `paladin-ports` gains nothing"
  - "A stop list on this wire is omitted and recorded in `paladin.params_omitted`, not refused (FA-05)"
  - "A `function` turn is refused, never remapped: remapping would change what the model is told"

patterns-established:
  - "Tests that build a body without sending it (`built(adapter, request)`): a refusal there proves no HTTP call was made"

requirements-completed: []  # RESP-03, RESP-07, RESP-08 advanced but none complete: see "Requirements"

coverage:
  - id: D1
    description: "A JSON-schema `response_format` reaches a pro model as the flat `text.format {type, name, schema, strict}`; a JSON object as `{type: json_object}`; no nested `json_schema` object and no `response_format` key; a profile that cannot honour the format downgrades or omits it and records `paladin.response_format_adjusted`"
    requirement: RESP-07
    verification:
      - kind: unit
        ref: "openai::responses::request::tests: a_json_schema_response_format_reaches_the_responses_wire_flat, a_json_object_response_format_reaches_the_responses_wire_flat, no_response_format_sends_no_text_key, a_format_the_profile_cannot_honour_is_adjusted_and_recorded, a_format_with_no_json_mode_at_all_is_omitted_and_recorded ok (mockito `/responses`, body captured)"
        status: pass
    human_judgment: false
  - id: D2
    description: "`max_tokens` 15 (and 0) is refused before HTTP with `UnsupportedParameter` naming `max_output_tokens`, the value and the 16-token minimum; 16 and 17 are sent as given; a value above a profile maximum is refused by the shared check; none set sends none"
    requirement: RESP-03
    verification:
      - kind: unit
        ref: "a_max_tokens_below_the_floor_is_refused_before_http, the_floor_boundary_16_and_17_are_sent_as_given, a_max_tokens_above_the_profile_maximum_is_refused_by_the_shared_check, no_max_tokens_sends_no_max_output_tokens ok"
        status: pass
    human_judgment: false
  - id: D3
    description: "Sampling on a Responses-wire model follows the profile chain with no Responses-specific mask: unprofiled ids send temperature and top_p as given; an override `not_sent` omits and records; an override range admits inside and omits outside; a seeded chat id moved by `wire: responses` keeps its seeded support; a vendor 400 refusing `temperature` surfaces once and is not re-sent under `max_retries: 3`"
    requirement: RESP-03
    verification:
      - kind: unit
        ref: "unprofiled_responses_sampling_follows_the_adapter_fallback, a_seeded_chat_id_moved_to_the_responses_wire_keeps_its_seeded_sampling, a_vendor_400_refusing_a_sent_temperature_surfaces_once_and_is_never_re_sent (mock expect(1)) ok"
        status: pass
    human_judgment: false
  - id: D4
    description: "A stop list is omitted and listed in `paladin.params_omitted`; an explicit effort on an unprofiled pro id is refused before HTTP; with an override `effort` the body carries `reasoning.effort` in the chat spelling"
    requirement: RESP-03
    verification:
      - kind: unit
        ref: "a_stop_list_is_omitted_and_recorded, an_explicit_effort_on_an_unprofiled_pro_id_is_refused_before_http, an_override_effort_reaches_the_body_with_the_chat_spelling ok"
        status: pass
    human_judgment: false
  - id: D5
    description: "`reasoning.summary` carries exactly the override's spelling (auto, concise, detailed) beside an admitted effort; a summary alone sends only the summary; an effort alone sends no summary key; neither sends no `reasoning` key; a summary belongs to its own model only"
    requirement: RESP-08
    verification:
      - kind: unit
        ref: "a_configured_summary_reaches_the_body_beside_the_effort, a_summary_with_no_effort_sends_only_the_summary, an_effort_with_no_summary_sends_no_summary_key, neither_effort_nor_summary_sends_no_reasoning_key, a_summary_belongs_to_its_own_model_only ok"
        status: pass
    human_judgment: false
  - id: D6
    description: "A `function`-role turn (text role or function prompt) is refused before HTTP with `InvalidPrompt` naming the role; system, user and assistant reach `input` unchanged"
    requirement: RESP-03
    verification:
      - kind: unit
        ref: "a_function_role_turn_is_refused_before_http_naming_the_role, system_user_and_assistant_roles_reach_input_unchanged ok"
        status: pass
    human_judgment: false
  - id: D7
    description: "No Responses body, buffered or streamed, with or without format, effort, summary, sampling or stop, carries `tools`, `tool_choice`, `parallel_tool_calls`, `function_call`, `previous_response_id`, `conversation`, `background`, `stream_options` or `stop`; `store` is `false`; capability flags stay false; an Arsenal-style tool envelope in the prompt is an ordinary turn, never a refusal"
    requirement: RESP-03
    verification:
      - kind: unit
        ref: "no_body_this_builder_produces_carries_a_forbidden_key (14 bodies), the_body_on_the_wire_carries_no_forbidden_key, a_responses_model_reports_no_tool_or_function_calling, an_arsenal_is_never_a_reason_to_refuse_the_request ok"
        status: pass
    human_judgment: false

duration: about 45min (start time not captured; mostly cargo builds and the 121 s full-crate test run)
completed: 2026-12-10
status: complete
---

# Phase 66 Plan 06: Complete Responses request shaping Summary

**Every field a developer can put on an `LlmRequest` for a pro-tier model now reaches the Responses body in its own shape (flat `text.format`, opt-in `reasoning.summary`, a 16-token output floor) or is refused or omitted by name, and the body type cannot carry a tool, chaining or stop key.**

## Accomplishments

- **Structured output (RESP-07, request side).** `ResponsesFormat` is a tagged enum serializing to `{type: json_schema, name, schema, strict}` or `{type: json_object}`, held in `ResponsesRequest.text.format`. The decision is the chat profile decision (`sampling::apply_response_format`: send, downgrade to `json_object`, or omit), recorded through the adapter's `format_log` so `paladin.response_format_adjusted` is stamped as on chat.
- **Output budget (D-20).** `build` refuses a `max_tokens` below 16 first, before the prompt is even converted, with `UnsupportedParameter { param: "max_output_tokens", value, reason }` (Permanent). 16 and 17 are sent as given; `check_max_tokens` still enforces a profile maximum; nothing is sent when the request sets none.
- **Sampling, stop, effort.** Pinned by tests, with no behaviour change to `responses_profile`'s logic: sampling follows the chat chain (seeded row, else override, else adapter fallback), stop is `NotSent` and recorded, an explicit effort on an unprofiled id is refused, an override `effort` reaches `reasoning.effort` in the chat spelling. `responses_profile` now documents the no-mask decision (FA-02) and the operator's `not_sent` route.
- **Reasoning summary (RESP-08, request side).** `ResponsesReasoning.summary` is filled from the model's override and serialized in the enum's spelling; `reasoning` is emitted only when effort or summary is present.
- **Roles.** Any turn whose role is not `system`, `user` or `assistant` (the chat `function` role, from either a text prompt or a function prompt) is refused with `InvalidPrompt` naming the role and model, before HTTP.
- **No wire-level tools (D-12 as ruled by D-18, T-66-21/22).** `ResponsesRequest` documents that it has no field for tools, chaining, background, stream options or stop (wire-level tools are RESP-12). A test serializes 14 bodies (7 requests, buffered and streamed) plus the body on the wire and asserts none of nine forbidden keys is present.

## Task Commits

1. **Task 1 (tracer): structured output as flat `text.format`** - `e07a59f` (feat)
2. **Task 2: output budget floor, profile-chain sampling, stop and effort pinned** - `94d23c6` (feat)
3. **Task 3: reasoning summary, role refusal, tool-free body pin** - `818f634` (feat)

**Plan metadata:** committed separately with this summary (docs: complete plan).

Tracer gate: the tracer's `<verify>` (`cargo test -p paladin-llm --lib openai::responses` and `cargo fmt --all --check`) was re-run green after the Task 1 commit before any expansion; no expansion happened on a failing tracer.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] `format_log` was private to `adapter.rs`**
- **Found during:** Task 1
- **Issue:** The plan says to record the format adjustment "through the adapter's `format_log`", but the field was private (`format_log: FormatLog`), so `openai::responses::request` could not reach it. The plan's frontmatter and Task 1 acceptance line ("`git diff --name-only HEAD~1 -- crates/paladin-llm/src/` prints exactly `request.rs`") assumed only `request.rs` changes.
- **Fix:** one visibility change, `format_log` to `pub(super)`, matching its sibling `omissions`. No logic change; the chat builder is untouched and the 42 golden files pass unchanged. The alternative (a second, module-level log) would have broken the once-per-instance contract.
- **Files modified:** `crates/paladin-llm/src/openai/adapter.rs`
- **Commit:** `e07a59f`. That commit therefore touches two files in `src/`, so the literal acceptance command prints both; the Task 2 and Task 3 commits touch `request.rs` only.

No other deviations. Several Task 2 and Task 3 tests (sampling, stop, effort, forbidden keys, capabilities, the 16/17 boundary) passed on first run because they pin behaviour plan 66-05 already had; the genuinely new behaviour (floor, summary, role refusal) was seen red first.

## Known Stubs from Plan 66-05: status

| 66-05 stub | Status |
|---|---|
| `response_format` not sent on the Responses wire | **Closed** by Task 1 (flat `text.format`, adjustment recorded). |
| `PromptRole::Function` turns used the chat role | **Closed** by Task 3 (refused with `InvalidPrompt` naming the role). |
| Default output cap: a default `PromptParameters` sends `max_output_tokens: 1000`, which a reasoning-heavy pro call can exhaust before producing text | **Still open, by design (D-20).** The 1000 is the caller's own `PromptParameters::default()` value, which D-20 says is sent as given. This plan adds only the lower bound (16); it does not and, under D-20, must not rewrite a caller's value. Whether the framework's `PromptParameters` default should change for pro-tier calls is a decision for the owner (candidates: plan 66-12 docs warning, 66-14 item list); recorded here as open (it is a default, not a stub in code, so no ledger entry). |
| Absent `usage` on a `completed` body maps to all-zero, unflagged | Open, owned by plan 66-07. |
| `cache_write_tokens` parsed and placed nowhere | Open, owned by plan 66-07 (FA-08). |
| `incomplete` treated like `failed` | Open, owned by plan 66-07. |

No new stubs were introduced by this plan.

## Requirements

None marked complete in `REQUIREMENTS.md`; all three stay Pending:

- **RESP-03** (`store:false`, no `previous_response_id`): holds for every body the builder makes, now pinned by the forbidden-keys tests; the vision path (66-08) and streaming (66-10) are not yet on this wire.
- **RESP-07** (vision inputs and structured `response_format`): the structured-output request side is delivered; vision is plan 66-08.
- **RESP-08** (opt-in reasoning summaries): the request field is delivered; surfacing the returned summary on the response is plan 66-07, and no summary level is configurable from YAML until the probe fills `OPENAI_PROBED_SUMMARY_LEVELS` (plan 66-15).

## Verification run

| Command | Result |
|---|---|
| `cargo test -p paladin-llm --lib openai::` | 184 passed, 0 failed |
| `cargo test -p paladin-llm --lib openai::responses::request` | 26 passed (Task 3 state), 0 failed |
| `cargo test -p paladin-llm --lib openai::adapter::tests::golden` | 1 passed (42 chat golden files byte for byte) |
| `git diff --stat 20a8c9a HEAD -- crates/paladin-llm/tests/golden/` | empty (never re-blessed) |
| `cargo test -p paladin-llm --all-features --lib` | 1718 passed, 0 failed |
| `cargo clippy -p paladin-llm --all-features --all-targets -- -D warnings` | clean |
| `cargo fmt --all --check` | clean |
| `cargo check --workspace` | finished, no errors |
| `make api-surface` | "API surface unchanged" (4331 items) |
| `./scripts/check-semver.sh --package paladin-llm` | 222 pass, 32 skip, 0 failure(s) |
| `grep -c 'max_output_tokens' .../responses/request.rs` | 14 (at least 3 required) |

Manual credential-handling review (security.instructions.md): this plan adds no new HTTP surface, logs nothing, and handles no response body. The one new error message (role refusal) names the model, provider and role only, never prompt content; the floor message names the parameter and value only. The 400 test asserts the key is absent from the surfaced error. No live vendor call was made; every test uses scripted mockito vendors or builds without sending.

## Threat Flags

None. The surface (the `/responses` request body) is the one T-66-19 to T-66-22 already cover: floor refused before HTTP (T-66-19), profile chain unchanged and a vendor refusal not re-sent (T-66-20), body type without tool fields plus serialized-key tests (T-66-21), forbidden-keys test includes `previous_response_id`, `conversation`, `background` with `store: false` asserted (T-66-22).

## Self-Check: PASSED

- Modified files exist: `crates/paladin-llm/src/openai/responses/request.rs`, `crates/paladin-llm/src/openai/adapter.rs`.
- Commits `e07a59f`, `94d23c6`, `818f634` are in `git log` on `claude/inspiring-rubin-pf3kvg`.
