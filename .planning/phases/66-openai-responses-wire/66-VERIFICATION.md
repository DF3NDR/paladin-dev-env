---
phase: 66-openai-responses-wire
verified: 2026-12-12T17:30:00Z
status: passed
score: 11/11 must-haves verified
behavior_unverified: 0
overrides_applied: 1
overrides:
  - must_have: "Operator-gated (ROADMAP SC5, RESP-09): the pro-tier model rows AND price rows are seeded from a dated live probe; until then the pro ids fail closed on pricing"
    reason: >
      The owner ruled on 2026-12-12 (D-22, 66-SEED-PROBE.md "Owner rulings", `### Gap-closure ruling (D-22,
      2026-12-12)`), replying verbatim "fail-closed", that fail-closed until an operator adds a row satisfies
      RESP-09. Acceptable because no price ships with Paladin (D-07), figures come only from the owner with a
      source and a date and no agent supplies one (D-08), an unpriced pro id is refused at Treasurer admission
      under a ceiling (ModelUnpriced) and an adapter-direct call returns cost None, and plan 66-18 makes an
      operator's own row keyed by the requested id settle buffered and streamed calls (proved on the
      configuration path by plan 66-21 Task 1, commit ac1b8af). The same holds for every other provider.
    accepted_by: owner
    accepted_at: "2026-12-12T15:07:00Z"
re_verification:
  previous_status: gaps_found
  previous_score: 8/11
  gaps_closed:
    - "gaps[0] (CR-02): the Treasurer charges a pro call exactly once; a dated served id now prices from its undated row (66-18, plus 66-21 Task 1 on the configuration path)"
    - "gaps[1] (CR-01, D-21): a timed-out pro call is never re-sent above the adapter (66-19 legacy Aegis patterns and Conclave, 66-20 superstep engine and the max_loops*60 s wall clock, 66-17 deterministic guards)"
    - "gaps[2] (RESP-09 price rows): met by the owner's D-22 fail-closed override, applied below"
  gaps_remaining: []
  regressions: []
---

# Phase 66: OpenAI Responses Wire Verification Report (re-verification after gap closure)

**Phase Goal:** A developer can call an OpenAI pro-tier model through the existing OpenAI adapter, with `generate` and `generate_stream`, over the Responses wire, charged exactly once and never silently retried, while every existing chat model's requests stay byte-identical.
**Verified:** 2026-12-12 (HEAD `a73750f`, clean working tree)
**Status:** passed
**Re-verification:** Yes, after gap closure plans 66-17..66-23. The initial verification (2026-12-11) found 3 gaps (8/11).

All three prior gaps are closed against the code, not the SUMMARYs. I re-read the changed production regions (`pricing.rs`, `spend_scope.rs`, `responses/mod.rs`, `paladin_execution_service.rs`, `aegis_attempt.rs`, `superstep.rs`) and ran the targeted tests that pin each guarantee (below). The 66-REVIEW.md re-review (0 critical, 1 warning, 3 info) is consistent with what I found.

## Goal Achievement

### Observable Truths

