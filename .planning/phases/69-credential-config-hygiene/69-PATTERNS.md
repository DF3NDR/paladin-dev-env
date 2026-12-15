# Phase 69: Credential & Config Hygiene - Pattern Map

**Mapped:** 2026-12-15
**Files analyzed:** 22 new/modified file groups
**Analogs found:** 21 / 22 (HYG-04 worker-role boot switch has only a partial analog)

**Owner decisions pending (RESEARCH "Findings That Change the Plan").** Patterns below follow the research-recommended shape. Where they depart from CONTEXT.md, that is marked PENDING:
- F1 / D-06 (PENDING, Open Questions 1 and 5): the worker is the `paladin-server` binary and refuses to boot with no `http.auth` credentials. The mapped shape is an explicit worker-role signal that builds a deny-all auth config. The allowance cross-check (`validate_against`) for the worker is undecided.
- F2 / D-15 (PENDING, Open Question 2): `NotificationConfig::default().enabled` is `true`. The mapped shape refuses only on an explicit opt-in.
- F3 / D-13, D-14 (PENDING, Open Question 3): a constructor-only refusal is bypassable. The mapped shape is `TriggerCondition::validate()` plus enforcement at registration, `matches_event` and `start_processing`.
- F4 / D-09: `read_env` is not the only env seam. Conversion must also reach direct `std::env::var` readers.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|---|---|---|---|---|
| `crates/paladin-content/src/adapters/input/news_api_fetcher.rs` (HYG-01) | adapter | request-response | `src/application/cli/commands/provider_probe.rs` (`probe_client`) | role-match (same no-redirect + custom key header) |
| `src/config/treasurer.rs` overlay + `AllowanceConfig::resolve` (HYG-02/03) | config | transform | `src/config/agents.rs:237-246` | exact (placeholder refusal) |
| `crates/paladin-storage/src/minio.rs` `s3_error_code` (HYG-05) | adapter utility | transform | same file, `s3_err_summary` and `paladin-llm/src/redaction.rs` | role-match |
| `src/application/cli/commands/onboarding.rs` (HYG-06) | CLI command | request-response | `provider_probe.rs` `probe_failure` (pure helper style) | partial |
| `src/config/env_utils.rs` (`EnvLookup`, `read_env_from`, trait method) (HYG-07) | utility | transform | `crates/paladin-llm/src/provider_factory.rs:49-56` | exact |
| ~33 `EnvOverridable` impls in `src/config/*.rs` | config | transform | `src/config/treasurer.rs:980-993` | exact |
| `src/config/settings.rs` (`Settings::new_with`, `get_*_config_from`) | config | transform | `Settings::new()` (same file, `:138-148`) | exact |
| `tests/config_example_roundtrip.rs` (D-12) | test | file-I/O | same file (`load_from_file` tests) | exact |
| `src/bin/paladin-server.rs` `OverlayEnvGuard` removal, worker role | server boot | request-response | same file `:505-520`, `:855-895` | exact |
| `scripts/check-env-mutation.sh` + `.allowlist` (D-10) | gate script | batch | `scripts/check-first-log-line.sh`, `scripts/check-key-shapes.allowlist` | exact |
| `tests/scripts/check-env-mutation_test.sh` | test | batch | `tests/scripts/check-first-log-line_test.sh` | exact |
| `scripts/check-worker-secrets.sh` (D-08) + `tests/scripts/check-worker-secrets_test.sh` | gate script | batch | `scripts/check-workflow-triggers.sh` (PyYAML) + `check-first-log-line.sh` shape | role-match |
| `k8s/server/worker-secret.yaml.example`, `k8s/server/worker-deployment.yaml`, `k8s/README.md` | manifest | config | `k8s/server/secret.yaml.example`, `worker-deployment.yaml:116-154` | exact |
| `Makefile` (`check-gates`), `.github/workflows/ci.yml` | wiring | batch | `Makefile:293`, `ci.yml:200-206` | exact |
| `.devcontainer/Dockerfile.dev:129` (HYG-08) | config | n/a | `release.toml:48-50` | exact |
| `crates/paladin-core/src/platform/container/trigger.rs` (HYG-09 D-13/14) | domain model | transform | same file `:195-265`; error enum per `copilot-instructions.md` thiserror pattern | role-match |
| `src/application/services/orchestration/mod.rs` `create_workflow_listener`, `create_trigger` | service | request-response | same file `:885-901`, `:971-1010` | exact |
| `src/config/setup/service_runner.rs:574-608` (D-15) | setup | request-response | same function | exact |
| `crates/paladin-battalion/src/council_service.rs:734` (D-16) | test | n/a | delete one comment | exact |
| `crates/doc-examples/src/orchestration.rs`, `docs/src/user-guides/orchestration.md` | docs | n/a | existing text | exact |
| `MIGRATION.md`, `CHANGELOG.md`, crate CHANGELOGs, `CODEQL-DISMISSALS.md` | docs | n/a | existing rows (next free id M-B-87, confirm) | exact |
| worker-role boot code (HYG-04, PENDING) | server boot | request-response | `AgentAuthConfig` deny-all (`agent_auth.rs:243-262`) | partial |

