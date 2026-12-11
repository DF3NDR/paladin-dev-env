---
phase: 66-openai-responses-wire
reviewed: 2026-12-11T00:00:00Z
depth: standard
files_reviewed: 34
files_reviewed_list:
  - crates/paladin-llm/src/openai/responses/mod.rs
  - crates/paladin-llm/src/openai/responses/parse.rs
  - crates/paladin-llm/src/openai/responses/request.rs
  - crates/paladin-llm/src/openai/responses/stream.rs
  - crates/paladin-llm/src/openai/wire.rs
  - crates/paladin-llm/src/openai/http.rs
  - crates/paladin-llm/src/openai/adapter.rs
  - crates/paladin-llm/src/openai/vision.rs
  - crates/paladin-llm/src/openai/mod.rs
  - crates/paladin-llm/src/sse.rs
  - crates/paladin-llm/src/usage_reconcile.rs
  - crates/paladin-llm/src/pricing.rs
  - crates/paladin-llm/src/fallback.rs
  - crates/paladin-llm/src/conformance.rs
  - crates/paladin-llm/src/registry/mod.rs
  - crates/paladin-llm/src/registry/seeded.rs
  - crates/paladin-llm/src/config/bridge.rs
  - crates/paladin-llm/src/config/layers.rs
  - crates/paladin-llm/examples/live_vendor_smoke.rs
  - crates/paladin-ports/src/output/llm_port.rs
  - crates/paladin-battalion/src/llm_decision.rs
  - crates/paladin-battalion/src/llm_failure.rs
  - src/application/services/paladin/middleware/resilience.rs
  - src/application/services/paladin/paladin_builder.rs
  - src/application/services/treasurer/tests.rs
  - config.example.yml
  - tests/fixtures/config/config.example.full.yml
  - docs/src/user-guides/switching-providers.md
  - docs/src/user-guides/reasoning-effort.md
  - docs/src/getting-started/configuration.md
  - MIGRATION.md
  - CHANGELOG.md
  - crates/paladin-llm/CHANGELOG.md
  - crates/paladin-ports/CHANGELOG.md
findings:
  critical: 2
  warning: 6
  info: 4
  total: 12
status: issues_found
---

# Phase 66: Code Review Report

**Reviewed:** 2026-12-11
**Depth:** standard (phase-changed regions via `git diff 4fc79b0..HEAD`, plus cross-file tracing into callers the phase relies on)
**Files Reviewed:** 34
**Status:** issues_found

## Summary

The adapter-local design is sound. Pre-send versus post-send classification, the single `open()` send shared by buffered and streamed calls, the one status table, the stream state machine (one terminal item, no `Ok` after a failure event, usage recorded once), redact-before-truncate on every vendor-text path, `Policy::none()` on the one shared client, and the byte-identity goldens (pinned in commits that precede the adapter edits) all held up under tracing.

The two Critical findings are about the phase's headline guarantees failing **above** the adapter, where the unit tests do not reach:

- A pro call is still dropped and re-sent by the Paladin execution wrapper and by Aegis timeouts (CR-01).
- A pro call that succeeds is priced against the dated served-model id, so an operator who follows the docs and adds a row for `gpt-5.5-pro` gets `cost: None` and no ceiling decrement (CR-02).

Verification performed: `cargo test -p paladin-llm --lib --all-features` ran 1830 tests. 1829 passed and 1 failed, and the failure is a flaky timing test (WR-04). `cargo test -p paladin-ai --lib` ran 1465 tests, all passed, with zero connections reaching a logging HTTPS proxy.

## Specific items requested by the orchestrator

**A. Live vendor access during `cargo test --workspace`: not isolated, Phase 66 does not appear to have introduced it.**

