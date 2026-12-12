---
phase: 66-openai-responses-wire
verified: 2026-12-11T00:00:00Z
status: gaps_found
score: 8/11 must-haves verified
behavior_unverified: 0
overrides_applied: 0
re_verification: false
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
gaps:
  - truth: "The Treasurer charges a pro call exactly once (ROADMAP SC3, RESP-04): a successful buffered pro call is priced and settled against the ceiling"
    status: failed
    reason: >
      The Responses wire returns the vendor's dated served-model id in LlmResponse.model
      (parse.rs:322 prefers body.model; responses/mod.rs:351). The live probe shows the vendor always
      serves `gpt-5.5-pro-2026-04-23` for request id `gpt-5.5-pro` (66-SEED-PROBE.md P-01..P-05, 22 rows).
      PricingLlmAdapter::generate prices `response.model` through PriceTable::row, an exact
      case-sensitive map lookup (pricing.rs:~253, cost.rs:468). An operator who follows the docs and adds a
      `treasurer.pricing` row keyed `gpt-5.5-pro` is admitted (admission keys on the request id), but the
      buffered call returns `cost: None` and nothing is settled against the ceiling (the execution service
      records spend only from response.cost, paladin_execution_service.rs:2058-2063). Streamed calls price
      by the REQUEST model (pricing.rs generate_stream), so buffered and streamed calls of one request are
      priced differently. The phase's own tests hide it: pricing.rs
      `pro_adapter_over_a_completed_responses_body` sets the mock body `model` to the request id, which is
      not what the vendor returns.
    artifacts:
      - path: "crates/paladin-llm/src/pricing.rs"
        issue: "generate() prices response.model only (exact match), no fallback to request.model"
      - path: "crates/paladin-llm/src/openai/responses/mod.rs"
        issue: "line 351 and 337: served dated id placed in LlmResponse.model and in the bill model"
      - path: "crates/paladin-llm/src/pricing.rs"
        issue: "tests use PRO_MODEL as served model; no test serves the dated id against a row keyed by the request id"
    missing:
      - "One pricing rule applied on both paths: price served model, fall back to request.model when the served id has no row (or report the requested id as the billed model)"
      - "Test: serve gpt-5.5-pro-2026-04-23 against a table keyed gpt-5.5-pro, for generate, generate_stream and a billed PostSendFailure; assert cost is Some"
  - truth: "A timed-out pro call is never retried automatically (ROADMAP SC3, RESP-05, goal wording 'never silently retried'), end to end through the Paladin execution stack"
    status: partial
    reason: >
      Adapter scope is verified: timeout, 408/5xx, cut body and unparsable 2xx return
      LlmError::PostSendFailure (Permanent), and neither the adapter loop, the fallback chain nor the
      resilience middleware re-sends it. Above the adapter the guarantee does not hold. execute_bounded
      wraps the whole execution in `timeout(max_loops * 60 s)` (paladin_execution_service.rs:1521,1528),
      far below the adapter's 1800 s pro timeout, and drops the in-flight request without any LlmError.
      The result is PaladinError::Timeout, classed Transient (paladin_error.rs:180). Aegis TimeoutPolicy
      run/idle timeouts fire as Transient NodeError and are retried under RetryPolicy (aegis.rs:199-206);
      MIGRATION M-B-06/M-B-09 show CommanderBuilder defaults to 300 s per attempt and the Conclave retries
      a PaladinError::Timeout by default (2 retries). A pro call cancelled this way may still run and bill,
      and is then sent again. The docs (switching-providers.md "What an interrupted call guarantees",
      MIGRATION item 22) state the Aegis retry policy leaves a pro call alone, which is true only for the
      typed error. Classified partial rather than failed: every roadmap criterion is worded at the adapter
      surface and the adapter guarantee is real and tested; the end-to-end claim and the docs overreach.
    artifacts:
      - path: "src/application/services/paladin/paladin_execution_service.rs"
        issue: "line 1528 timeout(max_loops*60s) cancels an in-flight pro call and returns a Transient Timeout"
      - path: "crates/paladin-core/src/platform/container/aegis.rs"
        issue: "lines 199-216 timeouts are Transient and retried"
      - path: "docs/src/user-guides/switching-providers.md"
        issue: "states the Aegis retry policy leaves an interrupted pro call alone; does not warn that max_loops*60 s and TimeoutPolicy bound it below the adapter timeout"
    missing:
      - "At minimum: document that max_loops*60 s and Aegis TimeoutPolicy bound a pro call below the adapter timeout and that a timeout-triggered retry re-sends it (switching-providers.md, MIGRATION item 22)"
      - "Preferably: make a cancelled-in-flight Responses call non-retryable (map a timeout that fires while an LLM call is in flight to Permanent), with a test: response slower than a 1 s TimeoutPolicy under RetryPolicy{max_attempts:3} produces exactly one request"
      - "Owner decision: fix here, or accept as outside Phase 66's adapter-level scope and record an override or a follow-up phase"
  - truth: "Operator-gated (ROADMAP SC5, RESP-09): the pro-tier model rows AND price rows are seeded from a dated live probe; until then the pro ids fail closed on pricing"
    status: partial
    reason: >
      Owner-gated, not a code defect. The dated, owner-run probe under a 105-call ceiling is recorded
      (66-SEED-PROBE.md, 2026-12-10) and the three pro model rows (gpt-5.5-pro, gpt-5.4-pro, gpt-5.2-pro)
      are seeded from it (registry/seeded.rs:1552,1592,1632, auto effort per ruling 14). The owner supplied
      NO prices (D-08; ruling 3, "approve recommendations"), so no price row exists anywhere. The fail-closed
      half holds: Treasurer admission refuses an unpriced model under a ceiling
      (treasurer/derive.rs:127 ModelUnpriced; treasurer/tests.rs a_model_moved_onto_the_responses_wire_is_refused_the_same_way)
      and an adapter-direct call returns cost: None with a one-time warning. REQUIREMENTS.md correctly keeps
      RESP-09 Pending.
    artifacts:
      - path: ".planning/phases/66-openai-responses-wire/66-SEED-PROBE.md"
        issue: "## Prices table: none supplied on 2026-12-10 for all three ids"
    missing:
      - "Owner supplies dated, sourced prices for the pro ids (written as copy-paste rows, never compiled in), OR rules that fail-closed-until-the-operator-adds-a-row satisfies RESP-09 (then mark it Complete)"
      - "Close CR-02 first, or the first price row an operator adds will not settle buffered calls"
