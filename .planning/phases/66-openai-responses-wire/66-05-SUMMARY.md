---
phase: 66-openai-responses-wire
plan: 05
subsystem: llm-adapter
tags: [openai, responses-wire, wire-selector, post-send-failure, timeout, store-false, prov-05, resp-01, resp-03, resp-05]

requires:
  - phase: 66-openai-responses-wire
    provides: "plan 66-02 golden chat pin and `openai/http.rs` (`authed_post`, `run_with_retries`, `map_status_error`, `snapshot_rate_limit_hints`); plan 66-03 `LlmError::PostSendFailure`; plan 66-04 `ModelOverride.wire` and `.timeout_seconds`"
provides:
  - "`openai/wire.rs` (crate-private): `RESPONSES_ONLY_MODELS`, `wire_for`, `RESPONSES_DEFAULT_TIMEOUT_SECONDS` (1800, unmeasured), `TimeoutSource`, `responses_timeout`, `chat_timeout_override`"
  - "`openai/responses/{mod,request,parse}.rs` (crate-private): the buffered Responses call, request body type, lenient parse, outcome and usage mapping"
  - "`OpenAIAdapter::generate` dispatches per model on `wire_for`; a pro-tier id is answered over `POST <base>/responses`"
  - "A chat-wire model's `timeout_seconds` override bounds its request"
affects: [66-06 request shaping, 66-07 outcomes, 66-08 wire errors and vision, 66-10 streaming, 66-11 conformance, 66-15 timeout re-ruling]

tech-stack:
  added: []
  patterns:
    - "Classify a transport failure as before or after the send at the `reqwest::Error`, and let the retry predicate admit only the pre-send class"
    - "Exclude a call from every re-send layer by returning a `Permanent` error (PostSendFailure), with no change to the retry or fallback layers"
    - "A request type with no field for what must never be sent (no chaining, tools, stop, stream options)"

key-files:
  created:
    - crates/paladin-llm/src/openai/wire.rs
    - crates/paladin-llm/src/openai/responses/mod.rs
    - crates/paladin-llm/src/openai/responses/request.rs
    - crates/paladin-llm/src/openai/responses/parse.rs
  modified:
    - crates/paladin-llm/src/openai/adapter.rs
    - crates/paladin-llm/src/openai/mod.rs

key-decisions:
  - "`finish` takes the originating request id as a second argument (`request_id: Uuid`); the plan's signature omitted it but `LlmResponse::new` needs it for correlation"
  - "A connect timeout (`is_connect() && is_timeout()`) is treated as possibly sent, so it is a PostSendFailure and never retried; only a non-timeout connect failure is a NetworkError"
  - "A completed body with no `usage` maps to the all-zero usage (the Gemini precedent) and is not flagged; plan 66-07 refines how a missing report is surfaced"
  - "`ModelProfile` gains no wire field; `LlmPort::model_profile` and `check_reasoning` go through `profile_on_its_wire`, which uses the Responses profile (stop `NotSent`) for a Responses-wire model"

patterns-established:
  - "`bare_request(model)` in the Responses tests clears `PromptParameters` (a default carries `max_tokens` 1000, `temperature` 0.7, `top_p` 1.0) so tests of what the adapter itself adds start from nothing"

requirements-completed: []  # PROV-05, RESP-01, RESP-03, RESP-05 advanced but none complete: see "Requirements"