## Pattern Assignments

### HYG-01 `news_api_fetcher.rs` (adapter, request-response)

**Analog:** `src/application/cli/commands/provider_probe.rs` (house no-redirect client).

**Client pattern** (`provider_probe.rs:45-56`):
```rust
fn probe_client() -> CliResult<Client> {
    Client::builder()
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| CliError::execution(format!("Failed to create HTTP client: {}", e)))
}
```
Use `reqwest::blocking::Client::builder()` here. Keep `NewsApiFetcher::new(String) -> Self` infallible and do not panic (RESEARCH offers a `try_new` plus a fallback).

**Header pattern** (`provider_probe.rs:99-103`, custom `x-api-key` header). Add `HeaderValue::set_sensitive(true)` per RESEARCH.

**Current defects to change** (`news_api_fetcher.rs`):
- `:10-11` `#[derive(Debug, Clone)]` over `api_key: String`. Replace with a manual `Debug` that prints `<redacted>`.
- `:54` `reqwest::blocking::Client::new()`.
- `:64-72` `build_news_api_url` embeds `&apiKey={}`. Drop it from the URL.
- `:143-146` `.get(&url)` and `.map_err(|e| format!("Failed to fetch from News API: {}", e))`. Use `e.without_url()`.
- `:156-160` `news_response.status` is server text embedded in an error. Bound and sanitise it.
- Test at `:299` (`url.contains("apiKey=test-key")`) is inverted.

**Test pattern:** mockito 1.7 (already a dev-dependency). Add a private `base_url` seam. Required cases: header present, `apiKey` absent from the request line, 302 not followed, error text and `Debug` omit the key. Plant red by reverting to `Client::new()`.

---

### HYG-02 / HYG-03 `src/config/treasurer.rs` (config, transform)

**Analog for refusal:** `src/config/agents.rs:237-246`:
```rust
// FIRST-01, D-01/D-02: any '${' marks an unexpanded placeholder ...
if entry.key.contains("${") {
    return Err(format!(
        "http.auth.api_keys[{name}]: 'key' is an unexpanded '${{…}}' placeholder -- \
         the server does not expand environment variables in http.auth.api_keys; \
         set the literal key value"
    ));
}
```
Place the webhook-secret check in `AllowanceConfig::resolve` beside the existing url check (`treasurer.rs:546-550`):
```rust
if let Some(webhook) = &self.webhook
    && webhook.url.trim().is_empty()
{
    return Err("treasurer.allowance.webhook.url must be a non-empty http(s) URL".into());
}
```
`resolve` runs post-overlay via `get_treasurer_config().validate()`, which satisfies D-03. Never echo the value.

**Overlay to change** (`treasurer.rs:984-991`):
```rust
if let Some(webhook) = self.allowance.webhook.as_mut()
    && let Some(v) = read_env::<String>("APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET")
{
    webhook.secret = Some(v).filter(|secret| !secret.is_empty());
}
```
Filter the env value before assigning: `read_env_from::<String>(env, NAME).filter(|s| !s.is_empty())`. Tests to rewrite: `yaml_env_placeholder_is_not_expanded` (`:1770`) and `empty_env_operator_webhook_secret_is_treated_as_absent` (`:1828`). Update the `resolve` doc comment (`:535-541`) to list the new refusal. This plan also owns the 32 `set_var` conversions in this file.

