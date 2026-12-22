---
phase: 69-credential-config-hygiene
plan: 09
subsystem: config
tags: [env-injection, EnvLookup, EnvOverridable, notifications, file-storage, herald, citadel, queue, thiserror, hexagonal]

requires:
  - phase: 69-credential-config-hygiene
    provides: "69-01 seam: EnvLookup, process_env, read_env_from, EnvOverridable::apply_env_overrides_from, Settings::get_notification_config_from"
provides:
  - "NotificationSetupError::ChannelAdaptersNotWired (#[non_exhaustive], thiserror) returned by notification setup for an explicit opt-in"
  - "private notifications_opted_in(settings, env) and init_notification_service_with(settings, message_service, env); create_message_service_config_from(settings, env)"
  - "apply_env_overrides_from overrides on NotificationConfig, FileStorageConfig, HeraldConfig, CitadelConfig, QueueConfig; no process-env read or write left in the six files"
affects: [69-11, 69-13, 69-16, 69-17]

tech-stack:
  added: []
  patterns:
    - "Impl overrides apply_env_overrides_from only; apply_env_overrides is the provided process-lookup delegate"
    - "Test helper overlay(&mut config, &[(name, value)]) builds a HashMap-backed closure and applies it"
    - "Private *_with(.., env) twin holds the body; the old entry point delegates with &process_env"

key-files:
  created: []
  modified:
    - src/config/notifications.rs
    - src/config/setup/service_runner.rs
    - src/config/file_storage.rs
    - src/config/herald.rs
    - src/config/citadel.rs
    - src/config/queue.rs

key-decisions:
  - "D-15 as amended by D-20: only an explicit opt-in is refused (settings.notifications Some with enabled: true, or APP_NOTIFICATIONS_ENABLED parsing as true; the env value wins over the file exactly as the overlay does). No notifications block, or enabled: false, boots as today"
  - "The implicit-default path now logs one warn! that channel adapters are not wired (replacing the old info! line); the adapter-wrapper TODO is deleted"
  - "NotificationSetupError and its opt-in test are gated on feature = notifications, like the service they guard"
  - "D-09/D-11: parse rules are untouched; the overlays only change where a value is read from"
  - "Tracer gate pre-approved by user (2026-12-16)"

requirements-completed: []  # HYG-09 and HYG-07 contribution recorded below; plan 69-17 (phase gate) ticks every HYG requirement

duration: n/a
completed: 2026-12-16
status: complete
---

# Phase 69 Plan 09: Notifications opt-in refusal and storage/herald/citadel/queue overlays Summary

**An operator who explicitly enables notifications now gets a typed `NotificationSetupError::ChannelAdaptersNotWired` at setup instead of a service that delivers nothing, and five more `EnvOverridable` impls plus the `MESSAGE_SERVICE_*` reads take the injected lookup.**

## Accomplishments

- Task 1 (tracer): `NotificationSetupError` added to `service_runner.rs` (`#[non_exhaustive]`, `thiserror`, rustdoc plus a doc test; the message names no adapter credential). `notifications_opted_in` decides the opt-in from the file block and the lookup. `init_notification_service_with(settings, message_service, env)` holds the body: disabled (file or env) logs and returns a service, an opt-in returns the typed error before any service is built, and the implicit default warns once and returns a service (`UserService` still gets one). `init_notification_service` delegates with `&process_env`. `create_message_service_config` gained a `_from` twin so the six `MESSAGE_SERVICE_*` reads take the lookup. `NotificationConfig` overrides `apply_env_overrides_from`; `Default` still has `enabled: true`.
- Task 2: `FileStorageConfig` (12 reads) and `HeraldConfig` (8 reads) converted; both tests that mutated the process are map-fed with the same expected values.
- Task 3: `CitadelConfig` (5 reads) and `QueueConfig` (8 reads) converted; the citadel test is map-fed and `QueueConfig` gained a map test for every variable.
- Every module gained an empty-lookup test and an unparseable-value test; the three credential-bearing configs (`NotificationConfig`, `FileStorageConfig`, `QueueConfig`) have a test that a secret read from the lookup stays redacted in `Debug` (T-69-24, existing redacting impls untouched). `#[serial]`, `serial_test` and `std::env` imports are gone from the files that had them.

## Task Commits

| Task | Name | Commit |
| ---- | ---- | ------ |
| 1 (tracer) | Refuse an explicit notifications opt-in with a typed setup error | b7e0c556 |
| 2 | file_storage and herald overlays read an injected env | e80ea74b |
| 3 | citadel and queue overlays read an injected env | a26f88e4 |

## RED runs

