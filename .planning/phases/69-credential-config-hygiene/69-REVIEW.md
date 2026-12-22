---
phase: 69-credential-config-hygiene
reviewed: 2026-12-22T20:42:01Z
depth: standard
files_reviewed: 75
files_reviewed_list:
  - .devcontainer/Dockerfile.dev
  - .github/workflows/ci.yml
  - .project/current-exports.txt
  - crates/doc-examples/src/orchestration.rs
  - crates/paladin-battalion/src/council_service.rs
  - crates/paladin-content/CHANGELOG.md
  - crates/paladin-content/src/adapters/input/news_api_fetcher.rs
  - crates/paladin-core/CHANGELOG.md
  - crates/paladin-core/src/platform/container/trigger.rs
  - crates/paladin-eval/src/runner.rs
  - crates/paladin-llm/CHANGELOG.md
  - crates/paladin-llm/src/provider_factory.rs
  - crates/paladin-storage/CHANGELOG.md
  - crates/paladin-storage/src/minio.rs
  - docs/src/architecture/treasurer.md
  - docs/src/deployment-topologies/http-service-host.md
  - docs/src/deployment/kubernetes.md
  - docs/src/getting-started/configuration.md
  - docs/src/user-guides/orchestration.md
  - k8s/README.md
  - k8s/server/worker-deployment.yaml
  - k8s/server/worker-secret.yaml.example
  - scripts/check-env-mutation.allowlist
  - scripts/check-env-mutation.sh
  - scripts/check-key-shapes.allowlist
  - scripts/check-worker-secrets.sh
  - src/application/cli/commands/graph.rs
  - src/application/cli/commands/onboarding.rs
  - src/application/cli/commands/run.rs
  - src/application/cli/commands/setup_check.rs
  - src/application/services/orchestration/mod.rs
  - src/bin/paladin-server.rs
  - src/config/agent_runtime.rs
  - src/config/assistants.rs
  - src/config/citadel.rs
  - src/config/engine.rs
  - src/config/env_utils.rs
  - src/config/file_storage.rs
  - src/config/herald.rs
  - src/config/node_cache.rs
  - src/config/notifications.rs
  - src/config/queue.rs
  - src/config/run_queue.rs
  - src/config/run_store.rs
  - src/config/run_stream.rs
  - src/config/run_worker.rs
  - src/config/schedules.rs
  - src/config/settings.rs
  - src/config/setup/service_runner.rs
  - src/config/trace.rs
  - src/config/treasurer.rs
  - src/config/waypoint_retention.rs
  - src/config/waypoint_store.rs
  - src/config/web_server.rs
  - src/config/webhooks.rs
  - src/infrastructure/adapters/logs/system_log_adapter.rs
  - src/infrastructure/cadence.rs
  - src/infrastructure/web/facade_provisioner.rs
  - src/infrastructure/web/run_api_wiring.rs
  - tests/cli/graph_export_test.rs
  - tests/cli/integration_tests.rs
  - tests/cli/mod.rs
  - tests/cli/run_export_test.rs
  - tests/config_example_roundtrip.rs
  - tests/fixtures/config/config.example.full.yml
  - tests/integration/cli_integration_test.rs
  - tests/integration/e2e_platform_api_test.rs
  - tests/integration/system_log_integration_test.rs
  - tests/integration/v0_9_config_boot_test.rs
  - tests/lib.rs
  - tests/scripts/check-env-mutation_test.sh
  - tests/scripts/check-worker-secrets_test.sh
  - tests/shipped_config_boot_test.rs
  - tests/unit/llm/provider_factory_test.rs
  - tests/unit/settings_config_test.rs
findings:
  critical: 1
  warning: 7
  info: 6
  total: 14
status: issues_found
---

# Phase 69: Code Review Report

**Reviewed:** 2026-12-22T20:42:01Z
**Depth:** standard
**Files Reviewed:** 75
**Status:** issues_found

## Summary

This review replaces the 2026-12-16 review. It has one new BLOCKER, `Settings::new()` panicking on a
non-Unicode environment variable (CR-01). The phase introduced it (plan 69-01) and the earlier review
missed it.