- `paladin-llm --lib --all-features` (1830 tests) was run with `HTTPS_PROXY` pointed at a refused local port. Every test passed except the WR-04 flake. No test needed vendor connectivity to pass.
- `paladin-ai --lib` (1465 tests) was run with `HTTPS_PROXY` pointed at a local logging proxy and `--test-threads=1`. The proxy logged zero CONNECT attempts. The root lib is therefore not the source.
- The `--workspace --tests` run, which would cover the integration binaries, was aborted by disk exhaustion, so I could not finish isolating the rest. Doc tests were not run.
- Every Phase 66 test I read builds its adapter with `.base_url = server.url()` from mockito (`responses/mod.rs`, `request.rs`, `stream.rs`, `vision.rs`, `pricing.rs`, `cadence.rs`). The two exceptions that use the default OpenAI base URL only build a config or adapter and never send (`lib.rs:321`, `registry/mod.rs:4135`).
- Pre-existing candidates that do reach `https://api.openai.com/v1/models`:
  - `src/application/cli/commands/setup_check.rs:163` (`check_openai` calls `validate_openai_key` whenever `OPENAI_API_KEY` is set).
  - `src/application/cli/commands/onboarding.rs:315`.
  - The `#[ignore]`d `test_validate_openai_key_invalid` tests, which do not run by default.
- None of these touch Phase 66 files. Next step for whoever owns this: run `cargo test --workspace --tests` and then `--doc` separately against a logging proxy, one binary at a time.

**B. RESP-07 on the streamed path: confirmed gap (IN-01).**

## Critical Issues

### CR-01: A Responses-wire call is still dropped and re-sent above the adapter (Paladin wall-clock wrapper, Aegis `TimeoutPolicy`)

**File:** `src/application/services/paladin/paladin_execution_service.rs:1528` (reached through `paladin_builder.rs`; not in the changed set, but it is the production caller of the new wire). Also `crates/paladin-core/src/platform/container/aegis.rs:199-216` and `crates/paladin-core/src/platform/container/paladin_error.rs:180`.

**Issue:** The "never re-sent after it may have been sent" guarantee is enforced only for errors the adapter itself returns. Two caller-side mechanisms cancel an in-flight pro call without any `LlmError` and then classify the cancellation as `Transient`:

1. `execute_bounded` wraps the whole execution in `timeout(max_loops * 60 s)`. A Paladin with `max_loops` 1 to 3 gets 60 to 180 s. The phase docs say pro calls take minutes (7 to 19 min per the `wire.rs` rustdoc), and the adapter's own timeout is 1800 s. At 60 s × `max_loops` the future holding the request is dropped. The request has already been sent and OpenAI may keep running and billing it. The wrapper returns `PaladinError::Timeout`, which `PaladinError::transience()` classes `Transient` (`paladin_error.rs:180`). Any engine-level `RetryPolicy` or Aegis retry then admits it (`RetryPredicate::TransientOnly`) and sends the request again.
2. Aegis `TimeoutPolicy.run_timeout` and `idle_timeout` "fire as `NodeError { source: Timeout(kind), transience: Transient }` ... so a timed-out attempt is retried like any other transient failure" (`aegis.rs:199-206`). `idle_timeout` degrades to a wall clock for a buffered `generate`, which reports no progress. MIGRATION M-B-06 records that `CommanderBuilder`'s default is 300 s per attempt.

So the 1800 s adapter timeout is unreachable for default-configured Paladins, and the retry path the phase set out to close is open one layer up. The new test `a_post_send_failure_reaches_the_llm_once_through_the_retry_middleware` only covers the adapter returning `PostSendFailure`. It does not cover a cancelled in-flight call. `MIGRATION.md` and `switching-providers.md` state that "the Aegis retry policy ... leave it alone". That is true only for the typed error.

**Fix:**
- At minimum, document in `switching-providers.md` and in MIGRATION item 22 that `max_loops * 60 s` and Aegis `TimeoutPolicy` bound a pro call below the adapter's timeout and that a timeout-triggered retry re-sends it. Tell operators to set `max_loops` and Aegis timeouts above the pro timeout, and not to pair `TimeoutPolicy` with `RetryPolicy` for Responses-wire models.
- Better: make the cancelled-in-flight case non-retryable for Responses-wire calls.
  - Option 1: in `execute_bounded`, map a timeout that fires while an LLM call is in flight to a `Permanent` `LlmFailure`.
  - Option 2: have the Responses wire mark the request in flight with a drop guard, so the surrounding layer can tell "sent and dropped" from "never sent".
