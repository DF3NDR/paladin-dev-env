---
phase: 66-openai-responses-wire
plan: 23
subsystem: llm-closure
tags: [coverage-gate, phase-gates, credential-review, gap-closure, closure-record, resp-04, resp-09]
status: complete

requires:
  - phase: 66-openai-responses-wire
    provides: "plans 66-17 to 66-22 (the closure code, docs and owner rulings this plan re-gates)"
provides:
  - "COVERAGE.md passes the seal-time gate (api-coverage.verify-pre: passed true, block false) with every decision unchanged"
  - "Every local phase gate green on the final tree, including cargo test --workspace (no disk fallback used)"
  - "Manual credential-handling review of the five files the closure changed"
  - "The gap-to-plan map, D-23 finding map and operator-gated status the re-verifier reads"
affects: [phase 66 re-verification (requirement and phase status are set there, not here)]

tech-stack:
  added: []
  patterns:
    - "Capability cells state the post-probe ruling and cite it in the reason cell, within the validator's 80/200 character limits"

key-files:
  created: []
  modified:
    - .planning/phases/66-openai-responses-wire/COVERAGE.md

key-decisions:
  - "No decision in COVERAGE.md changed: the INTEGRATE/OPT-OUT column diff before and after is empty and the row count is 37 before and after"

requirements-completed: []

duration: two runs (Task 1 tracer in the prior run; Task 2 gates, review and record in this one, about 35 minutes of which the gate run was about 30)
completed: 2026-12-12
---

# Phase 66 Plan 23: Coverage gate and closure record Summary

**The API coverage matrix now passes the seal-time gate with no decision changed, every local phase gate (including the full `cargo test --workspace`, 8,265 passed, 0 failed) is green on the final tree, and this record maps every verification gap and review finding to the plan and test that closed it.**

## Performance

- **Tasks:** 2 of 2 (Task 1 tracer a2cd966; Task 2 produced this record, no code change)
- **Files created:** 0 (besides this SUMMARY); **modified:** 1 (`COVERAGE.md`)

## Accomplishments

- **Task 1 (tracer, a2cd966):** the capability cells of the response `usage` row (row 28, cites owner ruling 13 of 2026-12-10, P-04: cache-write tokens stay an unplaced, flagged count) and the message `phase` row (row 34, cites owner ruling 10 of 2026-12-10, P-12: every message's text is returned, no `final_answer` filter) were reworded to at most 80 characters, with the citation in the reason cell. Both stay `INTEGRATE`. The decision column diff before and after is empty and the table has 37 rows before and after. The tracer feedback gate was approved by the owner before this run resumed.
- **Task 2:** every gate of the plan's verify line was run on the final tree (HEAD `a2cd966`, clean working tree) with `CARGO_INCREMENTAL=0`, each as its own command with its own exit status; the manual credential review below was done by reading the closure's diff of the five named files.

## Gates

All run from `/home/user/paladin-dev-env` on HEAD `a2cd966`, branch `claude/inspiring-rubin-pf3kvg`, with `CARGO_INCREMENTAL=0`, as one sequential script that stops at the first failure (none stopped it). The disk precondition held (12G free at the start, at least 8G); no `No space left on device` occurred, the disk fallback of step 1b was not used and so no `GAP` row exists.

| Gate | Exit |
|------|------|
| `make security` | 0 (advisories ok, bans ok, licenses ok, sources ok) |
| `make check-gates` | 0 (0 credential key shapes in 5,343 files, allowlisted 9; config-rendering probe 0 log lines, 0 credential fields in derived-Debug types) |
| `make test-shell-guards` | 0 (88 assertions passed; `PASS (no mutation)`) |
| `make api-surface` | 0 (API surface unchanged) |
| `./scripts/check-semver.sh --package paladin-llm` | 0 (222 pass, 32 skip, 0 failures) |
| `./scripts/check-semver.sh --package paladin-ports` | 0 (220 pass, 34 skip, 0 failures) |
| `./scripts/check-semver.sh --package paladin-ai-core` | 0 (213 pass, 41 skip, 0 failures) |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | 0 |
| `cargo clippy -p paladin-llm --all-targets --no-default-features --features deepseek -- -D warnings` | 0 |
| `cargo fmt --all --check` | 0 |
| `cargo test -p paladin-llm --lib openai::responses -- --test-threads=16`, run 1 of 5 | 0 (127 passed, 0 failed) |
| same, run 2 of 5 | 0 (127 passed) |
| same, run 3 of 5 | 0 (127 passed) |
| same, run 4 of 5 | 0 (127 passed) |
| same, run 5 of 5 | 0 (127 passed) |
| `cargo test --workspace` | 0 (8,265 passed, 0 failed, 232 ignored, summed over every `test result` line) |
| `check api-coverage.verify-pre .planning/phases/66-openai-responses-wire --raw` | 0 (`passed: true`, `block: false`, the grep for `"passed": true` matched) |

Observations, none a gate result:

- The agent proxy refused three connections to `api.openai.com:443` (HTTP 403, network policy) during the run, the same observation as 66-16's `## Gates` (and 66-REVIEW's check that no test needs vendor connectivity); every test still passed.
- Disk: free space fell from 12G to 5.3G and `target/` grew from 42G to 47G across the run (`CARGO_INCREMENTAL=0` was set). The run finished without a disk error, but the next full run starts below the 8G precondition; the owner may want to free space before any re-verification run.
- Production code and the closure plans' files were not touched by this plan; nothing was weakened, skipped or allow-listed.
- Acceptance check `git diff --stat 1701eb7^ HEAD -- .planning/REQUIREMENTS.md .planning/ROADMAP.md`: REQUIREMENTS.md is untouched. ROADMAP.md differs by exactly six lines, the `[ ]` to `[x]` plan-checklist ticks of 66-17 to 66-22 written by each plan's `roadmap update-plan-progress` step; no requirement, phase or roadmap-entry completion was written (the acceptance wording `prints nothing` is read as "no completion mark", since the per-plan progress ticks are the executor protocol).

