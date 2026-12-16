---
phase: 69-credential-config-hygiene
plan: 01
subsystem: config
tags: [env-injection, EnvLookup, EnvOverridable, Settings, config-crate, hexagonal]

requires: []
provides:
  - "paladin::config::env_utils::{EnvLookup, process_env, read_env_from}; read_env delegates"
  - "EnvOverridable::apply_env_overrides_from (provided); apply_env_overrides is now a provided delegate"
  - "Settings::new_with(config_stem, &config::Map<String, String>); Settings::new() delegates"
  - "Settings::validate_from and 12 get_*_config_from getters (garrison, sanctum, vision read only the lookup)"
  - "env-independent full-fixture round trip (no cwd change, no env mutation, no #[serial])"
affects: [69-02, 69-07, 69-08, 69-16, 69-17]

tech-stack:
  added: []
  patterns:
    - "Injected env lookup (EnvLookup) instead of process-environment mutation in tests"
    - "Mutually delegating provided trait methods so the change is additive for external impls"

key-files:
  created: []
  modified:
    - src/config/env_utils.rs
    - src/config/settings.rs
    - tests/config_example_roundtrip.rs

key-decisions:
  - "D-09: EnvLookup is a plain `&dyn Fn(&str) -> Option<String>` alias, process_env its production value"
  - "D-11: both EnvOverridable methods are provided and delegate to each other; in-repo impls override apply_env_overrides_from, old-style impls keep compiling (their _from default ignores env)"
  - "new_with takes the full config::Map, not a lookup, because the config crate must enumerate every APP_* name"
  - "Tracer gate pre-approved by user (2026-12-16)"

patterns-established:
  - "Tests pass a HashMap-backed closure through *_from; no unsafe set_var/remove_var in env_utils.rs or settings.rs"

requirements-completed: []  # HYG-07 contribution recorded below; plan 69-17 (phase gate) ticks every HYG requirement

duration: n/a
completed: 2026-12-16
status: complete
---

# Phase 69 Plan 01: Env-injection seam Summary

**An injected `EnvLookup` plus additive `apply_env_overrides_from`, `Settings::new_with` and 12 lookup-taking getters now exist, and the config round-trip test no longer depends on the process environment or the working directory.**

## Performance

- **Tasks:** 2 of 2 (Task 1 tracer by the previous executor, Task 2 by this continuation)
- **Files modified:** 3 (`src/config/env_utils.rs`, `src/config/settings.rs`, `tests/config_example_roundtrip.rs`)

## Accomplishments

- Task 1 (tracer): `EnvLookup`, `process_env`, `read_env_from` in env_utils.rs (`read_env` delegates); `Settings::new_with` in settings.rs (`Settings::new()` collects `std::env::vars()` and delegates with stem `"config"`); `full_fixture_round_trips_through_settings_new` loads the full fixture through `new_with` with an empty map. Tracer gate pre-approved by user.
- Task 2: `EnvOverridable` gained the provided `apply_env_overrides_from`; `apply_env_overrides` became a provided delegate; the trait docs state the mutual-default rule and carry two doc tests (a `_from` impl driven by a map, an old-style impl proving it still compiles). `Settings` gained `validate_from` and the 12 `get_*_config_from` getters; every old getter and `validate()` delegates with `&process_env`. The direct process reads in garrison, sanctum and vision now read the lookup only (identical parse and filter semantics).
- All env-mutation calls are gone from env_utils.rs and settings.rs tests: final count for the two src files is 0.

## Task Commits

| Task | Name | Commit |
| ---- | ---- | ------ |
| 1 (tracer) | Full-fixture round trip loads through an injected env map | 21f86ca6 |
| 2 | Additive lookup-taking EnvOverridable and Settings getters | 933b931b |

## Verification

| Command | Result |
| ------- | ------ |
| `cargo test -p paladin-ai --test config_example_roundtrip --offline` | pass (16 passed) |
| `cargo test -p paladin-ai --lib --offline -- config::` | pass (268 passed, 0 failed) |
| `cargo test -p paladin-ai --doc env_utils --offline` | pass (6 passed) |
| `cargo test -p paladin-ai --doc --offline settings` | pass (4 passed) |
| `cargo fmt --all --check` | pass |
| `cargo clippy -p paladin-ai --all-targets --offline -- -D warnings` | pass |
| `make api-surface` | FAILS with expected drift (see below); baseline deliberately not refreshed, 69-17 does that |

Acceptance greps: set_var/remove_var outside comments in the two src files = 0 (the one remaining textual match is a `///` doc sentence); `std::env::var(` in settings.rs = 0 (the process collection in `Settings::new()` uses `std::env::vars()`); `pub fn get_.*_config_from` = 12; `pub fn validate_from` = 1.