Task 1, `cargo test -p paladin-ai --features notifications --lib --offline -- config::setup config::notifications`: failed to compile (15 errors): 8x `E0425 cannot find function notifications_opted_in in this scope`, 3x `E0599 no associated function create_message_service_config_from`, 1x `E0599 no associated function init_notification_service_with`, 3x `cannot find type NotificationSetupError`. (The plan's command line as written, with the two filters before `--`, is rejected by cargo; the filters go after `--`.)

Task 2, `cargo test -p paladin-ai --lib --offline -- config::file_storage config::herald` (tests map-fed, impls still process-reading): 14 passed, 5 failed: `file_storage::test_file_storage_config_env_override` (`left: "localhost:9000", right: "minio-server:9000"`), `file_storage::credentials_from_the_lookup_stay_redacted_in_debug` (`left: "minioadmin", right: "inert-access-value"`), `herald::test_herald_config_env_override` (`left: "json", right: "markdown"`), `herald::test_herald_config_app_prefix_override` and `herald::app_prefixed_formatter_wins_over_the_bare_name` (`left: "json", right: "table"`).

Task 3, `... -- config::citadel config::queue`: 13 passed, 3 failed: `citadel::test_citadel_config_env_override`, `queue::every_queue_variable_is_applied_from_the_injected_lookup` (`left: "localhost", right: "redis.example.test"`), `queue::password_from_the_lookup_stays_redacted_in_debug` (`left: None, right: Some("inert-test-value")`). The empty-lookup and unparseable tests pass against the old impls by construction (the real environment holds none of these names).

Tracer gate pre-approved by user: the Task 1 verify (tests and clippy with `--features notifications`) was green on the committed code, continued straight on.

## Verification

| Command | Result |
| ------- | ------ |
| `cargo test -p paladin-ai --features notifications --lib --offline -- config::setup config::notifications` | pass (36 passed) |
| `cargo test -p paladin-ai --features notifications --doc --offline -- NotificationSetupError` | pass (1 passed) |
| `cargo test -p paladin-ai --lib --offline -- config::file_storage config::herald` | pass (19 passed) |
| `cargo test -p paladin-ai --lib config:: --offline` | pass (304 passed, 0 failed) |
| `cargo test -p paladin-ai --features notifications --lib config:: --offline` | pass (326 passed, 0 failed) |
| `cargo fmt --all --check` | pass |
| `cargo clippy -p paladin-ai --features notifications --all-targets --offline -- -D warnings` | pass |
| `cargo clippy -p paladin-ai --all-targets --offline -- -D warnings` | pass |
| `bash scripts/check-key-shapes.sh` | pass (0 key shapes) |
| `make api-surface` | FAILS with additive drift only (121 added lines, 0 removed; baseline not refreshed, 69-17 does that) |

Acceptance greps: `ChannelAdaptersNotWired` in service_runner.rs = 6 (at least 2), `non_exhaustive` = 1, no `TODO` left in service_runner.rs, `env::var(` = 0 in notifications.rs and service_runner.rs, `enabled: true` still at the `Default` impl in notifications.rs, `set_var|remove_var` outside comments = 0 across all six files, `read_env(` / `env::var(` residue = 0 in file_storage.rs, herald.rs, citadel.rs and queue.rs, no `serial` test attribute left in any of the six files. The `config::` runs above execute tests (304 / 326), so none is vacuous; the `notifications` tests are only compiled with `--features notifications`, which is why every Task 1 command carries it.

## API drift (make api-surface, baseline not refreshed)

Additive only. Plan-introduced lines:
- `apply_env_overrides_from(&mut self, EnvLookup<'_>)` on `CitadelConfig`, `FileStorageConfig`, `HeraldConfig`, `QueueConfig` (same provided-method-inheritance lines as earlier plans).
- Not visible in the baseline build because `notifications` is not a default feature: `NotificationSetupError` (new public enum, `ChannelAdaptersNotWired`, `#[non_exhaustive]`) in `paladin::config::setup::service_runner`, and `apply_env_overrides_from` on `NotificationConfig`. The private `notifications_opted_in`, `init_notification_service_with` and `create_message_service_config_from` are not public API.

## Deviations from Plan

**1. [Rule 1 - Plan command] Verify command syntax**
- The plan's Task 1 RED/verify line passes two filters before `--`, which cargo rejects (`unexpected argument`). Used `cargo test ... --lib --offline -- config::setup config::notifications`, as the plan's own verify block does.

**2. [Rule 3 - Blocking] Clippy `field_reassign_with_default` in the new test helper**
- `settings_with` first assigned `settings.notifications` after `Settings::default()`; rewritten as a struct update expression. Test-only.

Otherwise: none. No auth gates. No package changes.

## Known Stubs

None. The not-wired notification state is now the typed error rather than a TODO; the channel bridge itself remains deferred to its own phase (per D-15).

## Threat Flags

None. T-69-23: an explicit opt-in is refused with a typed error, the implicit default warns once, no silent no-op service for an operator who asked for delivery. T-69-24: the redacting `Debug` impls are unchanged, the refusal message names no credential (asserted), test maps hold inert literals. T-69-25: no `notifications:` block and no env opt-in boots as today (`no_block_and_no_env_boots_with_a_service`).

## Follow-ups for later plans

- **69-17 (MIGRATION row and root CHANGELOG, D-17):** a config that sets `notifications.enabled: true` (or `APP_NOTIFICATIONS_ENABLED=true`) in a `notifications`-feature build now fails `run_services` with `ChannelAdaptersNotWired`; the remedy is `notifications.enabled: false` or removing the block. Also the api-surface baseline refresh above.
- **FA-69-09-a (as flagged in the plan):** `Settings::default()` carries `Some(NotificationConfig::default())` (`enabled: true`), so a programmatic default `Settings` is an explicit opt-in under `setup_and_run` in `notifications`-feature builds and is refused. `test_setup_and_run_with_default_config` accepts either result and passes. If the owner wants programmatic defaults to boot too, `Settings::default().notifications` would become `None` (a public `Default` change) in a follow-up. Decided 2026-12-22 as D-22, implemented by 69-19.
- No residual `set_var`/`remove_var` blocked by an out-of-plan API in these files; nothing left `#[serial]`.

## HYG-09 and HYG-07 contribution

HYG-09: explicit notification opt-in (file or env) is a typed setup refusal, with the implicit-default path warning. HYG-07: converts 5 more `EnvOverridable` impls (31 of 33 now, counting 69-07 and 69-08), the six `MESSAGE_SERVICE_*` reads, and removes all process-env writes (file_storage 24 calls, herald 16, citadel 10) and their `#[serial]` markers from these files. Neither requirement is ticked here; 69-17 ticks every HYG requirement.

## Self-Check: PASSED

- All six source files modified and present; commits b7e0c556, e80ea74b and a26f88e4 exist on the branch.
