---
phase: 69-credential-config-hygiene
reviewed: 2026-12-16T00:00:00Z
depth: standard
files_reviewed: 78
files_reviewed_list:
  - .devcontainer/Dockerfile.dev
  - .github/workflows/ci.yml
  - .gitignore
  - CODEQL-DISMISSALS.md
  - Makefile
  - config.example.yml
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
  critical: 0
  warning: 4
  info: 6
  total: 10
status: issues_found
---

# Phase 69: Code Review Report

**Reviewed:** 2026-12-16
**Depth:** standard
**Files Reviewed:** 78
**Status:** issues_found

## Summary

The credential-handling work holds up. I traced each of the focus areas and found no BLOCKER.

- **`news_api_fetcher.rs`.** The key goes in a sensitive `X-Api-Key` header. The client uses
  `redirect::Policy::none()` and a 3xx is returned as an error before the body is read. Transport and
  parse errors use `without_url()`. The server `status` is shape-checked on the whole value before it
  is embedded. `Debug` is manual and prints `<redacted>`. Empty keys and keys with invalid header
  bytes are refused before a request exists.
- **`minio.rs`.** `s3_error_code` checks the whole token and drops an over-long token whole, so
  nothing is truncated after the check. The slice in `is_key_id_shaped` is safe because the length
  and ASCII prefix are tested first.
- **`treasurer.rs`.** The `${` refusal runs in `AllowanceConfig::resolve` after the env overlay. The
  message never echoes the value. An empty env override is filtered before assignment, so it no longer
  erases a YAML secret.
- **Server role.** `ServerRole::from_env_value` rejects any value other than unset, empty, `api` or
  `worker`, and does not echo the value. The worker auth is `enabled: true` with no keys and no
  verifier. The worker allowance membership check is vacuous by design (D-19), but `validate_against`
  still runs its empty-allowance and disabled-store checks. Tests drive the worker through the
  production router and show 401 on `/v1/*` and 200 on `/health` and `/ready`. They also show that
  allowance admission still refuses on a worker.
- **Config overlays.** Every `impl EnvOverridable` in the tree overrides `apply_env_overrides_from`.
  No process-env read remains in `src/config/*.rs` apart from the deliberate `process_env` wrappers.
  The nested `AgentRuntimeConfig` overlays pass `env` down. I found no removed `#[test]` and no
  file where removed assertions outnumber added ones.
- **Gates.** `scripts/check-env-mutation.sh` and `scripts/check-worker-secrets.sh` both pass on the
  tree, and both shell test suites pass (35 and 19 assertions). I also fuzzed the env-mutation
  lexer with raw strings, char literals, lifetimes and macro bodies. It flags the right lines.
  `scripts/check-codeql-dismissals.sh` passes, so the re-pointed dismissal line numbers are correct.

The four warnings are about robustness and failure ordering, not about leaking a secret. The
infos are gate-coverage gaps and hardening suggestions.

**Skimmed rather than read in full:**

- `docs/**`, `k8s/README.md` and the four `CHANGELOG.md` files: checked for consistency with the code only.
- Mechanical `apply_env_overrides_from` conversions in `src/config/{queue,herald,citadel,node_cache,run_queue,run_store,run_stream,run_worker,schedules,assistants,engine,web_server,webhooks,waypoint_*,trace}.rs`: confirmed by grep and by the diff-level assertion and test counts.
- `src/application/cli/commands/{graph,run,setup_check}.rs`: signature plumbing only.
- `tests/cli/*`, `tests/integration/{cli_integration,system_log_integration}_test.rs`, `tests/unit/settings_config_test.rs`: only the assertion and test-count heuristic.
- `run_api_wiring.rs`: the new role code and the plumbing; the roughly 4,000-line test module was only grepped.

## Warnings

### WR-01: `create_workflow` leaves orphaned queues and listeners when a later listener is refused

**File:** `src/application/services/orchestration/mod.rs:301-336` (refusal added at `:892-901`)
**Issue:** `create_workflow_listener` can now fail (a payload condition or cooldown). It is called
inside the registration loop, after the queues have been created (`:304-321`) and after every earlier
listener has been registered with `listener_service` (`:327-339`). If listener N is refused, `?`
returns `Err`, but the queues and listeners 0..N-1 stay registered. The workflow itself is never
stored (`:357`). Those listeners will keep matching events and creating triggers for a workflow id
that does not exist. Before this phase `create_workflow_listener` always returned `Ok`, so the path
was dead. The new test `create_workflow_refuses_listener_with_cooldown` uses a single listener and
does not exercise it.
**Fix:** Validate every listener before any side effect:
```rust
// at the top of create_workflow, before the queue loop
for (i, wl) in workflow.listeners.iter().enumerate() {
    for (j, c) in wl.conditions.iter().enumerate() {
        c.validate().map_err(|e| OrchestratorError::ConfigurationError(
            format!("workflow listener {i} condition {j}: {e}")))?;
    }
}
```
Keep the check in `create_workflow_listener` as defence in depth. Add a test with two listeners, the
second invalid, asserting that `listener_service` holds no listener and no queue was created.

