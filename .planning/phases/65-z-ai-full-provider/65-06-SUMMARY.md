---
phase: 65-z-ai-full-provider
plan: 06
subsystem: config-example-and-swap-matrix
tags: [config-example, roundtrip, swap-matrix, z-ai, glm, agent-host]

requires:
  - phase: 65-z-ai-full-provider
    provides: "z.ai adapter, `LlmConfig.zai`, factory arm and the three `provider_factory` z.ai tests (plans 65-01 to 65-05)"
provides:
  - "A real `llm.zai` block in `config.example.yml` and the full roundtrip fixture, with the `${ZAI_API_KEY}` placeholder only"
  - "`verbatim_example_round_trips_through_load_from_file` expecting ten exempt secret paths, `llm.zai.api_key` included"
  - "`the_shipped_example_config_builds_every_agent_it_describes` builds a z.ai agent with no provider skipped"
  - "z.ai in `tests/provider_swap_matrix.rs`: ten providers, five z.ai cases, no name-keyed branch"
affects: [65-07 docs tables, 65-08 MIGRATION and CHANGELOG, 65-10 operator probe, 65-12 docs sweep]

tech-stack:
  added: []
  patterns:
    - "A provider joins the swap matrix by one `PROVIDERS` entry, one `provider()` row, one `port_from_config` arm and five `matrix_case!` lines; the shared cases stay provider-agnostic"

key-files:
  created: []
  modified:
    - config.example.yml
    - tests/fixtures/config/config.example.full.yml
    - tests/config_example_roundtrip.rs
    - src/infrastructure/web/agent_host.rs
    - tests/provider_swap_matrix.rs

key-decisions:
  - "z.ai is appended after the existing providers in every list (least churn)"
  - "The example block's `default_model` is `glm-5.3`, equal to `ZAI_DEFAULT_MODEL`"
  - "No shared swap-matrix case needed changing: the same-agent case already keys on the declared `StopSupport` profile, and z.ai passed as written"

patterns-established:
  - "Example comments must not start a line with `word:` inside a block, or `full_fixture_carries_every_example_key` reads it as a key"

requirements-completed: [ZAI-02]

duration: 25min
completed: 2026-12-09
status: complete
---

# Phase 65 Plan 06: z.ai in the Shipped Example and the Swap Matrix Summary

**The shipped `llm.zai` example block now reaches a built z.ai agent, the roundtrip fixtures carry it with a ten-path secret expectation, and z.ai passes the same five provider-swap-matrix cases as the nine other providers with no name-keyed branch.**

## Performance

- **Duration:** about 25 min (Task 1 plus the approved tracer gate, then Task 2)
- **Completed:** 2026-12-09
- **Tasks:** 2 of 2 (Task 1 tracer, Task 2 TDD)
- **Files modified:** 5

## Accomplishments

- `config.example.yml` carries a real `llm.zai` block (`api_key: "${ZAI_API_KEY}"`, `base_url: https://api.z.ai/api/paas/v4`, `default_model: glm-5.3`, `timeout_seconds: 300`). Its comment covers the Zhipu AI/GLM identity, the four `ZAI_*` per-field fallbacks (the block value wins), that the key type decides billing and the general endpoint draws API balance (Coding Plan recipe later), that every model sits on the adapter-wide fallback profile with explicit effort refused until a dated probe (ADR-0061), and that it is not live-verified (facts from docs.z.ai).
- `tests/fixtures/config/config.example.full.yml` carries the same block with the placeholder; `config_example_roundtrip.rs` expects `zai` after `gemini` and "ten exempt secret paths".
- `agent_host.rs`: `&mut llm.zai` joins the key-rewrite list and the z.ai `continue` skip is gone, so the shipped-example test builds an agent for every compiled provider.
- `tests/provider_swap_matrix.rs`: `PROVIDERS: [&str; 10]`, `ZAI_DEFAULT_MODEL` row on the OpenAI-chat wire, `"zai" => config.zai = block` arm, five `matrix_case!("zai", ...)` rows, "all ten" comments, `PROVIDERS.len() == 10`.

## Task Commits

1. **Task 1 (tracer): the shipped `llm.zai` example block reaches a built z.ai agent, and the roundtrip fixtures carry it** - `17effa0` (feat)
2. **Task 2: z.ai joins the provider swap matrix** - `63588e4` (test)

## RED evidence

