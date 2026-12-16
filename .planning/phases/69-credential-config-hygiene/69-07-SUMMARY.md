---
phase: 69-credential-config-hygiene
plan: 07
subsystem: config
tags: [env-injection, EnvLookup, EnvOverridable, agent-runtime, trace, engine, node-cache, hexagonal]

requires:
  - phase: 69-credential-config-hygiene
    provides: "69-01 seam: EnvLookup, read_env_from, EnvOverridable::apply_env_overrides_from"
provides:
  - "apply_env_overrides_from overrides on the 13 agent-runtime configs, TraceConfig, EngineConfig, NodeCacheConfig (16 impls); no read_env or env::var left in their non-test code"
  - "Map-fed override tests for all four files; trace and agent_runtime overlay assertions restored in settings.rs"
affects: [69-08, 69-13, 69-16, 69-17]

tech-stack:
  added: []
  patterns:
    - "Impl overrides apply_env_overrides_from only; apply_env_overrides is the provided process-lookup delegate"
    - "Test helper overlay(&[(name, value)]) builds a HashMap-backed closure and applies it to a default config"

key-files:
  created: []
  modified:
    - src/config/agent_runtime.rs
    - src/config/trace.rs
    - src/config/engine.rs
    - src/config/node_cache.rs
    - src/config/settings.rs
    - .planning/phases/69-credential-config-hygiene/deferred-items.md

key-decisions:
  - "D-09/D-11: AgentRuntimeConfig passes the same lookup to all 12 children; parse and validation rules are untouched"
  - "The 10 provider-credential env writes in four agent_runtime.rs tests stay (LlmProviderFactory::create takes no lookup); recorded as a deviation and a deferred item"
  - "Tracer gate pre-approved by user (2026-12-16)"

requirements-completed: []  # HYG-07 contribution recorded below; plan 69-17 (phase gate) ticks every HYG requirement

duration: n/a
completed: 2026-12-16
status: complete
---

# Phase 69 Plan 07: Agent-runtime, trace, engine and node-cache overlays Summary

**16 `EnvOverridable` impls now read an injected `EnvLookup`, and 66 of the 76 process-env writes in their tests are gone; the 10 left are provider-credential writes for a factory in another crate.**

## Accomplishments

- Task 1 (tracer): all 13 agent-runtime impls (`AgentRuntimeConfig` and its 12 children) override `apply_env_overrides_from` and use `read_env_from`; the parent hands its `env` to every child. New tests: one variable per middleware through the parent, an empty lookup, invalid values (non-numeric limit, non-boolean flag, negative number, unknown retry-on and tool-error modes, non-numeric score floor), and case-insensitive mode spellings. `env_overrides_apply_to_scalar_fields_only` is map-fed and no longer `#[serial]`.
- Task 2: `TraceConfig`, `EngineConfig`, `NodeCacheConfig` converted the same way; every original assertion is kept and map-fed; each file gained an empty-lookup test and an invalid-value test; trace gained `a_zero_channel_capacity_in_the_lookup_is_refused_by_validate` (overlay accepts 0, `validate` and `validate_typed` refuse it, as before). The engine muster-limit end-to-end test now builds its config from a map.
- Carried follow-up (orchestrator-approved, `src/config/settings.rs`, one test only): in `section_wrappers_return_an_overlaid_copy_and_leave_settings_untouched` the `_trace` and `_agent_runtime` bindings are now asserted: `trace.persist` ("PALADIN_TRACE_PERSIST was not overlaid") and `agent_runtime.token_budget.enabled`. `_web_server` is left for 69-08. No `set_var`/`remove_var` introduced.

## Task Commits

| Task | Name | Commit |
| ---- | ---- | ------ |
| 1 (tracer) | agent_runtime overlays read an injected env | 9e5983f1 |
| 2 | trace, engine and node_cache overlays read an injected env (plus settings.rs follow-up) | 3aab60a1 |

## RED runs (map ignored before the impl change)

Task 1, `cargo test -p paladin-ai --lib config::agent_runtime --offline` with tests map-fed and impls still old-style: 37 passed, 3 failed.

- `env_overrides_apply_to_scalar_fields_only`: `assertion failed: config.token_budget.enabled`
- `one_variable_per_middleware_reaches_its_field_through_the_injected_lookup`: `left: 10, right: 7` (model_call_limit.max_calls)
- `mode_spellings_are_case_insensitive_through_the_injected_lookup`: `left: TransientOnly, right: TransientAndUnknown`

Task 2, `cargo test -p paladin-ai --lib --offline -- config::trace config::engine config::node_cache`: 24 passed, 8 failed (`engine_config_reads_shutdown_env_overrides`, `env_overrides_apply_for_every_field` (engine), `app_engine_max_muster_tasks_reaches_a_running_engines_limit`, `waypoint_durability_parses_both_variants_case_insensitively`, `env_overrides_apply_for_every_field` (node_cache), `unparseable_values_leave_the_fields_unchanged_and_backend_is_case_insensitive`, `trace_env_overrides_apply`, `a_zero_channel_capacity_in_the_lookup_is_refused_by_validate`). The "unset means default" and "unparseable leaves default" tests pass with the old impls by construction (the real environment holds none of these names).