coverage:
  - id: D1
    description: "`gpt-5.5-pro` `generate` with no configuration POSTs once to `/responses` (never `/chat/completions`) and returns the text, served model and usage mapped once (81 in, 1035 out, 832 reasoning as a sub-count, total 1116, no unreconciled key)"
    requirement: PROV-05
    verification:
      - kind: unit
        ref: "cargo test -p paladin-llm --lib openai::responses: gpt_5_5_pro_generate_goes_over_the_responses_wire ok (/responses expect(1), /chat/completions expect(0))"
        status: pass
    human_judgment: false
  - id: D2
    description: "The wire is chosen per model by `wire_for`: override wins either direction; exactly the four listed ids are Responses; every `seeded::OPENAI` id is chat; matching is exact (snapshot, case, trailing space are chat); an empty map or unset `wire` changes nothing"
    requirement: RESP-01
    verification:
      - kind: unit
        ref: "openai::wire::tests: seeded_ids_are_chat_and_exactly_the_listed_ids_are_responses, an_operator_override_wins_in_either_direction, matching_is_exact_a_snapshot_a_case_change_and_a_trailing_space_are_chat, an_empty_map_or_an_unset_wire_leaves_the_built_in_decision ok; openai::responses::tests: an_override_moves_a_chat_model_onto_the_responses_wire, an_override_keeps_a_listed_model_on_chat, the_dated_snapshot_id_goes_to_chat ok"
        status: pass
    human_judgment: false
  - id: D3
    description: "The 42 chat golden files still pass byte for byte and are unchanged"
    requirement: RESP-01
    verification:
      - kind: unit
        ref: "openai::adapter::tests::golden::chat_request_bytes_match_the_pre_phase_66_golden_files ok; git diff --stat HEAD~2 -- crates/paladin-llm/tests/golden/ prints nothing"
        status: pass
    human_judgment: false
  - id: D4
    description: "Two concurrent `generate` calls on one `Arc<OpenAIAdapter>` (pro and gpt-4o) each reach only their own endpoint once; both Responses bodies of a concurrent pair carry `store: false`"
    requirement: RESP-01
    verification:
      - kind: unit
        ref: "concurrent_calls_on_one_adapter_reach_only_their_own_endpoint, two_concurrent_responses_calls_both_send_store_false ok"
        status: pass
    human_judgment: false
  - id: D5
    description: "Every Responses body carries `store: false`; two consecutive identical requests send byte-identical bodies with no `previous_response_id`, `conversation` or `background`; `max_output_tokens` is sent only when the request sets `max_tokens`"
    requirement: RESP-03
    verification:
      - kind: unit
        ref: "consecutive_calls_send_identical_bodies_with_no_chaining_state, max_output_tokens_is_sent_only_when_the_request_sets_max_tokens, tracer body assertions ok"
        status: pass
    human_judgment: false
  - id: D6
    description: "A timeout, HTTP 408, HTTP 5xx, a body cut off mid-read and an unparsable 2xx body each return `PostSendFailure` after exactly one request with `max_retries: 3`; a 429 is surfaced once (`RateLimitExceeded`, `UsageLimitExceeded` for insufficient quota); only a refused connection is retried"
    requirement: RESP-05
    verification:
      - kind: unit
        ref: "a_post_send_timeout_is_not_re_sent, a_5xx_..._is_not_re_sent, a_408_..._is_not_re_sent, a_body_cut_off_mid_read_is_not_re_sent, an_unparsable_2xx_body_is_a_post_send_failure, a_429_..._is_surfaced_once, an_insufficient_quota_429_is_a_usage_limit_once, a_refused_connection_is_retried_under_max_retries (start_paused, 3-3.6 s of back-off; 5 consecutive runs ok) all ok, each mock expect(1)"
        status: pass
    human_judgment: false
  - id: D7
    description: "`FallbackLlmAdapter` over a Responses-wire adapter answering 500 returns the PostSendFailure and never calls its backup"
    requirement: RESP-05
    verification:
      - kind: unit
        ref: "fallback_does_not_hop_on_a_responses_post_send_failure ok (backup call_count 0)"
        status: pass
    human_judgment: false
  - id: D8
    description: "Responses timeout is the model override, else max(adapter-wide, 1800 s placeholder); the placeholder is pinned, documented UNMEASURED, and warned once per model; a chat model's override bounds its request, unset changes nothing"
    requirement: RESP-05
    verification:
      - kind: unit
        ref: "wire::tests::responses_default_timeout_is_the_unmeasured_d02_placeholder, responses_timeout_table; responses::tests::a_chat_model_timeout_override_bounds_its_request, the_default_timeout_warning_is_recorded_once_per_model ok; grep -c 'UNMEASURED placeholder (Phase 66 D-02)' wire.rs = 1"
        status: pass
    human_judgment: false

duration: 70min
completed: 2026-12-10
status: complete
---

# Phase 66 Plan 05: Pro-tier `generate` over the Responses wire Summary

**A pro-tier `generate` call now travels selector, Responses request, `/responses`, lenient parse and `LlmResponse`, billed once and never re-sent after it may have been sent, never stored server-side, and bounded by its own 1800 s placeholder timeout, with the 42 chat golden files unchanged.**

## Performance

- **Duration:** about 70 min (start time not captured at the top of the run; most of it cargo builds and the 117 s full-crate test run)
- **Completed:** 2026-12-10
- **Tasks:** 2 of 2
- **Files:** 4 created, 2 modified (all in `crates/paladin-llm/src/openai/`)

## Accomplishments