---

# Phase 66: OpenAI Responses Wire Verification Report

**Phase Goal:** A developer can call an OpenAI pro-tier model through the existing OpenAI adapter, with `generate` and `generate_stream`, over the Responses wire, charged exactly once and never silently retried, while every existing chat model's requests stay byte-identical.
**Verified:** 2026-12-11
**Status:** gaps_found
**Re-verification:** No, initial verification

The wire itself (selection, request shaping, buffered and streamed settle, the pre-send versus post-send split, byte-identity of chat) is real and well tested. The goal's two money guarantees ("charged exactly once", "never silently retried") hold inside the adapter but not end to end. Both gaps sit in layers the adapter's own tests do not reach, and a third item is owner-gated.

## Goal Achievement

### Observable Truths

| #  | Truth | Status | Evidence |
|----|-------|--------|----------|
| 1  | SC1: `generate` and `generate_stream` on a pro model go over `/responses` through `OpenAIAdapter` | VERIFIED | adapter.rs:1221-1222 and 1293-1296 dispatch on `wire_for`; `responses::generate` (responses/mod.rs) and `responses::stream::generate_stream`. `cargo test -p paladin-llm --lib --all-features -- openai:: pricing:: registry::` ran 411 tests, 0 failed (mockito `/responses` mocks) |
| 2  | SC1: a stream that ends without a terminal event is an error, not a truncated success | VERIFIED | stream.rs:161 "ended without a terminal event"; test `a_body_that_ends_without_a_terminal_event_is_a_post_send_failure` (stream.rs:632), cut-body, stall, malformed-frame and over-cap-line tests all return `PostSendFailure`; no `Ok` after a failure |
| 3  | SC2: wire chosen per model by operator override plus a built-in Responses-only list | VERIFIED | wire.rs:34 `RESPONSES_ONLY_MODELS` (four ids, each cited to a measured 404), `wire_for` override-first; invariant test `seeded_ids_are_chat_and_exactly_the_listed_ids_are_responses` |
| 4  | SC2: golden test shows every existing chat model's request unchanged byte for byte | VERIFIED | `tests/golden/openai_chat_requests/` (buffered and stream per seeded id, plus format variants) pinned in db54525 BEFORE the extraction refactor (4399053) and adapter edits; files never modified since (only the vision golden added, 5577594); compare-based, writes only under `UPDATE_OPENAI_CHAT_GOLDEN`; the `golden` module passed in the run above |
| 5  | SC2: `store:false` by default, never `previous_response_id` | VERIFIED | `ResponsesRequest.store` set `false` at request.rs:289; the type has no chaining, `background`, tools or stream-options field; forbidden-key test at request.rs:1051; vision body also pins `store:false`; concurrency test `two_concurrent_responses_calls_both_send_store_false` |
| 6  | SC2: calling a Responses-only model on the chat wire returns a typed error naming the fix | VERIFIED | http.rs:119,150-170 maps the two measured 404 phrases to `UnsupportedParameter` naming `llm.openai.models.<id>.wire: responses`; vision refuses a Responses-wire model before any request (vision.rs:512-522); forced `wire: chat` is honoured on the wire (D-17) |
| 7  | SC3: usage settles once on `completed`, `incomplete`, `failed`, reasoning not double counted | VERIFIED | parse.rs outcome/terminal mapping; `usage_log.record_with_unplaced` once per call; `a_priced_pro_call_is_costed_once` asserts 81 in / 1035 out, reasoning 832 not re-added; streamed `an_incomplete_terminal_is_a_length_finish_with_its_usage_once`, `a_failed_terminal_is_a_post_send_failure_carrying_its_bill_redacted` |
| 8  | SC3: the Treasurer charges a pro call exactly once | FAILED | CR-02, see gap 1: a buffered call priced against the dated served id never matches a row keyed by the request id, so `cost: None` and zero settlement. Streamed calls price by request model. Chat path has the same served-model rule (adapter.rs:1272 `response.model`), so this is latent behaviour made consequential here; it is not Phase 66-specific code but it defeats the Phase 66 criterion |
| 9  | SC3: own longer per-model timeout; a timed-out pro call is never retried automatically | PARTIAL | Adapter scope VERIFIED: wire.rs `responses_timeout` (override wins, else max(adapter-wide, 1800 s)); `open_once` sets per-request `.timeout`; only a provable pre-send connect failure is retried (responses/mod.rs:50-61); `PostSendFailure` is `Permanent` (llm_port.rs:1159) and fallback/battalion classification leave it alone. End to end: gap 2 (CR-01). The 1800 s default is an unmeasured, owner-kept placeholder (longest probe call 30.3 s), disclosed in code and docs |
| 10 | SC4: vision inputs, structured `response_format`, opt-in reasoning summaries; docs cover the wire, `store` default, timeout behaviour | VERIFIED | vision.rs:103-425 Responses `input_image` body; request.rs flat `text.format` (buffered tests); `reasoning.summary` plumbing and levels `auto/concise/detailed` (config/layers.rs:538-552, ruling 2); `docs/src/user-guides/switching-providers.md` (wire, store, timeout rule, interrupted-call guarantee) and `reasoning-effort.md`; `make check-doc-config` and drift tests reported passing. Minor: structured output on the STREAMED path has no test (IN-01), RESP-07 shares `request::build` so a regression is unlikely |
| 11 | SC5: dated live probe recorded; pro model rows AND price rows seeded; unpriced pro ids fail closed | PARTIAL | Gap 3, owner-gated. Probe and three model rows done; no price rows (owner supplied none); fail-closed refusal verified in code and tests |

