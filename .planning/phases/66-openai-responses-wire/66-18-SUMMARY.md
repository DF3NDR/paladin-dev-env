---
phase: 66-openai-responses-wire
plan: 18
subsystem: llm-pricing
tags: [pricing, treasurer, openai, responses-wire, dated-snapshot, cr-02, gap-closure, resp-04]
status: complete

requires:
  - phase: 66-openai-responses-wire
    provides: "plan 66-09 (pro-tier pricing proved, admission keyed on the requested id) and the Responses wire's served-model reporting"
provides:
  - "One price-key rule in the pricing decorator: the served id's own row, else (for a -YYYY-MM-DD snapshot) its undated row, else cost None"
  - "Tests on every path: buffered, streamed, billed failed body, billed response.failed event, mock bill, fallback hop, edge table"
  - "Operator docs, PriceTable rustdoc, MIGRATION 12.1 M-B-72 (+ upgrade item 26) and both CHANGELOGs state the rule"
affects: [66-21 (a row keyed by the requested pro id now settles buffered and streamed calls)]

tech-stack:
  added: []
  patterns:
    - "A price lookup falls back from a provider-dated snapshot to its undated id only after an exact miss, only on a shape-exact suffix, only to an operator-configured row"
    - "The decorator prices in exactly one place (price_or_warn); every path routes through it"

key-files:
  created: []
  modified:
    - crates/paladin-llm/src/pricing.rs
    - crates/paladin-core/src/platform/container/cost.rs
    - docs/src/getting-started/configuration.md
    - docs/src/user-guides/switching-providers.md
    - MIGRATION.md
    - CHANGELOG.md
    - crates/paladin-llm/CHANGELOG.md

key-decisions:
  - "Add-alongside, not promote: the price key stays the served model; the undated form is a second key consulted only after an exact miss. Keying on the requested id would price a fallback backup's usage at the requested model's rate"
  - "PriceTable::row/price stay exact and case-sensitive; the rule lives in the decorator, so it covers chat snapshots on every adapter"
  - "Accepted debt: a stream terminal chunk is priced against the request model (StreamingResponse carries no served id), so if an operator prices both the undated id and the snapshot at different rates a buffered call settles at the snapshot row and a streamed call at the requested id's row"

requirements-completed: [RESP-04, RESP-10]

duration: ~70 min (Task 1 in the prior run; Tasks 2 and 3 plus summary in this run)
completed: 2026-12-11
---

# Phase 66 Plan 18: Price a dated served snapshot from its undated row Summary

**The pricing decorator now prices a call whose served model is a provider-dated snapshot (`gpt-5.5-pro-2026-04-23`) from the operator's row for the id they requested (`gpt-5.5-pro`), on buffered, streamed, billed-failure and hopped-bill paths alike, and never from the requested model's row after a fallback hop.**

## Accomplishments