- Add a test: a mock whose response is slower than a 1 s `TimeoutPolicy`, under `RetryPolicy { max_attempts: 3 }`. Assert exactly one request.

### CR-02: A successful pro call is priced against the dated served-model id, so a price row for `gpt-5.5-pro` never matches and spend is never counted

**File:** `crates/paladin-llm/src/openai/responses/mod.rs:351` (`LlmResponse::new(request_id, served_model, ...)`), with `crates/paladin-llm/src/pricing.rs:253` and `crates/paladin-core/src/platform/container/cost.rs:468`.

**Issue:**
- The Responses body's `model` is a dated snapshot. The probe shows `served_model=gpt-5.5-pro-2026-04-23` on every row (`66-SEED-PROBE.md` P-01 to P-05), and the tracer fixture at `mod.rs:460` encodes the same. `finish_with_summaries` puts that served id in `LlmResponse.model`.
- `PricingLlmAdapter::generate` prices `response.model` through `PriceTable::row`, which is an exact, case-sensitive map lookup (`cost.rs:468`). The same applies to billed errors (`bill(err, &served_model, ...)` at `mod.rs:337`, priced against `bill.model`).
- The docs, `config.example.yml` and `treasurer/tests.rs` tell the operator to add a `treasurer.pricing` row keyed `gpt-5.5-pro`. Admission is keyed on the request id, so the run is admitted. The call then returns `cost: None` with a one-time warning. Nothing is settled against the ceiling, so a principal with an allowance ceiling can spend on pro models without limit.
- The phase's own tests hide this. `pro_adapter_over_a_completed_responses_body` in `pricing.rs` sets the mock's `model` to `PRO_MODEL`, the request id, which is not what the vendor returns. The streamed path prices the terminal chunk by the request model (`pricing.rs` `generate_stream`), so buffered and streamed calls of the same request are priced differently.

This is a latent behaviour for chat models too, but Phase 66 makes it consequential. The pro tier is the most expensive and the phase advertises "settle-once billing" and "refused unless priced".

**Fix:** Pick one rule and apply it on both paths.
- Price by the requested model when the served id has no row: look up `response.model`, then fall back to `request.model`.
- Or have the Responses wire return the requested id as the billed `BilledUsage.model` and keep the served id in metadata.

Add a test that serves `gpt-5.5-pro-2026-04-23` with a table keyed `gpt-5.5-pro`, for both `generate` and `generate_stream`, and for a billed `PostSendFailure`. Assert a non-`None` cost.

## Warnings

### WR-01: Builder and serialization errors are reported as "failed after it may have been sent ... may have been billed"

**File:** `crates/paladin-llm/src/openai/responses/mod.rs:50-61`

**Issue:** `classify_send_error` treats everything that is not `is_connect && !is_timeout` as a `PostSendFailure`. reqwest defers request-building failures to `send()`: an invalid `OpenAI-Organization` header value, or a `.json(body)` serialization error, surfaces as `Err` with `is_builder()` true. Nothing was sent, but the caller is told the call "may have been billed". The error is permanent either way, so this is a diagnostic and ledger correctness bug, not a re-send bug. Operators will chase a phantom charge.

**Fix:**
```rust
if err.is_builder() {
    return LlmError::InvalidPrompt(format!("the request could not be built: {err}"));
}
```
Place it before the connect check. Add a test with an organisation value containing `\n`.

### WR-02: A buffered `completed` body with no `usage` reports a fabricated zero usage with no flag, and pricing turns it into a zero cost

**File:** `crates/paladin-llm/src/openai/responses/mod.rs:339-342`