Tracer gate pre-approved by user: re-ran the Task 1 verify after commit, it passed (below), continued.

## Verification

| Command | Result |
| ------- | ------ |
| `cargo test -p paladin-ai --lib config::agent_runtime --offline` | pass (40 passed) |
| `cargo test -p paladin-ai --lib --offline -- config::trace config::engine config::node_cache` | pass (after GREEN) |
| `cargo test -p paladin-ai --lib --offline -- config::trace config::engine config::node_cache config::settings` | pass (41 passed) |
| `cargo test -p paladin-ai --lib --offline -- config::` | pass (278 passed, 0 failed) |
| `cargo fmt --all --check` | pass |
| `cargo clippy -p paladin-ai --all-targets -- -D warnings` | pass |
| `scripts/check-key-shapes.sh` | pass (0 key shapes) |
| `make api-surface` | FAILS with additive drift only (baseline not refreshed; 69-17 does that) |

Acceptance greps: `set_var|remove_var` outside comments: trace 0, engine 0, node_cache 0, agent_runtime 10 (see deviation); `read_env(`/`env::var(` residue: 0 in all four files; `fn apply_env_overrides_from` in agent_runtime.rs = 13, `fn apply_env_overrides(&mut self)` = 0; no `#[serial]` or `serial_test` in trace.rs, engine.rs, node_cache.rs.

## API drift (make api-surface, baseline not refreshed)

Additive only, no removed lines: `apply_env_overrides_from(&mut self, EnvLookup<'_>)` on the 16 impls (the 13 agent-runtime configs, `TraceConfig`, `EngineConfig`, `NodeCacheConfig`). These are the same provided-method-inheritance lines 69-01 already described; the `apply_env_overrides` lines stay in the listing because the trait still provides them per impl. No other items.

## Deviations from Plan

**1. [Rule 3 - Blocking, scoped] 10 provider-credential env writes stay in agent_runtime.rs**
- **Found during:** Task 1
- **Issue:** The plan counts 20 `set_var`/`remove_var` calls in agent_runtime.rs and requires 0. Ten of them (`OPENAI_API_KEY`, `DEEPSEEK_API_KEY` in four tests) are not overlay tests: they feed `ModelFallbackConfig::resolve_chain` -> `LlmProviderFactory::create` in `crates/paladin-llm`, which reads `process_env` directly (`create_from_config_with_env` is `pub(crate)`; there is no public lookup-taking entry point). Removing them needs a paladin-llm API addition plus threading a lookup through `resolve_chain`/`build_chain`, outside this plan's four files and a new public surface.
- **Fix:** converted the 10 overlay-test writes (token-budget test); left the 10 credential writes, kept `#[serial]` on exactly those four tests and added a comment on each saying it guards the process environment's provider credential. Removed `#[serial]` from the two config-file tests that only guarded env. Logged in `deferred-items.md` with a suggested fix (`LlmProviderFactory::create_with_env`, additive).
- **Net effect on the plan's numbers:** 66 of 76 mutations removed (trace 18, engine 24, node_cache 14, agent_runtime 10).
- **Files:** src/config/agent_runtime.rs, deferred-items.md
- **Commit:** 9e5983f1

**2. [Orchestrator-approved] src/config/settings.rs added to this plan's files** for the carried follow-up above (one test only). Commit 3aab60a1.

Otherwise: none. No auth gates. No package changes.

## Known Stubs

None.

## Threat Flags

None. T-69-19: production parse and validation rules are unchanged (same `FromStr` parse via `read_env_from`, same match arms for retry-on, tool-error mode, durability and backend; the zero channel capacity is still refused by `validate`); `apply_env_overrides()` still resolves to `process_env`. T-69-20: no process-env writes remain in trace.rs, engine.rs, node_cache.rs; agent_runtime.rs keeps only the provider-credential writes under `#[serial]` (deviation 1).

## HYG-07 contribution

Converts 16 of the 33 `EnvOverridable` impls (all in agent_runtime.rs, trace.rs, engine.rs, node_cache.rs) to the injected lookup and removes 66 process-env writes with every original override assertion kept. 10 writes remain in agent_runtime.rs pending an injected-lookup factory entry point in paladin-llm (deferred). HYG-07 is not ticked here; 69-17 ticks every HYG requirement.

## Follow-ups for later plans

- 69-08: add the `web_server` assertion (`web_server.dev_ui.mermaid_url == "/static/mermaid.esm.min.mjs"`) in `section_wrappers_return_an_overlaid_copy_and_leave_settings_untouched`; the `_web_server` binding is still unasserted.
- 69-13: `get_trace_config_from` and `get_agent_runtime_config_from` now honour the injected map, so its `load_settings_with` can rely on them.
- 69-17 (or a new plan): the 10 provider-credential writes (see `deferred-items.md`).

## Self-Check: PASSED

- src/config/agent_runtime.rs, trace.rs, engine.rs, node_cache.rs, settings.rs and this SUMMARY exist.
- Commits 9e5983f1 and 3aab60a1 exist.
