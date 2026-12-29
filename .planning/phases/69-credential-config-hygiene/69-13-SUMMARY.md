---
phase: 69-credential-config-hygiene
plan: 13
subsystem: server-boot-and-cadence
tags: [env-injection, EnvLookup, load_settings_with, build_cadence_with_env, FacadeProvisioner, hermetic-tests, hygiene]

requires:
  - phase: 69-credential-config-hygiene
    provides: "69-01 seam (EnvLookup, process_env, Settings::*_from, validate_from); 69-06 role-aware run(); 69-07/69-08 trace, agent_runtime and web_server overlays; 69-10 TreasurerConfig/CadenceConfig validate_from; 69-11 hermetic provider key in Settings (A2)"
provides:
  - "bin-private load_settings_with(config_path, env) in paladin-server; load_settings delegates with process_env; OverlayEnvGuard, OVERLAY_PREFIXES and with_overlay_env are deleted"
  - "paladin::infrastructure::cadence::build_cadence_with_env(config, env) (additive public); build_cadence delegates with process_env"
  - "crate-private CadenceConfig::policy_from(env); policy() delegates with process_env"
  - "FacadeProvisioner carries a crate-private lookup (process_env in production, #[cfg(test)] with_env)"
  - "Settings::validate_from threads the injected lookup into TreasurerConfig::validate_from (carried follow-up from 69-10)"
  - "six files (and the carried settings.rs change) free of process-env writes"
affects: [69-14, 69-15, 69-16, 69-17]

tech-stack:
  added: []
  patterns:
    - "Bin-private *_with(config_path, env) body with the public/private entry point delegating process_env"
    - "Crate-private lookup field on a long-lived provisioner, defaulting to process_env, replaced by a #[cfg(test)] setter"
    - "Recording lookup: an empty injected env that also captures every name asked for, to keep an enumerated variable list exact"

key-files:
  created: []
  modified:
    - src/bin/paladin-server.rs
    - tests/integration/v0_9_config_boot_test.rs
    - src/infrastructure/cadence.rs
    - src/infrastructure/web/facade_provisioner.rs
    - tests/integration/e2e_platform_api_test.rs
    - tests/unit/settings_config_test.rs
    - src/config/settings.rs
    - src/config/treasurer.rs

key-decisions:
  - "D-09: load_settings_with takes EnvLookup and runs the three overlays, the treasurer check and Settings::validate_from through it; load_settings is the only process-env entry point"
  - "D-11: build_cadence_with_env is additive public; build_cadence keeps its signature"
  - "Provisioner route: crate-private lookup field (the plan's first option), because provision() itself validates the cadence url_env and with_treasurer builds the wiring, so the variable is read on both paths"
  - "Tracer gate pre-approved by user (2026-12-16)"

requirements-completed: []  # HYG-07 contribution recorded below; plan 69-17 (phase gate) ticks every HYG requirement

duration: n/a
completed: 2026-12-16
status: complete
---

# Phase 69 Plan 13: Server boot, cadence and the last config-consumer tests read an injected env Summary

**`paladin-server` judges its boot configuration through `load_settings_with(path, env)` and no longer needs the snapshot-and-restore `OverlayEnvGuard`; cadence and the facade provisioner resolve the Redis URL variable through a lookup; and six files (33 + 7 + 4 + 3 + 3 + 2 env mutations) plus the 69-10 follow-up are free of process-env writes.**

## Accomplishments

