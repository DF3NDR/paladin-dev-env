---
phase: 67-model-registry-pricing-reasoning-budget
plan: 13
subsystem: llm
tags: [reasoning-budget, max_tokens, compat-engine, kimi, qwen, zai, grok, ollama, openai-compatible, conformance]

requires:
  - phase: 67-model-registry-pricing-reasoning-budget
    provides: "pure judge, BudgetLog::apply, RequestNotes fields, conformance hook (67-01, 67-12); reasoning_budget on every preset config (67-05)"
provides:
  - "The reasoning-budget policy at the compat engine's check_max_tokens seam, for all six presets"
  - "CompatEngine::with_reasoning_budget (crate-private) and registry::budgets_by_model"
  - "adapter_with_reasoning_budget for the Kimi, Qwen, Z.ai, Grok, Ollama and OpenAI-compatible fixtures; six raise goldens"
affects: [67-15, 67-16, 67-18]

tech-stack:
  added: []
  patterns:
    - "Per-model budgets are read from config.model_overrides before the move into ModelRegistry::with_overrides, which keeps profile fields only"
    - "The engine owns one BudgetLog and calls BudgetLog::apply on the effective cap before sampling::check_max_tokens"

key-files:
  created:
    - crates/paladin-llm/tests/golden/reasoning_budget_raise/kimi.json
    - crates/paladin-llm/tests/golden/reasoning_budget_raise/qwen.json
    - crates/paladin-llm/tests/golden/reasoning_budget_raise/zai.json
    - crates/paladin-llm/tests/golden/reasoning_budget_raise/grok.json
    - crates/paladin-llm/tests/golden/reasoning_budget_raise/ollama.json
    - crates/paladin-llm/tests/golden/reasoning_budget_raise/openai-compatible.json
  modified:
    - crates/paladin-llm/src/compat/engine.rs
    - crates/paladin-llm/src/registry/mod.rs
    - crates/paladin-llm/src/kimi/adapter.rs
    - crates/paladin-llm/src/qwen/adapter.rs
    - crates/paladin-llm/src/zai/adapter.rs
    - crates/paladin-llm/src/grok/adapter.rs
    - crates/paladin-llm/src/ollama/adapter.rs
    - crates/paladin-llm/src/openai_compatible/adapter.rs

key-decisions:
  - "The engine judges the effective cap (request cap, else the preset's default cap, filtered by the preset's request_parameters.max_tokens), so a preset that does not carry max_tokens never fires and an absent cap never gains one"
  - "Reuse BudgetLog::apply from 67-12 instead of a second judge-and-act path"
  - "Per-model budgets are held in an engine map keyed by model id; overrides stating neither field are omitted"

patterns-established:
  - "One shared helper (registry::budgets_by_model) used by every compat preset constructor"

requirements-completed: []

duration: ~45min
completed: 2026-12-14
status: complete
---

# Phase 67 Plan 13: Reasoning-budget policy in the compat engine Summary

**The shared compat engine now applies the operator's refuse, warn, raise and ignore policy for Kimi, Qwen, Z.ai, Grok, Ollama and OpenAI-compatible, taking the provider-level value from each preset config and per-model values from `model_overrides`; with no floor set the request bytes are unchanged.**

## Accomplishments

- `CompatEngine` gained a crate-private `with_reasoning_budget(provider_level, per_model)` builder, an engine-owned `BudgetLog`, and a `BudgetLog::apply` call at the `check_max_tokens` seam. A raise stamps `paladin.max_tokens_requested` / `paladin.max_tokens_effective` through `RequestNotes`. Key names in refusals use the engine's provider name (for example `llm.kimi.models.kimi-k3.reasoning_budget_floor`).
- `registry::budgets_by_model` reads every override's budget before `model_overrides` moves into the registry (T-67-28). All six constructors call `.with_reasoning_budget(config.reasoning_budget, model_budgets)` next to `.with_default_reasoning(...)`.
- All six fixtures implement `adapter_with_reasoning_budget` (an override making the default model reasoning plus the policy and floor). Six raise goldens blessed with `UPDATE_REASONING_BUDGET_GOLDEN=1`; each differs from the matching `reasoning_unset` body only in `max_tokens` (256 against 1000). `reasoning_unset/` unchanged.
- Per-preset tests: Kimi (3: per-model refuse names the key and sends nothing, raise lifts the cap and adds none when absent, provider-level value applies and the per-model floor wins field by field); Qwen, Z.ai, Grok, Ollama and OpenAI-compatible (1 each: per-model refusal and raise survive the registry move).