### WR-02: Notifications opt-in refusal fires after live resources are started, and `Settings::default()` counts as an opt-in

**File:** `src/config/setup/service_runner.rs:170` (call site), `:591-600` and `:665-673` (`notifications_opted_in`)
**Issue:** There are two related problems.
1. `run_services` refuses the explicit opt-in only after the Redis queue adapter, the MinIO adapter
   and the `MessageService` have been constructed and started (`:120-170`). The `?` return then leaves
   `self.message_service` running with no `shutdown()`. A config mistake that is detectable from
   `Settings` alone should refuse before any connection is opened.
2. `Settings::default()` sets `notifications: Some(NotificationConfig::default())` (`settings.rs:662`)
   and that default has `enabled: true`. `notifications_opted_in` therefore returns true for it. The
   docs and tests only cover a file with no block (`None`). Any embedder or test that calls
   `run_services(Arc::new(Settings::default()))` now gets the "not wired" refusal. This contradicts
   the documented "no block, no opt-in, keeps booting" contract.
**Fix:** Run the opt-in check at the top of `run_services`, before the first adapter is built:
```rust
#[cfg(feature = "notifications")]
if notifications_opted_in(&config, &process_env) && config.get_notification_config().enabled {
    return Err(Box::new(NotificationSetupError::ChannelAdaptersNotWired));
}
```
For the `Default` case, either document that `Settings::default()` is an opt-in, or make the opt-in
signal "a block was present in the loaded file" (for example, drop the `Some(..)` from `Default`).
Add a test for `Settings::default()`.

### WR-03: A fail-closed trigger drops events with no diagnostic

**File:** `crates/paladin-core/src/platform/container/trigger.rs:289-293` (`matches_event`), `:386-389` (`start_processing`)
**Issue:** `matches_event` returns `false` silently when `condition.validate()` fails. A trigger
that was persisted or deserialised before this change, with a `cooldown_seconds` or a payload
condition, stops firing after the upgrade. Nothing is logged, and no counter or error is raised.
Previously it fired on every event. The only visible signal is a missing effect. `start_processing`
does return `Err`, but `matches_event` is the gate that runs first, so that error is rarely reached.
This is a security-positive refusal (it never matches everything), but it is hard to operate.
**Fix:** Log once per refusal at `warn!` or `error!` level, carrying the trigger id and the error
text (the error text never carries a payload value):
```rust
if let Err(e) = self.condition.validate() {
    log::warn!("trigger {} never matches: {e}", self.id);
    return false;
}
```
Also point the MIGRATION.md M-B-93 note at "persisted or deserialised triggers are affected".

### WR-04: `EnvOverridable` default methods call each other, so an impl that overrides neither overflows the stack

**File:** `src/config/env_utils.rs:82-96`
**Issue:** `apply_env_overrides` delegates to `apply_env_overrides_from`, and `apply_env_overrides_from`
delegates back and ignores `env`. An impl that overrides neither compiles cleanly and recurses until
the stack overflows. The doc comment warns about this, but the compiler does not enforce it. Separately,
an old-style impl nested inside a new overlay silently reads the process environment instead of the
injected lookup. This is the failure mode the phase set out to remove. In-repo, all 33 impls override
`_from`, so there is no live bug. The `v0_9_config_boot_test` "no-op" proof also passes trivially if a
struct ignores the lookup: it would simply read the ambient process env.
**Fix:** Make `apply_env_overrides_from` the one required method (no default), and make
`apply_env_overrides` the provided method that calls it with `&process_env`. If compatibility with
old impls must be kept, add a test that fails on a recursive default. In `v0_9_config_boot_test`,
also assert that `asked` is non-empty, so a struct that ignores the lookup is detected.

## Info

### IN-01: `s3_error_code` shape denylist covers only one credential family

**File:** `crates/paladin-storage/src/minio.rs:160-166`, `:180-190`
**Issue:** The "do not echo a credential" check rejects only a 20-character token with an AWS
access-key-id prefix. A MinIO access key is operator-chosen (for example a plain word such as
`minioadmin`) and passes `is_s3_code_shaped`. So do the other AWS id families and a 40-character
alphanumeric secret. A server that echoes a credential into `<Code>` would still have it reach errors
and logs. The risk is low: the access key id is already sent to that server, and the secret key is
never sent. The stronger control is an allowlist of known S3 error codes with `unknown` as the
fallback, which avoids guessing credential shapes.
**Fix:** Match `code` against the fixed set of S3 error code names (`AccessDenied`, `NoSuchKey`,
`NoSuchBucket`, `SlowDown`, `SignatureDoesNotMatch`, and so on) and keep the shape check as a backstop.
Also wrap the over-long doc line at `:208`, which is over 100 columns.