- Task 1 (tracer): `load_settings_with` holds today's body with `get_trace_config_from`, `get_agent_runtime_config_from`, `get_web_server_config_from`, `get_treasurer_config_from(env).validate_from(env)` and `Settings::validate_from(env)`; `load_settings` delegates with `process_env` and its doc comment says the overlays come from the injected lookup (DF-26). The guard, its prefix constant and its helper are gone along with every env-only `#[serial]` in the bin. New tests: an invalid `APP_TREASURER_CURRENCY` from the injected env is refused with the treasurer message (T-69-34), and `load_settings` agrees with `load_settings_with` over `process_env`. `apply_env_overrides_is_a_no_op_with_no_app_vars` now drives all nine platform structs through `apply_env_overrides_from` with an empty recording lookup and asserts every name they asked for is in `ALL_PLATFORM_APP_ENV_VARS` (the list stays exact; it did).
- Carried follow-up from 69-10 (own commit): `Settings::validate_from` calls `get_treasurer_config_from(env).validate_from(env)`, with a test that a `url_env` variable present only in the map is valid, absent is refused naming the variable, and the value is never echoed.
- Task 2: `build_cadence_with_env` (rustdoc with the fail-closed and no-echo contract and a doc test); `build_cadence` delegates. `FacadeProvisioner` gained a crate-private `env` field (`Arc<dyn Fn + Send + Sync>`, `process_env` by default) used by `with_treasurer` (wiring build) and `provision` (cadence validation); a `#[cfg(test)] with_env` setter supplies the map. The `hunter2` assertions survive in the provisioner and cadence tests, URL now map-supplied, plus two new no-echo cases (an unresolved variable whose lookup holds a different variable). The e2e platform test builds its `Settings` with `llm.openai.api_key` and `base_url = <mockito url>` and a named default provider; its 4 env writes are gone.
- Task 3: all 17 tests in `settings_config_test.rs` call `Settings::get_*_config_from` with a map (an empty map for the "unset" and default cases, including the file-load regression), original expected values unchanged, the env snapshot helper and every `#[serial]` removed.

## Task Commits

| Task | Name | Commit |
| ---- | ---- | ------ |
| carried | Settings::validate_from threads the lookup into the cadence check | 2f27f7ed |
| 1 (tracer) | paladin-server loads settings from an injected env; drop OverlayEnvGuard | 14c0c962 |
| 2 | Cadence and provisioner read an injected env | e1cab848 |
| 3 | Settings integration tests use an injected env | b800f53b |

Tracer gate pre-approved by user (2026-12-16): after committing Task 1 the verify (39 bin tests, 9 `v0_9_config_boot` tests, clippy `-D warnings`, all with `--features web-server`) was green on the committed tree, so execution continued straight on.

## RED runs

- Task 1: the bin overlay tests were rewritten to call `load_settings_with` first. `cargo test -p paladin-ai --features web-server --bin paladin-server --offline --no-run`: `error[E0425]: cannot find function load_settings_with in this scope` (two sites: the test helper and the delegate test), `error: could not compile paladin-ai (bin "paladin-server" test) due to 2 previous errors`.
- Carried follow-up: with the old `.validate()` call restored and the new test in place, `cargo test -p paladin-ai --lib --offline validate_from_judges`: `left: Err("treasurer.cadence.backend.redis.url_env names env var 'PALADIN_TEST_SETTINGS_VALIDATE_FROM_CADENCE_URL', which is not set")  right: Ok(())`. After restoring the fix: 1 passed.
- Task 2: no compile-failure RED was captured for the new builder (the production seam was written before the cadence tests were converted). A genuine behavioural RED did occur on the feature-on build: `cargo test -p paladin-ai --features web-server,redis-cadence --lib --offline -- infrastructure::cadence::tests::build_cadence_redis_backend_builds` failed with `Error: "treasurer.cadence.backend.redis.url_env names env var 'PALADIN_TEST_CADENCE_BUILD_REDIS_URL', which is not set"` because `CadenceConfig::policy()` re-validates against the process (see Deviation 2). Fixed, then 29 passed with the feature on.
- Task 3: the conversion has no failing-first step to show: the tests assert unchanged behaviour through a different route, and all 17 passed on the first run.

## Provisioner route chosen

