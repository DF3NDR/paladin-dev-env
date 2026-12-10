---
phase: 66-openai-responses-wire
plan: 10
subsystem: llm-adapter
tags: [openai, responses-wire, streaming, sse, post-send-failure, resp-02, resp-04, resp-08, fa-03]
status: complete

requires:
  - phase: 66-openai-responses-wire
    provides: "plan 66-05 the send, timeout and pre/post-send classification; plan 66-06 `request::build(.., stream)`; plan 66-07 the status table, `record_with_unplaced` and the D-15 sentence; plan 66-08 the shared sender made generic over the body"
provides:
  - "`generate_stream` on a Responses-wire model: one POST to `/responses` with `stream: true`, `store: false` and no `stream_options`; text deltas in wire order; exactly one terminal item carrying the finish reason and the usage; no earlier item carries usage"
  - "A strict `Reading -> Terminal | Failed` state machine: a body that ends with no terminal event, an `error` event, a malformed frame before the terminal, a read failure, a stall past the call's timeout and an over-long line each end the stream with `PostSendFailure` after one request"
  - "`parse::terminal` / `parse::Terminal`: the one status table a buffered call and a streamed terminal event share"
  - "`responses::open`: the one send for buffered and streamed calls (timeout, pre/post-send classification, pre-send-only retry, 408/5xx as `PostSendFailure`, the D-15 sentence on an opted-in `InvalidPrompt`)"
  - "`SseLines::with_max_line_bytes`, `SseLines::push_checked`, `LineTooLong`: a bounded line reader that reports an over-long line instead of dropping it; `SseLines::default()` is unchanged"
  - "`RESPONSES_MAX_LINE_BYTES`: 32 MiB, an UNMEASURED placeholder, pinned (FA-03)"
affects: [66-11 conformance, 66-12 docs, 66-14 intake (items 9, 10, 13), 66-15 probe application]

tech-stack:
  added: []
  patterns:
    - "A pure state machine (`Machine`) driven by a thin `unfold` loop, so the stream's failure modes are unit-testable with a 64-byte cap and no connection"
    - "A bound that fails loudly, never one that discards: an under-sized number shows up as a typed error, not as silent truncation"
    - "The event type, not the embedded body, is the authority on how a stream ended"

key-files:
  created:
    - crates/paladin-llm/src/openai/responses/stream.rs
  modified:
    - crates/paladin-llm/src/openai/responses/mod.rs
    - crates/paladin-llm/src/openai/responses/parse.rs
    - crates/paladin-llm/src/sse.rs
    - crates/paladin-llm/src/openai/adapter.rs

key-decisions:
  - "A stream is `Ok` only if a terminal event arrived. End of body while `Reading` is `PostSendFailure`, never an `Ok` terminal item (RESP-02)."
  - "Everything after a request may have been sent is `PostSendFailure` (a `Permanent` error, so no retry loop, retry policy or fallback hop re-sends it): `error` events, malformed frames, read errors, timeouts, over-long lines. Only a refused connection on open is retried."
  - "A stream that reports no usage ends with a usage-less terminal item (the `StreamingResponse` contract), unlike the buffered path's all-zero usage. No fabricated zero."
  - "A `data:` frame that is not JSON, or a text/refusal delta event with no `delta` string, before the terminal event ends the stream: skipping it could skip the answer or the terminal itself. After the terminal event every line is ignored, malformed or not."
  - "A terminal event whose embedded response omits `status` is read as the status its event type names. A `response.failed` event whose response is not `failed` is a `PostSendFailure` carrying its usage."
  - "`[DONE]` and an empty `data:` payload are tolerated and ignored; a body that ends after `[DONE]` with no terminal event is still an error."
  - "`parse::outcome` is compiled only for tests (`#[cfg(test)]`) instead of carrying an `allow(dead_code)`: the stream settles through `terminal` and the buffered path through `outcome_with_summaries`."

patterns-established:
  - "`Machine::new(usage_log, model, api_key, metadata, summaries, max_line_bytes)` takes the cap, so the line-cap path is tested with a small cap rather than a 32 MiB body"

requirements-completed: [RESP-02]  # RESP-04 and RESP-08 advanced, not complete: see "Requirements"

