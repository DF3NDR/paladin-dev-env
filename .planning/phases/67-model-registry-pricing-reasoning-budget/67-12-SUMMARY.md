---
phase: 67-model-registry-pricing-reasoning-budget
plan: 12
subsystem: llm
tags: [reasoning-budget, max_tokens, responses-wire, deepseek, anthropic, gemini, conformance]

requires:
  - phase: 67-model-registry-pricing-reasoning-budget
    provides: "pure judge, BudgetLog, RequestNotes fields, conformance hook (67-01); reasoning_budget on every adapter config (67-05)"
provides:
  - "The reasoning-budget policy on the OpenAI Responses, DeepSeek, Anthropic and Gemini request builders"
  - "BudgetLog::apply: the one shared judge-and-act seam (crate-private)"
  - "adapter_with_reasoning_budget for the four fixtures; four raise goldens"
affects: [67-13, 67-15, 67-16, 67-18]

tech-stack:
  added: []
  patterns:
    - "Judge the effective cap before sampling::check_max_tokens; an absent cap never fires"
    - "BudgetLog::apply returns AppliedCap (cap plus the two metadata values) so each builder is a few lines"

key-files:
  created:
    - crates/paladin-llm/tests/golden/reasoning_budget_raise/openai-responses.json
    - crates/paladin-llm/tests/golden/reasoning_budget_raise/deepseek.json
    - crates/paladin-llm/tests/golden/reasoning_budget_raise/anthropic.json
    - crates/paladin-llm/tests/golden/reasoning_budget_raise/gemini.json
  modified:
    - crates/paladin-llm/src/openai/responses/request.rs
    - crates/paladin-llm/src/openai/adapter.rs
    - crates/paladin-llm/src/deepseek/adapter.rs
    - crates/paladin-llm/src/anthropic/adapter.rs
    - crates/paladin-llm/src/gemini/adapter.rs
    - crates/paladin-llm/src/reasoning_budget.rs

key-decisions:
  - "Responses wire: the minimum-16 check moved from the requested cap to the effective cap, after the judge, so a raise can rescue a cap of 10 and a raised cap is still held to 16"
  - "A shared BudgetLog::apply helper serves DeepSeek, Anthropic and Gemini; the Responses seam inlines the same logic beside its own minimum-16 rule"
  - "Anthropic: the budget-versus-cap rule (reasoning::admit) and check_max_tokens both see the effective cap"

patterns-established:
  - "Each adapter owns one BudgetLog field (warn deduplicated per instance)"

requirements-completed: []

duration: ~50min
completed: 2026-12-14
status: complete
---

# Phase 67 Plan 12: Reasoning-budget policy on the Responses, DeepSeek, Anthropic and Gemini wires Summary

**The same refuse, warn, raise and ignore policy now runs at the `check_max_tokens` seam of all four remaining direct wires; a Responses-wire request with no cap still sends none, and the unset goldens are untouched.**

## Accomplishments