- **The rule** (`crates/paladin-llm/src/pricing.rs`): private `undated_snapshot(model)` (a trailing `-YYYY-MM-DD`, byte checks only, non-empty base) and `priced_row_key(table, model)` (exact row, else undated row if it exists, else `None`). `price_or_warn` is the only pricing site and goes through `priced_row_key`, so `generate`, `price_billed_error` (both wires), the stream terminal chunk, the hop pricer and `price_hopped_bills` share it. The warn-once key stays the served id and the warning names the undated id to add.
- **Before/after of `a_priced_pro_call_is_costed_once`:** the mock `/responses` body now serves `gpt-5.5-pro-2026-04-23` (the id the 2026-12-10 probe measured), with a table keyed `gpt-5.5-pro` only. On the old exact lookup it failed (`cost: None`, the CR-02 reproduction); on the new rule it passes with `cost == expected_pro_nanos(81, 1035)`, reasoning counted once, and `response.model` still the dated id.
- **Task 2 tests** (all under the Phase 66 block, real `OpenAIAdapter` over mockito where a wire is involved):
  - `a_streamed_pro_call_is_priced_like_the_buffered_one`: terminal `response.completed` naming the dated id; streamed cost equals the buffered cost for equal usage.
  - `a_billed_failed_body_naming_the_dated_id_is_priced_from_the_undated_row` and `a_billed_failed_event_naming_the_dated_id_is_priced_from_the_undated_row`: the bill keeps the served id and carries the row price; re-pricing leaves it unchanged.
  - `a_mock_billed_failure_naming_the_dated_id_is_priced_once`.
  - `prices_the_served_model_after_fallback_hop` gained the requested-model-priced / backup-unpriced case (`cost: None`) and the dated-backup-with-undated-row case (priced at the backup's rate).
  - `the_price_key_rule_edge_table`: exact dated row wins; `gpt-4o-mini` with only `gpt-4o`, `gpt-5.5-pro-preview`, `-20260423`, `-2026-4-23`, upper case, `-2026-04-23` and the empty id stay unpriced; non-ASCII ids do not panic.
- **Docs and registers (Task 3):** `PriceTable` rustdoc (doc comment only, doctest unchanged), `configuration.md` table row and key paragraph, `switching-providers.md` pricing paragraph, **MIGRATION 12.1 row M-B-72** plus upgrade item 26, and `[Unreleased]` `### Fixed` entries in both CHANGELOGs.
- **For plan 66-21:** gap 1 closed; a row keyed by the requested pro id settles buffered and streamed calls.

## Task Commits

1. **Task 1 (tracer): a buffered pro call answered with the dated id is priced from the undated row** - `67cb55a` (fix)
2. **Task 2: the rule on streams, billed failures and hops, with its edge table** - `f5a84ad` (test)
3. **Task 3: docs, PriceTable rustdoc, MIGRATION M-B-72, CHANGELOGs** - `bab5e64` (docs)

## Verification

- `cargo test -p paladin-llm --lib pricing::` 27 passed; `--all-features` 28 passed, 0 failed.
- `cargo clippy -p paladin-llm --all-targets --all-features -- -D warnings` clean; `cargo fmt --all --check` clean.
- Production code prices in exactly one place (`awk ... | grep -c '\.price('` prints 1).
- `cargo test -p paladin-ai-core --doc cost` 9 passed; `make check-doc-config` (162 blocks, 0 failed), `make check-changelogs`, `./scripts/check-migration-allowlist.sh` and `cargo test -p paladin-llm --all-features --lib registry::switching_page_tests` (15 passed) all green.
- `make api-surface`: unchanged (4331 items); no public item moved.
- The full workspace `cargo test` and `make security` were not run in this plan; the change is one private function in `paladin-llm` plus doc text.

## Deviations from Plan

### Auto-fixed Issues

None to production behaviour. Two notes on test shape:

- **Task 2 tests started green.** The plan expected no production change beyond Task 1, so the Task 2 tests pin existing behaviour from Task 1's change rather than failing first; the RED for the rule was Task 1's `a_priced_pro_call_is_costed_once`.
- **Fallback hop case:** folded into `prices_the_served_model_after_fallback_hop` as the plan asked, rather than a parallel test (an interim separate test was merged back).
- **Extra:** upgrade-list item 26 in MIGRATION.md (not in the plan's file-by-file text) so an operator reading the numbered list sees the ceiling review.

## Known Stubs

None.

## Threat Flags

None. No new endpoint, auth path or schema; T-66-62 (unsettled pro spend), T-66-63 (vendor-chosen id, shape-exact suffix only) and T-66-64 (hop mis-charge) are mitigated by the tests above.

## Issues Encountered

None.

## Self-Check: PASSED

- `crates/paladin-llm/src/pricing.rs` contains `fn undated_snapshot` (1) and `gpt-5.5-pro-2026-04-23`; MIGRATION.md has the M-B-72 row.
- Commits `67cb55a`, `f5a84ad`, `bab5e64` present in `git log`.