## Manual credential review

Per `.github/instructions/security.instructions.md`. Scope: the diff of each file from `1701eb7^` (the parent of plan 66-17's first commit) to HEAD, production code read in full, tests read for what they assert. No static taint tool covers first-party Rust (CodeQL is advisory-only), so this review is the primary control.

| File | What the closure changed | Redact before truncate | No key or URL in a message or log | No redirect on the credentialed client |
|------|--------------------------|------------------------|-----------------------------------|----------------------------------------|
| `crates/paladin-llm/src/openai/responses/mod.rs` | `classify_send_error` gains a builder class; `open_once` returns the `SendInFlight` guard and settles it on send error, non-408 4xx, and after the body read | The vendor-body paths (`diagnostic_excerpt`) are unchanged by the closure; no new place truncates a body, and the new texts embed no vendor body | The new "request could not be built, so it was not sent" text is built from `err.without_url()` (line 58) and `reqwest` renders a builder failure without header values; the test `a_request_that_could_not_be_built_is_invalid_prompt_not_possibly_billed` asserts the text carries no server URL, no `127.0.0.1` and no `sk-test-key`, and that nothing reaches the server. The "cut in flight" text is a fixed string (see `spend_scope.rs` note below) with the bound only. No log statement was added | Unchanged: the client is built once in `openai/adapter.rs` with `redirect::Policy::none()` (line 621), a 3xx is a refused redirect, covered by `openai_client_refuses_to_follow_a_redirect`; the Responses sends go through that client |
| `crates/paladin-llm/src/openai/responses/stream.rs` | Handles the lines read before an over-long line, then the cap failure; the guard moves into the stream state and settles at the first finish | No truncation added. The over-long-line failure text is `a stream line of {n} bytes passed the {cap} byte line cap ... may have been billed`: counts only, never line content, so a secret in a line cannot be sliced or echoed | Chunk errors are mapped with `reqwest::Error::without_url` (line 437, unchanged). No URL, key or log line added | Same shared client (`open_once`); no second client |
| `crates/paladin-llm/src/openai/vision.rs` | `vision_error_from` maps `LlmError::PostSendFailure` to the new `VisionError::PostSendFailure(rendered)` | `rendered` is the source error's own `Display` plus a bill suffix, and the source error "was redacted where it was built" (comment at line 487); nothing is truncated here | The bill suffix names token counts and the model id only; no URL, no key. The tests assert the bill text and the "was not re-sent" wording | Vision reaches the sender through `send_buffered` and so `open_once` and the same redirect-free client; no new client |
| `crates/paladin-llm/src/sse.rs` | `push_checked` returns `(lines, Option<LineTooLong>)` so lines read before an over-long line are not dropped | Not applicable: the reader holds bytes and reports a byte count only; `LineTooLong { bytes }` carries no content | No message or log is built here | Not applicable (no HTTP client) |
| `crates/paladin-llm/src/pricing.rs` | One private price-key rule (`undated_snapshot`, `priced_row_key`); a warn-once text that names the undated id to add | Not applicable: no vendor body is handled | The only new log lines are the two `log::warn!` texts naming the served model id and the undated id (operator-visible model ids, shape-checked as `-YYYY-MM-DD` by byte tests so a vendor-chosen id cannot smuggle content past the suffix rule); no key, no URL, no config type is Debug-formatted | Not applicable (no HTTP client) |

Also read because they carry the new "cut in flight" texts: `crates/paladin-ports/src/output/spend_scope.rs` `cut_in_flight_failure` (fixed text: `the attempt timed out after {bound:?} while a model request that may have been billed was in flight; the request was not re-sent`, `provider: None`, `status: None`; no URL, no key) and the `error!` in `paladin_execution_service.rs` (execution id and elapsed only, per 66-20). Verdict: no credential-handling finding. T-66-81 is mitigated by this review plus `make check-gates` (0 key shapes, 0 credential fields in derived-Debug types).

## Coverage

Pending CI. The workspace line figure is produced by the CI `coverage` job (`cargo llvm-cov --fail-under-lines`, floor 82 percent, ADR-0006); `cargo-llvm-cov` is not run in this plan's verify line and no figure is claimed here.

## Gap closure map

Source: `66-VERIFICATION.md` `gaps:` (three) and the seal-time coverage blocker (orchestrator finding 1).

| Gap | Closed by | Proving tests and records |
|-----|-----------|---------------------------|
| Gap 1 (`gaps[0]`, CR-02): the Treasurer charges a pro call exactly once; a dated served id never matched a row keyed by the requested id | **66-18** (price-key rule, `67cb55a`, `f5a84ad`, `bab5e64`), plus **66-21 Task 1** (`ac1b8af`) on the configuration path | 66-18: `a_priced_pro_call_is_costed_once` (serves `gpt-5.5-pro-2026-04-23` against a table keyed `gpt-5.5-pro`; failed on the old exact lookup, passes now), `a_streamed_pro_call_is_priced_like_the_buffered_one`, `a_billed_failed_body_naming_the_dated_id_is_priced_from_the_undated_row`, `a_billed_failed_event_naming_the_dated_id_is_priced_from_the_undated_row`, `a_mock_billed_failure_naming_the_dated_id_is_priced_once`, `prices_the_served_model_after_fallback_hop`, `the_price_key_rule_edge_table`. 66-21: `a_pricing_row_keyed_by_the_requested_pro_id_settles_a_dated_served_call` in `src/config/treasurer.rs` (real configuration loader, real adapter) |
| Gap 2 (`gaps[1]`, CR-01, D-21): a timed-out pro call is re-sent above the adapter (Aegis timeouts, the `max_loops * 60 s` wall clock) | **66-19** (legacy Aegis patterns, Conclave) and **66-20** (superstep engine, wall clock, docs); **66-17** adds the deterministic guards | The owner's one-request tests: 66-19 `no_resend_tests` (`PaladinExecutionService` over a real `OpenAIAdapter`, `gpt-5.5-pro`, 1 s bound, `max_attempts: 3`): 3 requests before, 1 after, `gpt-4o` control still 3; 66-20 `engine::no_resend_tests::an_engine_node_slower_than_its_aegis_bound_sends_a_responses_call_once` (and its `gpt-4o` control), `an_idle_bound_that_cuts_a_marked_send_is_permanent`, `paladin_execution_service::no_resend_tests::a_wall_clock_that_cuts_a_marked_send_is_a_permanent_llm_failure`; 66-19 `conclave_expert_cut_with_a_send_in_flight_is_not_retried`. Docs and MIGRATION M-B-68, M-B-72, M-B-73, item 22 corrected in 66-20. 66-17: `a_post_send_timeout_is_not_re_sent`, `a_timeout_before_the_response_head_is_not_re_sent`, the two streamed guards, counted at arrival, run five consecutive times in this plan's gates (127 passed each) |
| Gap 3 (`gaps[2]`, RESP-09, owner-gated): pro price rows | **66-21** (D-22) | Owner ruling `fail-closed`, 2026-12-12, recorded verbatim in 66-SEED-PROBE.md and as one `overrides:` entry in 66-VERIFICATION.md frontmatter (`accepted_by: owner`, `accepted_at: 2026-12-12T15:07:00Z`); see D-22 outcome below |
| Coverage matrix blocked the seal (orchestrator finding 1) | **this plan, Task 1** (`a2cd966`) | `check api-coverage.verify-pre`: `passed: true`, `block: false`; decision-column diff empty; 37 rows before and after; re-run as the last gate above |

D-22 outcome (from `66-21-SUMMARY.md`): option `fail-closed`, ruled by the owner on 2026-12-12, reply verbatim `fail-closed`. No price was supplied, fetched or estimated (D-07, D-08). Fail-closed behaviour in force: Treasurer admission refuses an unpriced pro id under a ceiling (`ModelUnpriced`), an adapter-direct call returns `cost: None`, and an operator's own row keyed by the requested id now settles buffered and streamed calls.

## D-23 findings

| Finding | Disposition | Plan and test |
|---------|-------------|---------------|
| WR-04 flaky timing tests | Fixed | 66-17: a counting local server replaces mockito's hit record in every no-re-send guard; five consecutive runs here, 127 passed each |
| WR-01 builder errors reported as possibly billed | Fixed | 66-17: `a_request_that_could_not_be_built_is_invalid_prompt_not_possibly_billed`, `a_refused_connection_is_still_a_network_error` |
| WR-05 SSE reader dropped lines before an over-long line | Fixed | 66-17: `push_checked` returns the lines with the error; `the_lines_read_before_an_over_long_line_come_back_with_the_error`, the terminal-before-over-long-line and deltas-before-over-long-line stream tests |
| IN-01 no test for structured output on the streamed path | Fixed | 66-17: streamed `JsonSchema`, `JsonObject` and downgraded-format tests |
| IN-02 nothing pins that the per-request timeout replaces the client-wide one | Fixed | 66-17: `the_per_request_timeout_replaces_the_client_wide_one` |
| WR-06 vision surface lost the typed do-not-re-send signal | Fixed, with the owner's choice | 66-22: owner chose `variant-non-exhaustive` on 2026-12-12 (reply verbatim `variant-non-exhaustive`): `VisionError::PostSendFailure(String)` and `#[non_exhaustive]` on `VisionError`, break registered (semver allowlist, MIGRATION 12.2 row); tests `a_responses_vision_post_send_failure_maps_to_one_request`, `a_billed_post_send_failure_keeps_its_bill_in_the_typed_vision_error`, `rate_limit_and_network_errors_keep_their_vision_classes`, `execute_with_vision_maps_a_vision_post_send_failure` |
| WR-02 buffered `completed` body with no `usage` | Not worked, as ruled: reversing it would reverse owner ruling 15 of 2026-12-10 (absent `usage` on a `completed` body stays unflagged), per `66-CONTEXT.md` D-23 | stays in `66-REVIEW.md` |
| WR-03 Responses outages never trip the circuit breaker | Not worked, as ruled (not selected, D-23) | stays in `66-REVIEW.md` |
| IN-03 default `max_tokens` of 1000 reaches the Responses wire | Not worked, as ruled (not selected, D-23) | stays in `66-REVIEW.md` |
| IN-04 stale-looking `cfg_attr(dead_code)` on `send_buffered` and `finish` | Not worked, as ruled (not selected, D-23) | stays in `66-REVIEW.md` |

## Operator-gated requirements

Status only; nothing is marked Complete here and no checkbox or traceability row was edited.

- **RESP-09** (pro-tier model rows and price rows seeded from a dated live probe; until then the pro ids fail closed on pricing): the dated probe and the three pro model rows exist (66-SEED-PROBE.md, 2026-12-10); no price row exists anywhere because the owner supplied none. The owner ruled `fail-closed` on 2026-12-12 (D-22, 66-21): fail-closed until an operator adds a row satisfies RESP-09, recorded as a VERIFICATION override. The requirement's checkbox in REQUIREMENTS.md is left for re-verification to set. The code path an operator's row takes is proved on the configuration path (66-21 Task 1).
- **RESP-08** (opt-in reasoning summaries): the configuration opt-in is closed per 66-16-SUMMARY.md, by owner ruling item 2 (2026-12-10). All three levels (`auto`, `concise`, `detailed`) load from `llm.openai.models.<id>.reasoning_summary` and reach the wire, buffered and streamed (plan 66-15, `a_yaml_summary_level_loads_and_reaches_the_wire`). The summary text itself stays a flagged assumption of the wire reading (not measured live). 66-16 recorded RESP-08 as already marked Complete by 66-15; this plan changes nothing about it.

## Task Commits

1. **Task 1 (tracer): the coverage matrix passes the seal-time gate, every decision unchanged** - `a2cd966` (docs)
2. **Task 2: every phase gate, manual review, closure record** - this SUMMARY (no code or planning file other than this record changed)

## Deviations from Plan

None - plan executed exactly as written.

## Auth gates

None.

## Known Stubs

None. No stub, skipped test or unrun `<verify>` was introduced; nothing was appended to `.planning/WINDOWS.md`.

## Threat Flags

None. No file with a new endpoint, auth path, file access or schema was created or modified by this plan. T-66-81 mitigated (manual review, `make check-gates`), T-66-82 mitigated (decision column diff empty, rulings cited by number and date), T-66-83 mitigated (`make security` exits 0 on the final tree).

## Self-Check: PASSED

- `.planning/phases/66-openai-responses-wire/COVERAGE.md` exists and carries the Task 1 change; commit `a2cd966` is in `git log`.
- `grep -cE '^## (Gates|Manual credential review|Coverage|Gap closure map|D-23 findings|Operator-gated requirements)$'` on this file prints 6; `grep -c 'GAP: not run (disk)'` prints 0 (correct: no fallback was used).
- Every gate row above has exit 0 in the gate log of this run.