**Score:** 8/11 truths verified (1 failed, 2 partial). Overrides: none.

### Deferred Items

None. Phase 67 covers unpriced-model reporting for graph nodes and the reasoning-budget policy, not served-model price matching or execution-layer timeouts, so neither gap is deferred.

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `crates/paladin-llm/src/openai/wire.rs` | selector, Responses-only list, timeout rule | VERIFIED | 282 lines, wired in adapter.rs:40,663,1221,1293 |
| `crates/paladin-llm/src/openai/http.rs` | shared plumbing, chat 404 naming | VERIFIED | 415 lines, used by both wires |
| `crates/paladin-llm/src/openai/responses/{mod,parse,request,stream}.rs` | the wire | VERIFIED | 1679/658/1148/1200 lines, substantive, tested |
| `crates/paladin-llm/src/registry/seeded.rs` pro rows | three pro profiles from the probe | VERIFIED | gpt_5_5_pro, gpt_5_4_pro, gpt_5_2_pro (1552-1665), `with_auto(true)` per ruling 14 |
| `crates/paladin-ports/src/output/llm_port.rs` `PostSendFailure` | Permanent, bill-carrying | VERIFIED | line 614, transience 1159, bill accessor 1047 |
| `crates/paladin-llm/tests/golden/openai_chat_requests/*` | chat request goldens | VERIFIED | see truth 4 |
| price rows for pro ids | owner-attested rows | MISSING (owner-gated) | none supplied; documented in 66-SEED-PROBE.md `## Prices` |

