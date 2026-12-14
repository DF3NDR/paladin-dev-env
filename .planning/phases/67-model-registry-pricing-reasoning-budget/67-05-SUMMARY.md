---
phase: 67-model-registry-pricing-reasoning-budget
plan: 05
subsystem: llm
tags: [reasoning-budget, config, layered, bridge, adapter-config, load-validation]

requires:
  - phase: 67-model-registry-pricing-reasoning-budget
    provides: "ReasoningBudget / ReasoningBudgetPolicy, the judge and the OpenAI chat seam (plan 67-01)"
provides:
  - "llm.<provider>.reasoning_budget_policy and llm.<provider>.reasoning_budget_floor YAML keys for every provider"
  - "reasoning_budget: ReasoningBudget field and with_reasoning_budget builder on all ten adapter configs"
  - "Load-time refusals: zero floor (either level), per-model floor above the known max_output_tokens"
  - "OpenAI chat seam reads the provider-level budget (per-model value overrides field by field)"
affects: [67-12, 67-13, 67-16, 67-18]

tech-stack:
  added: []
  patterns:
    - "Provider-level value carried Layered -> bridge -> adapter config, one field, unset stays unset"
    - "Shared builder for all ten configs lives in the config_knob_builders! @common arm"

key-files:
  created: []
  modified:
    - crates/paladin-llm/src/config/llm.rs
    - crates/paladin-llm/src/config/layers.rs
    - crates/paladin-llm/src/config/bridge.rs
    - crates/paladin-llm/src/registry/mod.rs
    - crates/paladin-llm/src/openai/adapter.rs
    - crates/paladin-llm/src/deepseek/adapter.rs
    - crates/paladin-llm/src/anthropic/adapter.rs
    - crates/paladin-llm/src/gemini/adapter.rs
    - crates/paladin-llm/src/kimi/adapter.rs
    - crates/paladin-llm/src/qwen/adapter.rs
    - crates/paladin-llm/src/zai/adapter.rs
    - crates/paladin-llm/src/grok/adapter.rs
    - crates/paladin-llm/src/ollama/adapter.rs
    - crates/paladin-llm/src/openai_compatible/adapter.rs

key-decisions:
  - "with_reasoning_budget lives once in the config_knob_builders! @common arm instead of ten hand-written methods"
  - "The per-model budget load checks sit outside the openai-only branch, so every provider validates its own models' floors"
  - "A per-model floor above the known maximum is refused under every policy value (a floor that can never be met is a config error even for ignore/warn)"
  - "A provider-level floor gets no load check against individual models; the request-time refusal from 67-01 covers it"

patterns-established:
  - "Crate-private registry::seeded_max_output_tokens(provider, model) for load-time checks against a seeded row"

requirements-completed: []

duration: ~45min
completed: 2026-12-14
status: complete
---

# Phase 67 Plan 05: Provider-level reasoning-budget keys on every adapter config Summary

**An operator sets `reasoning_budget_policy` and `reasoning_budget_floor` once under `llm.<provider>`; both reach all ten adapter configs, the OpenAI chat wire applies them (per-model value wins field by field), and a floor that can never be met fails at load naming the key.**

## Accomplishments

