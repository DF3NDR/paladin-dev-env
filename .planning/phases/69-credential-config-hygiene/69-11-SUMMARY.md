---
phase: 69-credential-config-hygiene
plan: 11
subsystem: server-wiring
tags: [env-injection, EnvLookup, EnginePortSource, run-api-wiring, hermetic-tests, webhook-secret, hygiene]

requires:
  - phase: 69-credential-config-hygiene
    provides: "69-01 seam (EnvLookup, process_env, get_treasurer_config_from, apply_env_overrides_from); 69-06 role-aware build_run_api_for_role; 69-10 placeholder refusal in AllowanceConfig::resolve"
provides:
  - "run_api_wiring.rs holds zero process-env writes (36 at HEAD removed) and no #[serial] key group"
  - "hermetic_settings(): a literal llm.openai key plus an explicit default provider in Settings, so the real provider port builds with no process env (RESEARCH A2 settled)"
  - "EnvLookup carried by crate-private EnginePortSource<'a>; the five url_env store builders resolve their URL variable through it"
  - "build_treasury_ledger_with_env / build_treasury_notices_with_env (pub(crate)); the public builders keep their signatures and pass process_env"
  - "operator_webhook_secret_warning_line docs say a placeholder secret is refused at boot"
affects: [69-12, 69-17]

tech-stack:
  added: []
  patterns:
    - "Hermetic provider key: a literal key in the test Settings llm block, default provider named explicitly so the factory never probes the process"
    - "Crate-private seam struct carries the env lookup; public entry points pass process_env"
    - "Public builder kept, pub(crate) *_with_env sibling takes the lookup"

key-files:
  created: []
  modified:
    - src/infrastructure/web/run_api_wiring.rs

key-decisions:
  - "A2 settled: a literal llm.openai.api_key in Settings suffices; no env lookup is needed on EnginePortSource for the provider key"
  - "EnginePortSource gained `env` anyway, for the url_env builders, the treasurer overlay (get_treasurer_config_from) and the engine overlay (apply_env_overrides_from)"
  - "The *_with_env siblings of the two public treasury builders are pub(crate), not pub, so this plan adds no public API"
  - "Tracer gate pre-approved by user (2026-12-16)"

requirements-completed: []  # HYG-07 and HYG-02 contributions recorded below; plan 69-17 (phase gate) ticks every HYG requirement

coverage:
  - id: D1
    description: "The 16 OPENAI_API_KEY wiring tests build a real provider port from a literal key in Settings, write no process env and share no serial group"
    requirement: "HYG-07"
    verification:
      - kind: unit
        ref: "cargo test -p paladin-ai --features web-server --lib run_api_wiring --offline -- --test-threads=8 (70 passed, OPENAI_API_KEY unset)"
        status: pass
    human_judgment: false
  - id: D2
    description: "The five url_env store builders read their variable through an injected lookup; missing variable fails closed naming the variable and never a value; public builders still read the process"
    requirement: "HYG-07"
    verification:
      - kind: unit
        ref: "run_api_wiring::tests::{postgres_url_variable_is_resolved_through_the_lookup, postgres_url_variable_missing_from_the_lookup_fails_closed_naming_it, redis_url_variable_is_resolved_through_the_lookup, public_treasury_builders_still_read_the_process_and_siblings_read_the_lookup}; run with and without storage-postgres,redis-queue"
        status: pass
    human_judgment: false
  - id: D3
    description: "operator_webhook_secret_warning_line documentation no longer says a placeholder is silently accepted; it says it is refused at boot"
    requirement: "HYG-02"
    verification:
      - kind: command
        ref: "grep -c 'refused at boot' src/infrastructure/web/run_api_wiring.rs (2)"
        status: pass
    human_judgment: false

duration: ~45min
completed: 2026-12-16
status: complete
---

# Phase 69 Plan 11: Run-API wiring reads an injected environment Summary

**`run_api_wiring.rs` no longer touches the process environment in tests (36 writes and the named `serial` key group gone): a literal provider key in `Settings` builds the real port, and the five `url_env` store builders read their URL variable through an `EnvLookup` carried by `EnginePortSource` that production fills from the process.**

