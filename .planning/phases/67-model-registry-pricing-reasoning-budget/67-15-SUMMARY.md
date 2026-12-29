---
phase: 67-model-registry-pricing-reasoning-budget
plan: 15
subsystem: llm
tags: [empty-completion, reasoning-tokens, max_tokens, conformance, response-guards]

requires:
  - phase: 67-model-registry-pricing-reasoning-budget
    provides: "BudgetLog::apply, RequestNotes max_tokens fields, conformance hook on all eleven fixtures (67-01, 67-12, 67-13)"
provides:
  - "Crate-private CompletionFacts; the finish_reason=length EmptyCompletion detail names effort, reasoning_tokens and the cap"
  - "RequestNotes::output_cap (crate-private): the cap the request body carried"
  - "ConformanceFixture::adapter_with_reasoning_budget is a required method; the three budget cases fail, never skip, for a full-suite fixture"
affects: [67-16, 67-18]

tech-stack:
  added: []
  patterns:
    - "Request-side facts travel on RequestNotes (effort in force, cap sent); the vendor's reasoning count joins at classification time"

key-files:
  modified:
    - crates/paladin-llm/src/response_guards.rs
    - crates/paladin-llm/src/sampling.rs
    - crates/paladin-llm/src/openai/adapter.rs
    - crates/paladin-llm/src/openai/responses/mod.rs
    - crates/paladin-llm/src/openai/responses/request.rs
    - crates/paladin-llm/src/openai/responses/stream.rs
    - crates/paladin-llm/src/openai/vision.rs
    - crates/paladin-llm/src/deepseek/adapter.rs
    - crates/paladin-llm/src/anthropic/adapter.rs
    - crates/paladin-llm/src/gemini/adapter.rs
    - crates/paladin-llm/src/compat/engine.rs
    - crates/paladin-llm/src/kimi/adapter.rs
    - crates/paladin-llm/src/conformance.rs

key-decisions:
  - "The cap and effort come from RequestNotes (new output_cap field plus the existing reasoning_effective), set by each request builder, so buffered and streamed paths read one source and the Responses vision path states its own cap"
  - "CompletionFacts owns its effort label (String) so the streaming closures, which must be 'static, can hold it"
  - "classify_completion and StreamCompletion::finish take &CompletionFacts; the reasoning count is read from the usage each path already maps (held usage frame on streams)"
  - "Absent facts are worded by value, never by provider: no effort reads 'not set (vendor default)', no count 'not reported', no cap 'none sent'"

patterns-established:
  - "A required trait method with an explicit None in the one transport-only fixture beats a skipping default"

requirements-completed: [REASON-09]
requirements-contributed: [REASON-08]

duration: ~70min
completed: 2026-12-14
status: complete
---

# Phase 67 Plan 15: Report effort, reasoning tokens and the cap on an empty length completion Summary

**A `finish_reason=length` empty completion now reads `... budget (effort: high; reasoning_tokens: 4096; max_tokens: 1000); retry with a larger max_tokens` on every adapter and on both the buffered and the streamed path, and the reasoning-budget conformance hook is a required method with no skipping default.**

## Accomplishments