**The gap-closure changes (`1952df6d..HEAD`, plans 69-18 and 69-19) introduce no new defect that I
found.**

- The rustdoc link edits in `graph.rs`, `run.rs`, `paladin-server.rs` and `run_api_wiring.rs` are
  comment-only. Every shortened link target is imported in its module. I did not run `cargo doc`.
- `Settings::default().notifications = None` matches its tests, `MIGRATION.md` and `CHANGELOG.md`.
  The MIGRATION description of where the refusal fires matches `run_services`.
- `tests/shipped_config_boot_test.rs` skips only the three files the Docker test stage does not copy,
  and only in a tree with none of `docs/`, `notes/`, `k8s/`, `.github/`. This agrees with
  `docker/testserver/Dockerfile` and `.dockerignore`.

**Status of the earlier findings**

| Earlier | Now | Note |
|---|---|---|
| WR-01 orphaned queues and listeners | Stands | Code unchanged. |
| WR-02 notifications opt-in | Half closed | `Settings::default()` half closed by 69-19. Late refusal still open (WR-02 below). |
| WR-03 silent fail-closed trigger | Stands | Code unchanged. |
| WR-04 mutually recursive trait defaults | Stands | Code unchanged; `MIGRATION.md` item 44 now documents it. |
| IN-01 to IN-05 | Stand | Code unchanged. |
| IN-06 test reads files outside `include` | Stands, narrower | Only `config.example.yml` now breaks it. |

WR-05, WR-06 and WR-07 are new. WR-06 and WR-07 predate the phase.

**How much was read.** I read in full the gap-closure diff, `shipped_config_boot_test.rs` and the
production part of `service_runner.rs`. I read phase diffs or targeted sections for the config
modules, provider factory, onboarding, setup check, cadence, provisioner, log adapter, eval runner,
k8s, CI and docs changes. I did not re-read `news_api_fetcher.rs`, the shell gates and their test
suites, the other test files, the crate changelogs, `council_service.rs`, the doc example or the
allowlists. None of them changed since the earlier review, and I relied on it for them.
`scripts/check-env-mutation.sh` and `scripts/check-worker-secrets.sh` both exit 0 on the tree. No
cargo build or test was run.

## Critical Issues

### CR-01: `Settings::new()` panics on any non-Unicode environment variable and prints its value

**File:** `src/config/settings.rs:147`
**Issue:** `Settings::new()` now collects the whole process environment with
`std::env::vars().collect()`. `std::env::vars()` panics when any variable name or value is not valid
Unicode, including variables that have nothing to do with Paladin. The panic message contains the
raw value. I confirmed this with a small `rustc` probe:

```
called `Result::unwrap()` on an `Err` value: "fake-secret-value-\xFF"
```

Before plan 69-01 the code used `Environment::with_prefix("APP")`, which reads `vars_os()`, ignores
non-`APP_` variables that are not Unicode, and returns a `ConfigError` for a bad `APP_` value. So
this is a regression: a public library function can now crash, and can write a credential to stderr
and logs. The trigger is narrow (a non-UTF-8 byte in the environment). The in-repo caller is
`handle_arsenal_list` in `src/application/cli/commands/arsenal.rs`, plus any embedder.
`paladin-server` and `paladin` use `load_from_file` and are not affected.
**Fix:** Read with `vars_os()`, keep only `APP_` names, and report a bad value by name only:
```rust
pub fn new() -> Result<Self, ConfigError> {
    let mut vars = config::Map::new();
    for (key, value) in std::env::vars_os() {
        let Ok(key) = key.into_string() else { continue };
        if !key.to_ascii_lowercase().starts_with("app_") {
            continue;
        }
        let value = value.into_string().map_err(|_| {
            ConfigError::Message(format!("environment variable {key} is not valid Unicode"))
        })?;
        vars.insert(key, value);
    }
    Self::new_with("config", &vars)
}
```

## Warnings

### WR-01: `create_workflow` leaves orphaned queues and listeners when a later listener is refused