## Accomplishments

- Task 1 (tracer): `hermetic_settings()` (a literal `llm.openai` key, `default_provider: "openai"` named so the factory never probes the process for a default). `allowance_settings` builds on it. The 16 tests that set and removed `OPENAI_API_KEY` lost both, and the `paladin_run_api_wiring_openai_api_key` serial attribute (15 uses) is gone with them.
- Task 2: `EnvLookup<'_>` parameter on `build_postgres_quartet`, `build_postgres_treasury_ledger`, `build_postgres_treasury_notices`, `build_postgres_run_trace_store` and `build_redis_run_queue` (feature-off twins take `_env`). `build_treasury_ledger` and `build_treasury_notices` stay public with unchanged signatures and delegate to `pub(crate)` `*_with_env` siblings with `&process_env`. `EnginePortSource<'a>` carries `env`; `build_run_api_for_role` passes `&process_env`. The body of `build_run_api_with_engine_port` also reads the treasurer overlay (`get_treasurer_config_from`) and the engine overlay (`apply_env_overrides_from`) through the lookup.
- The `operator_webhook_secret_warning_line` doc comment (and the matching test comment) now say a `${...}` placeholder is refused at boot by `AllowanceConfig::resolve` (HYG-02, 69-10), that an empty `APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET` is ignored so a YAML secret survives it (HYG-03), and that the line never echoes a secret. The silent-with-a-secret test is kept.

## A2 spike result (RESEARCH A2, FA-69-11-a)

`sqlite_and_in_memory_wires_three_tasks_and_every_state_field` was changed alone: `llm.openai.api_key` set to `sk-test-run-api-wiring-hermetic` in its `Settings`, env set/remove and serial attribute deleted. Run with `env -u OPENAI_API_KEY` (the container holds no `OPENAI_API_KEY`/`DEFAULT_LLM*` variable either): **passed** (1 passed). The route taken is therefore the first one: a literal key in `Settings`, no env lookup threaded for the provider key. One addition was needed beyond the key: `default_provider: Some("openai")`, because `default_provider_name` otherwise calls `LlmProviderFactory::get_default_provider()`, which probes the process env directly. Applied to the other 15 tests; all pass.

## Task Commits

| Task | Name | Commit |
| ---- | ---- | ------ |
| 1 (tracer) | Run-API wiring tests take the provider key from Settings, not the process | 846b536a |
| 2 | Store builders read an injected env; warning doc says placeholders are refused | af9815b8 |

Tracer gate pre-approved by user (2026-12-16): the Task 1 verify (tests with `--test-threads=8` and clippy `-D warnings`, both with `--features web-server`) was green on the committed tree, so execution continued straight on.

## TDD note

Task 1: the spike was the RED/GREEN probe (settled A2). Task 2: the production seam (the `env` parameters) was written before the new tests, so no compile-failure RED run was captured. The default build cannot demonstrate a behavioural RED for the builders in any case: without `storage-postgres` / `redis-queue` the builders never read the variable (they name the missing feature), so the lookup tests assert properties that hold in both builds and the builders' real read path was proved by running the same tests with `--features web-server,storage-postgres,redis-queue` (68 passed). This is a deviation from strict test-first order, recorded below.

## Verification

| Command | Result |
| ------- | ------ |
| `env -u OPENAI_API_KEY cargo test -p paladin-ai --features web-server --lib run_api_wiring --offline -- --test-threads=8` | pass (70 passed, 0 failed) |
| `env -u OPENAI_API_KEY cargo test -p paladin-ai --features web-server,storage-postgres,redis-queue --lib run_api_wiring --offline -- --test-threads=8` | pass (68 passed, 0 failed; the two gate modules are compiled out in this build) |
| `cargo clippy -p paladin-ai --features web-server --all-targets --offline -- -D warnings` | pass |
| `cargo clippy -p paladin-ai --all-targets --offline -- -D warnings` | pass |
| `cargo clippy -p paladin-ai --features web-server,storage-postgres,redis-queue --all-targets --offline -- -D warnings` | pass |
| `cargo fmt --all --check` | pass |
| `bash scripts/check-key-shapes.sh` | OK, 0 credential key shapes |
| `make api-surface` | fails on drift from earlier 69 plans only; no line mentions `run_api_wiring`, `build_treasury_*` or `EnginePortSource` (module is behind `web-server`, absent from the default-feature baseline) |

