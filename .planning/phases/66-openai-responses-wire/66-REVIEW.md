---
phase: 66-openai-responses-wire
reviewed: 2026-12-12T00:00:00Z
depth: standard
files_reviewed: 25
files_reviewed_list:
  - .cargo/semver-checks-allowlist.toml
  - crates/paladin-battalion/src/aegis_attempt.rs
  - crates/paladin-battalion/src/conclave_execution_service.rs
  - crates/paladin-battalion/src/engine/mod.rs
  - crates/paladin-battalion/src/engine/no_resend_tests.rs
  - crates/paladin-battalion/src/engine/superstep.rs
  - crates/paladin-core/Cargo.toml
  - crates/paladin-core/src/platform/container/aegis.rs
  - crates/paladin-core/src/platform/container/cost.rs
  - crates/paladin-core/src/platform/container/paladin_error.rs
  - crates/paladin-core/src/platform/container/vision.rs
  - crates/paladin-llm/src/openai/responses/mod.rs
  - crates/paladin-llm/src/openai/responses/stream.rs
  - crates/paladin-llm/src/openai/responses/test_server.rs
  - crates/paladin-llm/src/openai/vision.rs
  - crates/paladin-llm/src/pricing.rs
  - crates/paladin-llm/src/sse.rs
  - crates/paladin-ports/src/output/spend_scope.rs
  - crates/paladin-ports/src/output/vision_port.rs
  - docs/src/getting-started/configuration.md
  - docs/src/user-guides/switching-providers.md
  - src/application/services/paladin/mod.rs
  - src/application/services/paladin/no_resend_tests.rs
  - src/application/services/paladin/paladin_execution_service.rs
  - src/config/treasurer.rs
findings:
  critical: 0
  warning: 1
  info: 3
  total: 4
status: issues_found
---

# Phase 66: Code Review Report (re-review after gap closure 66-17..66-23)

**Reviewed:** 2026-12-12
**Depth:** standard (changed regions of `git diff 3725285..HEAD` plus the callers and callees they depend on)
**Files Reviewed:** 25
**Status:** issues_found

## Summary

The gap-closure code closes both prior Critical findings and the prior Warnings it set out to close. I found no new Critical issue. The send-in-flight guard is sound. I traced these properties:

- **Single arming site.** `open_once` arms the guard immediately before `send()`. Every Responses call goes through it: buffered, streamed and vision.
- **Settle sites.**
  - A failed `send()` settles.
  - A 4xx other than 408 settles.
  - A 408 or 5xx stays armed through the body read.
  - A 2xx hands the guard to the caller, who settles after the body read (buffered) or when the stream machine finishes.
  - Every other exit drops it armed, which counts as cut.
- **Reader semantics.**
  - The reader value is "cut plus still in flight", so it does not depend on whether the combinator has dropped the future yet.
  - `Drop` increments `cut` before it decrements `in_flight`, per record, under that record's lock. The chain walk locks one record at a time and never nests locks, so there is no deadlock.
  - Counts propagate up the parent chain, and each reader reads its own child scope. I checked the Phalanx shared-scope race: a peer's settled send cannot hide this attempt's cut, and a peer's cut cannot taint this attempt.
- **Timer sites.** All four production timer sites that can cancel a Responses call and then be retried read their own scope: `attempt_once`, `race_attempt` for `Run` and `Idle`, `execute_bounded` and `execute_with_vision`. The `EngineRun` budget is correctly excluded because it is never retried.
- **Spend visibility.** Installing a fresh scope where none was visible is harmless. Every caller of `record_incurred_spend` ignores its return value, and the child shares the enclosing spend accumulator, so the engine and worker readers still see all spend.

The findings below are small. The one Warning is a diagnostic misattribution introduced by the WR-01 fix.

I did not run tests. Disk is constrained and the 66-23 SUMMARY reports a green `cargo test --workspace` (8,265 passed). Everything below is from reading the code and tracing it.

## Closure of prior findings