coverage:
  - id: S1
    description: "`generate_stream` on `gpt-5.5-pro` POSTs once to `/responses` (never `/chat/completions`) with `stream: true`, `store: false` and no `stream_options`, yields the text deltas in wire order, then exactly one terminal item with `FinishReason::Stop` and usage 5/3/8; no earlier item carries usage"
    requirement: RESP-02
    verification:
      - kind: unit
        ref: "openai::responses::stream::tests::gpt_5_5_pro_streams_over_the_responses_wire (`/responses` expect(1), `/chat/completions` expect(0)) ok"
        status: pass
    human_judgment: false
  - id: S2
    description: "A body that ends without `response.completed`, `response.incomplete` or `response.failed` ends with `Err(PostSendFailure)` (detail: ended without a terminal event) and no item carries a finish reason or usage; an unterminated final terminal line (no newline) is still read at the end of the body"
    requirement: RESP-02
    verification:
      - kind: unit
        ref: "a_body_that_ends_without_a_terminal_event_is_a_post_send_failure (expect(1), max_retries 3, error transience Permanent), an_unterminated_final_terminal_line_is_still_read ok"
        status: pass
    human_judgment: false
  - id: S3
    description: "An `error` event, a `data: {not json` frame before the terminal, a chunked body cut with an io error after two deltas, and a stall past an override `timeout_seconds: 1` each end with `PostSendFailure` after exactly one request under `max_retries: 3`; the error event's text is redacted (the key planted in it, and straddling the 4000-character bound, never appears) and nothing after the failure is read"
    requirement: RESP-02
    verification:
      - kind: unit
        ref: "an_error_event_ends_the_stream_redacted_after_one_request, an_error_event_whose_key_straddles_the_bound_leaks_no_tail, a_malformed_frame_before_the_terminal_is_a_post_send_failure, a_body_cut_mid_stream_is_a_post_send_failure_after_one_request, a_stall_past_the_calls_timeout_is_a_post_send_failure_after_one_request ok (each mock expect(1))"
        status: pass
    human_judgment: false
  - id: S4
    description: "A line past the stream's cap is a `PostSendFailure` naming the line size and is never dropped, for a complete line (106 bytes under a 64-byte cap) and an unterminated one (70 bytes); nothing is read after; the cap is a pinned 32 MiB whose doc comment begins `UNMEASURED placeholder (Phase 66 stream line cap)`"
    requirement: RESP-02
    verification:
      - kind: unit
        ref: "a_line_past_the_cap_is_a_post_send_failure_naming_its_size_never_dropped, an_unterminated_line_past_the_cap_is_a_post_send_failure_too, responses_max_line_bytes_is_the_unmeasured_placeholder; sse::tests a_complete_line_past_the_cap_is_an_error_not_a_drop, an_unterminated_line_past_the_cap_is_an_error_not_a_drop, a_line_of_exactly_the_cap_is_accepted ok; grep -c 'UNMEASURED placeholder (Phase 66 stream line cap)' stream.rs = 1"
        status: pass
    human_judgment: false
  - id: S5
    description: "After the terminal event every further line is ignored (a malformed line, further deltas, a second `response.completed` with different usage), so usage is settled exactly once; unknown event types, comment lines, `id:`/`retry:` lines, CRLF framing and `data:` without a following space are handled"
    requirement: RESP-04
    verification:
      - kind: unit
        ref: "every_line_after_the_terminal_is_ignored_even_a_malformed_one (one item with usage, total 8), unknown_events_are_ignored_and_data_without_a_space_is_read ok"
        status: pass
    human_judgment: false
  - id: S6
    description: "`response.incomplete` with reason `max_output_tokens` yields a `Length` terminal with its usage once (the buffered table); `response.failed` yields `PostSendFailure` with the vendor code redacted and its usage as the bill, or no bill and a sentence saying so when it reported none"
    requirement: RESP-04
    verification:
      - kind: unit
        ref: "an_incomplete_terminal_is_a_length_finish_with_its_usage_once, a_failed_terminal_is_a_post_send_failure_carrying_its_bill_redacted, a_failed_event_with_no_usage_carries_no_bill ok; the buffered parse::tests and responses::tests (status table now shared through `terminal`) unchanged and green"
        status: pass
    human_judgment: false
  - id: S7
    description: "Refusal deltas end the stream with `Refusal`, and a completed stream with no text deltas ends with `EmptyCompletion`, each carrying the billed usage on the served model, decided by the shared `StreamCompletion` guard; the deltas already yielded stay yielded"
    requirement: RESP-04
    verification:
      - kind: unit
        ref: "refusal_deltas_end_in_a_refusal_with_the_bill, a_completed_stream_with_no_text_is_an_empty_completion_with_the_bill ok"
        status: pass
    human_judgment: false
  - id: S8
    description: "With `reasoning_summary` opted in (set in code), `response.reasoning_summary_text.delta` fragments `A`, `B` arrive in wire order as `StreamingResponse.reasoning` on empty-delta items and the request body carries `reasoning.summary`; with it off no item carries `reasoning`"
    requirement: RESP-08
    verification:
      - kind: unit
        ref: "opted_in_summary_fragments_stream_in_order_as_reasoning, without_the_opt_in_no_item_carries_reasoning ok"
        status: pass
    human_judgment: false
  - id: S9
    description: "A streamed terminal reporting `cache_write_tokens` 12 carries `cache_write:reported=12,placement=unmeasured` on the `Ok` terminal item's metadata only, with the vendor's `input_tokens` as the prompt count and no cache-write sub-count placed; text deltas from `commentary` and `final_answer` messages are all yielded in order"
    requirement: RESP-04
    verification:
      - kind: unit
        ref: "a_reported_cache_write_is_flagged_on_the_terminal_item_not_placed, text_from_every_message_phase_is_yielded_in_order ok"
        status: pass
    human_judgment: false
  - id: S10
    description: "A 503 or 408 when opening the stream is `PostSendFailure` after one request under `max_retries: 3`, with the key redacted from the body excerpt; a refused connection is retried under the shared back-off then `NetworkError`; a 400 on an opted-in call stays `InvalidPrompt`, gains the D-15 sentence and is sent once"
    requirement: RESP-02
    verification:
      - kind: unit
        ref: "a_503_on_open_is_a_post_send_failure_after_one_request, a_408_on_open_is_a_post_send_failure_after_one_request, a_refused_connection_on_open_is_retried_then_a_network_error (start_paused), a_refused_opted_in_stream_names_the_setting_and_is_sent_once ok"
        status: pass
    human_judgment: false
  - id: S11
    description: "The chat stream and every other adapter's stream are unchanged: the chat golden files (including `.stream.json`) pass, `SseLines::default()` keeps its 4 MiB discard-and-warn behaviour with its original tests untouched, and the public API surface and semver are unchanged"
    requirement: RESP-01
    verification:
      - kind: golden
        ref: "openai::adapter::tests::golden::chat_request_bytes_match_the_pre_phase_66_golden_files ok; sse::tests an_unterminated_line_past_the_bound_is_discarded ok; cargo test -p paladin-llm --all-features: 1795 lib tests passed, 0 failed; make api-surface: unchanged; check-semver paladin-llm: 222 pass"
        status: pass
    human_judgment: false