| #  | Truth | Status | Evidence |
|----|-------|--------|----------|
| 1  | SC1: `generate` and `generate_stream` on a pro model go over `/responses` through `OpenAIAdapter`; a stream with no terminal event is an error | VERIFIED (regression check) | Unchanged dispatch (`git diff 3725285..HEAD` touches neither `adapter.rs` nor `http.rs`). `cargo test -p paladin-llm --lib openai::responses`: 127 passed, 0 failed, including the terminal-less-stream, cut-body, over-cap-line and prefix-before-over-long-line tests |
| 2  | SC2: wire chosen per model by operator override plus built-in Responses-only list | VERIFIED (regression check) | `wire.rs` untouched by the closure |
| 3  | SC2: golden test shows every chat model's request byte-identical | VERIFIED | `openai::adapter::tests::golden::chat_request_bytes_match_the_pre_phase_66_golden_files` passed in my run; golden dir has had one addition since `db54525` (the vision golden, +1 file) and no modification; `adapter.rs` and `http.rs` have an empty diff over the closure |
| 4  | SC2: `store:false` default, never `previous_response_id` | VERIFIED (regression check) | `two_concurrent_responses_calls_both_send_store_false` passed; request module not touched by the closure |
| 5  | SC2: Responses-only model on the chat wire returns a typed error naming the fix | VERIFIED (regression check) | `http.rs` untouched |
| 6  | SC3: usage settles once on `completed`/`incomplete`/`failed`, reasoning not double counted | VERIFIED | `a_priced_pro_call_is_costed_once` passes (re-run); closure only added the streamed/billed-error price-key paths |
| 7  | SC3 (prior gap 1, CR-02): the Treasurer charges a pro call exactly once | VERIFIED | `pricing.rs:252-282`: `undated_snapshot` (byte-exact `-YYYY-MM-DD`, non-empty base, `str::get` so non-ASCII cannot panic) and `priced_row_key` (exact row wins, else the undated row, else `None`); a single `price_or_warn` site is used by `generate`, `price_billed_error`, the stream terminal and both hop pricers. The served id, never the requested id, is the one priced, so a fallback hop is not mis-charged. Ran `cargo test -p paladin-llm --lib pricing::`: 27 passed, including `a_priced_pro_call_is_costed_once` (serves `gpt-5.5-pro-2026-04-23` against a row keyed `gpt-5.5-pro`), `a_streamed_pro_call_is_priced_like_the_buffered_one`, `the_price_key_rule_edge_table`, `prices_the_served_model_after_fallback_hop`. Operator path through the real config loader: `config::treasurer::tests::a_pricing_row_keyed_by_the_requested_pro_id_settles_a_dated_served_call` passed (`paladin-ai --lib`) |
| 8  | SC3: own longer per-model timeout | VERIFIED | `wire::responses_timeout` unchanged; `the_per_request_timeout_replaces_the_client_wide_one` passed (IN-02 closed) |
| 9  | SC3 (prior gap 2, CR-01): a timed-out pro call is never retried automatically, end to end | VERIFIED | One arming site: `responses/mod.rs:128` `mark_send_in_flight()` immediately before `send()` in `open_once`, shared by buffered, streamed and vision; settled on send error and non-408 4xx, kept armed through the body read for 2xx/408/5xx, so a dropped armed guard counts as cut. Readers each install their own `child_with_own_sends` scope outside the timed future and read `sends_cut_in_flight()` in the elapsed arm: `aegis_attempt.rs:215-224` (legacy Formation/Phalanx/Campaign and Conclave), `superstep.rs:750` (engine nodes; `EngineRun` budget excluded as it is never retried), `paladin_execution_service.rs:1536-1576` (`max_loops * 60 s` wall clock) and `:1635-1685` (vision wall clock); each returns the `Permanent` `cut_in_flight_failure`. Tests I ran: `paladin-ai --lib no_resend` 7 passed (`a_responses_call_slower_than_the_aegis_bound_is_sent_once` against a real `OpenAIAdapter` and a counting server, `a_chat_call_slower_than_the_aegis_bound_is_still_retried` control, `a_wall_clock_that_cuts_a_marked_send_is_a_permanent_llm_failure`, peer-isolation tests); `paladin-battalion --lib no_resend` 5 passed (engine one-request test and chat control, idle bound, run budget not reclassified); `aegis_attempt` 16 passed (marked-send vs unmarked retry contrast); `conclave_expert_cut_with_a_send_in_flight_is_not_retried` passed. Docs and MIGRATION M-B-68/72/73 now describe the guarantee with its bounds (switching-providers.md lines ~545-575). Residual, owner-ruled: FA-D21-3 crash/shutdown re-dispatch |
| 10 | SC4: vision inputs, structured `response_format`, opt-in reasoning summaries; docs cover wire, `store`, timeout | VERIFIED | Streamed structured-output tests added (IN-01 closed). Vision gap WR-06 closed: `VisionError::PostSendFailure(String)` plus `#[non_exhaustive]` (`vision.rs:189-255`), mapping covered by `a_responses_vision_post_send_failure_maps_to_one_request`, `a_billed_post_send_failure_keeps_its_bill_in_the_typed_vision_error`, `rate_limit_and_network_errors_keep_their_vision_classes` (3 passed with `--features vision`); `execute_with_vision` maps it to `LlmFailure`/`Permanent` (code read, `paladin_execution_service.rs:1664`). The break is registered in `.cargo/semver-checks-allowlist.toml` and MIGRATION 12.2, as the owner ruled |
| 11 | SC5 / RESP-09: dated probe recorded; pro model rows seeded; pro ids fail closed on pricing | PASSED (override) | Override: owner ruled `fail-closed` on 2026-12-12 (D-22), accepted by owner at 2026-12-12T15:07:00Z. Ruling recorded verbatim at 66-SEED-PROBE.md `### Gap-closure ruling (D-22, 2026-12-12)` (line 1005; reply on line 1019) and mirrored at line 923. Behaviour in force: Treasurer admission refuses an unpriced pro id under a ceiling (`ModelUnpriced`), adapter-direct call returns `cost: None` (`an_adapter_direct_pro_call_without_a_price_row_is_answered_with_no_cost` passed), and an operator's own row keyed by the requested id now settles buffered and streamed calls (gap 1 fix, so the override's precondition holds). Probe and the three pro model rows are unchanged |

**Score:** 11/11 truths verified (10 VERIFIED, 1 PASSED by override). 0 behavior-unverified: the cancellation/cleanup invariants (send armed, cut counted, retry refused) each have a passing behavioral test that drives a real `OpenAIAdapter` against a counting local server.

