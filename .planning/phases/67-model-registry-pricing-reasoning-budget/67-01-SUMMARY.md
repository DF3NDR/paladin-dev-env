---
phase: 67-model-registry-pricing-reasoning-budget
plan: 01
subsystem: llm
tags: [reasoning-budget, max_tokens, openai-chat, conformance, model-override, serde]

requires:
  - phase: 66-openai-responses-wire
    provides: "ModelOverride with wire override, OpenAI chat request builder, Responses fixture"
provides:
  - "ReasoningBudgetPolicy and ReasoningBudget (operator policy and floor, no Paladin-chosen number)"
  - "llm.<provider>.models.<id>.reasoning_budget_policy / reasoning_budget_floor on ModelOverride"
  - "Pure judge, BudgetLog (warn deduplicated, raise every call) reused by later adapter plans"
  - "paladin.max_tokens_requested / paladin.max_tokens_effective response metadata keys"
  - "ConformanceFixture::adapter_with_reasoning_budget plus three policy cases (CASE_COUNT 28)"
affects: [67-05, 67-12, 67-13, 67-15, 67-16, 67-18]

tech-stack:
  added: []
  patterns:
    - "Operator-set floor with an inert default: no floor, no effect under any policy value"
    - "Conformance hook with a None default so unimplemented fixtures return early until plan 67-15"

key-files:
  created:
    - crates/paladin-llm/src/reasoning_budget.rs
    - crates/paladin-llm/tests/golden/reasoning_budget_raise/openai.json
  modified:
    - crates/paladin-llm/src/lib.rs
    - crates/paladin-llm/src/registry/mod.rs
    - crates/paladin-llm/src/sampling.rs
    - crates/paladin-llm/src/openai/adapter.rs
    - crates/paladin-llm/src/conformance.rs
    - crates/paladin-llm/src/anthropic/adapter.rs
    - crates/paladin-llm/src/compat/engine.rs
    - crates/paladin-llm/src/deepseek/adapter.rs
    - crates/paladin-llm/src/gemini/adapter.rs
    - crates/paladin-llm/src/openai/responses/request.rs

key-decisions:
  - "Unset policy resolves to warn (FA-67-01): changes no request bytes, keeps the D-01 default"
  - "Refusals reuse LlmError::UnsupportedParameter (param max_tokens); no paladin-ports change"
  - "raise logs on every raised call (never deduplicated); warn is deduplicated per (model, cap) per adapter, bounded at 256"
  - "D-04 has no trigger: Treasurer admission never reads the per-call cap, so no admission guard"
  - "OPENAI_DEFAULT_MAX_TOKENS stays 4096 (D-06)"

patterns-established:
  - "Judge before sampling::check_max_tokens: the policy sees the requested cap, then the profile maximum bounds the effective cap"
  - "Raise goldens live under tests/golden/reasoning_budget_raise/<golden_name>.json, blessed with UPDATE_REASONING_BUDGET_GOLDEN=1"

requirements-completed: [REASON-08]

duration: ~25min (Task 1 by the previous executor; Task 2 and this summary about 10 min)
completed: 2026-12-13
status: complete
---

# Phase 67 Plan 01: Operator reasoning-budget policy on the OpenAI chat wire Summary

**An operator writes `reasoning_budget_policy` and `reasoning_budget_floor` under `llm.openai.models.<id>`, and the OpenAI chat wire refuses, warns, raises or ignores before HTTP; with nothing set the body is byte-identical to before.**

## Performance

- **Completed:** 2026-12-13
- **Tasks:** 2 (tracer plus conformance hook)
- **Files modified:** 12 (2 created)

## Accomplishments

- `reasoning_budget.rs`: the policy enum (hand-written `Deserialize` naming the four valid spellings), `ReasoningBudget`, a settings resolver that also reports the YAML key that supplied the floor, the pure `judge`, and `BudgetLog`.
- `ModelOverride` gained the two fields; `validate` refuses a zero floor; `apply_to` ignores them (not profile fields).
- OpenAI chat builder judges the effective cap before `check_max_tokens`; `raise` lifts to the floor, logs every raised call and records both metadata keys; a floor above the profile maximum is refused before HTTP naming the floor, the maximum and the key.
- Conformance: `ConformanceFixture::adapter_with_reasoning_budget`, three cases, `CASE_COUNT` 25 to 28, and the OpenAI chat raise golden (differs from a 64-cap body only in `max_completion_tokens`, which is 256).

## Task Commits

