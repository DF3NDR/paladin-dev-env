---
phase: 69-credential-config-hygiene
plan: 10
subsystem: config
tags: [treasurer, webhook-secret, env-injection, EnvLookup, fail-closed, hmac]

requires:
  - phase: 69-credential-config-hygiene
    provides: "69-01 seam: EnvLookup, process_env, read_env_from, EnvOverridable::apply_env_overrides_from"
provides:
  - "TreasurerConfig and CadenceConfig override apply_env_overrides_from and read only the lookup"
  - "An empty APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET is ignored before assignment (HYG-03, D-01)"
  - "AllowanceConfig::resolve refuses a webhook secret containing ${ on the final, post-overlay value (HYG-02, D-02, D-03)"
  - "CadenceConfig::validate_from and TreasurerConfig::validate_from (validate() delegates with process_env)"
  - "Docs, example config and derived full fixture say the placeholder is refused at boot"
affects: [69-11, 69-13, 69-16, 69-17]

tech-stack:
  added: []
  patterns:
    - "Env value filtered for empty BEFORE assignment so an empty override cannot erase a file value"
    - "Fail-closed refusal on the final value, message names key and variable, never the value"
    - "Test helper overlay(&mut config, &[(name, value)]) feeds a HashMap-backed lookup"

key-files:
  created: []
  modified:
    - src/config/treasurer.rs
    - config.example.yml
    - tests/fixtures/config/config.example.full.yml
    - docs/src/getting-started/configuration.md
    - docs/src/architecture/treasurer.md
    - docs/src/deployment-topologies/http-service-host.md

key-decisions:
  - "D-01: empty env secret is treated as not set (filtered before assignment); a whitespace-only value is still a value (FA-69-10-b)"
  - "D-02/D-03: the `${` refusal lives in AllowanceConfig::resolve, so it is judged on the post-overlay value through the existing validate() call paths with no new plumbing"
  - "Tracer gate pre-approved by user (2026-12-16)"

requirements-completed: []  # HYG-02, HYG-03, HYG-07 contribution recorded below; plan 69-17 (phase gate) ticks every HYG requirement

duration: n/a
completed: 2026-12-16
status: complete
---

# Phase 69 Plan 10: Treasurer webhook secret fails closed Summary

**The Treasurer webhook secret can no longer become a literal `${...}` HMAC key (refused at boot on the final value) and an empty env variable no longer erases a YAML secret; both Treasurer `EnvOverridable` impls now read an injected lookup and the module's tests touch no process environment.**

## Accomplishments

- Task 1 (tracer): `apply_env_overrides_from` on `TreasurerConfig` and `CadenceConfig`. The secret is read with `read_env_from::<String>` and filtered for non-empty before assignment, still only when a webhook exists. `AllowanceConfig::resolve` refuses any secret containing `${` (exact, embedded, partial; a lone `$` or `{` passes) with a message naming `treasurer.allowance.webhook.secret` and `APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET`, never the value. Judged after the overlay: a placeholder in YAML plus a real env value boots; a placeholder arriving from the env is refused. Module, field and `resolve` docs updated.
- Task 2: every remaining env-mutating test (currency, warn_at, three cadence override tests, the unset `url_env` test) is map-fed through `overlay(...)`; all original expected values kept. `std::env` import removed.
- Task 3: example config, derived full fixture, `configuration.md` (table row and prose), `architecture/treasurer.md` and `http-service-host.md` say the placeholder is refused at boot and describe the literal-value or env-variable patterns and the empty-variable rule.

## Task Commits

| Task | Name | Commit |
| ---- | ---- | ------ |
| 1 (tracer) | Webhook secret fails closed on placeholder and empty override | 53f38dc2 |
| 2 | Treasurer overlay tests use an injected env | 4e126868 |
| 3 | Docs say the placeholder is refused at boot | f179d104 |

Tracer gate pre-approved by user (2026-12-16): after committing Task 1 the verify (57 treasurer tests, clippy `-D warnings`) was green, so execution continued straight on.

## RED run (Task 1)

Tests were written map-fed through `apply_env_overrides_from` first. At that point `TreasurerConfig` did not override it, so the map was ignored (provided default, no process variable set) and the refusal did not exist. `cargo test -p paladin-ai --lib config::treasurer --offline`: 52 passed, 5 failed.

- `env_override_allowance_webhook_secret_only_with_a_webhook`: `left: None, right: Some("from-env")`
- `empty_env_operator_webhook_secret_is_treated_as_absent`: `a non-empty env value still overrides (unchanged behaviour)  left: Some("from-yaml") right: Some("from-env")`
- `env_sourced_placeholder_webhook_secret_is_refused`: `an env placeholder is refused: ()`
- `webhook_secret_refuses_a_dollar_brace_anywhere_and_never_echoes_it`: `a ${ secret is refused: ()`
- `yaml_env_placeholder_is_not_expanded`: `a placeholder secret is refused: ()`

None of these failure lines print a secret value. After GREEN: 57 passed, 0 failed (58 after Task 2).

## Verification