| Prior finding | Closed? | Evidence |
|---|---|---|
| **CR-01** (a pro call is dropped and re-sent above the adapter) | **Closed** for every in-tree timer that can cancel and then retry. | `aegis_attempt.rs:211-229` installs a child scope outside the timed future and reads it in the elapsed arm. The Conclave reads `PaladinError::transience()` on the same `AttemptFailure.error`, so it refuses too. `superstep.rs:749` (`resend_after_cut`) feeds `NodeFailure::Timeout(kind, Resend)`, and `node_error` maps `Refused` to `Permanent`. `paladin_execution_service.rs:1566` and `:1678` cover the `max_loops * 60 s` wall clock and the vision wall clock, each returning `cut_in_flight_failure` (`LlmFailure`, `Permanent`). The chat control tests keep `Transient` and 3 attempts. The audit table in the 66-20 SUMMARY lists the remaining timer sites. I checked Maneuver, which has no retry. Residual (owner-ruled): FA-D21-3 re-dispatch. |
| **CR-02** (a dated served id never matched the `gpt-5.5-pro` price row) | **Closed** for buffered, billed-error and hop pricing. | `pricing.rs:252-282`: exact row first, then the undated row for a shape-exact `-YYYY-MM-DD` suffix, else `None`. I checked the byte arithmetic: 11 bytes, hyphens at offsets 0, 5 and 8, digits elsewhere. A non-boundary split returns `None` from `str::get`, so non-ASCII input does not panic. An empty base is rejected. A single `price_or_warn` site uses it (lines 166, 206, 222, 240, 319, 369). The operator path through the real config loader is covered by `treasurer.rs` `a_pricing_row_keyed_by_the_requested_pro_id_settles_a_dated_served_call`. The stream terminal is priced against the requested id, which is accepted debt per the owner. It gives the same figure when the operator keys the requested id. |
| **WR-01** (builder errors reported as possibly billed) | **Closed.** | `responses/mod.rs:58-66`: the `is_builder` branch runs before the connect check and returns permanent, never-retried `InvalidPrompt` with the URL stripped. Tests assert no URL, host or key in the text and zero arrivals. See new WR-01 below for a side effect. |
| **WR-02** (buffered `completed` with no usage becomes zero usage) | **Not changed**, as ruled (66-17 plan: out of D-23). | `responses/mod.rs:394` still has `usage.unwrap_or_default()`. |
| **WR-03** (Responses outages never trip the breaker) | **Not changed**, as ruled. | The new `Permanent` wall-clock and Aegis cuts extend the same consequence to cut calls: they no longer count toward the breaker (previously `PaladinError::Timeout`, `Transient`). I did not re-verify that M-B-68 or M-B-73 state this. |
| **WR-04** (flaky no-re-send tests) | **Closed.** | `test_server.rs` counts at request-head arrival, before any reply byte, and the tests wait on a counter instead of mockito's post-handler hit record. The root and battalion tests use the same pattern. The 66-23 SUMMARY reports 5 consecutive runs of 127 passed. |
| **WR-05** (SSE reader dropped lines before an over-long line) | **Closed.** | `sse.rs` `push_checked` returns `(lines, Option<LineTooLong>)` on both the complete-line and unterminated-tail paths. `stream.rs` `Machine::feed` handles the prefix first, then fails only if the stream is not already finished. A terminal in the prefix wins, and tests pin both the terminal and the deltas cases. |
| **WR-06** (vision loses the do-not-re-send signal) | **Closed.** | `vision.rs` has `VisionError::PostSendFailure(String)` and `#[non_exhaustive]`. `vision_error_from` maps `LlmError::PostSendFailure` to it. `execute_with_vision` maps it to `LlmFailure`/`Permanent`. Every in-tree match on `VisionError` outside paladin-core has a wildcard arm: `openai/vision.rs:599`, `anthropic/vision.rs:409`, `paladin_execution_service.rs` and `examples/vision_analysis.rs:367`. The break is registered with two `[[entry]]` allowlist rows plus the matching crate allows, as ruled. |
| **IN-01** (no streamed structured-output test) | **Closed.** | `stream.rs` tests assert flat `text.format` for `json_schema` and `json_object` with `stream: true`, and the downgrade metadata on the terminal item. |
| **IN-02** (no test pins the per-request timeout overriding the client-wide one) | **Closed.** | `the_per_request_timeout_replaces_the_client_wide_one`: client timeout 1 s, no override, a 2 s answer succeeds. |
| **IN-03, IN-04** | Not worked, as ruled. | n/a |

## Narrative Findings (AI reviewer)

### Warnings

#### WR-01: A request-build failure is reported as `InvalidPrompt`, so it picks up the "remove reasoning_summary" note and, on the vision path, surfaces as `InvalidImage`