Task 1: after removing the skip and adding `&mut llm.zai` but before editing the example, `cargo test -p paladin-ai --lib --features web-server,llm-all the_shipped_example_config_builds_every_agent_it_describes` panicked at `agent_host.rs:2337`: "config.example.yml has no `llm.zai` block for a compiled provider". After the block was added: `cargo test -p paladin-ai --test config_example_roundtrip` 16 passed, the shipped-example test 1 passed.

Task 2: with the five `matrix_case!("zai", ...)` rows and `PROVIDERS.len()` at 10 but no `zai` row in `provider()`, `cargo test -p paladin-ai --features llm-all --test provider_swap_matrix` gave `51 passed; 6 failed`: `matrix_covers_every_provider` and the five `zai_*` cases, each panicking on "matrix has no row for provider 'zai'". After GREEN: `57 passed; 0 failed`, including all five `zai_*` cases and `matrix_covers_every_provider`.

## Shared-case adjustments

None. The plan anticipated that `zai_same_agent_is_equivalent_or_refused_by_name` might fail on z.ai's one-stop-sequence cap. It did not: the shared case only consults `StopSupport::NotSent` on the declared model profile (`provider_swap_matrix.rs` around line 606), and the z.ai adapter's fallback profile is not `NotSent`, so the case passed as written. No shared case was edited, no branch keys on the provider name (`grep -cE 'name == "zai"|"zai" *=> *return|if p\.name == "zai"'` is 0), and no stop assertion was weakened for any provider. The over-cap omission behaviour stays pinned by the adapter's own `zai_one_stop_sequence_reaches_the_wire_and_a_second_is_omitted` test (plan 65-01).

## Verification

- `cargo test -p paladin-ai --features llm-all --test provider_swap_matrix`: 57 passed, 0 failed.
- `cargo test -p paladin-ai --test config_example_roundtrip`: 16 passed; `cargo test -p paladin-ai --lib --features web-server,llm-all the_shipped_example_config_builds_every_agent_it_describes`: passed.
- `cargo test -p paladin-llm --no-default-features --features zai provider_factory`: the three z.ai factory tests from 65-01 (`zai_builds_from_env_vars_and_reaches_the_mock_wire`, `zai_without_its_key_is_a_named_configuration_error`, `zai_unset_placeholder_is_a_named_error_and_not_configured`) pass with the rest of the `provider_factory` set.
- `cargo clippy -p paladin-ai --features llm-all --tests -- -D warnings` and `cargo fmt --all --check`: exit 0.
- `./scripts/check-key-shapes.sh`: exit 0 (0 key shapes in 5222 files).
- Acceptance greps: `const PROVIDERS: [&str; 10]` 1, `assert_eq!(PROVIDERS.len(), 10)` 1, name-keyed skip 0, `all nine` 0.
- Not run: `cargo-llvm-cov` is not installed here, so the workspace coverage gate was not exercised locally. `make api-surface` was not run: this plan changes tests, a shipped example and a test-only region of `agent_host.rs`, with no public item added.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Example comment line broke `full_fixture_carries_every_example_key`**
- **Found during:** Task 1
- **Issue:** a comment line in the new z.ai block began `BILLING:`-style (`word:`), which the key-coverage test read as a missing key ("llm / BILLING").
- **Fix:** reworded to "The type of the key decides how a call is billed ...".
- **Files modified:** `config.example.yml`
- **Commit:** `17effa0`

Task 2: none; plan executed as written.

## Auth gates

None. No live vendor call was made; the example is documented as not live-verified.

## Known Stubs

None.

## Threat surface

No new surface. T-65-20: only the `${ZAI_API_KEY}` placeholder is committed, `check-key-shapes.sh` is clean and `serialised_settings_carry_no_llm_api_key_and_no_webhook_secret` passes. T-65-21: the example comment states not-live-verified, unprofiled until the probe, and the per-field fallback rule. T-65-22: no name-keyed branch exists in the matrix.

## Requirements

ZAI-02 is delivered in full: z.ai is in the swap matrix and the roundtrip fixtures, and the three `provider_factory` tests pass under `--no-default-features --features zai`. ZAI-06 is NOT ticked: its docs, rustdoc and switching-providers/reasoning-effort table halves land in plans 65-07, 65-08 and 65-12; this plan delivered only the example-block and removed-pin parts.

## Self-Check: PASSED

- `config.example.yml`, `tests/fixtures/config/config.example.full.yml`, `tests/config_example_roundtrip.rs`, `src/infrastructure/web/agent_host.rs`, `tests/provider_swap_matrix.rs` exist.
- Commits `17effa0` and `63588e4` are in `git log`.