**File:** `src/application/services/orchestration/mod.rs:305-340` (refusal at `:892-901`)
**Issue:** Still present. `create_workflow_listener` can now fail, and it is called inside the
registration loop after the queues are created and after earlier listeners are registered. When
listener N is refused, `?` returns `Err`, but the queues and listeners 0..N-1 stay. The workflow is
never stored, so those listeners act for a workflow id that does not exist.
**Fix:** Validate every listener before the first side effect:
```rust
for (i, wl) in workflow.listeners.iter().enumerate() {
    for (j, c) in wl.conditions.iter().enumerate() {
        c.validate().map_err(|e| OrchestratorError::ConfigurationError(
            format!("workflow listener {i} condition {j}: {e}")))?;
    }
}
```
Add a test with two listeners, the second invalid, asserting that nothing was registered.

### WR-02: The notifications opt-in refusal still fires after live services have started

**File:** `src/config/setup/service_runner.rs:166-173` (call), `:598-600` (refusal)
**Issue:** Half of the earlier finding is closed: `Settings::default()` now has
`notifications: None`, so it is no longer an opt-in. The ordering half is unchanged. `run_services`
refuses only after it has opened the database, the log adapter, the Redis and MinIO adapters (when
their features are on), and started the message service and event service. The `?` return calls no
`shutdown()`, so an embedder that keeps the `ServiceRunner` is left with them running. A Redis or
MinIO outage is also reported before the configuration mistake. `MIGRATION.md` M-B-94 now describes
this accurately, which documents it but does not fix it.
**Fix:** Check at the top of `run_services`, before the first adapter is built:
```rust
#[cfg(feature = "notifications")]
if config.get_notification_config().enabled && notifications_opted_in(&config, &process_env) {
    return Err(Box::new(NotificationSetupError::ChannelAdaptersNotWired));
}
```

### WR-03: A fail-closed trigger drops events with no diagnostic

**File:** `crates/paladin-core/src/platform/container/trigger.rs:289-293`
**Issue:** Still present. `matches_event` returns `false` silently when `condition.validate()` fails.
A persisted or deserialised trigger with a cooldown or a payload condition fired before the upgrade
and now never fires, with no log line, counter or error.
**Fix:** Log the refusal with the trigger id and the error text (which carries no payload value):
```rust
if let Err(e) = self.condition.validate() {
    log::warn!("trigger {} never matches: {e}", self.id);
    return false;
}
```

### WR-04: The two `EnvOverridable` defaults call each other

**File:** `src/config/env_utils.rs:82-96`
**Issue:** Still present. An impl that overrides neither method compiles and recurses until the
stack overflows. An old-style impl nested in a new overlay also reads the process environment and
ignores the injected lookup. All in-repo impls override `apply_env_overrides_from`, so there is no
live failure. `MIGRATION.md` item 44 documents the trap but the compiler does not enforce it.
**Fix:** Make `apply_env_overrides_from` the single required method and keep
`apply_env_overrides` as the provided one. If old impls must keep compiling, add a test that guards
the recursion case and assert in `v0_9_config_boot_test` that the lookup was actually consulted.

### WR-05: The notification messages recommend settings that do not work

**File:** `src/config/setup/service_runner.rs:622-625` (warning), `:653-657` (error);
`src/config/notifications.rs:12-27`
**Issue:** Not reported before. Two cases, both found by reading the code (not run):

1. The `warn!` fires only when no opt-in exists, in practice when there is no `notifications:`
   block, and says "set notifications.enabled: false to silence this". `NotificationConfig` has no
   `#[serde(default)]`, so `max_retries`, `retry_delay_seconds` and `enable_delivery_tracking` are
   required. An operator who adds `notifications: { enabled: false }` gets
   `missing field` at load and the process does not start. No shipped YAML shows a full block.
2. When the opt-in comes from `APP_NOTIFICATIONS_ENABLED=true`, the error says "set
   notifications.enabled: false or remove the notifications block". Neither works, because the
   variable wins over the file. The operator has to unset it, and the message never names it.

**Fix:** Add `#[serde(default)]` to `NotificationConfig` and a load test for
`notifications: { enabled: false }`. Note that a block without `enabled` then defaults to `true` and
is refused; say so in the docs. Name the variable in both messages, for example: "set
notifications.enabled: false in the config file, and unset APP_NOTIFICATIONS_ENABLED or set it to
false".