## Task Commits

1. **Task 1 (tracer): Kimi through the compat engine** - `0dd9509` (feat)
2. **Task 2: Qwen, Z.ai, Grok, Ollama, OpenAI-compatible** - `306cfa4` (feat)

Tracer gate auto-approved by user instruction (orchestrator brief); the tracer's own tests, `kimi::` (105 passed) and `compat::` (98 passed), were green before expansion.

## Verification (real results)

- `cargo test -p paladin-llm --all-features --lib`: 1956 passed, 0 failed. Lib test count: 1948 before the plan (from 67-12), 1956 after (3 Kimi plus 5 per-preset tests).
- `cargo test -p paladin-llm --all-features --lib kimi::` 105 passed; the three `reasoning_budget_*` conformance cases print ok for Kimi.
- `reasoning_budget_raise_sends_the_floor` prints ok for 11 fixtures (chat, Responses, DeepSeek, Anthropic, Gemini plus these six); `ls reasoning_budget_raise` lists 11 files.
- `cargo test -p paladin-llm --all-features --doc`: 43 passed, 0 failed.
- `git diff --quiet HEAD -- crates/paladin-llm/tests/golden/reasoning_unset/` exits 0; `cargo fmt --all --check` clean.
- `cargo clippy -p paladin-llm --all-features --all-targets -- -D warnings` clean; `cargo clippy -p paladin-llm --no-default-features [--features kimi|qwen|zai|grok|ollama|openai-compatible] --lib -- -D warnings` clean for each.
- `make api-surface`: unchanged (4346 items).
- Not run: `make security`, workspace-wide `cargo test`, coverage gate, `scripts/check-semver.sh` (nothing public changed).

## Deviations from Plan

**1. [Rule 3 - Blocking/structure] `registry::budgets_by_model` helper added to `registry/mod.rs`** (not in `files_modified`). Six constructors need the same read-before-move step; one crate-private helper replaces six copies. It carries a `cfg_attr(allow(dead_code))` for builds without a compat preset feature. Commit 0dd9509.

**2. [Rule 1 - Bug] `..RequestNotes::default()` removed from the engine's `RequestNotes` literal.** With the two new fields every field is named, so clippy `needless_update` failed under `-D warnings`. Found when running the plan's clippy verify after Task 2; the fix is in commit 306cfa4. The Task 1 commit therefore does not pass `clippy -D warnings` by itself (it compiles and its tests pass).

**3. [Process] Two commits** (tracer committed on its own per the orchestrator brief) instead of the plan's single combined commit.

## Auth gates

None.

## Known Stubs

None. Plan 67-15 removes the `None` default from `ConformanceFixture::adapter_with_reasoning_budget`; after this plan all eleven fixtures implement it.

## Threat Flags

None. T-67-28 mitigated: budgets are read before the move into the registry and every preset has a per-model refusal and raise test. Refusal and log text carry provider, model, integers and key names only (shared `judge` text).

## Register items (for plans 67-16 and 67-18: MIGRATION and CHANGELOGs)

- **Behaviour:** `llm.<provider>.models.<id>.reasoning_budget_policy` / `reasoning_budget_floor` and the provider-level pair now take effect on Kimi, Qwen, Z.ai, Grok, Ollama and OpenAI-compatible. A preset whose `request_parameters.max_tokens` is false, or a request with no cap and no configured default cap, never fires. Request bytes are unchanged when no floor is set.
- **No new public items.** Crate-private: `CompatEngine::with_reasoning_budget`, `registry::budgets_by_model`.
- **Test-only:** six more fixtures implement `adapter_with_reasoning_budget`.
- **Requirements contribution (not ticked, shared):** REASON-08 (six compat presets; with 67-01 and 67-12 every adapter with a reasoning profile now applies the policy).

## Self-Check: PASSED

- FOUND: the six raise goldens under `crates/paladin-llm/tests/golden/reasoning_budget_raise/` (11 files with the earlier five)
- FOUND commits: 0dd9509, 306cfa4