duration: 55min
completed: 2026-12-10
---

# Phase 66 Plan 10: Streaming over the Responses wire Summary

**`generate_stream` for pro-tier models now runs as a strict state machine over typed SSE events: text deltas in order, exactly one terminal item with the usage once, and every way a stream can end without a terminal event (no terminal, `error` event, malformed frame, read failure, stall, over-long line) is a non-retried `PostSendFailure` instead of a truncated success.**

## What was built

- **Stream state machine (`stream.rs`).** `Machine` reads `data:` lines (with or without a following space) and dispatches on the JSON `type`. `response.output_text.delta` becomes a content delta, whatever the message's `phase` (FA-07). `response.refusal.delta` feeds the shared `StreamCompletion` guard. `response.reasoning_summary_text.delta` becomes an empty-delta item with the typed `reasoning` fragment, only when the call opted in (D-16). Unknown event types, `event:`/`id:`/comment lines, `[DONE]` and empty payloads are ignored. `response.completed|incomplete|failed` settle once: the embedded response goes through `parse::terminal`, the guard decides refusal and empty answers, usage is reconciled with `record_with_unplaced`, one terminal item (or error) is emitted, and nothing after it is read. `drive` is a thin `futures::stream::unfold` loop that stops the instant the machine is finished.
- **Shared terminal mapping (`parse.rs`).** `terminal(&ResponsesBody, requested_model, api_key) -> Result<Terminal, LlmError>` is the plan 66-07 status table extracted; `outcome_with_summaries` is now built on it, so buffered and streamed calls cannot drift. The `ResponsesUsage` family gained `Clone` (crate-private types) so `terminal` can borrow.
- **One send (`mod.rs`).** `open(adapter, model, body, summary)` is the former `send_once` + retry + D-15 handling returning the 2xx `reqwest::Response` unread; `send_buffered_with_summary` is now `open` plus the body read, with the same errors. The per-call `RequestBuilder::timeout` bounds the streamed body too, so a stall ends the stream.
- **Bounded reader (`sse.rs`).** `with_max_line_bytes` and `push_checked` return `LineTooLong { bytes }` for a line past the cap, complete or still unterminated. A terminal event carries the whole response on one line, so a discard would turn a billed call into "no terminal event". `Default`, `push` and `finish` are untouched.
- **Dispatch (`adapter.rs`).** `LlmPort::generate_stream` consults `wire_for` first; the chat branch below it is byte-for-byte what it was.