---

### HYG-05 `s3_error_code` (`crates/paladin-storage/src/minio.rs:150-159`)

**Current:**
```rust
fn s3_error_code(body: &str) -> String {
    body.split_once("<Code>")
        .and_then(|(_, rest)| rest.split_once("</Code>"))
        .map(|(code, _)| code.chars().take(64).collect())
        .unwrap_or_else(|| "unknown".to_string())
}
```
**Pattern to apply:** validate the whole token against `[A-Za-z][A-Za-z0-9_.-]{0,63}` and return `"unknown"` on any miss. See RESEARCH "Pattern: S3 code allowlist". There is no truncation boundary, so redact-before-bound holds by construction. `paladin-storage` does not depend on `paladin-llm`, so do not add that dependency. Call sites are `s3_err_summary` (`:172`) and `:1183`. Extend the existing test `s3_err_summary_never_echoes_the_response_body` (`:1348`).

---

### HYG-06 `onboarding.rs:306-340` (CLI, request-response)

Current unconditional `formatter.success("All API keys validated successfully!")` at `:338`. The `Err` arm at `:326-332` already prints the failure and the continue-anyway warning. Add counters in the loop and a pure `fn validation_summary(validated, failed) -> ...` that is unit-testable (the step itself calls `block_in_place` and the network). Print success only when `failed == 0 && validated > 0`. Keep `Ok(StepResult::Continue)`. Probe redaction already exists (`provider_probe.rs:58-83`, `diagnostic_excerpt` before bound).

---

### HYG-07 env injection (`src/config/env_utils.rs` plus ~33 impls)

**Analog (exact, same type and name):** `crates/paladin-llm/src/provider_factory.rs:49-56`:
```rust
type EnvLookup<'a> = &'a dyn Fn(&str) -> Option<String>;
fn process_env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}
```
**Current target** (`env_utils.rs:33-54`):
```rust
pub trait EnvOverridable { fn apply_env_overrides(&mut self); }
pub fn read_env<T: std::str::FromStr>(var_name: &str) -> Option<T> {
    std::env::var(var_name).ok()?.parse::<T>().ok()
}
```
Make `EnvLookup` and `process_env` `pub`. Add `read_env_from(env, name)`. Keep `read_env` delegating. Add mutually-defaulted `apply_env_overrides_from(&mut self, env: EnvLookup<'_>)` to the trait per RESEARCH D-11, and document that an implementor must override one. The trait doc example (`:17-32`) is a doc test and must be updated. In-repo impls implement the `_from` form.

**Test conversion pattern:** replace `unsafe { env::set_var(..) }` plus `#[serial]` (e.g. `env_utils.rs:64-71`) with a map: `let m = HashMap::from([("K","v")]); read_env_from::<String>(&|k| m.get(k).cloned(), "K")`.

**Direct readers to reach (F4):** `file_storage.rs`, `herald.rs`, `queue.rs`, `notifications.rs`, `citadel.rs`, `settings.rs` getters, `service_runner.rs`, `cadence.rs:146`, and five `std::env::var(url_env)` in `run_api_wiring.rs` (:341, :419, :477, :534, :564).

**`Settings` seam** (`settings.rs:138-148`, `Settings::new()`): inject with `config::Environment::with_prefix("APP").source(Some(map))` and a path-taking constructor so `tests/config_example_roundtrip.rs:364-380` stops calling `set_current_dir`.

**`OverlayEnvGuard` (`paladin-server.rs:859-893`)** becomes dead once `load_settings` takes a lookup. Delete it.

**Allowlist candidates** (reasoned, keyed on path plus var): `tests/lib.rs` `RUST_BACKTRACE`, and `system_log_adapter.rs:131` `RUST_LOG` unless replaced by `Builder::parse_filters`. `examples/` is excluded in the script header with the reason.

---

### D-10 gate `scripts/check-env-mutation.sh` + allowlist + test harness