### Key Link Verification

| From | To | Via | Status | Details |
|------|----|-----|--------|---------|
| `OpenAIAdapter::generate` / `generate_stream` | `responses::generate` / `stream::generate_stream` | `wire_for` | WIRED | adapter.rs:1221, 1293 |
| `responses::generate` | `PricingLlmAdapter` | `LlmResponse.model` priced by exact match | PARTIAL | served dated id breaks the match (gap 1) |
| `PostSendFailure` | retry loop, fallback, Aegis retry, resilience middleware | `Transience::Permanent` | WIRED | typed error only; cancellation above the adapter bypasses it (gap 2) |
| `PricingLlmAdapter` / Treasurer | pro id admission | `ModelUnpriced` | WIRED | treasurer/derive.rs:127 |
| vision `analyze_image` | `/responses` | `wire_for` | WIRED | vision.rs:512-522; typed re-send signal collapses to `ProviderError` (WR-06) |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
|----------|---------------|--------|--------------------|--------|
| `LlmResponse.cost` on buffered pro call | `cost` | `PriceTable::row(response.model)` | Only if the row key equals the served dated id | HOLLOW (gap 1) |
| `LlmResponse.usage` | `usage` | parsed `usage` object | Yes | FLOWING (absent usage maps to zero, WR-02) |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Responses wire, golden, pricing, registry, seeded rows | `cargo test -p paladin-llm --lib --all-features -- openai:: pricing:: registry:: --test-threads=4` | 411 passed, 0 failed, 1419 filtered out | PASS |
| Served-model pricing mismatch | code reading only (parse.rs:322, pricing.rs generate, cost.rs:468); no test serves the dated id | not executed; disk at 95% and the mismatch follows from three exact-match lines | SKIP, confirmed by inspection |
| Full workspace suite | not re-run (orchestrator reports `make test` 5,869 passed, `cargo test --workspace` 8,200 passed, `make security` passes after commit 50f7289, clippy clean for all feature sets) | per orchestrator, not independently executed | NOT VERIFIED BY ME |

### Probe Execution

Step 7c: the phase's "probe" is the owner-run live vendor probe (`live_vendor_smoke --responses`), which needs a real key and was run by the owner on 2026-12-10; no repository `scripts/*/tests/probe-*.sh` is declared. Not re-executable here. Skipped.

### Requirements Coverage

All eleven IDs appear in plan frontmatter and in REQUIREMENTS.md (lines 103-113, traceability 259-269, Phase 66 row 313). No orphans.

| Requirement | Source Plans | Description | Status | Evidence |
|-------------|--------------|-------------|--------|----------|
| PROV-05 | 66-05 | pro-tier `generate` over Responses | SATISFIED | truth 1 |
| RESP-01 | 66-02, 04, 05 | wire per model, chat byte-identical | SATISFIED | truths 3, 4 |
| RESP-02 | 66-10, 11 | stream; no terminal event is an error | SATISFIED | truth 2 |
| RESP-03 | 66-05, 06, 08, 11 | `store:false`, no `previous_response_id` | SATISFIED | truth 5 |
| RESP-04 | 66-03, 07, 09, 10, 11 | usage settled once, reasoning not double counted, "Treasurer charges exactly once" | PARTIAL | usage mapping SATISFIED (truth 7); end-to-end charge FAILS for a priced buffered call (gap 1). REQUIREMENTS.md marks it Complete; that is optimistic until gap 1 closes |
| RESP-05 | 66-03, 04, 05, 11, 15 | longer per-model timeout, never retried after a timeout | PARTIAL | adapter SATISFIED; execution-layer timeouts re-send (gap 2). Marked Complete in REQUIREMENTS.md |
| RESP-06 | 66-08 | typed error naming the fix | SATISFIED | truth 6 |
| RESP-07 | 66-06, 08 | vision and structured `response_format` | SATISFIED | truth 10; streamed structured output untested (IN-01) |
| RESP-08 | 66-04, 06, 07, 10, 11, 15 | opt-in reasoning summaries | SATISFIED | truth 10 |
| RESP-09 | 66-01, 09, 12-16 | dated probe, model rows and price rows seeded | PARTIAL, owner-gated | gap 3; REQUIREMENTS.md correctly keeps it Pending |
| RESP-10 | 66-12, 16 | switching-providers and reasoning-effort docs | SATISFIED | truth 10; note the interrupted-call paragraph overclaims (gap 2) |

