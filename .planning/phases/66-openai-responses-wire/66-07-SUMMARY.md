---
phase: 66-openai-responses-wire
plan: 07
subsystem: llm-adapter
tags: [openai, responses-wire, outcome-table, usage-reconcile, reasoning-summary, cache-write, resp-04, resp-08]
status: complete

requires:
  - phase: 66-openai-responses-wire
    provides: "plan 66-05 `openai/responses/{mod,parse}.rs` (`outcome`, `finish`, `send_buffered`); plan 66-03 `LlmError::PostSendFailure` and its bill; plan 66-06 `ResponsesReasoning.summary`"
provides:
  - "`parse::outcome_with_summaries`: one status table (completed, incomplete, failed, every other status) for every buffered Responses body"
  - "`incomplete` is `Ok` with `Length`, `ContentFilter` or `Error(\"incomplete: <reason>\")` when text exists; `failed` and every unfinished status are `PostSendFailure` carrying the bill when usage was reported"
  - "`UsageLog::record_with_unplaced` and the `cache_write:reported=<n>,placement=unmeasured` finding"
  - "`send_buffered_with_summary`, `finish_with_summaries` and the D-15 setting sentence on an opted-in `InvalidPrompt`"
affects: [66-08 wire errors and vision, 66-10 streaming, 66-11 conformance, 66-12 docs, 66-14 intake (items 7, 10, 13), 66-15 probe application]

tech-stack:
  added: []
  patterns:
    - "A neutral pre-probe reading: flag an unmeasured fact on the call (metadata plus one warn) instead of acting on it"
    - "Keep a shared signature, add a `_with_*` sibling that holds the logic, and let the old name delegate"

key-files:
  created: []
  modified:
    - crates/paladin-llm/src/openai/responses/parse.rs
    - crates/paladin-llm/src/openai/responses/mod.rs
    - crates/paladin-llm/src/usage_reconcile.rs

key-decisions:
  - "`incomplete` with reason `content_filter` and no text stays `Ok(ContentFilter)`: the shared `classify_completion` exempts a content-filter finish from the empty check (D-09), and this plan does not fork that rule for one wire. Every other `incomplete` with no text is `EmptyCompletion` with the bill."
  - "The reason of an `incomplete` body is vendor text, so an unrecognised one is redacted and bounded (`diagnostic_excerpt`) before it is embedded in `FinishReason::Error`"
  - "What the request body asked for is what the call opted into: `generate` reads the summary level from the built `ResponsesRequest`, not from configuration a second time"
  - "The D-15 sentence is appended only to `InvalidPrompt` on an opted-in call; no status, `error.param` or phrase is matched (FA-09)"

patterns-established:
  - "`record_with_unplaced(.., None)` is exactly `record`, so no other adapter's behaviour changes"

requirements-completed: []  # RESP-04 and RESP-08 advanced, neither complete: see "Requirements"