**Analog (script shape):** `scripts/check-first-log-line.sh`. It uses a header comment of scope and rules, a test seam env var, `exec python3 -I - "${ROOT}" <<'PY'`, a first output line `STATUS: OK|FAIL|PROBE_TARGET_MISSING`, `FAIL: CODE: path:line: ...` lines with no values, and exit 0/1/2:
```bash
WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOT="${FIRST_LOG_LINE_ROOT:-${WORKSPACE_ROOT}}"
...
exec python3 -I - "${ROOT}" <<'PY'
```
Use a seam such as `ENV_MUTATION_ROOT`. Missing `src/`, `tests/` or `crates/` roots give `PROBE_TARGET_MISSING` (Pitfall 6).

**Analog (allowlist):** `scripts/check-key-shapes.allowlist`, one entry per line `<path>|<literal>|<reason>`. `STALE_ALLOW`, `ALLOW_MALFORMED` and `ALLOW_NO_REASON` all fail. `#` and blank lines are ignored.

**Analog (harness):** `tests/scripts/check-first-log-line_test.sh`:
```bash
SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/...XXXXXX")"; trap cleanup EXIT
fresh() { FX="${SCRATCH}/$1"; mkdir -p ...; }
put() { mkdir -p "$(dirname "${FX}/$1")"; printf '%s\n' "$2" >"${FX}/$1"; }
run_guard() { LAST_OUTPUT="$(FIRST_LOG_LINE_ROOT="$1" "${GUARD}" 2>&1)"; LAST_STATUS=$?; }
```
It uses `assert_fire` and `assert_silent`, asserts failing cases first, then passing, then the real tree, then a `git ls-files | cksum` check that the run mutated nothing. Plant: `set_var` in `src/` and `tests/`, inside `#[cfg(test)]`, multi-line `set_var(`, aliased `use std::env::set_var`, macro-hidden, and a stale allowlist entry. `make test-shell-guards` discovers `*_test.sh` automatically.

---

### D-08 gate `scripts/check-worker-secrets.sh` (PyYAML)

**Analog:** `scripts/check-workflow-triggers.sh` (`import yaml` at `:109`, PyYAML structural parse) with the `check-first-log-line.sh` status and exit shape. Walk `spec.template.spec.volumes[*].secret.secretName`, `containers[*].env[*].valueFrom.secretKeyRef.name` and `envFrom[*].secretRef.name`. Also scan non-comment raw text for the exact name `paladin-server-secrets` (not a prefix: `paladin-secrets` at `worker-deployment.yaml:82,93` is legitimate). Parse the worker example Secret's `stringData."config.yml"` and assert `http.auth.api_keys` is absent as a path (`treasurer.allowance.api_keys` is a different key). Plant a comment-only mention and `paladin-secrets` as must-pass cases. Keep the new example file passing `check-key-shapes` (use `REPLACE_ME` or empty values) and `check-version-strings`.

---

### HYG-04 manifests (`k8s/server/worker-deployment.yaml`, `worker-secret.yaml.example`)

**Lines to change in `worker-deployment.yaml`:**
```yaml
- name: OPENAI_API_KEY            # :116
  valueFrom:
    secretKeyRef:
      name: paladin-server-secrets   # :119 -> paladin-worker-secrets
      key: openai-api-key
...
- name: config                    # :148
  secret:
    secretName: paladin-server-secrets  # :150 -> paladin-worker-secrets
    defaultMode: 0440
    items:
      - key: config.yml
        path: config.yml
```
**New file analog:** `k8s/server/secret.yaml.example` (header comment explains empty `key: ""` refuses boot by design). The worker example has no `http.auth` keys. Update `k8s/README.md` for the two-Secret setup and a MIGRATION row (operators create `paladin-worker-secrets` before upgrade).

