---
phase: 69-credential-config-hygiene
reviewed: 2026-12-23T20:32:06Z
depth: standard
files_reviewed: 76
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
  - tests/cli/arsenal_list_env_test.rs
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
  info: 10
  total: 18
status: issues_found
---

# Phase 69: Code Review Report

**Reviewed:** 2026-12-23T20:32:06Z
**Depth:** standard
**Files Reviewed:** 76
**Status:** issues_found

## Summary

This review replaces the 2026-12-22 review (written at `95bfd529`).

**CR-01 is closed.** `Settings::new()` now reads `vars_os()`, keeps only `APP_*` names, and refuses
a non-Unicode `APP_*` value with an error built from the name alone
(`src/config/settings.rs:146-187`). The rejected `OsString` is dropped without being formatted. A
non-`APP_` variable is never judged, and a non-Unicode name is skipped. No panic path remains in
`new()` or `app_vars_from`. The three unit tests and the three CLI tests pass. By reading, they fail
against both the old `std::env::vars()` code and the 0.11.1 behaviour that quoted the value; I did
not run them against mutated code. The CLI tests run only with `--features cli`, which the
`cli-tests` CI job sets. M-B-97 and the CHANGELOG line match the code.

Two limits on that closure:

- A **Unicode** `APP_*` value can still appear in the error when its name matches a section or
  numeric key (WR-08, new). This predates the phase and is outside what CR-01 described.
- The refusal is specific to `Settings::new()`. The `get_*_config()` overlays that `paladin-server`
  uses still treat a non-Unicode variable as unset, as before.

**WR-07 is raised to BLOCKER.** I ran the `paladin` binary and it panics at start. The shipped root
`Dockerfile` uses it as `ENTRYPOINT`, which meets the condition the earlier review set for blocker
severity. It predates the phase and is not a result of plan 69-20.

**Status of the earlier findings**

| Earlier | Now | Note |
|---|---|---|
| CR-01 | Closed | Plan 69-20. |
| WR-01, WR-02, WR-03, WR-04 | Stand | Code unchanged. |
| WR-05 | Stands | Knowingly open, awaiting an owner decision. |
| WR-06 | Stands | Line moved to `settings.rs:675`. |
| WR-07 | Stands, now BLOCKER | Confirmed by running the binary. |
| IN-01 to IN-06 | Stand | Code unchanged. |

WR-08 and IN-07 to IN-10 are new.

**Method and coverage.** I read the phase diff (`45fd5dda^..HEAD`) for the listed files, and
`settings.rs` and `service_runner.rs` in full. I checked `.project/current-exports.txt` by its
changed lines only. I did not read the unchanged parts of the other files, apart from targeted
sections needed for a finding.

Run: the six new tests, `scripts/check-env-mutation.sh` and `scripts/check-worker-secrets.sh` (both
`STATUS: OK`), their two shell harnesses (35 and 19 assertions, all pass), and probes of
`paladin-cli` and `paladin`. Not run: the full test suite, clippy, `cargo doc`.

## Critical Issues

### WR-07: The `paladin` binary cannot start (raised to BLOCKER; predates the phase)

**File:** `src/infrastructure/adapters/logs/system_log_adapter.rs:216`; `src/main.rs:48`;
`src/config/setup/service_runner.rs:210`, `:547-550`; `Dockerfile:39`, `:78`
**Issue:** `main()` installs `env_logger`. `run_services` then reaches `SystemLogAdapter::new`,
whose `builder.init()` panics because a logger already exists. Observed with the built binary and a
`database.db` present:

```
INFO  paladin::config::setup::service_runner] Database initialized successfully
panicked at env_logger-0.11.10/src/logger.rs:522:14:
Builder::init should not be called after logger initialized: SetLoggerError(())
exit 101
```

Two more failures surround it:

- Without an existing `database.db`, it stops earlier with `unable to open database file` (observed),
  because `sqlite:database.db` does not create the file.
- By reading, not run: past the panic, a build without the `notifications` feature (`cli` does not
  enable it, and the Dockerfile builds with `--features cli`) fails in `init_user_service`, which
  requires a notification service.