coverage:
  - id: D1
    description: "A buffered pro call whose response is `incomplete` with `max_output_tokens` and visible text is `Ok` with `FinishReason::Length`, the text and the usage mapped once; `content_filter` maps to `ContentFilter`; any other or missing reason maps to `Error(\"incomplete: <reason or unspecified>\")`, never `Stop`; an incomplete body with no text is `EmptyCompletion` carrying the mapped usage as its bill"
    requirement: RESP-04
    verification:
      - kind: unit
        ref: "openai::responses::tests: an_incomplete_pro_answer_with_text_is_ok_with_length, an_incomplete_answer_maps_each_reason_and_never_stops, an_incomplete_answer_with_no_text_is_an_empty_completion_with_the_bill; parse::tests::an_incomplete_body_maps_each_reason_to_a_finish ok (mockito `/responses` expect(1), max_retries 3)"
        status: pass
    human_judgment: false
  - id: D2
    description: "A `failed` response is `PostSendFailure` whose detail is the redacted, bounded vendor code and message, with the usage as its bill when reported and none (plus a sentence saying usage was not reported and the call may have been billed) when `usage` is null; the adapter's key never reaches the detail; `cancelled`, `queued`, `in_progress` and a missing status are `PostSendFailure`, never `Ok`"
    requirement: RESP-04
    verification:
      - kind: unit
        ref: "a_failed_response_carries_the_vendor_code_and_its_bill, a_failed_response_with_null_usage_has_no_bill_and_says_so, a_failed_detail_never_carries_the_api_key, a_status_that_is_not_finished_is_never_ok; parse::tests::a_failed_body_names_code_and_message_and_redacts_the_key_before_bounding ok"
        status: pass
    human_judgment: false
  - id: D3
    description: "A `refusal` content part is `Refusal` carrying the bill (the shared guard decides, refusal wins over text); every message's text is returned in wire order whatever its `phase`"
    requirement: RESP-04
    verification:
      - kind: unit
        ref: "a_refusal_part_is_a_refusal_carrying_the_bill, every_message_text_is_returned_whatever_its_phase (both mod.rs and parse.rs) ok"
        status: pass
    human_judgment: false
  - id: D4
    description: "Reasoning stays a sub-count and is never added; a disagreeing vendor total or reasoning above output sets `paladin.usage_unreconciled` and the mapped total is never repaired; a reported non-zero `cache_write_tokens` is neither placed nor folded and is flagged `cache_write:reported=<n>,placement=unmeasured` (zero or absent adds nothing); `record_with_unplaced(None)` equals `record` and warns once per (model, cache_write)"
    requirement: RESP-04
    verification:
      - kind: unit
        ref: "a_disagreeing_vendor_total_is_flagged_never_repaired, reasoning_beyond_output_is_flagged_and_never_added, a_reported_cache_write_count_is_flagged_not_placed, a_zero_or_absent_cache_write_count_adds_no_finding; usage_reconcile::tests: record_with_unplaced_none_is_exactly_record, an_unplaced_cache_write_is_appended_after_the_fixed_order_findings, an_unplaced_cache_write_warns_once_per_model ok"
        status: pass
    human_judgment: false
  - id: D5
    description: "With a summary opted in, the summary text of the `reasoning` items lands in `LlmResponse.reasoning` in wire order; with no opt-in `reasoning` is `None` and a serialized response has no `reasoning` key; summary text and `encrypted_content` never reach metadata"
    requirement: RESP-08
    verification:
      - kind: unit
        ref: "an_opted_in_summary_reaches_the_typed_reasoning_field_in_wire_order, without_an_opt_in_the_summary_text_is_dropped_and_the_response_is_unchanged; parse::tests::summaries_are_returned_only_when_opted_in ok"
        status: pass
    human_judgment: false
  - id: D6
    description: "A vendor 400 on an opted-in call keeps the shared `InvalidPrompt` variant, gains one fixed sentence naming `llm.openai.models.<id>.reasoning_summary`, and is sent exactly once under `max_retries: 3`; the same three 400 bodies (a `reasoning.summary` param, a verified-organisation phrase, an unrelated param) get identical treatment; without an opt-in the message equals the shared mapper's byte for byte; a 401 and a 429 on an opted-in call keep their own variants with no sentence"
    requirement: RESP-08
    verification:
      - kind: unit
        ref: "a_400_on_an_opted_in_call_keeps_its_variant_names_the_setting_and_is_sent_once, the_same_400s_without_an_opt_in_keep_todays_message_byte_for_byte, a_401_and_a_429_on_an_opted_in_call_keep_their_own_variants_without_the_sentence (mock expect(1)) ok"
        status: pass
    human_judgment: false

duration: 15min
completed: 2026-12-10
---

# Phase 66 Plan 07: Responses outcomes, usage reconciliation and summaries Summary

**Every buffered Responses status now settles once: a cut-off answer is `Ok(Length)` with its usage counted once, `failed` and unfinished statuses are `PostSendFailure` with the bill, an unmeasured cache-write count is flagged on the call instead of priced, and opted-in reasoning summaries reach `LlmResponse.reasoning`.**