**Worker-role boot (PENDING F1).** Partial analogs:
- Fail-closed contract to preserve for the API role: `src/bin/paladin-server.rs:505-520` (`build_auth_config`, error "authentication is enabled but no credentials are configured"), pinned by `build_auth_config_fails_closed_when_enabled_with_no_credentials` (`:1127`).
- Deny-all shape: `AgentAuthConfig { enabled: true, api_keys: {}, token_verifier: None, bearer_tenant }`, enforced by `require_authentication` (`crates/paladin-web/src/agent_auth.rs:243-262`). It answers every `/v1` request 401, and `/health` and `/ready` sit outside the auth layer.
- Allowance cross-check coupling: `run_api_wiring.rs:1208-1214` (`validate_against` over `known_allowance_targets`, `:1601`). The worker's treatment is undecided (Open Question 1).

---

### HYG-09 `trigger.rs` (domain model, transform)

**Current stubs:** `trigger.rs:216-217` (payload TODO, returns `true`) and `:261-262` (cooldown TODO). `matches_event(&self, event) -> bool` cannot return an error. `Trigger::new` / `with_config` are infallible, and all fields are `pub`, so a literal or `serde` build bypasses a constructor-only refusal.

**Error pattern:** repo `thiserror` convention (`copilot-instructions.md`), with `#[non_exhaustive]`:
```rust
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum TriggerConditionError {
    #[error("payload conditions are not implemented: ...")] PayloadConditionsUnsupported,
    #[error("time_conditions.cooldown_seconds is not implemented: ...")] CooldownUnsupported,
}
impl TriggerCondition { pub fn validate(&self) -> Result<(), TriggerConditionError> { /* ... */ } }
```
Enforcement:
1. `Orchestrator::create_workflow_listener` (`orchestration/mod.rs:885-901`, already `Result<_, OrchestratorError>`; currently builds `WorkflowEventListener` with `conditions: workflow_listener.conditions` unvalidated). Validate each condition before `Ok(Box::new(..))`.
2. `WorkflowEventListener::create_trigger` (`:971-1010`, `Result<_, ListenerError>`).
3. `Trigger::matches_event` returns `false` on a failed `validate()`. `start_processing` (`Result<(), String>`) returns the error text.

Each of 3's behaviour changes needs a MIGRATION row and CHANGELOG entry in `paladin-ai-core`. Fix `crates/doc-examples/src/orchestration.rs:188-198` and `docs/src/user-guides/orchestration.md:266-268`. Existing tests pass `payload_conditions: vec![]` and `time_conditions: None`, so none start failing.

### `service_runner.rs:574-608` (D-15, PENDING F2)

Current structure to extend (`:596-607`):
```rust
if !notification_config.enabled {
    log::info!("Notification service is disabled in configuration");
    return Ok(Arc::new(notification_service));
}
// TODO: Create adapter wrappers ...
log::info!("Notification service configured (adapter registration pending)");
Ok(Arc::new(notification_service))
```
Replace the enabled path with a typed setup error. Because `enabled` defaults to `true`, refuse only on explicit opt-in: `settings.notifications` is `Some` with `enabled: true` as loaded, or `APP_NOTIFICATIONS_ENABLED` parsed true. Keep the disabled path returning a service (`init_user_service` requires it, `:548-551`). The function is `#[cfg(feature = "notifications")]` and reached only from `run_services` (`:168-173`). Note `test_setup_and_run_with_default_config` tolerates either result.

### `council_service.rs:734` (D-16)

Delete the single stale line `// TODO: Add registry parameter to service constructor`. The constructor at `:83-87` already takes the registry.

---

### HYG-08 `.devcontainer/Dockerfile.dev:127-129`

```dockerfile
# Install cargo-release (pinned) — drives `make release` ...
RUN cargo install --locked --version 1.1.2 cargo-release
```
Change `1.1.2` to `1.1.7` (`release.toml:48-50` records 1.1.7, the current crates.io release). Optional drift check in `scripts/check-version-strings.sh`. Unpinned installs also exist at `Makefile:101`, `docs/src/appendix/release-automation.md:56,160` and `docs/src/contributing/development-setup.md:660`.

## Shared Patterns

### No credential in logs, errors or `Debug`
**Source:** `.github/instructions/security.instructions.md`, `crates/paladin-llm/src/redaction.rs` (`redact_credentials`, `diagnostic_excerpt`), `provider_probe.rs:58-83`.
**Apply to:** HYG-01, HYG-05, HYG-06. Redact or shape-validate before any bound. Never name the value or variable in a refusal message. Record the manual credential review with file:line evidence in the phase SUMMARY.