### IN-02: `check-env-mutation.sh` has two coverage gaps

**File:** `scripts/check-env-mutation.sh:26-31`, `:216-221`
**Issue:**
1. Doc comments (`///`, `//!`) are blanked before matching, so a doctest that calls `set_var` is not
   flagged. Doctests are compiled and run. Each runs in its own process, so there is no cross-test
   race, but the "zero process-env mutations" claim is not literally true for doctests. `examples/`
   is also excluded (documented), and the examples still use `unsafe { env::set_var }`.
2. The allowlist snippet is matched against the raw source line (`lines[line - 1]`), which includes
   trailing comments. A new mutation on a line whose comment mentions the snippet (`// NO_COLOR`) is
   exempted. An allowlist entry also exempts every line in that path that contains the snippet, not
   one line.
**Fix:** Match the snippet against the comment-stripped line (`code.split("\n")[line - 1]`). Either
scan fenced Rust blocks inside doc comments for the identifier, or state the doctest exemption in
the header.

### IN-03: `check-worker-secrets.sh` is a negative check only

**File:** `scripts/check-worker-secrets.sh:131-155`
**Issue:** The gate fails if the worker Deployment names `paladin-server-secrets`. It does not
require that the Deployment mounts `paladin-worker-secrets`. A worker that mounted a differently
named Secret holding the admin keys (a renamed copy of the API Secret) passes. The role marker is
read only from `containers[].env[]` (not `initContainers`, `envFrom` or a patched overlay). That is
the stated contract, but the gate gives more assurance than it provides.
**Fix:** Add a positive rule that the pod's config volume's `secretName` is `paladin-worker-secrets`
(`WORKER_CONFIG_SECRET_WRONG`), and keep the existing name rule as defence in depth.

### IN-04: The worker role still serves the unauthenticated OpenAPI/Swagger routes when `http.docs.enabled` is set

**File:** `src/bin/paladin-server.rs:362-373`
**Issue:** The docs router is merged without auth and is gated only by `http.docs.enabled`. The worker
documentation says "answers 401 on every `/v1` route; `/health` and `/ready` stay open". If an operator
copies the API `http` block into the worker config, the worker also serves the spec and the UI. The
shipped worker example has no `http` block, so it is off by default. This is an exposure of the API
surface, not of a secret.
**Fix:** Skip `docs_router` when `role == ServerRole::Worker`, or log a warning when docs are enabled
for a worker.

### IN-05: The worker allowance carries no cross-check against the API config

**File:** `src/infrastructure/web/run_api_wiring.rs:1778-1792`; `k8s/server/worker-secret.yaml.example:62-66`
**Issue:** By design (D-19) the worker skips the name and tenant membership check. The worker example
ships `treasurer.pricing: {}` and no `allowance`, and asks the operator to copy the API config's
allowance by hand. The worker enables the schedule tick (`APP_SCHEDULES_ENABLED=true`), and those
runs are admitted through the worker's own Treasurer. If the worker's config omits the allowance or
drifts from the API's, scheduled runs are not capped and nothing at boot says so. The tests prove
enforcement when an allowance is present, not that it is present.
**Fix:** Log a one-line `info!` at worker boot that states the allowance entry counts. Document
"the worker's copy must equal the API's" as a deployment check. Where practical, validate the two
configs in CI.

### IN-06: `tests/shipped_config_boot_test.rs` reads files outside the crate's package `include` list

**File:** `tests/shipped_config_boot_test.rs:93-118`; `Cargo.toml:79-88`
**Issue:** The test reads `config.example.yml`, `k8s/server/*.yaml.example` and
`scripts/sdk-smoke/smoke-config.yml` via `CARGO_MANIFEST_DIR`. None of these paths is in the `include`
allowlist (`src/**`, `tests/**`, `examples/**`, `benches/**`). Running `cargo test` against the
published crate, or a vendored copy, panics on read. `config_example_roundtrip.rs` already has the
same limitation, so it is a pre-existing pattern that this phase extends. It is not a repo-level
problem.
**Fix:** Copy the fixtures into `tests/fixtures/` (as `config.example.full.yml` already is), or gate
the test with `#[cfg(not(packaged))]`. Otherwise record the limitation in the file header.

---

_Reviewed: 2026-12-16_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