| Command | Result |
| ------- | ------ |
| `cargo test -p paladin-ai --lib config::treasurer --offline` | pass (58 passed; filtered run is not vacuous) |
| `cargo test -p paladin-ai --lib config:: --offline` | pass (307 passed) |
| `cargo test -p paladin-ai --doc --offline treasurer` | pass (20 passed, includes the two new `validate_from` doc tests) |
| `cargo clippy -p paladin-ai --all-targets --offline -- -D warnings` | pass |
| `cargo fmt --all --check` | pass |
| `cargo test -p paladin-ai --test config_example_roundtrip --offline` | pass (16 passed) |
| `make check-doc-config` | pass (164 YAML blocks, 0 failed) |
| `make check-doc-models` | pass |
| `bash scripts/check-key-shapes.sh` | pass (0 key shapes) |
| `make api-surface` | FAILS with additive drift only (baseline not refreshed; 69-17 does that) |

Acceptance greps: `grep -c 'treasurer.allowance.webhook.secret is an unexpanded' src/config/treasurer.rs` = 1; `set_var|remove_var` (non-comment) = 0 (a local name `unset_var` matched the grep and was renamed `absent_name`, as in 69-08); `read_env(` / `env::var(` = 0; `#[test]`/`#[tokio::test]` count 55 at the parent of Task 1, 58 now (no test deleted); `s3cret` appears only as an accepted input; `refused at boot` is present in each of the four docs/example files (and once in the fixture).

## API drift (make api-surface, baseline not refreshed)

Additive only. Introduced by this plan: `CadenceConfig::validate_from(&self, EnvLookup<'_>) -> Result<(), String>` and `TreasurerConfig::validate_from(&self, EnvLookup<'_>) -> Result<(), String>`. The `apply_env_overrides_from` lines for the two impls are the same provided-method-inheritance lines as in earlier plans.

## Deviations from Plan

**1. [Rule 3 - Blocking] Additive `validate_from` on `CadenceConfig` and `TreasurerConfig`**
- **Found during:** Task 2
- **Issue:** `CadenceConfig::validate` reads the process environment (`std::env::var_os(url_env)`), so `validate_rejects_an_unset_url_env_naming_the_variable` could only run by calling `set_var`/`remove_var`.
- **Fix:** `validate_from(&self, EnvLookup<'_>)` on both types (precedent: 69-08); `validate()` delegates with `process_env`; error strings unchanged. The test resolves the named variable through a closure and also checks `TreasurerConfig::validate_from` threads the lookup. One edge: the check was `var_os(..).is_none()` and is now `env(..).is_none()` through `process_env` (`std::env::var(..).ok()`), so a non-Unicode URL value now counts as unset at boot. The Redis builders already read it with `std::env::var`, so a non-Unicode value failed there anyway; the failure now happens earlier with the existing message.
- **Files:** src/config/treasurer.rs
- **Commit:** 4e126868 (the Task 2 commit)

**2. [Judgement] Two `#[serial]` attributes kept**
- `v0_10_config_resolves_treasurer_inert` and `example_config_treasurer_block_round_trips_to_default` still carry `#[serial]` (and `serial_test::serial` stays imported). The first calls `Settings::load_from_file`, which reads the process environment, so it still needs to run apart from env-mutating tests in other modules that later plans convert. The second loads `config.example.yml` by relative path; I did not establish why it was serial and left it. Neither mutates the environment. 69-17 can drop them once no env mutation remains in the lib test binary.

Otherwise: none. No auth gates. No package changes.

## Known Stubs

None.

## Threat Flags

None new. T-69-26 (placeholder as HMAC key): refused at boot on the final value, pinned by `yaml_env_placeholder_is_not_expanded`, `webhook_secret_refuses_a_dollar_brace_anywhere_and_never_echoes_it`, `env_sourced_placeholder_webhook_secret_is_refused`. T-69-27 (empty override downgrades to unsigned): pinned by `empty_env_operator_webhook_secret_is_treated_as_absent`. T-69-28 (refusal text): tests assert the message contains neither the placeholder name nor the surrounding secret text.

## HYG-02 / HYG-03 / HYG-07 contribution

- HYG-02: webhook secret `${` refusal on the final value, prose updated in all six places the plan listed.
- HYG-03: empty `APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET` is ignored, YAML secret survives, no warning line (D-01).
- HYG-07: both Treasurer impls (`TreasurerConfig`, `CadenceConfig`) read the lookup and all 32 process-env mutations in `treasurer.rs` are gone. No requirement is ticked here; 69-17 ticks every HYG requirement.

## Follow-ups for later plans

- 69-13: `Settings::validate_from` (src/config/settings.rs:212) calls `get_treasurer_config_from(env).validate()`. It should call `.validate_from(env)` so the cadence `url_env` check honours the injected lookup too. Left alone here because settings.rs is outside this plan's file list.
- 69-11: the `operator_webhook_secret_warning_line` doc comment in `run_api_wiring.rs` still describes the old empty-value behaviour (as the plan noted).
- 69-17: CHANGELOG line 163 and `MIGRATION.md:324` describe the old behaviour; write the new MIGRATION row and refresh the api-surface baseline.
- FA-69-10-a/b stay unresolved by design: no edge truth beyond the behaviour list; a whitespace-only env value is still a value.

## Self-Check: PASSED

- src/config/treasurer.rs, config.example.yml, tests/fixtures/config/config.example.full.yml and the three docs pages exist and carry the edits.
- Commits 53f38dc2, 4e126868 and f179d104 exist on the branch.