### Anti-Patterns Found

TBD/FIXME/XXX scan over `openai/responses/`, `wire.rs`, `http.rs`: none. Review findings re-checked against the code and confirmed:

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| `crates/paladin-llm/src/pricing.rs` | ~253 | price by `response.model` exact match | BLOCKER | gap 1 |
| `src/application/services/paladin/paladin_execution_service.rs` | 1528 | `timeout(max_loops*60s)` drops in-flight call, Transient | BLOCKER for the end-to-end claim, WARNING for adapter scope | gap 2 |
| `crates/paladin-llm/src/openai/responses/mod.rs` | 50-61 | builder/serialisation `send()` errors classed as `PostSendFailure` ("may have been billed") | WARNING | WR-01, diagnostic only |
| `crates/paladin-llm/src/openai/responses/mod.rs` | 339-342 | buffered `completed` with no usage becomes zero usage, priced to `Cost(0)` | WARNING | WR-02, the streamed path differs |
| `src/infrastructure/resilience/circuit_breaker.rs` | 246 | Responses-wire outages are `Permanent`, so the breaker never opens | WARNING | WR-03, undocumented consequence |
| `crates/paladin-llm/src/openai/responses/mod.rs` | 1400-1432 | `a_post_send_timeout_is_not_re_sent` flakes under load (mockito hit recorded after handler returns) | WARNING | WR-04, a guard test for the headline guarantee is unreliable; confirmed as known flake |
| `crates/paladin-llm/src/sse.rs` | 95-111 | `push_checked` drops already-drained lines when a later line is over cap | WARNING | WR-05, a terminal in the prefix is lost, though the stream still fails loudly |
| `crates/paladin-llm/src/openai/vision.rs` | 488-503 | `PostSendFailure` collapses to `VisionError::ProviderError` | WARNING | WR-06, `VisionPort` callers lose the do-not-resend signal |

### Human Verification Required

None required beyond the owner decisions below. The 1800 s default timeout and the 32 MiB line cap are owner-accepted, unmeasured placeholders (rulings 1 and 9), disclosed in code and docs; they are not blockers.

### Gaps Summary

**Gap 1, charged exactly once (BLOCKER for SC3).** Closeable in one small change plus tests, in `paladin-llm`: price by served model with a fall back to the request model, or return the requested id as the billed model on the Responses wire, on `generate`, `generate_stream` and billed errors. Today this is masked only because no pro price row exists. The first price row an operator adds (the step that closes RESP-09) would not settle any buffered call. Chat shares the served-model rule (adapter.rs:1272, pre-existing); fixing it in the decorator fixes both.

**Gap 2, never silently retried (partial, needs an owner decision).** The adapter guarantee is correct and tested. The claim does not survive the Paladin execution wrapper (`max_loops*60 s`) or an Aegis `TimeoutPolicy` plus `RetryPolicy`, and the Conclave retries `PaladinError::Timeout` by default. This could reasonably be ruled outside the phase's adapter-level scope, in which case the minimum is correcting the docs that currently say Aegis retry leaves a pro call alone, and recording an override or a follow-up. The roadmap goal wording ("never silently retried") is user-facing, so I did not write it off silently.

**Gap 3, price rows (owner-gated).** Not a code gap. Needs the owner to supply dated, sourced prices or rule that fail-closed satisfies RESP-09. Sequence it after gap 1.

Not blocking, but recommended in the same closure plan: WR-04 (make the no-re-send tests deterministic), WR-01, WR-02, WR-05, WR-06 and IN-01/IN-02 tests. Gates reported by the orchestrator (`make test`, `cargo test --workspace`, `make security` after 50f7289, clippy for all feature sets) were not independently re-run in full; my own run covered the paladin-llm targeted suite (411 passed).

---

_Verified: 2026-12-11_
_Verifier: Claude (gsd-verifier)_