Acceptance greps: `set_var|remove_var` outside comments = 0; `std::env::var(url_env)` = 0; `refused at boot` = 2; `paladin_run_api_wiring_openai_api_key` = 0; `serial` = 0; `OPENAI_API_KEY` = 1 (a doc sentence in `hermetic_settings`).

## API drift (make api-surface, baseline not refreshed)

None from this plan. The new items are all crate-private or `pub(crate)` (`EnginePortSource<'a>.env`, `build_treasury_ledger_with_env`, `build_treasury_notices_with_env`) or sit in a feature-gated module the baseline does not cover; public signatures of `build_run_api`, `build_run_api_with_cadence`, `build_run_api_for_role`, `build_treasury_ledger`, `build_treasury_notices` are unchanged.

## Deviations from Plan

**1. [Rule 3 - Blocking] Plan verify commands ran 0 tests without the feature**
- **Found during:** Task 1 (known from 69-06)
- **Issue:** `cargo test -p paladin-ai --lib run_api_wiring` without `--features web-server` runs 0 tests.
- **Fix:** every cargo test and clippy command was run with `--features web-server`; a second matrix with `storage-postgres,redis-queue` covers the builders' real read path.
- **Files modified:** none (commands only)

**2. [Rule 1 - Bug] A redis URL that parses makes the feature-on test hang**
- **Found during:** Task 2, feature-on run
- **Issue:** the first draft of the redis lookup test used `redis://unused:6379`; with `redis-queue` on, `ConnectionManager::new` retried for over a minute.
- **Fix:** the test value is a deliberately unparsable string, so the connect attempt fails at once (and the storage crate's own redaction prints no value). The postgres test still uses `postgres://unused/db` and fails fast.
- **Commit:** af9815b8

**3. [Minor] `*_with_env` siblings are `pub(crate)`, not `pub`**
- The plan allowed a sibling for any `pub` builder; keeping the siblings crate-private adds no public API.

**4. [Minor] Test-first order not followed for the Task 2 production seam** (see TDD note above).

**Total deviations:** 4 (1 blocking command fix, 1 test bug, 2 minor). **Impact:** none on scope; behaviour matches the plan.

## Known Stubs

None.

## Threat Flags

None. T-69-29 mitigated (missing-variable error names the variable only; lookup tests assert the URL value is absent for postgres, redis and both treasury builders). T-69-30 mitigated (public signatures unchanged; production passes `process_env`; `public_treasury_builders_still_read_the_process_and_siblings_read_the_lookup` pins that).

## HYG-07 / HYG-02 contribution

HYG-07: the file with the most process-env writes (36: 32 `OPENAI_API_KEY`, 4 test URL variables) now writes none, loses its named `serial` key group, and reads the environment only through a lookup that production fills from the process. HYG-02: the webhook-secret warning documentation no longer describes a silently accepted placeholder. Neither requirement is ticked here; 69-17 ticks every HYG requirement.

## Follow-ups for later plans

- No `#[serial]` remains in this file, so nothing here needs handing to 69-12 for `crates/paladin-llm/src/provider_factory.rs` (the carried constraint never bit: the literal-key route needs no env write). `LlmProviderFactory::create_from_config` still reads the process for a key-less block, and `paladin_port_from_settings_with_cadence` still reads the treasurer overlay with `get_treasurer_config()`; both are reads only and neither can race a writer now that no test writes.
- Observation, not changed: some tests in this file drive an agent run through the real provider port with the dummy key and attempt connections (3 refused connections seen per run) to api.openai.com (refused by this container's proxy, harmless to the result). A later plan could give those tests the scripted `CannedAnswerPaladinPort`.
- 69-17: nothing to refresh in the API baseline for this plan.

## Self-Check: PASSED

- `src/infrastructure/web/run_api_wiring.rs` exists and carries the changes.
- Commits 846b536a and af9815b8 exist on the branch.