**Issue:** `usage.unwrap_or_default()` maps an absent `usage` to all-zero `TokenUsage`. `PriceTable::price` treats "a present row always prices, even a zero-token call" (`cost.rs:483`), so a billed call is recorded as `Cost(0)`. The streamed path does the opposite and ends with a usage-less terminal item (`stream.rs:318-320`). The code comment calls this an "open item", and `PostSendFailure`'s own contract promises "no zero bill is fabricated". A buffered 2xx with no usage under-meters silently.

**Fix:** Return `Usage: None`-equivalent semantics on `Ok`, or set `USAGE_UNRECONCILED_METADATA_KEY` with a `usage:absent` finding and leave cost `None`. Add a test mirroring the streamed one.

### WR-03: Responses-wire outages never trip the circuit breaker

**File:** `src/infrastructure/resilience/circuit_breaker.rs:246` (consequence of `llm_port.rs` `PostSendFailure => Permanent`)

**Issue:** The breaker counts only `Transience::Transient` failures. Every 408/5xx, timeout, cut body and `failed` status on the Responses wire is `Permanent`, so a vendor outage never opens the breaker. The next call goes straight to the vendor, and the fallback chain does not hop either (deliberate per D-03). The decision is documented for retry and fallback, but not for the breaker, and 502/503/504 from a front proxy are very rarely billed.

**Fix:** Document the breaker consequence in M-B-68. Better, give the breaker a way to count "failed after send" without retrying, for example a `LlmError::is_vendor_failure()` helper.

### WR-04: Flaky timing tests: `a_post_send_timeout_is_not_re_sent` (and the streamed stall twin) fail intermittently

**File:** `crates/paladin-llm/src/openai/responses/mod.rs:1400-1432`, `crates/paladin-llm/src/openai/responses/stream.rs:791-818`

**Issue:** Reproduced: `cargo test -p paladin-llm --lib --all-features` failed `a_post_send_timeout_is_not_re_sent` in the full-suite run and in one of three follow-up `-- openai::` runs. It passes in isolation. The panic is mockito's `mock.assert_async()` ("Expected 1 request(s)"). The mock closure blocks its server thread in `std::thread::sleep(3 s)`, the client gives up at 1 s, and the hit is recorded by mockito only after the handler returns. The assertion races it, and a loaded runner loses. The streamed stall test has the same shape. This is test reliability, not product code, but the tests guard the headline guarantee, and flaky guards get ignored.

**Fix:** Do not assert the hit count from the dropped-connection side. Count requests with a captured counter incremented at request arrival (`with_body_from_request`). Or use a raw `tokio::net::TcpListener` that accepts, counts, writes headers and never completes.

### WR-05: The checked SSE reader drops already-drained complete lines when a later line in the same read is too long

**File:** `crates/paladin-llm/src/sse.rs:95-111` (`push_checked`)

**Issue:** `push_checked` drains each complete line into `lines` as it goes, then returns `Err(LineTooLong)` for a later over-cap line in the same chunk. The `Err` discards `lines`, so complete, valid events from the same network read, possibly including a `response.completed` terminal or earlier `output_text.delta` fragments, are never processed. The doc says "never dropped silently", but this path drops them. The stream does end with a `PostSendFailure`, so the failure is loud, but the bill from a terminal event in the discarded prefix is lost.

**Fix:** Return the lines already read together with the error, for example `Err((lines, LineTooLong))`. Have `Machine::feed` process the prefix lines before failing. Add a test with `"data: {...completed...}\n" + 100 x 'x' + "\n"` under a small cap.

### WR-06: `VisionPort::analyze_image` on a Responses-wire model loses the typed "do not re-send" signal

**File:** `crates/paladin-llm/src/openai/vision.rs:488-503` (`vision_error_from`), `:663-690`

**Issue:** `VisionError` has no transience or bill field. A `PostSendFailure`, `Refusal` or `EmptyCompletion` collapses into `VisionError::ProviderError(String)`, indistinguishable from a retryable provider error. Callers that retry `ProviderError` (the Anthropic vision path treats 5xx as `ProviderError`, so retry loops on that variant are plausible) will re-send a possibly-billed pro image call. `generate_with_vision` keeps the typed error, so only the `VisionPort` surface is affected.