The M-B-94 refusal also cannot be reached through this binary. The old code used `env_logger::init()`,
so the phase did not introduce the panic, although it rewrote the function.
**Fix:** Tolerate an existing logger, then fix the two follow-on failures and add a start-up test for
the binary:
```rust
// system_log_adapter.rs
if builder.try_init().is_err() {
    log::debug!("a logger is already installed; SystemLogAdapter keeps it");
}

// service_runner.rs
let db = SqliteStore::new("sqlite:database.db?mode=rwc").await?;
// and make UserService setup not require a notification service in builds without the feature
```

## Warnings

### WR-01: `create_workflow` leaves orphaned queues and listeners when a later listener is refused

**File:** `src/application/services/orchestration/mod.rs:327-338` (refusal at `:895-901`)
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

### WR-02: The notifications opt-in refusal fires after live services have started

**File:** `src/config/setup/service_runner.rs:166-173` (call), `:598-600` (refusal)
**Issue:** Still present. `run_services` refuses only after it has opened the database, the log
adapter, the Redis and MinIO adapters (when their features are on), and started the message service
and event service. The `?` return calls no `shutdown()`, so an embedder that keeps the
`ServiceRunner` is left with them running. A Redis or MinIO outage is also reported before the
configuration mistake. `MIGRATION.md` M-B-94 documents the ordering but does not change it.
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
**Fix:** Log the refusal with the trigger id and the error text, which carries no payload value:
```rust
if let Err(e) = self.condition.validate() {
    log::warn!("trigger {} never matches: {e}", self.id);
    return false;
}
```

### WR-04: The two `EnvOverridable` defaults call each other

**File:** `src/config/env_utils.rs:90-102`
**Issue:** Still present. An impl that overrides neither method compiles and recurses until the
stack overflows. An old-style impl nested in a new overlay also reads the process environment and
ignores the injected lookup. All in-repo impls override `apply_env_overrides_from`, so there is no
live failure. `MIGRATION.md` item 44 documents the trap but the compiler does not enforce it.
**Fix:** Make `apply_env_overrides_from` the single required method and keep `apply_env_overrides`
as the provided one. If old impls must keep compiling, add a test that guards the recursion case.
Also make `tests/integration/v0_9_config_boot_test.rs` assert that the set of names asked equals
`ALL_PLATFORM_APP_ENV_VARS`. It now checks only that asked names are listed, so a struct that
ignores the lookup passes.

### WR-05: The notification messages recommend settings that do not work

**File:** `src/config/setup/service_runner.rs:622-625` (warning), `:653-657` (error);
`src/config/notifications.rs:12-27`
**Issue:** Stands as written; knowingly open, awaiting an owner decision. Found by reading (not run):

1. The `warn!` fires only when no opt-in exists, in practice when there is no `notifications:`
   block, and says "set notifications.enabled: false to silence this". `NotificationConfig` has no
   `#[serde(default)]`, so `max_retries`, `retry_delay_seconds` and `enable_delivery_tracking` are
   required. An operator who adds `notifications: { enabled: false }` gets `missing field` at load
   and the process does not start.
2. When the opt-in comes from `APP_NOTIFICATIONS_ENABLED=true`, the error says "set
   notifications.enabled: false or remove the notifications block". Neither works, because the
   variable wins over the file. The message never names the variable.

**Fix:** Add `#[serde(default)]` to `NotificationConfig` and a load test for
`notifications: { enabled: false }`. A block without `enabled` then defaults to `true` and is
refused, so say that in the docs. Name the variable in both messages: "set notifications.enabled:
false in the config file, and unset APP_NOTIFICATIONS_ENABLED or set it to false".

### WR-06: MinIO `max_retries` is filled from `max_idle_conns` (predates the phase)

**File:** `src/config/settings.rs:675`
**Issue:** `to_minio_config` sets `max_retries: fs_config.max_idle_conns.unwrap_or(3)`. With the
default `max_idle_conns: Some(10)` the adapter retries up to 10 times, not 3. An operator who
changes `APP_MINIO_MAX_IDLE_CONNS` changes the retry count, and `0` turns retries off.
**Fix:** `FileStorageConfig` has no retry field, so use the adapter default:
```rust
max_retries: 3, // or add FileStorageConfig::max_retries and map it here
```

### WR-08: `Settings::new()` still quotes a Unicode `APP_*` value in a type error (predates the phase)