## What was built

- **Outcome table** (`parse.rs`): `outcome_with_summaries` maps `completed` to `Stop`, `incomplete` to `Length` / `ContentFilter` / `Error("incomplete: <reason>")`, `failed` to a `PostSendFailure` whose detail is the redacted-then-bounded vendor `code: message`, and every other or missing status to a `PostSendFailure` naming the status. Each failure carries the mapped usage as its bill when the body reported one; a null `usage` gives no bill and a detail saying usage was not reported and the call may have been billed. `Outcome` gained `refusal` (every `refusal` content part) and `unplaced_cache_write`.
- **Usage** (`parse.rs`, `usage_reconcile.rs`): `map_usage` returns the reported `cache_write_tokens` as a third element and still sets no sub-count and never adds it to `input_tokens`. `UsageLog::record_with_unplaced` appends `cache_write:reported=<n>,placement=unmeasured` after the fixed-order findings (one warn per model, counts only). The rustdoc of `USAGE_UNRECONCILED_METADATA_KEY` lists the fourth finding; that is the only change to a public item, and `make api-surface` reports the surface unchanged.
- **Summaries and D-15** (`mod.rs`, `parse.rs`): summary text is returned only when the request body carried a summary level; `send_buffered_with_summary` appends one fixed sentence naming the `reasoning_summary` setting to an `InvalidPrompt` of an opted-in call, never re-sending.

## Signatures (for plans 66-08, 66-10, 66-14)

```rust
// crates/paladin-llm/src/openai/responses/parse.rs
pub(crate) fn outcome(body: ResponsesBody, requested_model: &str, api_key: &str)
    -> Result<Outcome, LlmError>;                       // delegates with summaries = false
pub(crate) fn outcome_with_summaries(body: ResponsesBody, requested_model: &str,
    api_key: &str, summaries: bool) -> Result<Outcome, LlmError>;
pub(crate) fn map_usage(usage: ResponsesUsage)
    -> (TokenUsage, Option<u32>, Option<u32>);          // mapped, vendor total, unplaced cache write
// Outcome { served_model, text, finish_reason, usage, vendor_total, reasoning,
//           refusal: Option<String>, unplaced_cache_write: Option<u32> }

// crates/paladin-llm/src/openai/responses/mod.rs
pub(crate) async fn send_buffered(adapter: &OpenAIAdapter, model: &str, body: &ResponsesRequest)
    -> Result<String, LlmError>;                        // unchanged; delegates with None
pub(crate) async fn send_buffered_with_summary(adapter: &OpenAIAdapter, model: &str,
    body: &ResponsesRequest, summary: Option<ReasoningSummary>) -> Result<String, LlmError>;
pub(crate) fn finish(adapter: &OpenAIAdapter, request_id: Uuid, model: &str, raw: &str,
    notes: RequestNotes) -> Result<LlmResponse, LlmError>;   // unchanged; delegates with false
pub(crate) fn finish_with_summaries(adapter: &OpenAIAdapter, request_id: Uuid, model: &str,
    raw: &str, notes: RequestNotes, summaries: bool) -> Result<LlmResponse, LlmError>;

// crates/paladin-llm/src/usage_reconcile.rs
pub(crate) fn UsageLog::record_with_unplaced(&self, provider: &str, model: &str,
    mapped: &TokenUsage, vendor_total: Option<u32>, unplaced_cache_write: Option<u32>)
    -> Option<String>;
```

Plan 66-10 should call `outcome_with_summaries` and `record_with_unplaced` for the stream's terminal event; the streaming terminal should also pass `Outcome.refusal` to the shared guard.

## Task commits

| Task | Commit | Subject |
| ---- | ------ | ------- |
| 1 (tracer) | `cef0b2e` | feat(66-07): settle an incomplete Responses answer once as a length finish |
| 2 | `1b07462` | feat(66-07): map every Responses status to one truthful outcome |
| 3 | `a8c895e` | feat(66-07): return opted-in reasoning summaries and name the setting on an opted-in refusal |

