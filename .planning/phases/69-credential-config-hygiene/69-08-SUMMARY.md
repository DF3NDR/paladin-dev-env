---
phase: 69-credential-config-hygiene
plan: 08
subsystem: config
tags: [env-injection, EnvLookup, EnvOverridable, run-platform, waypoint, webhooks, web-server, hexagonal]

requires:
  - phase: 69-credential-config-hygiene
    provides: "69-01 seam: EnvLookup, read_env_from, EnvOverridable::apply_env_overrides_from"
provides:
  - "apply_env_overrides_from overrides on RunStoreConfig, RunQueueConfig, RunWorkerConfig, WaypointStoreConfig, WaypointRetentionConfig, SchedulesConfig, WebhooksConfig, AssistantsConfig, RunStreamConfig, WebServerConfig; no read_env or env::var left in their non-test code"
  - "validate_from(&self, EnvLookup) on RunStoreConfig, RunQueueConfig, WaypointStoreConfig (validate() delegates with process_env)"
  - "Map-fed override tests for all ten files; web_server overlay assertion restored in settings.rs"
affects: [69-11, 69-13, 69-14, 69-16, 69-17]

tech-stack:
  added: []
  patterns:
    - "Impl overrides apply_env_overrides_from only; apply_env_overrides is the provided process-lookup delegate"
    - "Test helper overlay(&mut config, &[(name, value)]) builds a HashMap-backed closure and applies it"
    - "validate_from(env) resolves the url_env NAME a backend carries through the lookup; validate() delegates with process_env"

key-files:
  created: []
  modified:
    - src/config/run_store.rs
    - src/config/run_queue.rs
    - src/config/run_worker.rs
    - src/config/waypoint_store.rs
    - src/config/waypoint_retention.rs
    - src/config/schedules.rs
    - src/config/webhooks.rs
    - src/config/assistants.rs
    - src/config/run_stream.rs
    - src/config/web_server.rs
    - src/config/settings.rs

key-decisions:
  - "D-09/D-11: parse and validation rules are untouched; the overlays only change where a value is read from"
  - "validate() on the three store/queue configs read the process env directly (std::env::var(url_env)); added an additive validate_from(env) and made validate() delegate, so the plan's zero-env::var acceptance holds and the tests need no set_var"
  - "Tracer gate pre-approved by user (2026-12-16)"

requirements-completed: []  # HYG-07 contribution recorded below; plan 69-17 (phase gate) ticks every HYG requirement

duration: n/a
completed: 2026-12-16
status: complete
---

# Phase 69 Plan 08: Run-platform, waypoint, schedule, webhook, assistant, stream and web-server overlays Summary

**Ten `EnvOverridable` impls now read an injected `EnvLookup`, and all 65 process-env writes in their tests are gone with every original assertion kept map-fed.**

## Accomplishments

- Task 1 (tracer): `RunStoreConfig`, `RunQueueConfig`, `RunWorkerConfig` override `apply_env_overrides_from` and use `read_env_from`. Their `validate()` also read the process env directly to resolve the variable a postgres/redis backend names; each gained `validate_from(&self, EnvLookup)` and `validate()` delegates with `process_env`.
- Task 2: `WaypointStoreConfig` (same `validate_from` treatment), `WaypointRetentionConfig`, `SchedulesConfig` converted.
- Task 3: `WebhooksConfig`, `AssistantsConfig`, `RunStreamConfig`, `WebServerConfig` converted. `WebServerConfig` gained a map-fed test (`mermaid_url_is_applied_from_the_injected_lookup`); its overlay now honours `Settings::get_web_server_config_from`.
- Every module gained an empty-lookup test and (where the field is parsed) an unparseable-value test; webhooks proves a non-boolean `allow_private` keeps the SSRF guard engaged (T-69-21). Env-only `#[serial]` and `serial_test`/`std::env` imports removed from all nine files that had them.
- Carried follow-up (orchestrator-approved, `src/config/settings.rs`, one test only): `section_wrappers_return_an_overlaid_copy_and_leave_settings_untouched` now asserts `web_server.dev_ui.mermaid_url == "/static/mermaid.esm.min.mjs"` (the `_web_server` binding is gone) and its doc comment no longer says the overlay is pending. No `set_var`/`remove_var` added.

## Task Commits

| Task | Name | Commit |
| ---- | ---- | ------ |
| 1 (tracer) | run_store, run_queue, run_worker overlays read an injected env | af90e5e6 |
| 2 | waypoint and schedules overlays read an injected env | c7adca82 |
| 3 | webhooks, assistants, run_stream, web_server overlays (plus settings.rs follow-up) | a9984fd5 |

## RED runs (map ignored before the impl change)

RED was produced by temporarily reverting only the impls to `apply_env_overrides` + `read_env` (tests already map-fed), then restoring the committed GREEN code.

Task 1, `cargo test -p paladin-ai --lib --offline -- config::run_store config::run_queue config::run_worker`: 16 passed, 4 failed.
- `run_store::env_overrides_select_sqlite_and_postgres`: `left: Disabled, right: Sqlite { path: "sqlite://./data/runs.db" }`
- `run_queue::env_overrides_select_redis_with_default_key_prefix`: `left: InMemory, right: Redis { url_env: "RUN_QUEUE_REDIS_URL", key_prefix: "paladin:run_queue" }`
- `run_queue::env_override_sets_key_prefix`: `left: InMemory, right: Redis { ... key_prefix: "custom:run_queue" }`
- `run_worker::env_overrides_apply_for_every_field`: `left: 4, right: 8`