- `response_guards::CompletionFacts { effort, output_cap, reasoning_tokens }` is an argument of `classify_completion` and `StreamCompletion::finish`. Only the `Length` arm of `empty_payload` reads it; the existing sentence (still containing `max_tokens`) and the `; retry with a larger max_tokens` tail are kept, and the non-length detail is byte-identical (tested with exact string equality).
- All 12 production call sites pass real facts: OpenAI chat (buffered, stream), Responses (buffered `finish_with_summaries`, stream `Machine`), DeepSeek, Anthropic (`parse_response`, stream), Gemini (`parse_response`, `classify_stream_items`), compat engine (buffered, stream). `grep -c 'CompletionFacts::default()'` over the seven production adapter files prints 0 for each.
- The cap is the effective cap the builder sent (after any `raise`): each request builder now records it in the new crate-private `RequestNotes::output_cap`. The Responses vision path sets it to the caller's own `max_output_tokens`.
- `reasoning_tokens` is read from the usage each path already maps; it is `None`, and the detail says `not reported`, whenever the vendor sent none (keyed on the value, not the provider, so Z.ai's measured count is used when present).
- `ConformanceFixture::adapter_with_reasoning_budget` lost its default body. The compiler now demands twelve implementations: eleven adapter fixtures return `Some`; `TrivialFixture` returns `None` with a rustdoc line (no profile, sampling or budget seam; transport-only suite never calls it). The three budget cases replaced their `return` on `None` with a panic naming the fixture's provider.
- Tracer gate auto-approved by user instruction (orchestrator brief); the OpenAI chat tests (buffered and streamed) and `response_guards::` were green before expansion.

## Task Commits

1. **Task 1 (tracer): OpenAI chat** - `84a68b2` (feat)
2. **Task 2: remaining call sites, required hook** - `46e74ac` (feat)

## Example details (for the docs in plan 67-18)

All end `...; retry with a larger max_tokens` after `finish_reason=length with empty content (0 raw chars) — reasoning likely consumed the entire max_tokens budget`:

| Family | Parenthetical (as asserted in a test) |
|---|---|
| OpenAI chat (effort high) | `(effort: high; reasoning_tokens: 4096; max_tokens: 1000)` |
| OpenAI Responses | `(effort: not set (vendor default); reasoning_tokens: 64; max_tokens: 1000)` |
| DeepSeek | `(effort: not set (vendor default); reasoning_tokens: 900; max_tokens: 1000)` |
| Anthropic (effort high, thinking count 3, cap 4096) | `(effort: high; reasoning_tokens: 3; max_tokens: 4096)`, followed by the existing content-block census |
| Gemini | `(effort: high; reasoning_tokens: 1000; max_tokens: 1000)` |
| Compat engine (Kimi) | `(effort: not set (vendor default); reasoning_tokens: 1000; max_tokens: 1000)` |
| Vendor reported no count | `(effort: ...; reasoning_tokens: not reported; max_tokens: 1000)` |
| No cap sent | `max_tokens: none sent` |

(1000 is the cap a default prompt carries; it wins over an adapter's configured default.)

## Verification (real results)

- `cargo test -p paladin-llm --all-features --lib`: 1972 passed, 0 failed (1956 before the plan, per 67-13; +16: 6 in `response_guards`, 3 OpenAI chat, 2 Responses, 1 each DeepSeek, Gemini, Kimi, 2 Anthropic).
- `reasoning_budget_raise_sends_the_floor` prints ok for 11 fixtures; `ls tests/golden/reasoning_budget_raise/*.json | wc -l` prints 11.
- `rg ... 'fn adapter_with_reasoning_budget(...) -> Option<Arc<dyn LlmPort>>;'` prints 1 (declaration with no body); `rg -c 'fn adapter_with_reasoning_budget'` totals 13.
- `cargo test -p paladin-llm --all-features --doc`: 43 passed, 0 failed.
- `cargo clippy -p paladin-llm --all-features --all-targets -- -D warnings`: clean. `cargo clippy ... --no-default-features --lib` and `--features anthropic|gemini|deepseek|kimi`: clean. `cargo fmt --all --check`: clean.
- `make api-surface`: unchanged (4346 items). `scripts/check-semver.sh --package paladin-llm`: 222 checks, 0 failures.
- Not run: `make security`, workspace-wide `cargo test`, coverage gate (scoped crate only, per the brief).
- The plan's `cargo test ... --lib` was used as written (no `--all-targets` test run).

## Deviations from Plan

**1. [Rule 3 - structure] `RequestNotes::output_cap` added in `sampling.rs`** (not in `files_modified`). The plan said each site computes the cap; six builders and the vision path would each have needed a second channel. One crate-private field set where the body is built is read by both paths and costs no public surface. `sampling.rs` is crate-private; the new field is never emitted as metadata.

**2. [Rule 3 - structure] Files touched beyond `files_modified`:** `sampling.rs`, `openai/responses/request.rs`, `openai/vision.rs` (cap on the vision notes), `kimi/adapter.rs` (the compat-family test the plan asked for).

**3. `parse_response` signatures** on Anthropic and Gemini gained a `&RequestNotes` argument (crate-private); their existing unit tests pass `&RequestNotes::default()`.

**4. [Process] Two commits** (tracer on its own per the orchestrator brief).

## Deferred Issues (pre-existing, out of scope)

- `cargo clippy -p paladin-llm --no-default-features --features openai --lib -- -D warnings` fails with three dead-code errors in `reasoning_budget.rs` (`AppliedCap`, `AppliedCap::unchanged`, `BudgetLog::apply`), which only the other adapters call. Introduced by plan 67-12, not by this plan (file untouched here). The default and `--all-features` builds and the four other single-feature builds checked are clean. Suggested fix: a `cfg_attr(not(any(feature = ...)), allow(dead_code))` as `registry::budgets_by_model` carries.

## Known Stubs

None.

## Threat Flags

None. T-67-32 mitigated: the detail adds an effort label and three integers only (tests assert the exact string). T-67-33 mitigated: absent count reads `not reported`; tested on response_guards, OpenAI chat, Responses, DeepSeek, Anthropic, Gemini and Kimi.

## Register items (for plans 67-16 and 67-18)

- **Behaviour:** the `EmptyCompletion` detail for `finish_reason=length` gained a parenthetical (effort, reasoning_tokens, max_tokens). The existing sentence, the `max_tokens` wording and the retry advice are unchanged; code that matched the whole text of that detail should match on the prefix. The non-length detail is unchanged.
- **No public items added** (`make api-surface` and semver pass); `CompletionFacts`, `RequestNotes::output_cap` are crate-private. `ConformanceFixture` is test support behind the conformance module: `adapter_with_reasoning_budget` is now required, so an out-of-tree fixture must implement it.
- **Requirements:** REASON-09 completed by this plan; REASON-08 contribution: the hook can no longer be skipped by any fixture (already ticked).

## Self-Check: PASSED

- FOUND: 84a68b2, 46e74ac in `git log`
- FOUND: `CompletionFacts` in `crates/paladin-llm/src/response_guards.rs`; 11 files under `tests/golden/reasoning_budget_raise/`