Tracer gate (autonomous form): the tracer's `<verify>` (`cargo test -p paladin-llm --lib openai::responses`) was re-run before Task 2 and passed; expansion proceeded.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] `finish_with_summaries` takes `request_id`**
- **Found during:** Task 3
- **Issue:** The plan writes `finish_with_summaries(adapter, model, raw, notes, summaries)`, but plan 66-05's real `finish` is `(adapter, request_id, model, raw, notes)` and the response needs the request id.
- **Fix:** `finish_with_summaries(adapter, request_id, model, raw, notes, summaries)`; `finish` keeps its real 66-05 signature and delegates with `false`.
- **Commit:** `a8c895e`

**2. [Rule 3 - Blocking] `#[allow(dead_code)]` on three kept signatures**
- **Found during:** Task 3 (`clippy -D warnings`)
- **Issue:** `send_buffered`, `finish` and `outcome` must keep their 66-05 signatures for plans 66-08 and 66-10, but `generate` now calls their `_with_*` siblings, so nothing in the crate calls them until those plans land.
- **Fix:** `#[allow(dead_code)]` with a comment naming the plan that consumes each. Remove it when plans 66-08 and 66-10 land.
- **Commit:** `a8c895e`

**3. [Rule 1 - Bug in an existing test] `a_non_completed_status_is_a_post_send_failure_carrying_its_bill_redacted`**
- **Issue:** Its status list included `incomplete`, which this plan deliberately makes `Ok`.
- **Fix:** `incomplete` replaced by `queued`; `incomplete` is covered by its own tests.
- **Commit:** `cef0b2e`

**4. Test ordering.** Task 1's red run and Task 3's D-15 and summary tests were seen failing before their implementation. In Task 2 the parse-side implementation was written before the Task 2 tests were first run, so those tests were never observed red. They assert exact values and pass for the right reasons, but this is a departure from strict red-green order.

Otherwise the plan was executed as written. One interpretation to flag: the plan says an `incomplete` body with no visible text is `EmptyCompletion`, and the shared guard exempts a `content_filter` finish from the empty check, so an `incomplete`/`content_filter` body with no text is `Ok(ContentFilter)` (see key-decisions). Every other empty `incomplete` is `EmptyCompletion` with the bill.

## Open items inherited from plans 66-05 and 66-06

| Item | Status |
| ---- | ------ |
| `incomplete` and `failed` both a `PostSendFailure` with the bill | **Closed.** `incomplete` is now a labelled `Ok` (or `EmptyCompletion`); `failed` and the unfinished statuses keep `PostSendFailure` with the bill. |
| `cache_write_tokens` parsed but placed nowhere | **Closed, in its neutral form (FA-08).** It is returned from `map_usage`, flagged as `cache_write:reported=<n>,placement=unmeasured` with one warn per model, and never placed. Where it really sits is still unmeasured; plans 66-14 item 13 and 66-15 apply the placement. |
| An absent `usage` on a `completed` (or `incomplete`) body maps to all-zero usage, unflagged | **Still open.** None of this plan's tasks, truths or artifacts covers it: the plan's null-usage handling is for `failed` (no bill, said so in the detail), and flagging an `Ok` with no usage needs a new finding in the public `paladin.usage_unreconciled` contract, which is an owner decision. Until then a billed call whose body omits `usage` reports all-zero usage on `Ok` with no flag. The comment in `finish_with_summaries` points here. Suggested owner: plan 66-14 intake. |
| Default `max_output_tokens` of 1000 can be exhausted by a reasoning-heavy pro call (plan 66-06, D-20) | **Still open**, not owned by this plan. Its consequence is now softer: such a call returns `Ok(Length)` with whatever text exists, or `EmptyCompletion` with the bill, rather than a failure. |

## Neutral pre-probe readings (for plan 66-14's intake notes)