### Credential-bearing client never follows redirects
**Source:** `provider_probe.rs:45-56`. Reqwest strips only `Authorization`, `Cookie`, `Cookie2`, `Proxy-Authorization` and `WWW-Authenticate`, so custom headers such as `X-Api-Key` leak. **Apply to:** HYG-01.

### Gate wiring (red-first, then wired last)
**Makefile** (`Makefile:225-229` pattern, then `:293`):
```make
.PHONY: check-doc-models
check-doc-models: ## <description>
	@./scripts/check-doc-models.sh
...
check-gates: check-changelogs ... check-key-shapes check-first-log-line ## Run all offline release-gate guards
```
**CI** (`ci.yml:206`, `cargo-deny` job): CI does not call `make check-gates`, so each new gate needs its own named step:
```yaml
- name: Check startup logging renders no configuration (GATE-08)
  run: ./scripts/check-first-log-line.sh
```
**Apply to:** both new gates, in one final wiring plan that also owns the `Makefile` and `ci.yml` edits (serialise D-08 and D-10 edits).

### Behaviour change paperwork
MIGRATION row (next free id M-B-87, confirm against `MIGRATION.md:48`), CHANGELOG entry, `make api-surface-update` for the additive trait methods (`.project/current-exports.txt`). Needed for HYG-01, HYG-03, HYG-04, HYG-09, D-11 and (arguably) HYG-05. Also update `CODEQL-DISMISSALS.md` alert 54 text. Prose saying a `${VAR}` placeholder is "not expanded" gains "and is refused at boot": `treasurer.rs:37, :437-439`, `config.example.yml:375`, `tests/fixtures/config/config.example.full.yml:360`, `docs/src/getting-started/configuration.md:516, :654`, `docs/src/architecture/treasurer.md:231-232`, `docs/src/deployment-topologies/http-service-host.md:194-195`, `run_api_wiring.rs:827-829`.

### D-04 shipped-config boot test
Extract config text via `serde_yaml` (already used in `tests/config_example_roundtrip.rs`) from `config.example.yml`, the `config.yml` block in `k8s/server/secret.yaml.example`, the new worker example, `scripts/sdk-smoke/smoke-config.yml` and `tests/fixtures/config/config.example.full.yml`. Assert `load_from_file` succeeds, `AuthConfig::validate()` reports no `unexpanded` placeholder, and `TreasurerConfig::validate()` reports no webhook placeholder. For the two empty-key templates assert the exact documented `must not be empty` or no-credentials refusal class. Exclude the frozen `tests/fixtures/config/v0.9.0-config.example.yml` (it carries `${PALADIN_API_KEY_*}`) and say why.

## No Analog Found

| File | Role | Data Flow | Reason |
|---|---|---|---|
| Worker-role switch in `paladin-server.rs` `run()` (env var, name TBD) | server boot | request-response | No existing role signal; only the deny-all auth shape and the fail-closed API contract are reusable. Awaiting owner decision on Open Questions 1 and 5. |

## Metadata

**Analog search scope:** `crates/paladin-content`, `crates/paladin-storage`, `crates/paladin-llm`, `crates/paladin-core`, `src/config`, `src/bin`, `src/application`, `scripts/`, `tests/scripts/`, `k8s/server/`, `Makefile`, `.github/workflows/ci.yml`.
**Files read for excerpts:** news_api_fetcher.rs (1-170), provider_probe.rs (1-140), agents.rs (225-259), env_utils.rs (1-75), provider_factory.rs (40-64), treasurer.rs (532-556, 980-995), minio.rs (148-177), onboarding.rs (286-343), check-first-log-line.sh (1-120), check-first-log-line_test.sh (1-90), trigger.rs (190-279), service_runner.rs (570-611), worker-deployment.yaml (105-155), plus Makefile, ci.yml, allowlist, Dockerfile.dev, council_service.rs, orchestration/mod.rs, paladin-server.rs excerpts.
**Pattern extraction date:** 2026-12-15