## Task commits

| Task | Commit | Subject |
| ---- | ------ | ------- |
| 1 (tracer) | `c4d2c2b` | feat(66-10): stream pro-tier responses over the Responses wire |
| 2 | `85f89a2` | feat(66-10): end every broken Responses stream with a post-send failure |

Tracer gate (autonomous form): the tracer's `<verify>` (`cargo test -p paladin-llm --lib openai::`, `sse::`, the chat golden and `cargo fmt --all --check`) was run on the committed state, passed, and expansion proceeded.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] `LlmStream` does not exist in the crate**
- **Found during:** Task 1
- **Issue:** The plan's signature returns `Result<LlmStream, LlmError>`, but no such alias exists; `generate_stream` returns `Box<dyn Stream<..> + Send>`.
- **Fix:** a crate-private `LlmStream = Pin<Box<dyn Stream<..> + Send>>` in `stream.rs`; the adapter boxes it as the chat path does. No public item changed (`make api-surface`: unchanged).
- **Commit:** `c4d2c2b`

**2. [Rule 3 - Blocking] `terminal` borrows, so usage types needed `Clone`**
- **Found during:** Task 1
- **Issue:** The plan gives `terminal(body: &ResponsesBody, ..)`, but `map_usage` takes the usage by value.
- **Fix:** `Clone` on the crate-private `ResponsesUsage`, `ResponsesInputDetails`, `ResponsesOutputDetails`.
- **Commit:** `c4d2c2b`

**3. [Rule 2 - Missing critical] Malformed delta events and statusless terminal bodies**
- **Found during:** Task 2
- **Issue:** the plan names malformed *frames* but not a delta event with no `delta` string (skipping it could silently drop answer text), a terminal event whose embedded response omits `status` (the shared table would call it `missing` and fail a genuinely completed call), or a `response.failed` event whose body is not `failed` (the table would return `Ok`).
- **Fix:** a delta event with no text ends the stream (`PostSendFailure`); a missing status is read as the status the event type names; a `response.failed` event never yields an `Ok` terminal.
- **Commit:** `c4d2c2b`, `85f89a2`

**4. Test ordering.** Task 1's test was seen failing before the implementation. In Task 2, the four behaviours added by that task (the `error` event, the malformed frame, summary fragments, refusal deltas) were seen failing first; the other 22 tests passed on their first run, because Task 1's state machine already covered the end-of-body, read-error, timeout, line-cap, incomplete, failed, empty-answer and cache-write paths (the plan puts the terminal settlement and the end-of-body sentinel in Task 1). They assert exact values and pass for the right reasons, but they were not observed red.

Otherwise the plan was executed as written.

## Inherited open items

