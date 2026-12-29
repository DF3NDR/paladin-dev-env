---
phase: 66-openai-responses-wire
plan: 17
subsystem: openai-responses-wire
tags: [openai, responses-wire, no-re-send, test-determinism, sse, wr-01, wr-04, wr-05, in-01, in-02]
status: complete

requires:
  - phase: 66-openai-responses-wire
    provides: "plans 66-05 and 66-10: the no-re-send guards and the checked SSE reader this plan hardens"
provides:
  - "CountingServer: a test-only local HTTP server that counts requests at arrival, so a no-re-send guard cannot race mockito's hit record"
  - "Buffered and streamed no-re-send guards (post-send timeout, timeout before the head, stall, cut body) rewritten on it"
  - "SseLines::push_checked keeps the complete lines read before an over-long line; a terminal in that prefix settles once"
  - "An unbuildable Responses request is InvalidPrompt (not sent), never a possibly-billed PostSendFailure"
  - "Streamed structured output and the per-request-timeout-replaces-client-wide behaviours pinned by tests"
affects: [66-19, 66-20 (copy the arrival-counting pattern), every later plan that runs cargo test]

tech-stack:
  added: []
  patterns:
    - "Count a no-re-send guard at request arrival on a local TCP server, not through a mock's post-handler hit record"
    - "A checked line reader returns what it read together with its error, never only the error"

key-files:
  created:
    - crates/paladin-llm/src/openai/responses/test_server.rs
  modified:
    - crates/paladin-llm/src/openai/responses/mod.rs
    - crates/paladin-llm/src/openai/responses/stream.rs
    - crates/paladin-llm/src/sse.rs
    - crates/paladin-llm/CHANGELOG.md

key-decisions:
  - "The streamed cut-body guard was also moved to CountingServer: mockito's chunked handler returns its Err and only then records the hit, so the client could finish first (same race as the stall test)"
  - "WR-01 builder-failure test uses an organisation id containing a newline: OpenAIAdapter::new does not validate it, reqwest defers the invalid header value to send() as a builder error, so the real send path is exercised"
  - "push_checked returns (Vec<String>, Option<LineTooLong>) rather than Result, so the prefix cannot be dropped by a caller that only matches on Err"

requirements-completed: [RESP-02, RESP-04, RESP-05, RESP-07]

duration: ~65 min (this run: Tasks 2 and 3; Task 1 in the prior run)
completed: 2026-12-11
---

# Phase 66 Plan 17: Deterministic no-re-send guards and the small paladin-llm review fixes Summary

**A counting local server replaces mockito's hit record in every no-re-send guard (WR-04), the checked SSE reader keeps the lines it read before an over-long line (WR-05), and an unbuildable Responses request is reported as not sent (WR-01).**

## Performance

- **Tasks:** 3 of 3
- **Files created:** 1; **modified:** 4

## Accomplishments

- **CountingServer API** (`crates/paladin-llm/src/openai/responses/test_server.rs`, `#[cfg(test)] pub(crate)`; plans 66-19 and 66-20 mirror it outside paladin-llm):
  - `async fn start(reply: Reply) -> CountingServer` binds `127.0.0.1:0`, accept loop aborted on drop.
  - `Reply::Silent(Duration)`, `Reply::After(Duration, String)` (complete HTTP/1.1 response, see `ok_json(body)`), `Reply::Partial { prefix, hold }` (write the prefix, hold, then close).
  - `url()`, `arrivals()`, `async wait_for_arrivals(at_least, within)` (10 ms poll).
  - The counter is incremented when the request head has been read, before the body is drained and before any reply byte.
- Buffered guards: `a_post_send_timeout_is_not_re_sent` (timeout in the body read) and the new `a_timeout_before_the_response_head_is_not_re_sent`, both with `max_retries: 3`, still asserting `PostSendFailure` + `Transience::Permanent` and exactly one arrival.
- Streamed guards: the stall test and `a_body_cut_mid_stream_is_a_post_send_failure_after_one_request` on the same server; no `assert_async` left in either.
- WR-05: `SseLines::push_checked` now returns `(Vec<String>, Option<LineTooLong>)`; `Machine::feed` handles the lines first, then appends the failure item only if the stream is not already finished. Tests: terminal-before-over-long-line yields one terminal with usage and no failure; deltas-before-over-long-line yields the deltas then one `PostSendFailure`; two `sse::` unit tests for the prefix (complete and unterminated over-long tail).
- IN-01: streamed `JsonSchema`, `JsonObject` and downgraded-format tests assert flat `text.format`, `stream: true` and `paladin.response_format_adjusted` on the terminal item.
- WR-01: `classify_send_error` has three classes (not built, not connected, everything else); rustdoc updated.
- IN-02: `the_per_request_timeout_replaces_the_client_wide_one` (adapter-wide `timeout_seconds: 1`, answer after 2 s, `Ok`).

## Task Commits

1. **Task 1: counting test server, buffered guard** - `1701eb7` (test)
2. **Task 2: SSE prefix, streamed guard, IN-01** - `84a8459` (fix)
3. **Task 3: WR-01, IN-02, CHANGELOG** - `ee63b29` (fix)

## Verification

- Five-run loop `cargo test -p paladin-llm --lib openai::responses -- --test-threads=16` on the final tree: 5 of 5 runs, 119 passed, 0 failed each. Stream module alone: 3 of 3 runs at 31 passed in Task 2.
- `cargo test -p paladin-llm --lib sse::` 11 passed.
- `cargo clippy -p paladin-llm --all-targets -- -D warnings`, `--all-features`, and `--no-default-features --features deepseek` all clean; `cargo fmt --all --check` clean; `make check-changelogs` passes.
- `make api-surface` not run: every changed item is `pub(crate)` or test-only, so no public surface moved.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Own test fixture produced an EmptyCompletion**
- **Found during:** Task 2
- **Issue:** the first draft of the terminal-before-over-long-line test fed only a `completed` frame; the content guard rightly returned `EmptyCompletion` for an answer with no text.
- **Fix:** the fixture now carries a delta before the terminal; the test expects the delta and the terminal.
- **Files modified:** `crates/paladin-llm/src/openai/responses/stream.rs`
- **Commit:** `84a8459`

**2. [Rule 2 - Missing coverage] Extra tests beyond the plan list**
- A zero-arrival assertion on the WR-01 test (`wait_for_arrivals(1, 300 ms) == 0`), a no-URL/no-host/no-key assertion, and a refused-connection-stays-`NetworkError` test, so the three `classify_send_error` classes are all pinned. No production code beyond the plan.

Otherwise the plan was executed as written. The plan's optional second check (`a_body_cut_mid_stream...`) was moved to CountingServer, as recorded in key-decisions.

## Known Stubs

None.

## Threat Flags

None. No new network endpoint, auth path or schema; `CountingServer` binds loopback in tests only.

## Issues Encountered

None outside the first-draft fixture above.

## Self-Check: PASSED

- `crates/paladin-llm/src/openai/responses/test_server.rs` present; `grep -c 'pub(crate) struct CountingServer'` is 1.
- Commits `1701eb7`, `84a8459`, `ee63b29` present in `git log`.