- `LlmProviderConfig` gained the two keys (with `with_reasoning_budget_policy` / `with_reasoning_budget_floor` builders, `Debug` and `new()` updated); `Layered.reasoning_budget` carries them; `bridge.rs` copies the value in all ten constructors.
- `OpenAIConfig.reasoning_budget` is the provider level in the OpenAI chat seam (`self.config.reasoning_budget`), replacing the default 67-01 used. The per-model value overrides it per field.
- Load validation in `config/layers.rs`: a zero floor at provider or model level names its full key path; a per-model floor above the model's known maximum (the override's own `max_output_tokens`, else the seeded row via the new crate-private `registry::seeded_max_output_tokens`) names both numbers and `llm.<provider>.models.<id>.reasoning_budget_floor`. An invalid policy spelling fails at deserialisation naming `ignore, warn, refuse, raise` (67-01's hand-written `Deserialize`).
- The nine other adapter configs hold `reasoning_budget` (default inert) and a `with_reasoning_budget` builder; plans 67-12 and 67-13 read it.
- MODEL-01: the two retired `gpt-4` ids in `config/llm.rs` test YAML are now `gpt-4o-mini`; `rg` for the bare token prints nothing.

## Task Commits

1. **Task 1 (tracer): OpenAI YAML-to-seam** - `f2a3733` (feat)
2. **Task 2: load-time refusals** - `4373f64` (feat)
3. **Task 3: the nine other adapter configs** - `308ac00` (feat)

Tracer gate auto-approved by user instruction (orchestrator brief); the tracer's own tests and the OpenAI adapter suite were green before expansion.

## Verification (real results)

- `cargo test -p paladin-llm --all-features --lib config::` 150 passed (includes `openai_reasoning_budget_keys_reach_the_adapter_config`, `every_provider_carries_the_reasoning_budget`, the four `layers` tests).
- `cargo test -p paladin-llm --all-features --lib openai::adapter` 169 passed (three new provider-level tests in `reasoning_budget_wiring`).
- `cargo test -p paladin-llm --all-features --lib registry::` 102 passed.
- `cargo test -p paladin-llm --all-features --lib` (full lib suite) 1929 passed, 0 failed.
- `cargo test -p paladin-llm --all-features --doc reasoning_budget` 4 passed.
- `make api-surface` unchanged (4332 items); `make check-api-examples` 105 entry points OK; `cargo clippy -p paladin-llm --all-features --all-targets -- -D warnings` clean; `cargo clippy -p paladin-llm --no-default-features --lib -- -D warnings` clean; `cargo fmt --all --check` clean; `scripts/check-semver.sh --package paladin-llm` 222 pass, 0 failures.
- `cargo check --workspace --lib --bins --tests --examples` clean.
- Acceptance greps: `reasoning_budget: layered.reasoning_budget` count 10; `pub reasoning_budget: ReasoningBudget` in 10 adapter files; `self.config.reasoning_budget` present in `openai/adapter.rs`; no `gpt-4` token in `config/llm.rs`.
- Not run: `make security`, workspace-wide `cargo test` (outside the plan's verify), coverage gate. Doc tests beyond the filtered `reasoning_budget` set were not rerun.

## Deviations from Plan

### Auto-fixed / added

**1. [Rule 2 - Missing critical functionality] `LlmProviderConfig::with_reasoning_budget_policy` / `with_reasoning_budget_floor` builders added**
- **Issue:** `LlmProviderConfig` is `#[non_exhaustive]`, so external callers cannot set the new public fields without builders (every sibling field has one).
- **Fix:** two builders, one with a compiling `# Examples` block. **Commit:** f2a3733.

**2. [Rule 2] Per-model budget load checks run for every provider**
- The existing per-model loop `continue`s for non-openai providers before `over.validate()`, so a zero floor under `llm.kimi.models.x` would have loaded. The new checks sit before that branch (`reasoning_budget_keys_load_under_every_provider` covers it). **Commit:** 4373f64.

### Process deviations

**3. Three commits instead of the plan's single combined commit.** The orchestrator brief requires the tracer slice to be committed on its own; Tasks 2 and 3 are committed one each so every commit compiles and passes.

**4. `with_reasoning_budget` placed in the `config_knob_builders!` `@common` arm, not ten hand-written methods.** One definition serves all ten configs. The compiling `# Examples` block sits on `OpenAIConfig.reasoning_budget`'s field doc because a macro-generated method cannot name a per-config type path.

**5. `Debug` for `OllamaConfig` is derived,** so it shows the new field without a hand-edit; the other nine configs' hand-written `Debug` lines were extended.

## Auth gates

None.

## Known Stubs

None. The nine adapters other than OpenAI hold the value but do not read it yet: plans 67-12 and 67-13 add the readers, as the plan states. It is inert by default (no floor), so this is not a stub that blocks the plan's goal.

## Threat Flags

None. No new endpoint, auth path or file access. T-67-14 (unsatisfiable floor) mitigated at load for a per-model floor and at request time for a provider-level one; T-67-15: the new field is a policy plus an integer, and the hand-written `Debug` impls still redact the key.

## Register items (for plans 67-16 and 67-18: MIGRATION and CHANGELOGs)

- **New public fields:** `LlmProviderConfig.reasoning_budget_policy: Option<ReasoningBudgetPolicy>`, `LlmProviderConfig.reasoning_budget_floor: Option<u32>`; `reasoning_budget: ReasoningBudget` on `OpenAIConfig`, `DeepSeekConfig`, `AnthropicConfig`, `GeminiConfig`, `KimiConfig`, `QwenConfig`, `ZaiConfig`, `GrokConfig`, `OllamaConfig`, `OpenAiCompatibleConfig`.
- **New public methods:** `LlmProviderConfig::with_reasoning_budget_policy`, `LlmProviderConfig::with_reasoning_budget_floor`, and `with_reasoning_budget` on each of the ten adapter configs.
- **New YAML keys:** `llm.<provider>.reasoning_budget_policy` (`ignore|warn|refuse|raise`, default `warn`), `llm.<provider>.reasoning_budget_floor` (integer at least 1). Accepted under every provider; only the OpenAI chat wire acts on them until plans 67-12 and 67-13.
- **New load-time refusals:** zero floor (either level, full key path named); per-model floor above the model's known `max_output_tokens` (both numbers and the key named); a misspelt policy (the four valid values named).
- **Default behaviour:** unchanged. No YAML setting neither key changes any adapter config value or any request byte (D-01).
- **Crate-private:** `Layered.reasoning_budget`, `registry::seeded_max_output_tokens`.
- **Requirements contribution (not ticked, shared):** REASON-08 (provider-level plumbing and load validation), MODEL-01 (`gpt-4` removed from `config/llm.rs`).

## Self-Check: PASSED

- FOUND: crates/paladin-llm/src/config/llm.rs, layers.rs, bridge.rs; registry/mod.rs; all ten adapter files (`grep -l` count 10)
- FOUND commits: f2a3733, 4373f64, 308ac00