| Item | Status |
| ---- | ------ |
| `#[allow(dead_code)]` on `parse::outcome` (66-07/66-08) | **Removed.** `outcome` is now `#[cfg(test)]`: the stream calls `terminal` (not `outcome`), and the buffered path calls `outcome_with_summaries`, so the wrapper has no non-test caller. |
| `cfg_attr(not(feature = "vision"), allow(dead_code))` on `send_buffered` and `finish` | **Remain, by design.** The stream path calls `open` and `terminal`, not these two, so only the vision path uses them. Clippy is clean with no features, `--features vision` and `--all-features`. |
| Streamed terminal settlement (RESP-04) | **Closed.** Usage is recorded once on the `Ok` terminal, the unplaced cache-write finding rides that item only, an `Err` terminal carries the bill and records nothing. |
| Streamed reasoning summaries (RESP-08) | **Closed for the stream.** No YAML level is configurable until the probe fills `OPENAI_PROVIDER_PROBED_SUMMARY_LEVELS` (plan 66-15); that part stays open. |
| An absent `usage` on a `completed` body is unflagged | **Still open** (owner decision, plan 66-14 intake). On the stream it is a usage-less terminal item, matching the `StreamingResponse` contract, not the buffered path's all-zero usage; neither is flagged. |
| Default `max_output_tokens` of 1000 can be exhausted by a reasoning-heavy pro call (66-06, D-20) | **Still open**, not owned here. A streamed call that hits it ends `Ok(Length)` (or `EmptyCompletion` with the bill). |
| FA-03 line cap number | **Open by design.** 32 MiB is the labelled, pinned placeholder; plan 66-14 item 9 re-rules it from probe P-06's largest and terminal-event `data:` line sizes, 66-15 applies it. |
| FA-07 / FA-08 on the stream | **Applied neutrally** (every phase's text yielded; cache-write flagged, never placed). Plan 66-15 applies any ruling to both paths. |

## Credential-handling review (manual, `stream.rs`)

- Every vendor-text-bearing detail goes through `diagnostic_excerpt(text, api_key)` (redact, then bound): the `error` event's `code: message`, the JSON parse error text, the embedded-response parse error, and (via `parse::terminal`) the `failed` and unknown-status details. Tests plant the key in an `error` event and in a 5000-character message with the key straddling the bound; the tail never appears. A 503-on-open body excerpt is redacted by `open_once` as before.
- Read-failure errors use `reqwest::Error::without_url`; no URL or body is embedded.
- Summary fragments go only into `StreamingResponse.reasoning` and only when opted in; never metadata, never a log line. `encrypted_content` is never read. The only log lines added are none in `stream.rs`; the existing `warn!` in `record_with_unplaced` names provider, model, check and counts.
- No key is logged or Debug-formatted: `Machine` has no `Debug` derive, and the key is held only for redaction.
- No new HTTP client or redirect behaviour: the request goes through the existing `authed_post` (redirects not followed).
- A stream cut after send is a possibly-billed `PostSendFailure` (`Permanent`), never retried by the open loop, the retry policy or the fallback chain; every failure-mode test mocks `expect(1)` under `max_retries: 3`.

## Requirements

- **RESP-02 complete** in REQUIREMENTS.md: a developer can stream a pro-tier response with `generate_stream`, and a stream that ends without a terminal event is an error (S1, S2, S3, S4, S10). Plan 66-11 still adds conformance coverage that lists it.
- **RESP-04 stays Pending.** Buffered and streamed settlement are both delivered, but the absent-usage item above is open and plan 66-11's conformance test is the cross-wire check.
- **RESP-08 stays Pending.** Request side (66-06), buffered response (66-07) and the stream (this plan) are delivered, but no level is configurable from YAML until probe P-09 fills the probed list (plan 66-15).
- **RESP-03** stays Pending: `store: false` and no `previous_response_id` hold on the stream body (asserted in the tracer test), but conformance is plan 66-11. **RESP-07** stays Pending: the structured `text.format` is built by the shared `request::build` for streams, but no stream test exercises it.

## Verification run

| Command | Result |
| ------- | ------ |
| `cargo test -p paladin-llm --lib openai::responses::stream` | 26 passed, 0 failed |
| `cargo test -p paladin-llm --lib openai::` | 239 passed, 0 failed |
| `cargo test -p paladin-llm --lib sse::` | 9 passed, 0 failed (`an_unterminated_line_past_the_bound_is_discarded` ok) |
| `cargo test -p paladin-llm --lib openai::adapter::tests::golden` | 1 passed (chat goldens, including `.stream.json`) |
| `cargo test -p paladin-llm --all-features` | 1795 lib passed, 0 failed; integration binaries passed |
| `cargo clippy -p paladin-llm --all-targets -- -D warnings` (no features, `--features vision`, `--all-features`) | clean |
| `cargo fmt --all --check` | clean |
| `make api-surface` | API surface unchanged |
| `./scripts/check-semver.sh --package paladin-llm` | 222 checks pass, 0 failures |
| `cargo build --workspace` | builds |
| `grep -c 'UNMEASURED placeholder (Phase 66 stream line cap)' stream.rs` | 1 |

`make security` was not run: this plan adds no dependency. No live vendor call was made; every test uses a scripted mockito vendor.

## Known Stubs

None. (`RESPONSES_MAX_LINE_BYTES` is a labelled placeholder number, tracked as FA-03, not a stub.)

## Threat Flags

None. The surface is the response body of the existing `/responses` call, covered by T-66-34 to T-66-38.

## Self-Check: PASSED

- Created and modified files exist: `crates/paladin-llm/src/openai/responses/stream.rs`, `mod.rs`, `parse.rs`, `crates/paladin-llm/src/sse.rs`, `crates/paladin-llm/src/openai/adapter.rs`.
- Commits `c4d2c2b` and `85f89a2` are in `git log` on `claude/inspiring-rubin-pf3kvg`.
