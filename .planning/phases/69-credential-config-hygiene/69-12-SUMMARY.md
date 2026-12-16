---
phase: 69-credential-config-hygiene
plan: 12
subsystem: config
tags: [env-injection, EnvLookup, system-log, provider-factory, paladin-eval, hermetic-tests, hygiene]

requires:
  - phase: 69-credential-config-hygiene
    provides: "69-01 seam (EnvLookup, process_env); 69-11 A2 spike (literal Settings key builds the real port)"
provides:
  - "SystemLogAdapterConfig::from_lookup and SystemLogAdapter::from_lookup; the logger is built with env_logger::Builder::new().parse_filters(..) and nothing writes RUST_LOG (D-10: no production process-env write remains in the tree)"
  - "LlmProviderFactory::{list_available_providers_with_env, get_default_provider_with_env, create_with_env} over &dyn Fn(&str) -> Option<String>; the old methods delegate with process_env"
  - "paladin-eval check_live_mode reads through a crate-private check_live_mode_with_env"
  - "pub(crate) AgentRuntimeConfig::build_chain_with_env and ModelFallbackConfig::resolve_chain_with_env"
  - "src/config/agent_runtime.rs, system_log_adapter.rs, its integration test, provider_factory_test.rs and paladin-eval runner.rs hold no set_var/remove_var"
affects: [69-16, 69-17]

tech-stack:
  added: []
  patterns:
    - "Public additive *_with_env sibling over &dyn Fn(&str) -> Option<String>; the original delegates with process_env"
    - "In-memory ProviderEnv test double replaces a process-env guard plus Mutex"

key-files:
  created: []
  modified:
    - src/infrastructure/adapters/logs/system_log_adapter.rs
    - tests/integration/system_log_integration_test.rs
    - crates/paladin-llm/src/provider_factory.rs
    - crates/paladin-llm/CHANGELOG.md
    - tests/unit/llm/provider_factory_test.rs
    - crates/paladin-eval/src/runner.rs
    - tests/lib.rs
    - src/config/agent_runtime.rs

key-decisions:
  - "D-10: effective logger filter is the process RUST_LOG when set, else config.log_level, read at the outermost call (SystemLogAdapter::new passes process_env; from_lookup passes its lookup). Same precedence as the old set-if-unset write, with RUST_LOG_STYLE still honoured."
  - "create_with_env was added to paladin-llm in Task 2 (not only in the carried-gap task) because the provider-factory tests call create under the former process guard and could not drop it otherwise."
  - "Carried gap closed by route (b): resolve_chain takes only provider names, so a literal Settings key (route a) cannot reach it. The paladin-ai entry points are pub(crate), so the only new public API for the gap is paladin-llm's create_with_env."
  - "RESEARCH A5: the ENVIRONMENT write in tests/lib.rs was deleted; nothing in src/, crates/ or tests/ reads it."
  - "Tracer gate pre-approved by user (2026-12-16)"

requirements-completed: []  # HYG-07 contribution recorded below; plan 69-17 (phase gate) ticks every HYG requirement

duration: ~1h
completed: 2026-12-16
status: complete
---

# Phase 69 Plan 12: Non-config env readers take an injected lookup Summary