- Responses builder (`openai/responses/request.rs`): judges the request's own cap (66 D-20: the 4096 chat default never reaches this wire), lifts it on `raise`, then runs the minimum-16 check and `check_max_tokens` on the effective cap. Stamps `paladin.max_tokens_requested` / `paladin.max_tokens_effective` on a raise.
- DeepSeek, Anthropic and Gemini builders: one `BudgetLog::apply` call each before `check_max_tokens`, per-model value over `config.reasoning_budget`. On Anthropic the cap is always present, so a floor can lift the prompt's default cap; `reasoning::admit` (budget versus cap) receives the effective cap. With no floor, `a_budget_that_leaves_no_output_room_is_refused_and_never_raises_max_tokens` still passes (ok).
- Fixtures: `adapter_with_reasoning_budget` implemented for `OpenAiResponsesFixture`, `DeepSeekFixture`, `AnthropicFixture`, `GeminiFixture`. Four raise goldens blessed with `UPDATE_REASONING_BUDGET_GOLDEN=1`; each differs from the matching `reasoning_unset` body only in the cap field (cap 256 in the raise body versus the unset body's 1000). `reasoning_unset/` unchanged (`git diff --quiet` clean after both commits).
- Per-adapter tests: Responses (7: absent cap under all four policies, raise, raise rescues cap 10, raised cap still held to 16, refuse naming max_tokens/model/64/256/floor key, warn and ignore unchanged, provider-level budget applies), DeepSeek (2), Anthropic (3), Gemini (2).

## Task Commits

1. **Task 1 (tracer): Responses wire** - `25c427d` (feat)
2. **Task 2: DeepSeek, Anthropic, Gemini** - `1966e91` (feat)

Tracer gate auto-approved by user instruction (orchestrator brief); the tracer's own tests and the full `openai::` suite (343 passed) were green before expansion.

## Verification (real results)

- `cargo test -p paladin-llm --all-features --lib openai::` 343 passed, 0 failed (after Task 1). The four `reasoning_budget_(refuse_sends_nothing|raise_sends_the_floor)` cases print `ok` for both the chat and Responses fixtures (4 lines).
- `cargo test -p paladin-llm --all-features --lib` (full) 1948 passed, 0 failed. Lib test count: 1933 before the plan (1940 after Task 1's 7 Responses builder tests, derived from the measured 1937 filtered plus 3 run), 1948 after Task 2 (1 helper unit test, 2 DeepSeek, 3 Anthropic, 2 Gemini). The three reasoning-budget conformance cases are now live (not vacuous) for the Responses, DeepSeek, Anthropic and Gemini fixtures.
- `cargo test -p paladin-llm --all-features --doc` 43 passed, 0 failed.
- `cargo clippy -p paladin-llm --all-features --all-targets -- -D warnings` clean; `cargo clippy -p paladin-llm --no-default-features --lib -- -D warnings` clean; `cargo fmt --all --check` clean.
- `make api-surface`: unchanged (4346 items).
- `grep -c '"max_output_tokens":256'` on the Responses raise golden prints 1; `ls reasoning_budget_raise | wc -l` prints 5.
- Not run: `make security`, workspace-wide `cargo test`, coverage gate, `scripts/check-semver.sh` (nothing public changed).

## Deviations from Plan

### Auto-fixed / added

**1. [Rule 3 - Blocking/structure] Shared helper `BudgetLog::apply` and `AppliedCap` added to `reasoning_budget.rs` (not in the plan's `files_modified`)**
- **Why:** three adapters needed identical judge, log and metadata plumbing; one crate-private helper with a unit test (`apply_returns_the_cap_per_policy_and_records_a_raise_only`) replaces three copies of about 30 lines. The Responses seam inlines the same steps because it also interleaves its own minimum-16 rule. **Commit:** 1966e91.

**2. [Rule 1 - Plan note corrected] Anthropic default cap**
- The planning note assumed a 4096 default; a default prompt actually carries `max_tokens` 1000 (the config default 4096 applies only when the prompt carries none). The Anthropic raise test reads the prompt's own cap rather than hard-coding either figure.

### Process deviations

**3. Two commits** (tracer committed on its own per the orchestrator brief), matching the plan's intent of one logical change but not its single commit.

## Auth gates

None.

## Known Stubs

None. Plan 67-15 still removes the `None` default from `ConformanceFixture::adapter_with_reasoning_budget` once the remaining fixtures (compat presets) implement it.

## Threat Flags

None. T-67-26 mitigated: `an_absent_cap_never_gains_one_under_any_policy` asserts no `max_output_tokens` under all four policies on the Responses wire. T-67-27: refusal and log text carry provider, model, integers and key names only (shared `judge` text).

## Register items (for plans 67-16 and 67-18: MIGRATION and CHANGELOGs)

- **Behaviour:** `llm.<provider>.models.<id>.reasoning_budget_policy` / `reasoning_budget_floor` and the provider-level pair now take effect on OpenAI Responses, DeepSeek, Anthropic and Gemini (previously OpenAI chat only). No public items added; request bytes unchanged when no floor is set.
- **Responses wire:** a raised cap is at least the floor; a request with no cap still sends no `max_output_tokens` under every policy; the 16-token minimum now judges the effective cap.
- **Test-only:** four more fixtures implement `adapter_with_reasoning_budget`.
- **Requirements contribution (not ticked, shared):** REASON-08 (four more wires).

## Self-Check: PASSED

- FOUND: the four raise goldens under `crates/paladin-llm/tests/golden/reasoning_budget_raise/` (5 files with `openai.json`)
- FOUND commits: 25c427d, 1966e91