The crate-private lookup field (first option in the plan note). Reason: the variable is read on two paths, `with_treasurer` (it builds the cadence wiring through the builder) and `provision` (it re-validates `treasurer.cadence` with a process read), so dropping the write and supplying the URL elsewhere was not possible. The field defaults to `Arc::new(process_env)`; `with_env` is `#[cfg(test)]`, so no public API is added and production reads the process exactly as before. `FacadeProvisioner::new`, `from_settings`, and the free `paladin_port_from_settings_*` functions (which still call `build_cadence` and so read the process) are unchanged; those functions were outside this plan's scope.

## Verification

| Command | Result |
| ------- | ------ |
| `cargo test -p paladin-ai --features web-server --bin paladin-server --offline` | pass (39 passed) |
| `cargo test -p paladin-ai --features web-server --test v0_9_config_boot --offline` | pass (9 passed) |
| `cargo test -p paladin-ai --features web-server --lib --offline -- cadence facade_provisioner` | pass (42 passed) |
| `cargo test -p paladin-ai --features web-server,redis-cadence --lib --offline -- infrastructure::cadence infrastructure::web::facade_provisioner` | pass (29 passed; the feature-on build of the cadence tests) |
| `cargo test -p paladin-ai --features web-server --test e2e_platform_api --offline` | pass (1 passed) |
| `cargo test -p paladin-ai --test unit --offline` | pass (442 passed, 11 ignored, 0 failed) |
| `cargo test -p paladin-ai --doc --offline build_cadence` | pass (2 passed, includes the new `build_cadence_with_env` doc test) |
| `cargo clippy -p paladin-ai --all-targets --offline -- -D warnings` | pass |
| `cargo clippy -p paladin-ai --features web-server --all-targets --offline -- -D warnings` | pass |
| `cargo clippy -p paladin-ai --features web-server,redis-cadence --all-targets --offline -- -D warnings` | pass |
| `cargo fmt --all --check` | pass |
| `bash scripts/check-key-shapes.sh` | OK, 0 key shapes |
| `make api-surface` | FAILS on additive drift only (baseline not refreshed; 69-17 does that) |

Acceptance greps: `OverlayEnvGuard|OVERLAY_PREFIXES|with_overlay_env` in the bin = 0; `set_var|remove_var` outside comments across all six listed files plus `settings.rs`/`treasurer.rs` = 0; `fn load_settings_with` = 1; `pub fn build_cadence_with_env` = 1; `#[test]` count in `settings_config_test.rs` 17 before and after; the `hunter2` no-echo assertions exist in `cadence.rs` (3) and `facade_provisioner.rs` (2) and pass. A cadence test name containing `unset_variable` matched the `set_var` grep and was renamed `..._unresolved_variable_...` (the same precedent as 69-08 and 69-10).

## API drift (make api-surface, baseline not refreshed)

One line added by this plan: `pub fn paladin::infrastructure::cadence::build_cadence_with_env(&CadenceConfig, EnvLookup<'_>) -> Result<Option<CadenceWiring>, String>`. Everything else the target reports comes from earlier plans (`validate_from` on `RunQueueConfig`, `RunStoreConfig`, `WaypointStoreConfig`, `CadenceConfig`, `TreasurerConfig`, `Settings`, and the `*_from` getters). `policy_from` is `pub(crate)`, the provisioner lookup and `with_env` are crate-private, and `load_settings_with` is bin-private, so none appear.

## Deviations from Plan

**1. [Rule 3 - Blocking] Plan verify commands ran 0 tests without the feature**
- **Issue:** `v0_9_config_boot`, `e2e_platform_api` and the bin require `web-server` (cargo refuses `e2e_platform_api` outright; `v0_9_config_boot` is `#![cfg(feature = "web-server")]`; the `facade_provisioner` tests are behind it too). The plan's `cargo test --test v0_9_config_boot` without the feature would run nothing.
- **Fix:** every cargo test and clippy command was run with `--features web-server`; the cadence and provisioner tests were additionally run with `redis-cadence`.