1. **Task 1 (tracer): per-model policy and floor to the chat wire** - `82713d0` (feat)
2. **Task 2: conformance hook, three policy cases, raise golden** - `69aaef5` (test)

## Verification (real results)

- `cargo test -p paladin-llm --all-features --lib reasoning_budget::` 10 passed; `registry::` 101 passed; `sampling::` 21 passed; `openai::adapter` 166 passed; `conformance` 324 passed; doc tests `reasoning_budget` 2 passed.
- The three new cases report `ok` for the OpenAI chat fixture (`openai::adapter::tests::conformance_suite::reasoning_budget_*`). The other eleven fixtures, including the Responses one, pass them vacuously by returning early (default `None`) until plan 67-15.
- `git diff --quiet HEAD -- crates/paladin-llm/tests/golden/reasoning_unset/` clean; `OPENAI_DEFAULT_MAX_TOKENS` grep prints 1; no `paladin-ports` diff.
- `cargo clippy -p paladin-llm --all-features --all-targets -- -D warnings` clean; `cargo fmt --all --check` clean.
- `make api-surface`: API surface unchanged (4331 items). `scripts/check-semver.sh --package paladin-llm`: 222 checks, 0 failures.
- Not run: `make security`, workspace-wide `cargo test`, coverage gate (outside this plan's verify command).

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] `..RequestNotes::default()` added to five struct literals outside files_modified**
- **Found during:** Task 1
- **Issue:** The two new `RequestNotes` fields stopped the existing literals in other adapters compiling.
- **Fix:** One `..RequestNotes::default()` line each in `anthropic/adapter.rs`, `compat/engine.rs`, `deepseek/adapter.rs`, `gemini/adapter.rs`, `openai/responses/request.rs`.
- **Commit:** 82713d0

### Process deviations

**2. Two commits instead of the plan's single combined commit.** Task 1 was a tracer, and the tracer feedback gate required it to be committed and verified before expansion, so the plan's Task 2 step 6 ("commit both tasks") became two commits (`82713d0`, `69aaef5`). Task 2's commit uses the `test(...)` type because it adds only test infrastructure and a golden.

**3. `registry/mod.rs` imports `ReasoningBudget` / `ReasoningBudgetPolicy` privately without re-export.** The public path is `paladin_llm::reasoning_budget::*` only; the registry does not add a second path.

**4. Doc updates beyond the plan:** the conformance module doc and the macro doc comment now describe 28 cases (eighteen behaviour cases).

## Auth gates

None.

## Known Stubs

None. The provider-level budget (`OpenAIConfig.reasoning_budget`) is deliberately not present: the chat builder passes `ReasoningBudget::default()` for the provider level until plan 67-05, as the plan states.

## Threat Flags

None. No new network endpoint, auth path or trust-boundary file access. Warn and raise text carries provider, model, integers and key names only (T-67-02).

## Register items (for plans 67-16 and 67-18: MIGRATION and CHANGELOGs)

- **New public items:** `paladin_llm::reasoning_budget::ReasoningBudgetPolicy { Ignore, Warn, Refuse, Raise }` (`#[non_exhaustive]`, `Default` = `Warn`, `Display`, serde snake_case), `paladin_llm::reasoning_budget::ReasoningBudget { policy, floor }` with `ReasoningBudget::new`, `ModelOverride.reasoning_budget_policy`, `ModelOverride.reasoning_budget_floor`, `sampling::MAX_TOKENS_REQUESTED_METADATA_KEY`, `sampling::MAX_TOKENS_EFFECTIVE_METADATA_KEY`.
- **New YAML keys:** `llm.<provider>.models.<id>.reasoning_budget_policy` (`ignore|warn|refuse|raise`, default `warn`), `llm.<provider>.models.<id>.reasoning_budget_floor` (integer at least 1). Only the OpenAI chat wire acts on them in this plan.
- **Default behaviour:** unset floor means nothing fires; unset policy means `warn`. No request bytes change for an operator who sets nothing.
- **New metadata keys:** `paladin.max_tokens_requested`, `paladin.max_tokens_effective`, present only on a raised call.
- **Test-only:** `ConformanceFixture::adapter_with_reasoning_budget` (default removed by plan 67-15), bless switch `UPDATE_REASONING_BUDGET_GOLDEN=1`.

## Self-Check: PASSED

- FOUND: crates/paladin-llm/src/reasoning_budget.rs
- FOUND: crates/paladin-llm/tests/golden/reasoning_budget_raise/openai.json
- FOUND commits: 82713d0, 69aaef5