**File:** `src/config/settings.rs:217-231` (`new_with`), reached from `:184-187`
**Issue:** New. An `APP_*` variable whose name matches a section, list or numeric field replaces that
field with a string, and the deserialise error quotes the string. Observed with `paladin-cli
arsenal list` for `APP_QUEUE`, `APP_LLM`, `APP_SERVER`, `APP_SOURCES`, `APP_MAX_FILE_SIZE` and
`app_file_storage`:

```
Failed to load configuration: invalid type: string "fake-not-a-secret-marker",
expected struct QueueConfig for key `queue`
```

A connection URL with a password put in `APP_QUEUE`, or a key put in `APP_LLM`, is therefore written
to stderr and to any log that records the `ConfigError`. It takes a wrongly named variable to
trigger, which is why this is a warning. 0.11.1 behaved the same way.
**Fix:** An environment string can never fill a section, so refuse those names before building and
name only the variable. Check numeric keys the same way:
```rust
const SECTION_KEYS: &[&str] = &[
    "server", "sources", "message_service", "queue", "file_storage", "notifications",
    "garrison", "sanctum", "rag", "memory_extraction", "arsenal", "citadel", "llm", "herald",
    "vision", "scheduler", "agents", "timeouts", "http", "agent_runtime", "trace",
    "web_server", "treasurer",
];
for (name, value) in env {
    let lower = name.to_ascii_lowercase();
    let Some(key) = lower.strip_prefix("app_") else { continue };
    if SECTION_KEYS.contains(&key)
        || (key == "max_file_size" && value.parse::<u64>().is_err())
    {
        return Err(ConfigError::Message(format!(
            "environment variable {name:?} cannot set the `{key}` setting"
        )));
    }
}
```
Add a test that plants a marker in `APP_QUEUE` and asserts it is absent from the error.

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

**File:** `tests/shipped_config_boot_test.rs:126-133`; `Cargo.toml:84-92`
**Issue:** Stands. A packaged tree looks like the Docker image, so the `k8s/` and `scripts/` files
are skipped. `config.example.yml` is still required and is not in `include`, so the test panics
there.
**Fix:** Add `config.example.yml` to `include`, or record the limitation in the file header.

### IN-07: The News API `status` shape check admits a key-shaped value

**File:** `crates/paladin-content/src/adapters/input/news_api_fetcher.rs:79-81`
**Issue:** New. `is_safe_status` accepts up to 32 ASCII alphanumerics. News API keys are commonly 32
hexadecimal characters, so a server or proxy that echoed the key in `status` would have it embedded
in the error.
**Fix:** Allowlist the known values (`ok`, `error`), or lower the bound well below a key length.

### IN-08: Two spellings of one `APP_*` name now resolve at random

**File:** `src/config/settings.rs:146-165`
**Issue:** New. The prefix matches in any case, and the variables are collected into a hash map. With
both `APP_MAX_FILE_SIZE=5` and `app_max_file_size=zzz` set, 40 runs gave 17 successful loads and 23
failures. Collecting into the map dates from plan 69-01.
**Fix:** Refuse two names that are equal ignoring case, naming both, or sort and document which wins.

### IN-09: The "writes no environment variable" test depends on test order and can print values

**File:** `tests/integration/system_log_integration_test.rs:440-470`
**Issue:** New. The logger is installed once per process. If another test in the binary installs it
first, the `before` snapshot is taken after any write, so the test cannot fail. It also uses
`std::env::vars()`, which panics on a non-Unicode variable and prints its value (the CR-01 pattern).
The static env-mutation gate still covers the regression.
**Fix:** Use `vars_os()`, and run the check in its own test binary.

### IN-10: A non-Unicode `PALADIN_SERVER_ROLE` is read as unset

**File:** `src/bin/paladin-server.rs:173`
**Issue:** New. `std::env::var(SERVER_ROLE_ENV).ok()` turns a non-Unicode value into `None`, which
selects `api`. The manifest comment says anything other than `api` or `worker` refuses boot.
**Fix:**
```rust
let raw = std::env::var_os(SERVER_ROLE_ENV)
    .map(|v| v.into_string().map_err(|_| format!("{SERVER_ROLE_ENV} is not valid Unicode")))
    .transpose()?;
let role = ServerRole::from_env_value(raw.as_deref())?;
```

---

_Reviewed: 2026-12-23T20:32:06Z_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