**2. [Rule 3 - Blocking] `CadenceConfig::policy_from` added (file outside the plan list)**
- **Found during:** Task 2, feature-on test run
- **Issue:** `CadenceConfig::policy()` re-runs `validate()` against the process environment, so with `redis-cadence` on, `build_cadence_with_env` passed its own `validate_from(env)` and then failed inside `config.policy()` for a URL variable that only the lookup held. The previously passing feature-on test `build_cadence_redis_backend_builds_without_connecting` failed. Default builds never reach that call for a Redis backend, so only the feature-on run exposed it.
- **Fix:** crate-private `CadenceConfig::policy_from(&self, env)` in `src/config/treasurer.rs`; `policy()` delegates with `process_env`; the three `policy()` calls in `cadence.rs` use `policy_from(env)`. A treasurer unit test pins it. `src/config/treasurer.rs` is not in the plan's `files_modified`; the change is additive and crate-private.
- **Commit:** e1cab848

**3. [Minor] Test-first order not followed for the Task 2 production seam** (see RED runs).

**4. [Minor] `get_treasurer_config_from(env).validate_from(env)` in `load_settings_with` instead of the plan's `.validate()`**, per the carried follow-up, so the cadence `url_env` check honours the lookup at the standalone treasurer check as well.

Otherwise: none. No auth gates. No package changes.

## Remaining set_var / remove_var calls

None in any file this plan touched. (`CADENCE_REDIS_TEST_URL` at `cadence.rs` is still read with `std::env::var` to decide whether the live-Redis test runs; the plan said to leave that read.)

## Known Stubs

None.

## Threat Flags

None new. T-69-34 (boot validation): `load_settings` delegates with `process_env`; tests pin refusal of a zero trace capacity (file and env), an invalid agent_runtime value, and an invalid treasurer currency from the injected env, through the same `load_settings_with` path. T-69-35 (cadence/provisioner errors): the `hunter2` userinfo is supplied by map in the without-feature builder test and the provisioner test, and an unresolved-variable case checks neither error echoes a URL held under a different variable. T-69-SC: no package added.

## HYG-07 contribution

HYG-07: the snapshot-and-restore env guard (and its prefix constant and helper) that D-09 makes unnecessary is deleted; the server's boot judgement and the cadence/provisioner wiring read only an injected lookup (process in production); and the last config-consumer tests (`settings_config_test.rs` 33 mutations, `cadence.rs` 7, `v0_9_config_boot_test.rs` 3, `paladin-server.rs` 3, `e2e_platform_api_test.rs` 4, `facade_provisioner.rs` 2) are free of process-env writes. No `#[serial]` remains in the converted files that was protecting an env write. HYG-07 is not ticked here; 69-17 ticks every HYG requirement.

## Follow-ups for later plans

- 69-17: refresh the api-surface baseline (the one line above plus earlier plans' drift).
- The free functions `paladin_port_from_settings_with_ledger` / `_with_cadence` in `facade_provisioner.rs` still call `build_cadence` and `settings.get_treasurer_config()`, which read the process. They hold no env write and no test writes the process now, so nothing races; a later plan may thread a lookup through them if wanted.
- `#[serial]` on `v0_10_config_resolves_treasurer_inert` and `example_config_treasurer_block_round_trips_to_default` (carried from 69-10) can be reviewed by 69-16/69-17 once no env mutation remains in the lib test binary.

## Self-Check: PASSED

- src/bin/paladin-server.rs, src/infrastructure/cadence.rs, src/infrastructure/web/facade_provisioner.rs, src/config/settings.rs, src/config/treasurer.rs, tests/integration/v0_9_config_boot_test.rs, tests/integration/e2e_platform_api_test.rs, tests/unit/settings_config_test.rs exist and carry the changes.
- Commits 2f27f7ed, 14c0c962, e1cab848 and b800f53b exist on the branch.