### Deferred Items

None.

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `crates/paladin-llm/src/pricing.rs` | one price-key rule on every path | VERIFIED | `undated_snapshot`, `priced_row_key`, single `price_or_warn` |
| `crates/paladin-ports/src/output/spend_scope.rs` | `SendInFlight`, `mark_send_in_flight`, `sends_cut_in_flight`, `child_with_own_sends`, `cut_in_flight_failure` | VERIFIED | counts-only record, parent-linked child scopes, lock-per-record chain walk (no nested locks) |
| `crates/paladin-llm/src/openai/responses/{mod,stream,test_server}.rs` | arming site, settle sites, builder-error class, counting server | VERIFIED | `open_once` is the only arming site |
| `crates/paladin-battalion/src/{aegis_attempt,engine/superstep,conclave_execution_service}.rs` | readers | VERIFIED | see truth 9 |
| `src/application/services/paladin/paladin_execution_service.rs` | wall-clock and vision readers | VERIFIED | lines 1536-1576, 1635-1685 |
| `crates/paladin-core/src/platform/container/vision.rs` | `VisionError::PostSendFailure`, `#[non_exhaustive]` | VERIFIED | lines 189-255 |
| `crates/paladin-llm/src/sse.rs` | lines before an over-long line returned with the error | VERIFIED | WR-05 closed, stream tests pass |
| `docs/src/user-guides/switching-providers.md`, `MIGRATION.md` (M-B-68/72/73) | corrected no-re-send wording | VERIFIED | matches the code; see IN-01 below for edges not yet named |
| Pro price rows | none | N/A by override | D-22 |

### Key Link Verification

| From | To | Via | Status | Details |
|------|----|-----|--------|---------|
| `OpenAIAdapter::generate`/`generate_stream` | `responses::*` | `wire_for` | WIRED | unchanged |
| `responses::open_once` | `ATTEMPT_SPEND` scope | `mark_send_in_flight` | WIRED | line 128 |
| Aegis / engine / wall-clock timers | `SpendScope::sends_cut_in_flight` | own `child_with_own_sends` scope | WIRED | five production timer sites, each tested |
| `PricingLlmAdapter` | `PriceTable` | `priced_row_key` | WIRED | all six `price_or_warn` call sites |
| `VisionError::PostSendFailure` | `execute_with_vision` | `LlmFailure`/`Permanent` | WIRED | |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
|----------|---------------|--------|--------------------|--------|
| `LlmResponse.cost` on a buffered pro call | `cost` | `priced_row_key(table, response.model)` | Yes when a row keyed by the requested or served id exists; `None` (fail closed) when none | FLOWING |

### Behavioral Spot-Checks

Targeted runs only (disk about 4.8 GB free; no full-workspace build or run). All run with `CARGO_INCREMENTAL=0`.

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Pricing rule, dated snapshot, stream, hop, billed error | `cargo test -p paladin-llm --lib pricing::` | 27 passed, 0 failed | PASS |
| Responses wire, no-re-send guards, SSE prefix, structured stream | `cargo test -p paladin-llm --lib openai::responses` | 127 passed, 0 failed | PASS |
| Chat request byte identity | `cargo test -p paladin-llm --lib byte` (includes `golden::chat_request_bytes_match_the_pre_phase_66_golden_files`) | 11 passed, 0 failed | PASS |
| Vision post-send mapping | `cargo test -p paladin-llm --lib --features vision -- a_responses_vision_post_send a_billed_post_send_failure_keeps rate_limit_and_network_errors_keep` | 3 passed | PASS |
| Engine node and idle bound over a pro call | `cargo test -p paladin-battalion --lib no_resend` | 5 passed | PASS |
| Legacy Aegis attempt retry vs marked send | `cargo test -p paladin-battalion --lib aegis_attempt` | 16 passed | PASS |
| Conclave expert cut | `cargo test -p paladin-battalion --lib conclave_expert_cut` | 1 passed | PASS |
| Wall clock and Aegis-over-real-adapter one-request tests | `cargo test -p paladin-ai --lib no_resend` | 7 passed | PASS |
| Operator price row through the real config loader | `cargo test -p paladin-ai --lib a_pricing_row_keyed_by_the_requested_pro_id` | 1 passed | PASS |
| Full workspace suite, make security, check-gates, semver x3, clippy x3, fmt, api-surface, api-coverage.verify-pre | not re-run by me | per 66-23-SUMMARY.md: all exit 0 on HEAD `a2cd966`, `cargo test --workspace` 8,265 passed / 0 failed; HEAD `a73750f` adds only 66-REVIEW.md | NOT INDEPENDENTLY RE-RUN (disk); targeted runs above agree |

### Probe Execution