### WR-06: MinIO `max_retries` is filled from `max_idle_conns` (predates the phase)

**File:** `src/config/settings.rs:637`
**Issue:** `to_minio_config` sets `max_retries: fs_config.max_idle_conns.unwrap_or(3)`. With the
default `max_idle_conns: Some(10)` the adapter retries up to 10 times, not 3. An operator who
changes `APP_MINIO_MAX_IDLE_CONNS` changes the retry count, and `0` turns retries off.
**Fix:** `FileStorageConfig` has no retry field, so use the adapter default:
```rust
max_retries: 3, // or add FileStorageConfig::max_retries and map it here
```

### WR-07: The `paladin` binary installs a logger twice and panics at start (predates the phase)

**File:** `src/infrastructure/adapters/logs/system_log_adapter.rs:216`
**Issue:** `init_logger` calls `builder.init()`, which panics if a global logger already exists.
`src/main.rs:48` installs one, then `setup_and_run` reaches `SystemLogAdapter::new`. So the binary
panics once database initialisation succeeds. The old code also used `init()`, so the phase did not
cause this, but it rewrote the function. It also means the M-B-94 refusal cannot be reached through
this binary. Found by reading; the binary was not run. Past this point, a build without the
`notifications` feature (`cli` does not enable it) would still fail in `init_user_service`
(`service_runner.rs:547-550`), which requires a notification service. I rate this a warning only
because it is pre-existing and `paladin-server` is the server entry point; if `paladin` is a
supported binary, treat it as a blocker.
**Fix:** Use `try_init` and tolerate an existing logger:
```rust
if builder.try_init().is_err() {
    log::debug!("a logger is already installed; SystemLogAdapter keeps it");
}
```

## Info

### IN-01: `s3_error_code` shape denylist covers only one credential family

**File:** `crates/paladin-storage/src/minio.rs:158-199`
**Issue:** Stands. Only a 20-character AWS access-key-id shape is rejected. An operator-chosen MinIO
access key or a 40-character alphanumeric secret echoed into `<Code>` passes the shape check.
**Fix:** Allowlist the known S3 error code names, with `unknown` as the fallback.

### IN-02: `check-env-mutation.sh` has two coverage gaps

**File:** `scripts/check-env-mutation.sh`
**Issue:** Stands. Doc comments are blanked, so a doctest calling `set_var` is not flagged. The
allowlist snippet is matched against the raw line, so a trailing comment can exempt a new mutation,
and one entry exempts every matching line in the file.
**Fix:** Match against the comment-stripped line, and state the doctest exemption in the header.

### IN-03: `check-worker-secrets.sh` is a negative check only

**File:** `scripts/check-worker-secrets.sh`
**Issue:** Stands. The gate rejects the name `paladin-server-secrets` but does not require the worker
config volume to be `paladin-worker-secrets`, so a renamed copy of the API Secret passes.
**Fix:** Add a positive `secretName` rule.

### IN-04: The worker role still serves unauthenticated docs routes when `http.docs.enabled` is set

**File:** `src/bin/paladin-server.rs:362-374`
**Issue:** Stands. The docs router is gated only by `http.docs.enabled`, not by the server role.
**Fix:** Skip it for `ServerRole::Worker`, or warn at boot.

### IN-05: The worker allowance has no cross-check against the API config

**File:** `src/infrastructure/web/run_api_wiring.rs:1779-1791`; `k8s/server/worker-secret.yaml.example`
**Issue:** Stands. By design (D-19) the worker skips the membership check. A worker config that
omits the allowance runs scheduled work uncapped, and nothing at boot says so.
**Fix:** Log the allowance entry counts at worker boot and document that the two copies must match.

### IN-06: The shipped-config test still cannot run from the published crate

**File:** `tests/shipped_config_boot_test.rs:126-133`; `Cargo.toml:45-53`
**Issue:** Stands, narrower. A packaged tree now looks like the Docker image, so the `k8s/` and
`scripts/` files are skipped. `config.example.yml` is still required and is not in `include`, so the
test panics there.
**Fix:** Add `config.example.yml` to `include`, or record the limitation in the file header.

---

_Reviewed: 2026-12-22T20:42:01Z_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