- **Selector (`wire.rs`).** `wire_for(&overrides, model)`: the operator's `wire` first, then exact membership in `RESPONSES_ONLY_MODELS` (`gpt-5.5-pro`, `gpt-5.4-pro`, `gpt-5.2-pro`, `gpt-5-pro`, from the 50.1 probe lines 191-192), else chat. A table test pins that every `seeded::OPENAI` id stays chat (the assumption-delta invariant).
- **Request (`request.rs`).** `ResponsesRequest` has fields only for `model`, `input`, `store` (always `false`), `stream`, `max_output_tokens`, `temperature`, `top_p`, `reasoning.effort`; it has no field for chaining, background, tools, stop or stream options, so none can be serialized. `max_output_tokens` comes from the request's own `max_tokens` only (D-20). Sampling and reasoning effort go through the same `sampling::apply` and `reasoning::{in_force, admit}` + `map_reasoning` as chat (explicit effort stays exact-or-refuse).
- **Parse (`parse.rs`).** Lenient body (unknown fields and item types ignored); `map_usage` maps `input_tokens`/`output_tokens` once with cache read and reasoning as sub-counts and returns the vendor total separately; `cache_write_tokens` is parsed and placed nowhere. `outcome` returns the text of every `output_text` part in order for `completed`, and a `PostSendFailure` carrying the usage as its bill for any other status.
- **Send (`mod.rs`).** `classify_send_error` makes `is_connect() && !is_timeout()` a `NetworkError` (the only retried class) and every other transport error a `PostSendFailure`; a body read failure, HTTP 408 and 5xx are `PostSendFailure` (5xx detail is `diagnostic_excerpt`, redacted then bounded); any other non-2xx goes through `http::map_status_error` (429 surfaced once). Every message uses `without_url()`.
- **Timeout.** `responses_timeout` applies `RequestBuilder::timeout` on every Responses call; the one-time warning names the model id only.
- **Chat.** A chat model's `timeout_seconds` override is applied through a new `chat_post` helper; with none set the request is built exactly as before.

## Signatures for plans 66-06 to 66-11

All `pub(crate)`.

```rust
// openai/responses/request.rs
fn build(adapter: &OpenAIAdapter, request: &LlmRequest, stream: bool)
    -> Result<(ResponsesRequest, RequestNotes), LlmError>;
fn responses_profile(adapter: &OpenAIAdapter, model: &str) -> ModelProfile;

// openai/responses/parse.rs
fn outcome(body: ResponsesBody, requested_model: &str, api_key: &str)
    -> Result<Outcome, LlmError>;
fn map_usage(usage: ResponsesUsage) -> (TokenUsage, Option<u32>);
// Outcome { served_model, text, finish_reason, usage: Option<TokenUsage>,
//           vendor_total: Option<u32>, reasoning: Option<String> }

// openai/responses/mod.rs
async fn send_buffered(adapter: &OpenAIAdapter, model: &str, body: &ResponsesRequest)
    -> Result<String, LlmError>;
fn finish(adapter: &OpenAIAdapter, request_id: Uuid, model: &str, raw: &str,
          notes: RequestNotes) -> Result<LlmResponse, LlmError>;   // note: request_id added
async fn generate(adapter: &OpenAIAdapter, request: LlmRequest)
    -> Result<LlmResponse, LlmError>;

// openai/wire.rs
fn wire_for(overrides: &BTreeMap<String, ModelOverride>, model: &str) -> OpenAiWire;
fn responses_timeout(config: &OpenAIConfig, model: &str) -> (Duration, TimeoutSource);
```

## Task Commits

1. **Task 1 (tracer): selector, request, send with pre/post-send classification, lenient parse, usage once** - `9c7676f` (feat)
2. **Task 2: never re-sent after send, retried only before send, bounded by its own timeout** - `ed405b1` (feat)

**Plan metadata:** committed separately with this summary (docs: complete plan).

Tracer gate: the tracer's `<verify>` (`cargo test -p paladin-llm --lib openai::` with the golden table and clippy) was re-run after the Task 1 commit and passed before Task 2 began; no expansion happened on a failing tracer.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] `finish` needs the originating request id**
- **Found during:** Task 1
- **Issue:** the plan's `finish(adapter, model, raw, notes)` has no way to set `LlmResponse.request_id`, which `LlmResponse::new` requires for correlation.
- **Fix:** added `request_id: Uuid` as the second parameter; `generate` passes `request.id`. Plans 66-08 (vision) and 66-10 must pass it too.
- **Files modified:** `crates/paladin-llm/src/openai/responses/mod.rs`
- **Commit:** `9c7676f`