- **FA-07 (RESEARCH A12, probe P-12):** every message's text is returned in wire order whatever its `phase`; nothing is filtered. Plan 66-14 item 10 puts the `final_answer` filter to the owner; 66-15 applies it only on that ruling.
- **FA-08 (RESEARCH A11, probe P-04):** a reported non-zero `cache_write_tokens` is flagged, never placed. Until the ruling, those tokens are priced at the prompt rate if they sit inside `input_tokens`, or not at all if they sit beside it, and either way the call says so. Plan 66-14 item 13 and 66-15 apply the placement.
- **FA-09 (RESEARCH S-02, probe P-09):** no status, `error.param` or message phrase classifies a refusal as a summary refusal. On an opted-in call every refusal keeps its shared variant, is sent once, and an `InvalidPrompt` names the setting to remove. Plan 66-14 item 7 and 66-15 add a precise `UnsupportedParameter { param: "reasoning.summary" }` mapping only on probe evidence and the owner's ruling.

## Requirements

RESP-04 and RESP-08 stay **Pending** in REQUIREMENTS.md.

- **RESP-04** ("usage is settled once on `completed`, `incomplete` and `failed`") is delivered for buffered calls. It is not complete because the streamed terminal event (plan 66-10) is not built, and the absent-usage item above is open.
- **RESP-08** (opt-in reasoning summaries): the request field (66-06) and the response field (this plan) are delivered, but no level is configurable from YAML until the probe fills `OPENAI_PROBED_SUMMARY_LEVELS` (plan 66-15), and streamed summaries are plan 66-10.

## Verification run

| Command | Result |
| ------- | ------ |
| `cargo test -p paladin-llm --lib openai::` | 207 passed, 0 failed |
| `cargo test -p paladin-llm --all-features --lib openai::` | 214 passed, 0 failed |
| `cargo test -p paladin-llm --all-features --lib usage_reconcile` | 11 passed, 0 failed (3 new, pre-existing unchanged) |
| `cargo test -p paladin-llm --all-features` (full crate) | lib 1744 passed, 0 failed; integration targets passed |
| `cargo test -p paladin-llm --all-features --doc` | 38 passed, 0 failed |
| chat golden pin (`--lib golden`; `git diff db54525 HEAD -- crates/paladin-llm/tests/golden`) | 1 passed over the 42 files; no golden file changed |
| `cargo clippy -p paladin-llm --all-features --all-targets -- -D warnings` | clean |
| `cargo fmt --all --check` | clean |
| `make api-surface` | API surface unchanged (4331 items) |
| `./scripts/check-semver.sh --package paladin-llm` | 222 checks pass, 0 failures |
| `cargo check --workspace` | builds |
| `grep -c 'placement=unmeasured' crates/paladin-llm/src/usage_reconcile.rs` | 5 |
| `grep -c 'pub(crate) async fn send_buffered('` and `'pub(crate) fn finish('` in `mod.rs` | 1 and 1 |

`make security` was not run: this plan adds no dependency. No live vendor call was made; every test uses a scripted mockito vendor.

## Credential-handling review (manual)

- `failed` detail: the vendor `code` and `message` are joined, then `diagnostic_excerpt` redacts the adapter's key and only then bounds; a 5000-character message with the key past the bound is tested. The unknown-status detail and the `incomplete` reason go through the same function.
- The D-15 sentence is fixed text plus the model id; it carries no vendor text.
- No log line was added that carries response content: the one new warn names provider, model, check and a token count. Summary text is only in `LlmResponse.reasoning`; `encrypted_content` is never read, and a test asserts neither appears in metadata or a serialized response without the opt-in.
- No new HTTP surface, no redirect-following change.

## Known Stubs

None.

## Threat Flags

None. The surface is the response body of the existing `/responses` call, covered by T-66-23 to T-66-26.

## Self-Check: PASSED

- Modified files exist: `crates/paladin-llm/src/openai/responses/parse.rs`, `crates/paladin-llm/src/openai/responses/mod.rs`, `crates/paladin-llm/src/usage_reconcile.rs`.
- Commits `cef0b2e`, `1b07462`, `a8c895e` are in `git log` on `claude/inspiring-rubin-pf3kvg`.