The RED step for Task 1 (the round-trip test and `read_env_from` unit tests failing to compile because the functions did not exist) was done by the previous executor; its exact compiler text is not reproduced here.

## API drift (make api-surface, baseline not refreshed)

114 added lines, no removed lines. New items:

- `paladin::config::env_utils::EnvLookup<'a>` (type alias), `process_env`, `read_env_from`
- `Settings::new_with(&str, &config::Map<String, String>)`, `Settings::validate_from`
- `Settings::get_{agent_runtime,citadel,file_storage,garrison,herald,queue,sanctum,trace,treasurer,vision,web_server}_config_from` (the 12th, `get_notification_config_from`, is behind `feature = "notifications"` and absent from the baseline build)
- `apply_env_overrides_from` on `EnvOverridable` and on every in-repo impl (provided-method inheritance)

## Deviations from Plan

**1. [Rule 3 - Blocking] Debug-string comparison instead of `assert_eq!` on foreign config types**
- **Found during:** Task 2 tests
- **Issue:** `GarrisonSettings`, `SanctumConfig` and `VisionConfig` live in other crates and do not implement `PartialEq`, so the planned equality checks did not compile.
- **Fix:** compare `format!("{:?}")` of the two values. No change to the other crates (out of scope).
- **Files:** src/config/settings.rs (tests)
- **Commit:** 933b931b

**2. [Orchestrator-approved] Trimmed process-env assertions in one settings.rs test**
- `section_wrappers_return_an_overlaid_copy_and_leave_settings_untouched` set `PALADIN_TRACE_*`, `APP_AGENT_RUNTIME_*` and `APP_WEB_SERVER_*` in the process. Those overlays are converted only by 69-07 and 69-08, so their `_from` getters cannot yet honour a map, while this task requires 0 `set_var`/`remove_var`. The test now keeps the "self is untouched" assertions, passes the same variables through the `_from` getters with a map, and the overlay itself is proven through the garrison, sanctum and vision `_from` getters (new tests). The dropped assertions are listed below.

Otherwise: none. No auth gates. No package changes.

## Known Stubs

None.

## Threat Flags

None. T-69-01 holds: `Settings::new`, every old getter and `validate` delegate with `process_env`, and `process_getters_delegate_to_the_from_getters_with_process_env` pins old-vs-`_from` equality for garrison, sanctum and vision. T-69-02: test maps hold inert literals and are never printed.

## HYG-07 contribution

This plan lays the injection seam (`EnvLookup`, `read_env_from`, `apply_env_overrides_from`, `Settings::*_from`) and removes all env mutation from env_utils.rs and settings.rs tests and from the config round-trip test. The 33 `EnvOverridable` impls and the remaining env-mutating tests are converted by later plans. HYG-07 is not ticked here; 69-17 ticks every HYG requirement.

## Follow-ups for later plans

Assertions dropped from `section_wrappers_return_an_overlaid_copy_and_leave_settings_untouched` (src/config/settings.rs). The test now passes all three variables in its map to the `_from` getters, so the converting plan only has to add the assertion:

| Converting plan | Section | Getter | Variable | Expected value |
| --------------- | ------- | ------ | -------- | -------------- |
| 69-07 | trace | `get_trace_config_from` | `PALADIN_TRACE_PERSIST=true` | `trace.persist == true` (message "PALADIN_TRACE_PERSIST was not overlaid") |
| 69-07 | agent_runtime | `get_agent_runtime_config_from` | `APP_AGENT_RUNTIME_TOKEN_BUDGET_ENABLED=true` | `agent_runtime.token_budget.enabled == true` |
| 69-08 | web_server | `get_web_server_config_from` | `APP_WEB_SERVER_DEV_UI_MERMAID_URL=/static/mermaid.esm.min.mjs` | `web_server.dev_ui.mermaid_url == "/static/mermaid.esm.min.mjs"` |

Currently the test binds these results to `_trace`, `_agent_runtime` and `_web_server`; rename and assert when the impl is converted.

Also for 69-07 and later: `Settings::get_notification_config_from` is cfg-gated on `notifications`; the `_from` getters for queue, file_storage, notification, citadel, herald, treasurer, trace, agent_runtime and web_server only honour the map once their impl overrides `apply_env_overrides_from`.

## Self-Check: PASSED

- 69-01-SUMMARY.md, src/config/env_utils.rs, src/config/settings.rs, tests/config_example_roundtrip.rs exist.
- Commits 21f86ca6 and 933b931b exist.