Task 2, `... config::waypoint_store config::waypoint_retention config::schedules`: 15 passed, 3 failed (`waypoint_store_config_reads_env_overrides`: `left: Disabled, right: Sqlite { path: "sqlite://./data/wp.db" }`; `test_waypoint_retention_config_env_override`; `schedules::env_overrides_apply_for_every_field`).

Task 3, `... config::webhooks config::assistants config::run_stream config::web_server config::settings`: 22 passed, 5 failed (`webhooks::env_overrides_apply_for_every_field`, `assistants::env_override_applies`, `run_stream::env_override_applies` with `left: 1000, right: 2500`, `web_server::mermaid_url_is_applied_from_the_injected_lookup`, and the restored settings assertion `APP_WEB_SERVER_DEV_UI_MERMAID_URL was not overlaid`). The "empty lookup" and "unparseable" tests pass with the old impls by construction (the real environment holds none of these names).

Tracer gate pre-approved by user: the Task 1 verify (tests and clippy) was green after the commit, continued straight on.

## Verification

| Command | Result |
| ------- | ------ |
| `cargo test -p paladin-ai --lib --offline -- config::run_store config::run_queue config::run_worker` | pass (20 passed) |
| `cargo test -p paladin-ai --lib --offline -- config::waypoint_store config::waypoint_retention config::schedules` | pass (18 passed) |
| `cargo test -p paladin-ai --lib config:: --offline` | pass (289 passed, 0 failed) |
| `cargo test -p paladin-ai --doc --offline -- config::run_store config::run_queue config::waypoint_store` | pass (9 passed, includes the three new `validate_from` doc tests) |
| `cargo fmt --all --check` | pass |
| `cargo clippy -p paladin-ai --all-targets --offline -- -D warnings` | pass |
| `bash scripts/check-key-shapes.sh` | pass (0 key shapes) |
| `make api-surface` | FAILS with additive drift only (baseline not refreshed; 69-17 does that) |

Acceptance greps: `set_var|remove_var` in the ten files = 0 (the literal grep initially matched the local name `unset_var`; renamed to `absent_name` so it prints 0); `read_env(` / `env::var(` residue = 0 in each of the ten files; `fn apply_env_overrides_from` in web_server.rs = 1; no `serial` / `serial_test` in any of the ten files.

## API drift (make api-surface, baseline not refreshed)

Additive only. Plan-introduced lines:
- `apply_env_overrides_from(&mut self, EnvLookup<'_>)` on `RunStoreConfig`, `RunQueueConfig`, `RunWorkerConfig`, `WaypointStoreConfig`, `WaypointRetentionConfig`, `SchedulesConfig`, `WebhooksConfig`, `AssistantsConfig`, `RunStreamConfig`, `WebServerConfig` (same provided-method-inheritance lines as 69-01/69-07).
- New public methods: `RunStoreConfig::validate_from`, `RunQueueConfig::validate_from`, `WaypointStoreConfig::validate_from`, each `(&self, EnvLookup<'_>) -> Result<(), String>`.

## Deviations from Plan

**1. [Rule 3 - Blocking] Additive `validate_from` on three configs**
- **Found during:** Task 1
- **Issue:** `RunStoreConfig::validate`, `RunQueueConfig::validate` and `WaypointStoreConfig::validate` call `std::env::var(url_env)` directly, so the plan's zero-`env::var` acceptance and the removal of the `set_var` in their validate tests were unreachable through `apply_env_overrides_from` alone.
- **Fix:** added `validate_from(&self, env: EnvLookup<'_>)` (mirrors the 69-01 `Settings::validate_from` precedent); `validate()` delegates with `process_env`; behaviour and error strings are unchanged. Tests resolve the named variable through a closure.
- **Files:** src/config/run_store.rs, run_queue.rs, waypoint_store.rs
- **Commits:** af90e5e6, c7adca82

**2. [Orchestrator-approved] src/config/settings.rs added to this plan's files** for the carried follow-up above (one test only). Commit a9984fd5.

Otherwise: none. No auth gates. No package changes.

## Known Stubs

None.

## Threat Flags

None. T-69-21: `allow_private`, SSRF and retry settings keep their `bool`/`u32`/`u64` parse rules; every original expected value is kept map-fed and a non-boolean `allow_private` provably leaves the guard engaged. T-69-22: no process-env writes remain in the ten files; no `#[serial]` remains in them. `apply_env_overrides()` and `validate()` still resolve to `process_env`, so production behaviour is unchanged.

## HYG-07 contribution

Converts 10 more of the 33 `EnvOverridable` impls (26 of 33 now, with 69-07) to the injected lookup and removes all 65 process-env writes from their tests (run_store 13, run_queue 13, run_worker 6, waypoint_store 13, waypoint_retention 6, schedules 4, webhooks 6, assistants 2, run_stream 2) with every original assertion kept. No residual `set_var`/`remove_var` or `#[serial]` is left in these files. HYG-07 is not ticked here; 69-17 ticks every HYG requirement.

## Follow-ups for later plans

- 69-11 / 69-14: the store builders still read the `*_URL` variable named by `url_env` from the process env; they can now call `validate_from` / the lookup for the same names.
- 69-13: `get_web_server_config_from` now honours the injected map, so `load_settings_with` can rely on it.

## Self-Check: PASSED

All ten source files and `settings.rs` modified and present; commits af90e5e6, c7adca82 and a9984fd5 exist on the branch.