**Fix:** Add a `VisionError::PostSend(String)` (or a non-retryable flag), or document on `VisionPort::analyze_image` that `ProviderError` containing "was not re-sent" must not be retried. At minimum, add a unit test pinning the mapping.

## Info

### IN-01: RESP-07 (structured `response_format`) has no test on the streamed Responses path

**File:** `crates/paladin-llm/src/openai/responses/request.rs:425-560`, `stream.rs:539-1190`

**Issue:** Every test that asserts `text.format` goes over the buffered `generate(...)` helper (`a_json_schema_response_format_reaches_the_responses_wire_flat`, `a_json_object_...`, the downgrade and omit tests). The only structured request built with `stream = true` is `no_body_this_builder_produces_carries_a_forbidden_key`, which asserts only that forbidden keys are absent and that `store` and `stream` are set. It never asserts `text.format`. No stream test sends a `ResponseFormat`, and `live_vendor_smoke` has no streamed-structured row either. The streamed path shares `request::build`, so a regression is unlikely today, but the requirement is not pinned.

**Fix:** Add a `stream_mock` test that sends `ResponseFormat::JsonSchema` and `JsonObject` to `generate_stream`, captures the body, and asserts `text.format` and `stream: true`. Assert the streamed terminal item carries `paladin.response_format_adjusted` when downgraded.

### IN-02: No test pins that the Responses per-request timeout extends the client-wide timeout

**File:** `crates/paladin-llm/src/openai/responses/mod.rs:84-104`, `wire.rs:87-106`

**Issue:** The central D-01/D-02 claim is that a Responses call "does not inherit the 300 s". It works only because reqwest's per-request `.timeout()` overrides `Client::builder().timeout(config.timeout_seconds)`. All timeout tests set a shorter override. None runs a call longer than the adapter-wide timeout and shorter than the built-in 1800 s and asserts success. A reqwest behaviour change would silently reintroduce the cut-off.

**Fix:** Add a test with `config.timeout_seconds = 1`, no override, and a 2 s body. Assert `Ok`.

### IN-03: Default `max_tokens` of 1000 reaches the Responses wire and can end a billed pro call as `Length` or empty

**File:** `crates/paladin-llm/src/openai/responses/request.rs:229`, `crates/paladin-core/src/platform/container/prompt.rs:152`

**Issue:** `PromptParameters::default()` carries `max_tokens: Some(1000)`, so `LlmRequest::new` for a pro model sends `max_output_tokens: 1000`. OpenAI counts reasoning inside it, and the tracer fixture itself shows 832 reasoning tokens of 1035 for a trivial call. The docs disclose this and defer it to Phase 67, which is acceptable. The code has no runtime hint, though. An `EmptyCompletion` for `Length` says "retry with a larger max_tokens", which invites exactly the second invoice the phase avoids.

**Fix:** Optional. When `finish_reason == Length` and `max_tokens` came from the default (not explicitly set), add a note to the `EmptyCompletion` payload. Or `log::warn!` once per model when a Responses call goes out with the default cap.

### IN-04: The stale-looking `#[cfg_attr(not(feature = "vision"), allow(dead_code))]` on `send_buffered` and `finish` hides unused-code regressions

**File:** `crates/paladin-llm/src/openai/responses/mod.rs:168`, `:269`

**Issue:** `send_buffered` and `finish` are one-line wrappers kept alive only for the `vision` feature. The `allow(dead_code)` is conditional, so it is correct. This is noted only because the same wrapper-for-one-caller pattern appears twice, and `parse::outcome` is `#[cfg(test)]`-only for the same reason. Not a defect.

**Fix:** Optional: call `send_buffered_with_summary(..., None)` and `finish_with_summaries(..., false)` directly from `vision.rs` and delete the wrappers.

---

_Reviewed: 2026-12-11_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