The phase's probe is the owner-run live vendor probe (`live_vendor_smoke --responses`), recorded in 66-SEED-PROBE.md on 2026-12-10 and not re-executable here (needs a real key). No `scripts/*/tests/probe-*.sh` is declared. SKIPPED.

### Requirements Coverage

All eleven IDs appear in plan frontmatter and in REQUIREMENTS.md (lines 103-113, traceability 259-269, phase row 313). No orphans. The 66-17..66-23 plans declare RESP-02, 04, 05, 07, 09, 10 (subsets); no ID outside the eleven.

| Requirement | Source Plans | Status | Evidence |
|-------------|--------------|--------|----------|
| PROV-05 | 66-05 | SATISFIED | truth 1 |
| RESP-01 | 66-02, 04, 05 | SATISFIED | truths 2, 3 |
| RESP-02 | 66-10, 11, 17 | SATISFIED | truth 1 |
| RESP-03 | 66-05, 06, 08, 11 | SATISFIED | truth 4 |
| RESP-04 | 66-03, 07, 09, 10, 11, 17, 18, 23 | SATISFIED | truths 6, 7 (gap 1 closed) |
| RESP-05 | 66-03, 04, 05, 11, 15, 17, 19, 20, 22 | SATISFIED | truths 8, 9 (gap 2 closed) |
| RESP-06 | 66-08 | SATISFIED | truth 5 |
| RESP-07 | 66-06, 08, 17, 22 | SATISFIED | truth 10 |
| RESP-08 | 66-04, 06, 07, 10, 11, 15 | SATISFIED | truth 10 |
| RESP-09 | 66-01, 09, 12-16, 21, 23 | SATISFIED (override) | truth 11, owner D-22 ruling |
| RESP-10 | 66-12, 16, 18, 20, 21 | SATISFIED | docs and MIGRATION now match the code |

REQUIREMENTS.md still shows these as unchecked with traceability "Gaps Found" (RESP-09 "Pending"). I did not edit it; the orchestrator's `phase.complete` sets them.

### Anti-Patterns Found

TBD/FIXME/XXX scan over every `.rs` file changed since `3725285`: none. No stubs. Non-blocking findings from 66-REVIEW.md, re-checked against the code:

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| `crates/paladin-llm/src/openai/responses/mod.rs` | 59-65, 304 | a request-build failure is `InvalidPrompt`, so the "remove reasoning_summary" note can attach and vision reports `InvalidImage` | WARNING (WR-01 of the re-review) | wrong operator hint only; permanent, nothing sent, no re-send or billing risk. Fix: a configuration-class variant, or guard the D-15 note. Not a phase blocker |
| `docs/src/user-guides/switching-providers.md` | ~559-570 | "No retry layer re-sends it" omits three edges: a completed pro call whose attempt later fails Transient is re-executed by attempt retry; a `RetryPredicate::Custom` can retry a Permanent timeout; FA-D21-3 re-dispatch (owner-ruled out of scope) | INFO (IN-01) | docs precision; the guarantee is correctly scoped to a call cut in flight |
| `crates/paladin-ports/src/output/spend_scope.rs` | 142-168 | the cut count is monotone per scope, so an earlier unrelated drop can make a later timeout Permanent | INFO (IN-02) | conservative only (a retry is refused, never invented); no money risk |
| test servers (3 copies), `vision.rs:254` | n/a | duplicated test server; "was not re-sent" printed twice | INFO (IN-03) | maintainability |
| `responses/mod.rs` | ~394 | buffered `completed` with no usage becomes zero usage | INFO (prior WR-02) | owner ruling 15 of 2026-12-10, deliberately kept |
| `src/infrastructure/resilience/circuit_breaker.rs` | 246 | Responses outages and now cut calls are Permanent, so the breaker does not open | INFO (prior WR-03) | owner not-selected; the cut-call extension is documented in review only |

### Human Verification Required

None. The unmeasured 1800 s default pro timeout and the 32 MiB SSE line cap are owner-accepted placeholders disclosed in code and docs. Coverage percentage is produced by CI (`cargo llvm-cov`, 82% floor, ADR-0006) and is not claimed here.

### Gaps Summary

No gaps. Gap 1 (price a dated served snapshot) and gap 2 (never re-send a cut pro call above the adapter) are closed in code with behavioral tests that drive the real adapter against a counting server, including chat-wire controls that prove the change does not spill onto other models. Gap 3 (RESP-09 price rows) is satisfied by the owner's recorded D-22 `fail-closed` ruling, applied as an override. Recommended follow-ups, none blocking: the WR-01 hint misattribution, the three doc edges in IN-01, and the two owner-deferred debts (WR-03 breaker, FA-D21-3 re-dispatch).

---

_Verified: 2026-12-12T17:30:00Z_
_Verifier: Claude (gsd-verifier)_