**File:** `crates/paladin-llm/src/openai/responses/mod.rs:59-65` and `:304-306`; `crates/paladin-llm/src/openai/vision.rs:499`
**Issue:** The 66-17 fix for the "possibly billed" misreport maps a builder error (for example an invalid `organization` header value or an unparsable URL) to `LlmError::InvalidPrompt`. That variant already had two consumers, and the new producer reaches both:
1. `open` appends `summary_setting_note(model)` to any `InvalidPrompt` when the call opted into reasoning summaries (`:304`). The note says "if OpenAI refused them for this model or organisation, remove that setting". A bad organisation header on a summary-enabled model therefore tells the operator to remove an unrelated setting, and the vendor never saw the request.
2. `vision_error_from` maps `InvalidPrompt` to `VisionError::InvalidImage` (`vision.rs:499`), so a bad configuration value on a vision call is reported as the caller's image being invalid.

The call is correctly permanent and not re-sent, so there is no re-send risk. The misdiagnosis sends operators to the wrong setting.

**Fix:** Use a variant that does not mean "the caller's input is bad" for a configuration failure. If `LlmError` has a configuration or `ProcessingError` variant that is permanent and never retried, use it. Otherwise, guard the D-15 note to vendor-refusal errors only (for example, have `classify_send_error` return a marker the `open` match can exclude), and add a test with `organization = Some("org\nbroken")` plus `reasoning_summary` set, asserting the text does not contain "remove that setting". The existing `a_request_that_could_not_be_built_is_invalid_prompt_not_possibly_billed` test is the natural place to extend.

### Info

#### IN-01: Operator docs state the no-re-send guarantee without its edges

**File:** `docs/src/user-guides/switching-providers.md` (the interrupted-call bullet, around lines 559-570)
**Issue:** The new text says "No retry layer re-sends it". As worded this is accurate for the layers it lists. It leaves out three edges an operator who sizes ceilings around it would want to know:
1. The guard protects a send that was cut in flight. A pro call that already completed (guard settled at the body read) and whose attempt then fails `Transient` later, for example a slow tool in a later loop, is re-executed in full by an attempt-level retry. That is ordinary attempt retry. It is not a cut call, but it is a second billed request of the same pro model.
2. A `RetryPredicate::Custom` evaluator is a user function and can retry a `Permanent` timeout.
3. Crash-recovery and shutdown-grace re-dispatch (FA-D21-3, out of D-21 scope by owner ruling) is not mentioned in the operator docs. I am not re-raising the code debt, only the doc silence.

**Fix:** Add one sentence naming the guarantee's scope: "a call cut in flight", not "a pro model's request is never sent twice". List the three edges briefly.

#### IN-02: The cut count is monotone per scope, so unrelated earlier drops can make a later retryable timeout `Permanent`

**File:** `crates/paladin-ports/src/output/spend_scope.rs:142-168` (`SendRecord`, `Drop for SendInFlight`); the reader sites above
**Issue:** `cut` never decrements. A reader sees every send dropped armed anywhere under its scope, not only one cut by the timer it is reading. The docs name one such case (a stream the caller stopped on purpose). Others exist and are not documented: a Phalanx `FirstSuccess` loser dropped by the winner, and a cooperative-cancel drop. All of these count on their own child scope and propagate to every ancestor. The effect is conservative (a retry is refused, never invented), so there is no money risk. The cost is a spurious `Permanent` plus the message "the attempt timed out while a model request that may have been billed was in flight" when nothing was in flight at the timeout.

**Fix:** Optional. Either document the conservative reading next to the stream sentence, or have the reader compare against a per-timer baseline. Per-timer scopes make this rare, and a baseline reintroduces the shared-scope peer bug the child-scope design removed, so documenting it is the better option.

#### IN-03: Test-server code is triplicated, and the typed vision text repeats itself

**File:** `crates/paladin-llm/src/openai/responses/test_server.rs`, `src/application/services/paladin/no_resend_tests.rs:41-130`, `crates/paladin-battalion/src/engine/no_resend_tests.rs:48-140`; `crates/paladin-core/src/platform/container/vision.rs:254`
**Issue:**
1. Three copies of the same counting server (`head_end`, `declared_length`, `serve`) exist, one per crate's test tree. A fix such as a request with a chunked body, which `declared_length` does not read, must be made three times. There is no shared `dev-dependency` test-support crate for them. The cost is maintainability only.
2. `VisionError::PostSendFailure`'s `#[error(...)]` prefix says "Request failed after it was sent and was not re-sent: {0}", and the payload is the already-rendered `LlmError` text, which also says "was not re-sent". The message reads the phrase twice.

**Fix:** Move the counting server to one `paladin-test-support`-style dev crate if one exists, or leave a comment in each copy pointing at the others. Shorten the `#[error]` prefix to "Request failed after it was sent: {0}".

---

_Reviewed: 2026-12-12_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