**The last production process-env write (`RUST_LOG` inside the log adapter's `Once`) is gone, and the log adapter, provider-factory listing and creation, eval live gate and the agent-runtime fallback tests now read an injected lookup instead of mutating the process.**

## Accomplishments

- Task 1 (tracer): `SystemLogAdapterConfig::from_lookup` and `SystemLogAdapter::from_lookup` carry the old `from_env` bodies; `from_env` delegates with `process_env`. `init_logger` builds the logger with `Builder::new().parse_filters(<RUST_LOG if set, else config.log_level>)` (plus `RUST_LOG_STYLE`, which `from_default_env` used to read) and no longer writes anything. The integration test uses maps and gained three tests: empty lookup gives defaults, `SYSTEM_LOG_LEVEL` is the `RUST_LOG` fallback, and creating the adapter twice leaves a read-only snapshot of `std::env::vars()` unchanged.
- Task 2: `list_available_providers_with_env`, `get_default_provider_with_env` and `create_with_env` (public, doc-tested) in `paladin-llm`; a shared `credential_available` helper removes the duplicated row predicate. `provider_factory_test.rs` drops its `Mutex`, its process-env guard and 10 env calls for an in-memory `ProviderEnv`. CHANGELOG entry added.
- Task 3: `paladin-eval` `check_live_mode` delegates to a private `check_live_mode_with_env`, which also feeds the provider-credential gate through `get_default_provider_with_env` (so the live-gate test no longer depends on the ambient process). The test is map-fed; a second test pins that the public entry refuses without `--live`. `tests/lib.rs` lost the `ENVIRONMENT` write.
- Carried gap (separately committed): the four `#[serial]` tests in `src/config/agent_runtime.rs` (`build_chain_with_model_fallback_builds_paced_and_unpaced`, `resolve_chain_builds_ports_in_configured_order`, `config_holds_no_credential`, `build_chain_uses_the_documented_fixed_order`) feed maps; 10 `set_var`/`remove_var` removed, `serial` and `use std::env` imports removed, every assertion kept.

## Task Commits

| Task | Name | Commit |
| ---- | ---- | ------ |
| 1 (tracer) | System log adapter reads an injected env and writes none | 36d55949 |
| 2 | Provider factory listing takes an injected env | d8b39859 |
| 3 | Eval live flag and test bootstrap stop needless env writes | 74367c8b |
| carried gap | Agent runtime fallback tests take provider keys from an injected lookup | 2c9d9c54 |

Tracer gate pre-approved by user (2026-12-16): the Task 1 verify (lib tests, integration test, doc tests, clippy `-D warnings`) was green on the committed tree, so execution continued straight on.

## Carried gap outcome (69-07 deferred item): closed, route (b)

Route (a) was not available: `ModelFallbackConfig::resolve_chain(&factory)` takes provider names only, with no `Settings` or `LlmConfig` through which a literal key could reach it. Route (b): `LlmProviderFactory::create_with_env` in paladin-llm (additive; `create` delegates with `process_env`, so nothing changes for callers), and in paladin-ai `pub(crate)` `resolve_chain_with_env` / `build_chain_with_env` that `resolve_chain` / `build_chain` delegate to. No public API was added in paladin-ai. `model_fallback.steps` resolution (`resolve_steps`) still goes through `create_from_config` with the process environment (its `_with_env` form is `pub(crate)` in paladin-llm); no test needs it injected. Result: `grep -cE 'set_var|remove_var' src/config/agent_runtime.rs` prints 0, and the tests pass with no `OPENAI_API_KEY`/`DEEPSEEK_API_KEY` in the process.

## Verification

| Command | Result |
| ------- | ------ |
| `cargo test -p paladin-ai --lib system_log_adapter --offline` | pass (5 passed) |
| `cargo test -p paladin-ai --doc system_log_adapter --offline` | pass (2 passed) |
| `cargo test -p paladin-ai --test system_log_integration --offline` | pass (11 passed) |
| `cargo test -p paladin-llm --lib provider_factory --offline` | pass (20 passed) |
| `cargo test -p paladin-llm --doc provider_factory --offline` | pass (6 passed) |
| `cargo test -p paladin-ai --test unit provider_factory --offline` | pass (17 passed) |
| `cargo test -p paladin-eval --lib runner --offline` | pass (11 passed) |
| `cargo test -p paladin-ai --test lib --offline -- --list` | pass (765 tests listed) |
| `cargo test -p paladin-ai --lib config::agent_runtime --offline` | pass (40 passed) |
| `cargo clippy -p paladin-ai / -p paladin-llm / -p paladin-eval --all-targets --offline -- -D warnings` | pass (each) |
| `cargo fmt --all --check` | pass |
| `bash scripts/check-key-shapes.sh` | OK, 0 credential key shapes |
| `make api-surface` | still fails on drift from earlier 69 plans; no line mentions this plan's items (see below) |

Acceptance greps: `set_var|remove_var` outside comments is 0 in `system_log_adapter.rs`, `system_log_integration_test.rs`, `provider_factory_test.rs`, `paladin-eval/src/runner.rs` (one `///` doc sentence names `set_var`) and `agent_runtime.rs`; `from_default_env` 0 and `parse_filters` 2 in the adapter; `pub fn from_lookup` 2; `_with_env` entries in the CHANGELOG 1.

## TDD note

Task 1 followed RED then GREEN: the converted integration test failed to compile with `E0599: no associated function or constant named 'from_lookup' found for struct 'SystemLogAdapterConfig'` before the implementation. For Tasks 2 and 3 and the carried gap the production seam was written before the test conversion, so no compile-failure RED run was captured; the converted tests were then run green. Recorded as a deviation from strict test-first order.

## API drift (make api-surface, baseline not refreshed)

None attributable to this plan in the baseline's surface (the root `paladin` crate with default features): `SystemLogAdapter*` are `#[doc(hidden)]`, and the paladin-ai additions are `pub(crate)`. For 69-17's reference, the public items this plan adds are:

- paladin-ai (hidden from the surface): `SystemLogAdapterConfig::from_lookup(EnvLookup<'_>)`, `SystemLogAdapter::from_lookup(EnvLookup<'_>)`
- paladin-llm: `LlmProviderFactory::list_available_providers_with_env(&dyn Fn(&str) -> Option<String>) -> Vec<String>`, `LlmProviderFactory::get_default_provider_with_env(&dyn Fn(&str) -> Option<String>) -> Option<String>`, `LlmProviderFactory::create_with_env(&self, &str, &dyn Fn(&str) -> Option<String>)`

## Deviations from Plan

**1. [Rule 3 - Blocking] `create_with_env` added to paladin-llm in Task 2**
- **Found during:** Task 2
- **Issue:** most tests in `provider_factory_test.rs` call `factory.create(..)` and relied on the process-env guard to see an empty environment; with no public lookup-taking `create`, dropping the guard would have left them reading the ambient process.
- **Fix:** added `create_with_env` (public, doc-tested, CHANGELOG-recorded). The carried-gap task then reused it.
- **Commit:** d8b39859

**2. [Minor] Associated functions, not methods, for the two listing siblings**
- The plan sketch showed `&self`; the existing `list_available_providers` and `get_default_provider` are associated functions, so the `_with_env` siblings match them.

**3. [Minor] Eval live gate also injects the provider-credential lookup**
- `check_live_mode_with_env` passes its lookup to `get_default_provider_with_env` so the third gate does not read the process either. Public `check_live_mode` signature and behaviour are unchanged.

**4. [Minor] Test-first order not followed for Tasks 2, 3 and the carried gap** (see TDD note).

**Total deviations:** 4, none changing scope. No auth gates, no package changes.

## Known Stubs

None.

## Threat Flags

None. T-69-31 mitigated: no production code writes `RUST_LOG`; a read-only `std::env::vars()` snapshot test pins that adapter creation writes nothing, and precedence (process `RUST_LOG`, then configured level) is preserved. T-69-32: test maps hold inert `test-key` values and never reach the process. T-69-33: the live gate decides from the injected lookup, so tests cannot flip it for concurrent tests.

## HYG-07 contribution

HYG-07: the only production process-env write is removed (D-10), the non-config readers (log adapter, provider factory, eval live gate, agent-runtime fallback resolution) take an injected lookup with additive APIs, and the files that mutated the process (system log integration test 6 calls, provider factory test 10, eval runner 3, agent_runtime 10, tests/lib.rs 1 of 2) lost 30 test-side calls (6, 10, 3, 10 and the `ENVIRONMENT` write) plus the production `RUST_LOG` write, a `Mutex` and four `serial` tests; one call remains. HYG-07 is not ticked here; 69-17 ticks every HYG requirement.

## Allowlist candidates (for 69-16)

Every remaining process-env mutation in this plan's files:

| Path | Variable | Reason |
| ---- | -------- | ------ |
| `tests/lib.rs` (`init_test_env`, `std::env::set_var`) | `RUST_BACKTRACE` | std's panic hook reads it directly from the process, so it cannot go through an injected lookup. The `ENVIRONMENT` write beside it was deleted (A5: no reader in `src/`, `crates/` or `tests/`; the only reader is `examples/sanctum_configuration.rs`, a separate binary that never runs `init_test_env`). |

No other call remains in `system_log_adapter.rs`, its integration test, `provider_factory.rs`, `provider_factory_test.rs`, `paladin-eval/src/runner.rs` or `agent_runtime.rs` (one `///` sentence in `runner.rs` names `set_var` in prose).

## Follow-ups for later plans

- `ModelFallbackConfig::resolve_steps` and `LlmProviderFactory::create_from_config` still read the process for a key-less `llm:` block (the `_with_env` form is `pub(crate)` in paladin-llm). Reads only; no test writes any more.
- `examples/sanctum_configuration.rs:89` reads `ENVIRONMENT` from the process; it is an example, not a test, and is untouched.

## Self-Check: PASSED

Commits 36d55949, d8b39859, 74367c8b and 2c9d9c54 are present on the branch; the eight modified source and test files exist; the working tree was clean after the task commits.