**2. [Rule 1 - Bug, in the test I wrote] tracer assertion on `max_output_tokens`**
- **Found during:** Task 1
- **Issue:** a default `PromptParameters` carries `max_tokens` 1000, `temperature` 0.7 and `top_p` 1.0, so the first run of the "no `max_output_tokens`" assertion saw 1000. The adapter was right (D-20: the request's own cap is sent); the test request was wrong.
- **Fix:** added `bare_request` (parameters cleared) for the tests of what the adapter itself adds or withholds.
- **Commit:** `9c7676f`

**3. [Plan-directed edit] golden test iterates only chat ids**
- The plan's step 6 asks the golden test to skip ids `wire_for` sends elsewhere (a `.filter` on the id list). All 19 seeded ids plus the unprofiled id are chat, so the comparison is unchanged and the files untouched.

No other deviations.

## Requirements

None marked complete in `REQUIREMENTS.md`; this plan advances all four:

- **PROV-05** (pro-tier `generate` over the Responses wire): delivered for the buffered text path against a scripted vendor; stays Pending until the owner-run live probe (plans 66-13 to 66-16) and the shaping/outcome plans make the call usable end to end.
- **RESP-01** (wire chosen per model, chat byte-identical): selector and the byte pin hold, but the `wire: chat` 404 naming and the remaining wire errors are plan 66-08.
- **RESP-03** (`store:false`, no `previous_response_id`): holds on the buffered text path; the vision path (66-08) and streaming (66-10) are not yet on this wire.
- **RESP-05** (longer timeout, no retry after timeout): holds, but the 1800 s value is an unmeasured placeholder re-ruled in plan 66-15.

## Known Stubs and Hand-offs to Later Plans

- **`response_format` is not sent on the Responses wire.** `build` ignores `LlmRequest.response_format` (plan 66-06 adds the flat `text.format`); until then a structured-output request to a pro model is answered without the schema. No `RequestNotes.format_adjusted` is recorded either.
- **Default output cap.** A request with default `PromptParameters` sends `max_output_tokens: 1000`, which a reasoning-heavy pro call can exhaust before producing text; plan 66-06's 16-token floor and shaping own this.
- **Absent `usage`** on a `completed` body maps to the all-zero usage, unflagged (plan 66-07).
- **`PromptRole::Function` turns** are converted to the chat `function` role, which the Responses `input` does not take (plan 66-06).
- **`cache_write_tokens`** is parsed (field carries `#[allow(dead_code)]`) and placed nowhere (plan 66-07 flags it, FA-08).
- `outcome` treats `incomplete` like `failed` (a PostSendFailure with the bill); plan 66-07 refines both.

## Verification run

| Command | Result |
|---|---|
| `cargo test -p paladin-llm --lib openai::` | 158 passed, 0 failed |
| `cargo test -p paladin-llm --lib openai::adapter::tests::golden` | 1 passed |
| `cargo test -p paladin-llm --lib fallback::` | 64 passed |
| `cargo test -p paladin-llm --all-features --lib` | 1692 passed, 0 failed |
| `cargo clippy -p paladin-llm --all-features --all-targets -- -D warnings` | clean (after each commit's file state) |
| `cargo fmt --all --check` | clean |
| `cargo check --workspace` | finished, no errors |
| `make api-surface` | "API surface unchanged" (4331 items) |
| `./scripts/check-semver.sh --package paladin-llm` | 222 pass, 32 skip, 0 failure(s) |
| `git diff --stat HEAD~2 -- crates/paladin-llm/tests/golden/` | empty |
| `grep -c 'is_connect()' .../responses/mod.rs` | 1 |
| `grep -c 'UNMEASURED placeholder (Phase 66 D-02)' .../wire.rs` | 1 |

Manual credential-handling review of `responses/mod.rs` (security.instructions.md): vendor bodies and the serde parse error go through `diagnostic_excerpt(body, key)` (redact, then bound); the 5xx test asserts the key is absent from the detail; transport errors use `without_url()` so no configured URL reaches a message; the client is the existing `redirect::Policy::none()` client and a 3xx is mapped by the shared mapper; no log line carries a key (the one warning names the model id and the placeholder). No live vendor call was made.

## Threat Flags

None. The `/responses` endpoint, its credential header and its error bodies are the surfaces T-66-14 to T-66-18 already cover.

## Self-Check: PASSED

- Created files exist: `wire.rs`, `responses/mod.rs`, `responses/request.rs`, `responses/parse.rs` (all under `crates/paladin-llm/src/openai/`).
- Commits `9c7676f` and `ed405b1` are in `git log` on `claude/inspiring-rubin-pf3kvg`.
