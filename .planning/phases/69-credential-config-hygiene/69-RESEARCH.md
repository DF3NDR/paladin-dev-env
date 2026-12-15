# Phase 69: Credential & Config Hygiene - Research

**Researched:** 2026-12-15
**Domain:** Rust credential handling (reqwest, redaction), layered config + env overlay, Kubernetes manifests, offline gate scripts
**Confidence:** HIGH on code facts (every claim below was read in the tree this session); MEDIUM on the three design calls that CONTEXT.md decided on a premise the tree does not support (see "Findings that change the plan").

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

Carried forward (locked earlier, not re-decided):
- House rules from Phases 52-58 (Phase 59 D-04) apply unchanged: every guard change is proven red on a planted failure before it is trusted, and a behaviour change in a published crate gets a MIGRATION row and a CHANGELOG entry; an intentional public-surface change is refreshed with `make api-surface-update`.
- `.github/instructions/security.instructions.md` governs HYG-01 and HYG-05: a client sending a credential header does not follow redirects; text is redacted/sanitised **before** it is bounded. The manual credential-handling review is performed and recorded in the phase (roadmap scope note).
- Phase 54 D-01: any `${` in an `http.auth.api_keys` key is refused as an unexpanded placeholder (`src/config/agents.rs:240` now; CONTEXT says :237). HYG-02 follows the same rule (D-02).
- Phase 63 (MSRV literal rewrite of `.devcontainer`) is complete, so HYG-08 is unblocked.

Treasurer webhook secret (HYG-02, HYG-03):
- **D-01:** An `APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET` that is set but empty is treated as **not set**: a YAML-configured secret is kept. No boot refusal and no warning line. The 41-REVIEW WR-05 intent still holds (an empty value never becomes `Some("")`); only the wipe of an existing YAML secret goes. The test `empty_env_operator_webhook_secret_is_treated_as_absent` (`src/config/treasurer.rs`, now :1828) currently asserts `None` and must be rewritten to assert the YAML secret survives. Behaviour change in a published crate: MIGRATION row + CHANGELOG entry.
- **D-02:** The webhook secret is refused at boot when it **contains `${` anywhere** (exact, embedded or partial), the same rule as Phase 54 D-01. One rule for both secrets.
- **D-03:** The refusal is checked on the **final value after the env overlay**, whichever source it came from. A `${...}` left in YAML but overridden by a real value in the env variable boots; a `${...}` arriving from the env variable is refused. The test `yaml_env_placeholder_is_not_expanded` (`src/config/treasurer.rs:1770`) pins today's literal load and must change with this.
- **D-04:** A test pins that **every shipped example config boots clean**: `config.example.yml` and the config embedded in `k8s/server/secret.yaml.example` (plus the new worker example from D-05) load through the real validation with no placeholder refusal for the webhook secret or the `http.auth` keys. The researcher lists any other shipped file that carries a config.

Worker pod configuration (HYG-04):
- **D-05:** Workers get a **separate Secret object** (working name `paladin-worker-secrets`) holding a worker `config.yml` with no `http.auth.api_keys`. `k8s/server/worker-deployment.yaml` mounts only that. Documenting the exposure instead was rejected.
- **D-06:** The worker **ignores `http.auth`**: it serves no `/v1` routes, so it must not validate or require that block, and the shipped worker config omits it. If research finds the worker shares the server's auth validation, a small code change removes that dependency for the worker path. Shipping `http.auth.enabled: false` in the worker file was rejected.
- **D-07:** The worker Secret also carries **its own copy of the provider key**, so the worker Deployment references `paladin-server-secrets` nowhere (today `worker-deployment.yaml:118-120` reads `openai-api-key` from it by `secretKeyRef`). `k8s/README.md` is updated for the two-Secret setup.
- **D-08:** Proof is an **offline check in `make check-gates` and CI**: it fails if the worker Deployment references `paladin-server-secrets` in any form, or if the worker example config carries `http.auth.api_keys`. Proven red first (house rule). Recorded evidence alone was rejected.

Env-mutation test races (HYG-07):
- **D-09:** The fix is to **inject the env source**: config overlay code takes an env lookup (a map or closure) and production passes the real process environment. Tests pass a map and stop calling `set_var` / `remove_var`. `serial_test` on readers and a separate test binary were rejected. Reversibility: costly.
- **D-10:** Scope is **all of it**: every `set_var` / `remove_var` in `src`, `tests` and `crates` is converted, and a check-gates script then fails on any new one outside an explicit, reasoned allowlist. Proven red first.
- **D-11:** Public API shape is **additive**: the existing `apply_env_overrides()` (and similar) methods stay and delegate to a new lookup-taking form. No semver break; the API-surface baseline is refreshed with a CHANGELOG entry.
- **D-12:** `tests/config_example_roundtrip.rs` has its claim **made true**: it loads through the injected lookup with an empty env, so no ambient `APP_*` variable can affect it and the module doc line (`:22`) stays as written. Correcting the doc instead was rejected.

Feature-stub dispositions (HYG-09):
- **D-13:** `crates/paladin-core/src/platform/container/trigger.rs:216` (JSONPath payload matching): **typed refusal**. A trigger that carries a payload condition is refused with a typed error when it is built or validated, so it can never silently match everything. No JSONPath dependency enters `paladin-core`.
- **D-14:** `trigger.rs:261` (cooldown): **typed refusal**. A trigger with a cooldown set is refused with a typed error until last-execution tracking exists.
- **D-15:** `src/config/setup/service_runner.rs:601` (notification adapter wrappers): **typed refusal**. Enabling notifications in config returns a typed setup error saying channel adapters are not wired, instead of starting a service that delivers nothing. Disabled behaves as today.
- **D-16:** `crates/paladin-battalion/src/council_service.rs:734`: the stale test comment is **deleted** so the folded todo closes whole (the constructor already takes a registry).
- **D-17:** D-13..D-15 change behaviour for configs/triggers that set these fields: each needs a MIGRATION row and a CHANGELOG entry, in the fence-not-finish spirit of v0.11.1 Phase 55.

### Claude's Discretion
- **HYG-01:** key in an `X-Api-Key` header, client built with `redirect::Policy::none()`, the URL stripped from mapped `reqwest` errors (and redaction applied before any bound). The test at `news_api_fetcher.rs:299` that pins `apiKey=` in the URL is inverted. Exact error shape is the planner's call.
- **HYG-05:** an allowlist character filter in `s3_error_code`, applied before the 64-character bound. The exact allowlist (S3 codes are ASCII alphanumerics) is the planner's call.
- **HYG-06:** count validation failures and print the success line only at zero; wording of the partial-failure summary is the planner's call.
- **HYG-08:** align `.devcontainer/Dockerfile.dev:129` to `cargo-release` 1.1.7 (`release.toml:49`).
- Names of the new typed error variants, the new Secret, the lookup trait/closure type and the two new check-gates scripts.
- Where exactly the typed refusals for D-13/D-14 fire (constructor, builder or validate), provided no accepted trigger can carry an unevaluated condition.

### Deferred Ideas (OUT OF SCOPE)
- JSONPath payload-condition matching for triggers (the feature behind D-13) — its own phase.
- Trigger cooldown with last-execution tracking (behind D-14) — its own phase.
- Notification channel adapter bridges, `NotificationDeliveryPort` -> `NotificationChannelHandler` (behind D-15) — its own phase.
- Reviewed, not folded: the 23 pending todos tagged for phases 61, 64, 65, 70, 71.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| HYG-01 | News API key in a header, not the URL; no error text can echo it | `news_api_fetcher.rs` read in full; reqwest 0.12.28 `Policy::none`, `Error::without_url` and the redirect header-stripping list verified in vendored source; derived `Debug` on the fetcher also leaks the key |
| HYG-02 | `${...}` in the Treasurer webhook secret refused at boot | Refusal belongs in `AllowanceConfig::resolve` (runs on the post-overlay value via `get_treasurer_config().validate()` in `load_settings`); mirror `agents.rs:240` |
| HYG-03 | Empty `APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET` must not wipe a YAML secret | One-line overlay change at `treasurer.rs:987-991`; two tests to rewrite |
| HYG-04 | Worker pods mount only what they use, no admin keys | Worker runs the SAME `paladin-server` binary and boots the full auth path: a code change is required (D-06's premise is false); allowance cross-check coupling found |
| HYG-05 | `s3_error_code` sanitises server text before embedding | Single choke point `minio.rs:154`, 2 production call sites; `paladin-storage` has no `paladin-llm` dependency, so no shared redactor |
| HYG-06 | Onboarding does not claim success after a failed validation | `onboarding.rs:338` unconditional; validators in `provider_probe.rs` already redact and refuse redirects |
| HYG-07 | Env-mutating tests cannot race env readers; round-trip test claim made true | Fresh inventory: 396 calls / 42 files (381 / 37 excluding `examples/`); `read_env` is NOT the single seam; `Settings::new()` reads env through the `config` crate |
| HYG-08 | `.devcontainer/Dockerfile.dev` pins the release process's `cargo-release` | `Dockerfile.dev:129` pins 1.1.2; `release.toml:49` records 1.1.7; 1.1.7 is the current crates.io release |
| HYG-09 | Each feature-stub TODO implemented, refused with a typed error, or removed | `Trigger::new` is infallible and every trigger struct has public fields and derives `Deserialize`: constructor-only refusal is bypassable; D-15's `enabled` defaults to `true` |
</phase_requirements>

## Summary

The nine fixes are small and well bounded except two: HYG-07 (the env-injection conversion, 396 mutation calls) and HYG-04 (worker pods). The tree contradicts three premises CONTEXT.md decided on, and the planner must resolve them before writing plans:

1. **D-06 "the worker serves no `/v1` routes" is false.** `k8s/server/worker-deployment.yaml` runs `image: paladin-server`, the same binary as the API Deployment. `run()` calls `build_auth_config(&http.auth)?` unconditionally, `AuthConfig::default()` is `enabled: true`, and `build_auth_config` returns "authentication is enabled but no credentials are configured" for enabled-with-no-keys. A worker config with no `http.auth` block therefore **refuses to boot today**. A code change is mandatory (see "HYG-04 trace"). A second coupling: `build_run_api` runs `treasurer.allowance.validate_against(known_api_keys)`, built from `http.auth`, and scheduled runs are admitted against the creator's allowance on the pod that ticks the schedule, which is the worker Deployment.
2. **D-15 "enabling notifications" is the default.** `NotificationConfig::default().enabled` is `true`, and `Settings::get_notification_config()` does `unwrap_or_default()`. With the `notifications` feature compiled in, a config with no `notifications:` key is "enabled", so a literal "enabled returns a typed setup error" refuses every default boot.
3. **D-13/D-14 "refused when built" cannot hold at the constructor.** `Trigger::new` / `with_config` return `Self` (infallible), `Trigger`, `TriggerCondition` and `TimeCondition` have all-`pub` fields and derive `Deserialize`, and `WorkflowListener.conditions: Vec<TriggerCondition>` is deserialisable workflow data. The real gates are `WorkflowEventListener`'s registration/`create_trigger` seam (already `Result`) plus a fail-closed `matches_event` and `start_processing`.

Also corrected: `read_env` is not the single overlay seam (five overlays and three `Settings` getters call `std::env::var` directly), and `Settings::new()` reads `APP_*` through the third-party `config` crate (injectable via `Environment::source`, verified).

**Primary recommendation:** Land a small foundation plan first (`EnvLookup` type, `read_env_from`, additive `EnvOverridable` method, `Settings` lookup seams, the gate script proven red), then convert in parallel by module with disjoint file sets, wire the gate into `make check-gates` and CI last, and put HYG-04's worker-role code change and HYG-09's three dispositions in plans whose design questions are answered by the owner first (Open Questions 1-3).

## Project Constraints (from CLAUDE.md)

- Rust 1.97.1 toolchain, MSRV 1.94 (`Cargo.toml` `rust-version`). Edition 2024: `env::set_var`/`remove_var` are `unsafe`.
- TDD red-green-refactor; coverage floor 82% workspace line coverage (ADR-0006); every public API needs doc tests.
- Dependencies flow inward only (core -> nothing; ports -> core; adapters -> core + ports). `paladin-content` and `paladin-storage` must not import infrastructure from core; HYG-01/HYG-05 helpers stay local to those crates.
- No `unwrap()`/`expect()`/`panic!` in library code; return `Result`. Prefer borrowing; lazy iterators.
- Ubiquitous language: Medieval Military terms (Paladin, Battalion, Garrison, Arsenal, Citadel, Herald, Quest, Cadence, Commissary...). `Entity<T>` stays generic; "node" only a WarGraph/Campaign vertex.
- Before committing a parent task: `cargo test` -> `cargo fmt --check` -> `cargo clippy` -> `make api-surface` (an intentional public-surface change: `make api-surface-update` plus a CHANGELOG entry), then a conventional commit. Stop after each major task.
- Security: `make security` (cargo-audit + cargo-deny) and `cargo clippy -- -D warnings` on new/modified code, plus the manual credential-handling review in `security.instructions.md`. CodeQL is advisory-only; Snyk was removed: **do not reintroduce a Snyk step or record a phase as blocked on one.**
- Manual review checklist that this phase must record (security.instructions.md): redact **before** truncation; no log statement interpolates an API key and no config type carrying one is `Debug`-formatted; HTTP clients sending a credential header do not follow redirects.
- Doc/model gate: shipped docs and examples must carry no deprecated model id (`check-doc-models`).

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| News API key transport and error text | Adapter (`paladin-content` input adapter) | — | Outbound HTTP client owned by the adapter; no inward dependency allowed |
| S3 error-code sanitising | Adapter (`paladin-storage`) | — | Server-controlled text enters at the adapter edge; sanitise there |
| Webhook secret placeholder refusal and empty-env overlay | Config layer (`paladin-ai` `src/config/treasurer.rs`) | Server boot (`paladin-server load_settings`) | Validation is a pure config method; boot calls it on the post-overlay value |
| Worker role: auth not required | Server boot (`src/bin/paladin-server.rs`) | Config (`AuthConfig`), wiring (`run_api_wiring`) | The decision of what the process serves is made in `run()`; config types stay passive |
| Worker/server Secret split | Deployment manifests (`k8s/server/`) | Offline gate script | Declarative; proven by a parse of the manifests, not by running a cluster |
| Env lookup injection | Config layer (`env_utils`, `Settings`) | Infrastructure wiring (`cadence`, `run_api_wiring`), CLI commands | The seam lives where env is read; production passes the process env at the outermost caller |
| Trigger/notification refusals | Domain (`paladin-core` trigger) for the typed error and validate | Application (`orchestration`), setup (`service_runner`) for the enforcement points | Pure validation in core; refusal at the places a trigger or a config becomes live |
| Onboarding result summary | CLI command layer | — | Presentation of probe results |

## Standard Stack

No new dependency is required. Everything below is already in the tree.

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| reqwest (blocking) | 0.12.28 (`Cargo.lock`) | News API client; `redirect::Policy::none()`, `Error::without_url()` | Workspace HTTP client; all LLM adapters and the webhook client already use `Policy::none()` [VERIFIED: vendored `reqwest-0.12.28/src/redirect.rs:58`, `error.rs:88`] |
| config | 0.15.23 (`Cargo.lock`) | `Settings::new()` loader; `Environment::source(Some(map))` injects the env map | Existing loader; injection seam verified [VERIFIED: vendored `config-0.15.23/src/env.rs:227`] |
| serial_test | existing dev-dep | Remains for non-env serialisation only | D-09 rejects it as the env fix |
| mockito | 1.7.0 (dev-dep of `paladin-content`) | Header / redirect tests for the News API fetcher | Already a dev-dependency |
| thiserror | workspace | Typed errors for D-13/D-14/D-15 | House error pattern |
| PyYAML | 6.0.1 locally; used by existing gate scripts | Structural parse in the D-08 gate | `check-workflow-triggers.sh` and `check-workflow-suppressions.sh` already run it in CI's offline-gates job |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| `paladin_llm::redaction` in `paladin-content` | Local exact-match replace | `paladin-llm` is an optional dependency of `paladin-content` behind feature `llm`, and `news-api = []` does not enable it. Do not couple the features; the News API fix needs no body text, so redaction is defence in depth only |
| `temp_env` / `serial_test` on readers | Injected lookup (D-09, locked) | Locked; not researched further |

**Installation:** none. **Package Legitimacy Audit:** this phase installs no external package; the only version-pin change is `cargo-release` 1.1.2 -> 1.1.7 in a Dockerfile, already named in `release.toml:49`. `cargo search cargo-release` and the crates.io index (`index.crates.io/ca/rg/cargo-release`) list 1.1.7 as the latest published version [VERIFIED: crates.io index, this session]. The `gsd-tools query package-legitimacy` seam was not run: there is nothing new to classify.

## Findings That Change the Plan

### F1. HYG-04 / D-06: the worker is the API binary (code change required)

Evidence:
- `k8s/server/worker-deployment.yaml:1-9, 55` — "Same image as k8s/server/deployment.yaml (the paladin-server binary), different env"; `image: paladin-server:0.11.1`; `containerPort: 8080`; probes `/health` and `/ready`.
- `src/bin/paladin-server.rs:196` — `let auth = build_auth_config(&http.auth)?;` runs before `TcpListener::bind` (:354) and the full route set (`agent_router` + `thread_router` + `run_router`, :338-340) is mounted regardless of role.
- `src/config/agents.rs:157-169` — `AuthConfig::default()` has `enabled: true`, `api_keys: []`.
- `src/bin/paladin-server.rs:513-519` — enabled with no credentials returns `Err("authentication is enabled but no credentials are configured ...")`. Pinned by the test `build_auth_config_fails_closed_when_enabled_with_no_credentials` (:1127). That contract must stay for the API role.
- Deny-all is expressible without refusing boot: `require_authentication` (`crates/paladin-web/src/agent_auth.rs:243-262`) with `AgentAuthConfig { enabled: true, api_keys: {}, token_verifier: None }` answers every `/v1` request 401; `/health` and `/ready` are outside the auth layer.

Consequences and options (the owner or planner picks one; recommendation first):
1. **Explicit worker role signal (recommended).** The worker Deployment sets one env var (name is the planner's call, for example `PALADIN_SERVER_ROLE=worker`); `run()` reads it once and, for the worker role, skips `build_auth_config` and builds a deny-all `AgentAuthConfig`. The API role is untouched, so the fail-closed contract and its test stay. New operator-visible surface: needs a MIGRATION row and a CHANGELOG entry (the root crate `paladin-ai` publishes the binary). Document it in `k8s/README.md` and the worker manifest.
2. Treat an absent `http.auth` block (not `enabled: true` with no keys) as deny-all. No new knob, but it changes the API role's boot behaviour for a config that forgot `http.auth` (from refused to booted-and-401-everything) and `HttpConfig.auth` is not an `Option` today, so absence is not representable without a public type change. Not recommended.
3. Ship `http.auth.enabled: false` in the worker file — rejected by D-06 (open routes on a pod with a listener).

**Coupling the planner must resolve (Open Question 1).** `build_run_api` (`run_api_wiring.rs:1208-1214`) calls `treasurer_config.allowance.validate_against(&known_tenants, &known_api_keys, ...)` where both sets are derived from the auth config (`known_allowance_targets`, :1601). A `treasurer.allowance.api_keys.<name>` entry whose name is not in `http.auth.api_keys` is a boot error ("names no key in http.auth.api_keys", `treasurer.rs` `validate_against`). `ScheduleService::tick_once` submits scheduled runs through `RunSubmissionService`, which admits against the creator's allowance (`schedule/service.rs:374-390`), and `APP_SCHEDULES_ENABLED=true` is set only on the worker Deployment. So a worker config that drops `http.auth.api_keys` must also drop `treasurer.allowance` entries (silently disabling allowance enforcement on scheduled runs) unless the worker role skips or relaxes the cross-check. This is a spend-control decision, not a mechanical one.

Other worker-config facts:
- The worker legitimately references `paladin-secrets` (infra Secret) at `worker-deployment.yaml:82` and `:93` (`run-db-url`, `redis-url`). The D-08 check must match the exact name `paladin-server-secrets`, not a prefix, and must ignore YAML comments.
- `paladin-server-secrets` appears at `:119` (provider key `secretKeyRef`) and `:150` (config volume `secretName`). Both move to the new Secret (D-05, D-07).
- `k8s/server/secret.yaml.example` ships `key: ""` on every API key, deliberately (header comment): an unfilled template refuses boot with `'key' must not be empty`. The worker example has no keys at all, so it must not fail that rule.

### F2. HYG-09 / D-15: `notifications.enabled` defaults to true

- `src/config/notifications.rs:30-41` — `NotificationConfig::default()` sets `enabled: true` (and default `email` and `system` adapter configs).
- `src/config/settings.rs:197-201` — `self.notifications.clone().unwrap_or_default()`; `Settings::default()` carries `notifications: Some(NotificationConfig::default())` (:502).
- The `notifications` feature is not a default feature (`Cargo.toml:526`, `default = ["llm-openai", "llm-anthropic", "llm-deepseek"]`), so this bites only feature-on builds, but there it bites every config without a `notifications:` key. No shipped config sets `notifications:` (`git grep` over `*.yml`/`*.yaml`: none). `config.test.yml:68 notifications_enabled: true` is an unrelated `user_preferences` key.
- `init_notification_service` (`service_runner.rs:575-607`) is reached only from `run_services` (`service_runner.rs:168-173`), itself only from `setup_and_run` (`src/config/setup/mod.rs:9`, called by `src/main.rs`). `init_user_service` requires the notification service to exist (`:548-551`), so the disabled path must keep returning a service.

Options: (a, recommended) refuse only when the operator opted in: `settings.notifications` is `Some` with `enabled: true` as loaded (absent block is `None` for a loaded file) or `APP_NOTIFICATIONS_ENABLED` parsed true; keep the disabled and implicit-default paths as today with the "adapter registration pending" log promoted to a `warn!`. (b) Flip `NotificationConfig::default().enabled` to `false` (public `Default` change: MIGRATION row, API-surface unaffected, behaviour change for feature-on users). (c) Refuse on the default (breaks feature-on default boot; not advisable). Ask the owner (Open Question 2).

### F3. HYG-09 / D-13, D-14: where a refusal cannot be bypassed

Entry paths for a trigger carrying `payload_conditions` or `time_conditions.cooldown_seconds` (all verified by `git grep`):

| Path | Evidence | Bypasses constructor refusal? |
|------|----------|-------------------------------|
| `Trigger::new` / `Trigger::with_config` | `trigger.rs:139`, `:172`; both return `Self` | n/a (infallible: changing to `Result` is a semver break of `paladin-ai-core`) |
| Struct literal `Trigger { .. }`, `TriggerCondition { .. }`, `TimeCondition { .. }` | all fields `pub`, `trigger.rs:46-136` | Yes |
| `serde` `Deserialize` of `Trigger`, `TriggerCondition`, `TimeCondition`, `WorkflowListener` | derives at `trigger.rs:46,61,72,99`; `workflow.rs:34-39` | Yes |
| Post-build mutation (`trigger.condition.payload_conditions.push(..)`) | pub fields | Yes |
| `WorkflowEventListener::create_trigger` | `src/application/services/orchestration/mod.rs:971-1010` clones `self.conditions.first()` into `Trigger::new` | The one production path; already returns `Result<_, ListenerError>` |
| `Orchestrator::create_workflow_listener` | `orchestration/mod.rs:887-901`, returns `Result<_, OrchestratorError>`, called at `:329` | Earliest registration seam |
| `Trigger::matches_event` | `trigger.rs:196-219`; no caller outside `trigger.rs` (two in-file tests, `:562`, `:570`) | `bool`: cannot return an error |
| `WorkflowEventListener::should_process` | `orchestration/mod.rs:963-969` evaluates only `event_type_pattern`; ignores payload, priority, time and cooldown | Silent today |

Recommended enforcement (additive, no signature break in `paladin-ai-core`):
1. Add `TriggerCondition::validate(&self) -> Result<(), TriggerConditionError>` in `trigger.rs` (new `thiserror` enum, `#[non_exhaustive]`, variants for unsupported payload condition and unsupported cooldown; message states the feature is not implemented and never echoes a JSONPath).
2. Call it at `create_workflow_listener` (refuse at registration with `OrchestratorError::ConfigurationError`/`ListenerError::InvalidConfiguration` wrapping the typed error) and again in `create_trigger`.
3. Make `Trigger::matches_event` fail closed (return `false`) when `validate()` fails, and make `Trigger::start_processing` (already `Result<(), String>`) return the typed error's text, so a trigger built by literal or `serde` can never execute with an unevaluated condition. The two behaviour changes (`matches_event` now `false`, `start_processing` now `Err`) each need a MIGRATION row and CHANGELOG entry in `paladin-ai-core` (D-17).
4. Fix `crates/doc-examples/src/orchestration.rs:188-198` (sets `cooldown_seconds: Some(300)`) and `docs/src/user-guides/orchestration.md:266-268` ("payload conditions ... and a cooldown"), which document both features as working. The example never builds a `Trigger`, so it keeps compiling; it must stop advertising the field.

Fixtures that set the fields today: none besides the doc example. Every `Trigger::new` caller in `src/` and `src/test_support/event_factory.rs` passes `payload_conditions: vec![]` and `time_conditions: None` (`listener.rs:756-758, 797-799, 1182-1184`; `event_factory.rs:224-226, 244-246, 261-263`), so no test starts failing.

D-16 confirmed: `council_service.rs:734` comment is stale (`CouncilExecutionService::new(paladin_port, garrison_port, registry)` at `:83-87` already takes the registry). Delete the comment; nothing else.

### F4. HYG-07: `read_env` is not the single seam, and the numbers moved

- `src/config/env_utils.rs:52` `read_env` is used by 16 modules. These do **not** use it and call `std::env::var` directly in non-test code: `file_storage.rs` (12), `herald.rs` (8), `queue.rs` (8), `notifications.rs` (8, feature-gated), `citadel.rs` (5), `settings.rs` (18, in `get_garrison_config`, `get_sanctum_config`, `get_vision_config`, `Settings::new`'s `APP_ENV`), `service_runner.rs` (6). The conversion must reach all of them.
- `Settings::new()` (`settings.rs:138-148`) uses `config::Environment::with_prefix("APP")`, which reads the process environment inside the third-party crate. Inject with `Environment::with_prefix("APP").source(Some(map))` [VERIFIED: `config-0.15.23/src/env.rs:227`]. It also resolves `File::with_name("config")` against the process cwd, which is why `tests/config_example_roundtrip.rs:364-380` calls `std::env::set_current_dir` (a second process-global mutation, guarded only by `#[serial]`). D-12 should add a path-taking, lookup-taking constructor so that test touches neither env nor cwd.
- `tests/config_example_roundtrip.rs:22` claim "sets, reads and depends on no `APP_*`" is false only for `full_fixture_round_trips_through_settings_new` (`:364`, `#[serial]`, calls `Settings::new()`); the `load_from_file` tests use only `File` sources and are env-independent.
- `#[serial_test::serial(paladin_run_api_wiring_openai_api_key)]` (`run_api_wiring.rs:1767`) is a named key group: it serialises only against tests sharing that key, so any unannotated test that reads env still races. That is the defect, in miniature.

## Fresh `set_var` / `remove_var` Inventory (D-09, D-10, D-11)

Method: `grep -rnE "\b(set_var|remove_var)\s*\(" --include=*.rs src tests crates benches examples`, comment lines excluded, then counted per occurrence (multi-line `set_var(` calls counted once). 3 doc-comment mentions in `crates/paladin-llm` excluded.

**Total: 396 calls (206 `set_var`, 190 `remove_var`) in 42 files.** Excluding `examples/` (15 calls, 5 files): **381 calls in 37 files** (`src/config` 248, `tests` 80, `src` other 50, `crates` 3). CONTEXT's "324 in 34" does not reproduce; the planner should use these figures. Only **one** production (non-test) call exists: `src/infrastructure/adapters/logs/system_log_adapter.rs:131`. Everything else is in `#[cfg(test)]` code, `tests/`, or `examples/`.

| Group | Files (calls) | Total |
|-------|---------------|-------|
| `src/config` unit tests | treasurer 32, file_storage 24, engine 24, env_utils 23, agent_runtime 20, trace 18, herald 16, node_cache 14, waypoint_store 13, run_store 13, run_queue 13, citadel 10, webhooks 6, waypoint_retention 6, run_worker 6, schedules 4, settings 2, run_stream 2, assistants 2 | 248 |
| `src` infrastructure | `web/run_api_wiring.rs` 36, `cadence.rs` 7, `web/facade_provisioner.rs` 2, `adapters/logs/system_log_adapter.rs` 1 (production) | 46 |
| `src` bin and CLI | `bin/paladin-server.rs` 3 (`OverlayEnvGuard`), `application/cli/commands/setup_check.rs` 1 | 4 |
| `tests/` unit and config | `unit/settings_config_test.rs` 33, `unit/llm/provider_factory_test.rs` 10, `lib.rs` 2 | 45 |
| `tests/` cli and integration | `cli/run_export_test.rs` 8, `cli/integration_tests.rs` 5, `cli/graph_export_test.rs` 4, `cli/mod.rs` 1, `integration/system_log_integration_test.rs` 6, `integration/cli_integration_test.rs` 4, `integration/e2e_platform_api_test.rs` 4, `integration/v0_9_config_boot_test.rs` 3 | 35 |
| `crates/` | `paladin-eval/src/runner.rs` 3 (`PALADIN_EVAL_LIVE_ENV`) | 3 |
| `examples/` (outside D-10's stated scope) | `graceful_shutdown.rs` 6, `node_result_cache.rs` 3, `war_engine_configuration.rs` 2, `observability_tracing.rs` 2, `control_flow_dynamic_routing.rs` 2 | 15 |

`paladin-llm` already has the pattern: `type EnvLookup<'a> = &'a dyn Fn(&str) -> Option<String>` and `process_env` (`provider_factory.rs:50-56`), with `create_from_config_with_env` / `is_configured_with_env` `pub(crate)` and `*_from_lookup`-style adapter constructors (`from_env` doc comments at `qwen/adapter.rs:266`, `grok/adapter.rs:166`, ...). Copy this type and name into `src/config/env_utils.rs` (`pub type EnvLookup<'a>`, `pub fn process_env`).

### Overlay and env-reader functions (additive-API constraint)

All of `src/config` belongs to the published crate `paladin-ai` (`Cargo.toml:67`; the root crate is the facade), and `.project/current-exports.txt` (8661 lines) lists every `EnvOverridable` impl, so each added method shows up in the baseline.

- `pub trait EnvOverridable { fn apply_env_overrides(&mut self); }` (`env_utils.rs:35`) with **33 impls**: `WaypointRetentionConfig`, `TraceConfig`, `HeraldConfig`, `AssistantsConfig`, `EngineConfig`, `WaypointStoreConfig`, `WebServerConfig`, `QueueConfig`, `NotificationConfig` (feature `notifications`), `CadenceConfig`, `TreasurerConfig`, `RunStreamConfig`, `WebhooksConfig`, `NodeCacheConfig`, `FileStorageConfig`, `RunQueueConfig`, `CitadelConfig`, `RunStoreConfig`, `RunWorkerConfig`, `SchedulesConfig`, plus 13 in `agent_runtime.rs` (`AgentRuntimeConfig`, `ModelCallLimitConfig`, `TokenBudgetConfig`, `ToolCallLimitConfig`, `GuardrailConfig`, `HistoryTrimmerConfig`, `SummarizationConfig`, `VaultRecallConfig`, `ModelRetryConfig`, `ModelFallbackConfig`, `ToolErrorConfig`, `StructuredOutputConfig`, `VaultToolsConfig`). Two more in `env_utils.rs` tests.
- `pub fn read_env<T: FromStr>(name) -> Option<T>` (`env_utils.rs:52`, doc-tested).
- `pub` getters on `Settings` that overlay: `get_queue_config`, `get_file_storage_config`, `get_notification_config`, `get_garrison_config`, `get_sanctum_config`, `get_citadel_config`, `get_herald_config`, `get_treasurer_config`, `get_trace_config`, `get_agent_runtime_config`, `get_web_server_config`, `get_vision_config`; plus `Settings::new()`.
- Other `pub` readers of process env: `infrastructure::cadence::build_cadence` (`cadence.rs:128`, reads `std::env::var(url_env)` at :146), `SystemLogAdapterConfig::from_env` and `SystemLogAdapter::from_env`, `run_api_wiring` store builders (5 `std::env::var(url_env)` at :341, :419, :477, :534, :564), `paladin-llm` `LlmProviderFactory::{create_from_config, is_configured, list_available_providers, get_default_provider}` and each adapter config's `from_env()`.
- Direct call sites by file (production code, tests excluded): `read_env` — agent_runtime 31, treasurer 10, trace 9, engine 7, node_cache 7, webhooks 3, waypoint_store 3, waypoint_retention 3, run_worker 3, run_store 3, run_queue 3, schedules 2, web_server 1, run_stream 1, assistants 1, env_utils 3. Direct `env::var` — see F4.

**Additive trait design (D-11).** Add to `EnvOverridable` a provided method pair so external implementors keep compiling:

```rust
// Source: pattern from crates/paladin-llm/src/provider_factory.rs:50-56; trait shape is a recommendation.
pub type EnvLookup<'a> = &'a dyn Fn(&str) -> Option<String>;
pub fn process_env(name: &str) -> Option<String> { std::env::var(name).ok() }
pub fn read_env_from<T: std::str::FromStr>(env: EnvLookup<'_>, name: &str) -> Option<T> {
    env(name)?.parse::<T>().ok()
}
pub fn read_env<T: std::str::FromStr>(name: &str) -> Option<T> { read_env_from(&process_env, name) }

pub trait EnvOverridable {
    /// Existing method: delegates to the lookup form by default.
    fn apply_env_overrides(&mut self) { self.apply_env_overrides_from(&process_env) }
    /// New: in-repo impls implement THIS. Default keeps an old external impl (which only
    /// overrides `apply_env_overrides`) compiling; it ignores `env`, which the docs must say.
    fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) { let _ = env; self.apply_env_overrides() }
}
```

Mutual defaults are safe because an implementor must override at least one; document that. [ASSUMED] that `cargo-semver-checks` classifies "required method became provided + new provided method" as non-breaking; confirm with `make check-semver` (needs crates.io) or reason from the semver reference, and refresh `.project/current-exports.txt` with `make api-surface-update`. Add `Settings::get_*_config_from(&self, env: EnvLookup<'_>)` and `Settings::new_with(path_stem, env_map)`; keep every existing signature.

### Calls that cannot (or should not) be converted: the reasoned allowlist candidates

These feed the allowlist for the D-10 gate (format below). Each needs a one-line reason; an entry that exempts nothing must fail as stale.

| Call site | Why it may stay | Better option if the planner wants zero |
|-----------|-----------------|------------------------------------------|
| `system_log_adapter.rs:131` `set_var("RUST_LOG", ..)` (production, inside `INIT.call_once`) | `env_logger::Builder::from_default_env()` reads `RUST_LOG` itself (third-party reads env) | Replace with `Builder::parse_filters(&config.log_level)`; removes the production mutation |
| `tests/lib.rs:93` `RUST_BACKTRACE`, `:96` `ENVIRONMENT` (a `Once` init) | std's panic hook reads `RUST_BACKTRACE` directly; nothing injectable | Allowlist; `ENVIRONMENT` is probably removable (confirm no reader) |
| `tests/cli/mod.rs:44` `NO_COLOR` (a `Once`) | Read by the `colored`/console crates directly | The next line already calls `colored::control::set_override(false)`; the `set_var` is likely redundant: try deleting it first |
| `tests/integration/system_log_integration_test.rs` (6) | Tests `SystemLogAdapterConfig::from_env`, whose contract is the process env | Add additive `from_lookup(env)` and test that |
| `tests/unit/llm/provider_factory_test.rs` (10, guarded by a `Mutex`) | Tests public env-only API (`list_available_providers`, `get_default_provider`) | Move to `paladin-llm` unit tests (where `*_with_env` is visible) or add `pub` `_with_env` variants |
| `tests/cli/run_export_test.rs` (8), `graph_export_test.rs` (4), `integration/cli_integration_test.rs` (4) | CLI command code calls `apply_env_overrides()` and `env::var` internally (`src/application/cli/commands/{run,graph,treasury,agent,battalion,arsenal}.rs`) | Thread an env lookup parameter into those command entry points (additive) |
| `tests/integration/e2e_platform_api_test.rs:354-355`, `run_api_wiring.rs` (32 `OPENAI_API_KEY` calls) | Provider adapters read `OPENAI_API_KEY` / `OPENAI_BASE_URL` through `LlmProviderFactory::create_from_config` -> `process_env` | [ASSUMED] set a literal `llm.openai.api_key` / `base_url` in the test `Settings` so no env is read; needs a Wave 0 spike |
| `run_api_wiring.rs:4879-4956`, `cadence.rs:264-713`, `facade_provisioner.rs:847` (`*_URL` vars named by `url_env`) | `std::env::var(url_env)` inside `build_*_store` / `build_cadence` | Add `build_cadence_with_env` and `*_with_env` store builders (additive `pub`) |
| `setup_check.rs:447`, `crates/paladin-eval/src/runner.rs:1715-1753` | Code under test reads env directly | Inject the key / live-flag lookup (small, local) |
| `src/bin/paladin-server.rs:859-893` `OverlayEnvGuard` | The guard D-09 makes unnecessary | Delete; make `load_settings` take a lookup (`load_settings_with`, bin-private) |
| `examples/*` (15) | Demonstrate the user-facing env contract; D-10 names `src`, `tests`, `crates` | Leave; record `examples/` as an explicit gate exclusion with the reason |

### Proposed split (disjoint file sets, parallel waves)

- **Wave 1, foundation (blocks conversions).** Plan A: `src/config/env_utils.rs`, `src/config/mod.rs` re-exports, `src/config/settings.rs`, `tests/unit/settings_config_test.rs`, `tests/config_example_roundtrip.rs` (D-12), `.project/current-exports.txt` refresh. Plan B (parallel, shares nothing with A): the D-10 gate `scripts/check-env-mutation.sh` + `scripts/check-env-mutation.allowlist` + `tests/scripts/check-env-mutation_test.sh` only; do **not** wire it into `check-gates` yet.
- **Wave 2, conversions (all depend on A, mutually disjoint, run in parallel).**
  - C `agent_runtime.rs`, `trace.rs`, `engine.rs`, `node_cache.rs` (76 calls)
  - D `run_store.rs`, `run_queue.rs`, `run_worker.rs`, `waypoint_store.rs`, `waypoint_retention.rs` (51)
  - E `file_storage.rs`, `herald.rs`, `citadel.rs`, `queue.rs`, `notifications.rs`, `schedules.rs`, `webhooks.rs`, `assistants.rs`, `run_stream.rs`, `web_server.rs` (64 calls plus the direct `env::var` readers)
  - F `src/config/treasurer.rs` **owned by the HYG-02/03 plan** (32 calls converted in the same plan, so one plan owns the file)
  - G `src/infrastructure/web/run_api_wiring.rs`, `cadence.rs`, `facade_provisioner.rs`, `src/bin/paladin-server.rs` (48); also takes the `operator_webhook_secret_warning_line` doc comment at `run_api_wiring.rs:827-829`, which says a `${...}` placeholder is silent (now false)
  - H CLI seam plus `tests/cli/*`, `tests/integration/*`, `tests/lib.rs`, `tests/unit/llm/provider_factory_test.rs`, `setup_check.rs` (about 48)
  - I `crates/paladin-eval/src/runner.rs` (3) and `system_log_adapter.rs` (1)
- **Last wave, wiring.** One plan edits `Makefile` (`check-gates` prerequisites), `.github/workflows/ci.yml`, and CHANGELOG/MIGRATION once, after every conversion. Wiring earlier turns the tree red mid-phase. The D-08 worker check and the D-10 check both edit `Makefile` and `ci.yml`: serialise them in this one plan.

## HYG-01 through HYG-09: implementation facts

### HYG-01 News API (`crates/paladin-content/src/adapters/input/news_api_fetcher.rs`)
- Current: `:54 reqwest::blocking::Client::new()` (follows up to 10 redirects), `:66` URL carries `&apiKey={}`, `:143 .get(&url)`, `:299 assert!(url.contains("apiKey=test-key"))`.
- Error echo: `:146 .map_err(|e| format!("Failed to fetch from News API: {}", e))`; reqwest's `Display` includes the request URL. Fix with `e.without_url()` before formatting [VERIFIED: `reqwest-0.12.28/src/error.rs:88`]. Also embedded server-controlled text: `news_response.status` at `:156-160` (bound and sanitise it).
- **Redirect risk is real for a custom header.** reqwest strips only `Authorization`, `Cookie`, `Cookie2`, `Proxy-Authorization`, `WWW-Authenticate` on a cross-host redirect [VERIFIED: `reqwest-0.12.28/src/redirect.rs:239-250`]. An `X-Api-Key` header is forwarded to the redirect target, so `Policy::none()` is mandatory, not optional. The house pattern for a credential-bearing client is `provider_probe.rs:48-55` (timeout + `Policy::none()` + a mapped build error); copy it. `reqwest::blocking::ClientBuilder::redirect` exists [VERIFIED: `blocking/client.rs:341`].
- `NewsApiFetcher::new(String) -> Self` is infallible; `Client::builder().build()` is fallible. Keep the public signature: store `Result`-free by falling back to a client built lazily, or add a `try_new` and have `new` use `unwrap_or_else` to a `Client::new()` only if builder fails (builder failure is TLS-backend init, same failure `Client::new()` would panic on). Planner's call; do not panic.
- **Derived `Debug` prints the key.** `#[derive(Debug, Clone)]` on `NewsApiFetcher` (`:10`) with `api_key: String`; the test `test_fetcher_debug_format` (`:521`) only asserts the type name. Replace with a manual `Debug` that prints `<redacted>` (security.instructions.md: no config type carrying a key is `Debug`-formatted). `check-first-log-line.sh` rule 2 does not cover this file (scope is `src/config/**` and `crates/*/src/**/config*.rs|settings*.rs`), so it will not flag it; add a unit test.
- Mark the header value `set_sensitive(true)` (`http::HeaderValue::set_sensitive`, [VERIFIED: `http-1.4.1/src/header/value.rs:314`]) so any `Debug` of the request redacts it.
- Testing needs a base-URL seam: no injection exists (`test_fetch_content_list_success` at `:240` builds a mock and asserts nothing). Add a private/`pub(crate)` `base_url` field; `NewsApiFetcher` is `#[doc(hidden)]` and absent from `api_surface_current.txt`/`.project/current-exports.txt`, so the baseline does not move. Tests: (1) mockito asserts header `x-api-key` present and `apiKey` absent from the request line; (2) a 302 to a second mockito server proves the second server never sees the header and the call returns an error; (3) error text from a connection failure contains neither the key nor the URL; (4) `Debug` omits the key. Plant-red: revert to `Client::new()` and (2) must fail.
- Cross-file effects: `CODEQL-DISMISSALS.md` alert 54 (`path = ...news_api_fetcher.rs:143`) cites `build_news_api_url` lines 64-72 and names HYG-01 as its `revisit_condition`; update its `why_dismissed`/`scope`/`revisit_condition` text (the gate `check-codeql-dismissals.sh` checks only that the path exists, not the line). `doc-examples` (`crates/doc-examples/src/content.rs:40-44`) builds the fetcher with `NewsApiFetcher::new(..)`; no change needed.
- Behaviour change in published `paladin-content` (feature `news-api`): MIGRATION row + `crates/paladin-content/CHANGELOG.md` entry (next free MIGRATION id is **M-B-87**; M-B-86 is the last at `MIGRATION.md:48`; confirm before writing).
- Header name `X-Api-Key` is accepted by News API: [ASSUMED] (newsapi.org was unreachable: `getaddrinfo ENOTFOUND newsapi.org`; it must be allowed in the session network settings to verify). CONTEXT already names the header.

### HYG-02 / HYG-03 Treasurer webhook secret (`src/config/treasurer.rs`)
- Overlay: `:987-991` `webhook.secret = Some(v).filter(|s| !s.is_empty())` assigns even when the env value is empty, which wipes a YAML secret. Fix: filter on the env value before assigning (`read_env::<String>(NAME).filter(|s| !s.is_empty())`). Keep "applied only to an existing webhook".
- Refusal site: `AllowanceConfig::resolve` (`:538-552`) already refuses an empty webhook `url`; add the secret check beside it, `if secret.contains("${")`, message naming `treasurer.allowance.webhook.secret`, never echoing the value or variable name, and pointing at `APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET`. `resolve` is reached through `TreasurerConfig::allowance_policy()` -> `validate()` (`:951-955`), and the server calls `settings.get_treasurer_config().validate()` (post-overlay) at `paladin-server.rs:137-140` and again inside `Settings::validate()` (`settings.rs:161`). So D-03 (final value after overlay) holds with no extra plumbing, and the YAML-placeholder-plus-real-env pattern boots.
- The refusal runs when the allowance has no entries too (`resolve` validates the webhook regardless), which matches "refused at boot".
- Tests to change: `yaml_env_placeholder_is_not_expanded` (`:1770`, asserts literal `${ALLOWANCE_WEBHOOK_SECRET}` loads: keep the load assertion, add the `validate()` refusal and the env-override-boots case), `empty_env_operator_webhook_secret_is_treated_as_absent` (`:1828`, rewrite to assert the YAML secret survives; the `None` case becomes "empty env, no YAML secret"), `env_override_allowance_webhook_secret_only_with_a_webhook` (`:1800`, still valid). The test at `run_api_wiring.rs:3464` loops over `"${ALLOWANCE_WEBHOOK_SECRET}"` to prove the warning line never echoes it; the warning function stays (`operator_webhook_secret_warning_line`, `:836-851`), keep the test, fix its doc comment.
- Prose that states "a `${VAR}` placeholder is not expanded" now needs "and is refused at boot": `treasurer.rs:37, :437-439`, `config.example.yml:375`, `tests/fixtures/config/config.example.full.yml:360` (note that fixture comment already shows a mangled `<placeholder>`; it is a derived fixture, keep it a derived copy), `docs/src/getting-started/configuration.md:516, :654`, `docs/src/architecture/treasurer.md:231-232`, `docs/src/deployment-topologies/http-service-host.md:194-195`.
- Existing CHANGELOG line 163 and `MIGRATION.md:324` (item 11) describe the old "empty is treated as absent + warn" behaviour; the new MIGRATION row must say a YAML secret now survives an empty env var.

### D-04 Every shipped file that carries a Paladin config

| File | `${` in webhook secret or `http.auth` key? | Boots under D-02/D-03? |
|------|-------------------------------------------|------------------------|
| `config.example.yml` (baked into `Dockerfile.server`) | No (`api_keys: []`, no uncommented `webhook:`; `${...}` appear only in `llm.*.api_key` and comments) | No placeholder refusal. Still refuses at `build_auth_config` (enabled, no credentials) by design (Dockerfile.server:11-13) |
| `k8s/server/secret.yaml.example` (`config.yml` block) | No | No placeholder refusal; every `key: ""` refuses with `'key' must not be empty` by design (file header) |
| new worker example (D-05) | No `http.auth` block | Must boot under the D-06 worker path; cannot boot under the API path (F1) |
| `scripts/sdk-smoke/smoke-config.yml` | No (literal `sdk-smoke-test-key`) | Yes |
| `tests/fixtures/config/config.example.full.yml` | No (literal `test-key-not-a-secret*`, webhook secret literal at `:367`) | Yes |
| `tests/fixtures/config/config.example.redis-cadence.yml`, `tests/fixtures/config/v0.9.0-config.test.yml`, `config.test.yml` | No auth, no webhook | n/a |
| `tests/fixtures/config/v0.9.0-config.example.yml` | **Yes**: `${PALADIN_API_KEY_CI}`, `${PALADIN_API_KEY_APP}` at `:158, :161` | Already refused today (Phase 54 D-01) and does not parse at HEAD either (`tests/fixtures/config/README.md`); frozen evidence copy, exclude from the D-04 test and say so |
| `docs/src/deployment-topologies/http-service-host.md:81`, `docs/src/getting-started/configuration.md:643` | `key: ""` / allowance map only | Doc snippets validated for parsing by `check-doc-config`, not booted |
| `k8s/configmap.yaml`, `k8s/secret.yaml.example` (legacy `paladin-secrets`), `docker/docker-compose*.yml` | No `http.auth`, no webhook | n/a (compose mounts the user's `config.yml`) |

**Test shape consequence for D-04:** "boots clean" cannot mean "`build_auth_config` succeeds" for the two shipped templates with empty keys. Assert (a) `Settings::load_from_file` succeeds, (b) `AuthConfig::validate()` returns no `unexpanded` placeholder error, (c) `TreasurerConfig::validate()` returns no webhook-secret placeholder error, and (d) for the two templates, the only auth refusal is the documented `must not be empty` / no-credentials one (assert the exact message class so a regression to a placeholder is red). Extract the k8s example's embedded `config.yml` with PyYAML in the test harness or in Rust via `serde_yaml` (already used by `tests/config_example_roundtrip.rs`).

### HYG-05 `s3_error_code` (`crates/paladin-storage/src/minio.rs:154-160`)
- Production call sites: `s3_err_summary` (`:172`, itself called from 19 sites) and the complete-multipart `<Error>` body path (`:1183`); plus one test (`:1360`). CONTEXT's "4 call sites" is 2 production + 1 test + the definition.
- Today: `body.split_once("<Code>")...chars().take(64)`: bounds but does not filter, so `<Code>` text carrying newlines, control characters, ANSI, or a key-shaped token flows into `FileStorageError` text, log lines and the health report.
- `paladin-storage` does **not** depend on `paladin-llm` (`Cargo.toml:62` is a comment only), so `paladin_llm::redaction` is unavailable. Do not add that dependency for this. Recommended: validate the whole token against a strict shape (`[A-Za-z][A-Za-z0-9_.-]*`, at most 64 characters) and return `"unknown"` on any miss, so a non-conforming token is dropped rather than sliced; because the filter runs on the whole token before any length decision there is no truncation boundary to slice a secret across (redact-before-bound by construction). Optionally reject tokens starting `AKIA`/`ASIA`. Unit tests: newline, ANSI escape, 65-character code, `AKIA...` code, empty `<Code></Code>`, and the existing `s3_err_summary_never_echoes_the_response_body` (`:1348`).
- Behaviour change (error text for odd codes becomes `unknown`): CHANGELOG entry in `crates/paladin-storage/CHANGELOG.md`; a MIGRATION row is arguable (diagnostic text), decide with the others.

### HYG-06 Onboarding (`src/application/cli/commands/onboarding.rs:288-340`)
- `ApiValidationStep::execute` prints `formatter.success("All API keys validated successfully!")` (`:338`) after the loop regardless of outcome, and also when no provider had a key (nothing was validated). The `Err` arm already prints `Validation failed: ...` and a continue-anyway warning (`:324-332`).
- Fix: count `validated`/`failed`/`skipped`; extract a pure `fn validation_summary(validated, failed) -> Summary` and unit-test it (the step itself calls `block_in_place` + live network; the probe functions' injectable `*_at(url, key)` forms exist in `provider_probe.rs:93-135`). Print success only when `failed == 0 && validated > 0`; a partial-failure line otherwise. `Ok(StepResult::Continue)` stays (the warning text says setup may continue).
- The probes already redact before bounding (`provider_probe.rs:67-85`, `diagnostic_excerpt`) and refuse redirects (`probe_client`, `:48-55`). The error-arm `e` is a `CliError` built from those; no extra redaction needed. `send()` errors at `:107` format the `reqwest` error with `{}` (URL only, the key travels in a header), acceptable but `without_url()` is cheap there too.

### HYG-08 `.devcontainer/Dockerfile.dev`
- `:129 RUN cargo install --locked --version 1.1.2 cargo-release`; `release.toml:48-50` records that the lockstep bump ran on 1.1.7 installed with `--locked`. Only `Dockerfile.dev` pins a version; `Makefile:101` and `docs/src/appendix/release-automation.md:56,160`, `docs/src/contributing/development-setup.md:660` install unpinned, while the docs say "pinned and `--locked`". Minimum fix: `1.1.2` -> `1.1.7`. Optional hardening: pin the same version in those unpinned commands and add a drift check to an existing gate (for example `check-version-strings.sh`) so the two pins cannot diverge again. Update the comment at `:127-128`.
- Phase 63 already rewrote the MSRV literal in `.devcontainer`; read `Dockerfile.dev` fresh before editing.

## Gate wiring and how a gate proves itself red

- **Makefile** (`Makefile:225-293`): one `.PHONY` target per script with a `##` description, then added to the `check-gates` prerequisite list at `:293` (`check-changelogs ... check-key-shapes check-first-log-line`). `make test-shell-guards` (`:301-316`) loops over every `tests/scripts/*_test.sh`, so a new `*_test.sh` is discovered automatically.
- **CI** (`.github/workflows/ci.yml`): CI does not call `make check-gates`; each gate script has its own named step in the `cargo-deny` job (display name "License & Dependency Policy", job starts `:125`, steps through about `:272`), for example `Check startup logging renders no configuration (GATE-08)` at `:206` runs `./scripts/check-first-log-line.sh`. `Run shell-guard regression tests` (`make test-shell-guards`) is in the same job. A gate that is only in the Makefile "cannot fail a pull request" (the comment at `:209-212` records exactly that mistake for `check-doc-models`). Add both new gates as CI steps.
- **Script shape to copy** (`scripts/check-first-log-line.sh`): header comment states scope and rules; test-seam env var (`FIRST_LOG_LINE_ROOT`) points the script at a fixture root; `python3 -I -` stdlib-only body; first output line `STATUS: OK|FAIL|PROBE_TARGET_MISSING`; one `FAIL: <CODE>: <path>:<line>: ...` per finding that never prints a value; a required target that is absent or a glob that matches nothing is `PROBE_TARGET_MISSING` (exit 2), never a silent pass; exit 0 clean / 1 findings / 2 usage.
- **Allowlist shape to copy** (`scripts/check-key-shapes.allowlist` + `check-key-shapes.sh`): one line per entry `<path>|<literal>|<reason>`; `STALE_ALLOW` fails when an entry exempts nothing, `ALLOW_MALFORMED` and `ALLOW_NO_REASON` fail on a bad line; the allowlist file is itself tracked and scanned. For D-10 use `<path>|<snippet-or-var-name>|<reason>`, keyed on the exact env var name plus path (not a whole file or directory) so a new `set_var` in an allowlisted file still fails.
- **Proving red** (`tests/scripts/check-first-log-line_test.sh`): builds each fixture under one `mktemp -d` scratch dir removed on exit; `fresh NAME` makes a clean fixture root, `put FILE TEXT` plants a defect, `assert_fire ROOT DESC NEEDLE...` requires non-zero exit and the named finding, `assert_silent` the opposite; failing cases are asserted first, then passing cases, then the real tree, and last a `git ls-files | cksum` comparison proving the run mutated nothing. For D-10 plant `unsafe { std::env::set_var("X","1") }` in a fixture `src/x.rs` and in `tests/y.rs`, also inside `#[cfg(test)]`, a multi-line `set_var(`, an aliased `use std::env::set_var`, a macro-hidden call, and an allowlisted-but-stale entry. For D-08 plant (a) a worker manifest with `secretName: paladin-server-secrets`, (b) a `secretKeyRef.name: paladin-server-secrets`, (c) the same name only inside a YAML comment (must pass), (d) a worker example config with `http.auth.api_keys` (red) and with `treasurer.allowance.api_keys` only (must not be confused with it), and (e) `paladin-secrets` (the legitimate infra Secret; must pass).
- **D-08 implementation note.** Use PyYAML for a structural check (precedent: `check-workflow-triggers.sh`, `check-workflow-suppressions.sh`, `check-version-strings.sh:403`). Parse the worker Deployment, walk `spec.template.spec.volumes[*].secret.secretName`, `containers[*].env[*].valueFrom.secretKeyRef.name`, `envFrom[*].secretRef.name`, and also scan raw non-comment text for the literal name ("in any form"). Parse the worker example Secret's `stringData."config.yml"` as YAML and assert `http.auth.api_keys` is absent (the path, not the substring: `treasurer.allowance.api_keys` is a different key). The new file name must also pass `check-key-shapes` (use `REPLACE_ME`/empty values) and `check-version-strings` (it scans `k8s/`; keep image tags at the workspace version).

## Architecture Patterns

### Recommended structure for the new artefacts
```
scripts/check-env-mutation.sh              # D-10 gate (python3 -I body)
scripts/check-env-mutation.allowlist       # path|var|reason lines, STALE_ALLOW enforced
scripts/check-worker-secrets.sh            # D-08 gate (PyYAML)
tests/scripts/check-env-mutation_test.sh   # proves red first, then clean, then real tree
tests/scripts/check-worker-secrets_test.sh
k8s/server/worker-secret.yaml.example      # paladin-worker-secrets + worker config.yml + provider key
```

### Pattern: injected env lookup, production passes the process env
```rust
// Source: crates/paladin-llm/src/provider_factory.rs:50-56 (existing precedent, same type and name)
type EnvLookup<'a> = &'a dyn Fn(&str) -> Option<String>;
fn process_env(name: &str) -> Option<String> { std::env::var(name).ok() }

// A test builds a map and passes `&|k| map.get(k).cloned()`; no set_var, nothing to race.
```

### Pattern: News API request with a header and no redirects
```rust
// Sources: crates/paladin-content/.../news_api_fetcher.rs (current client), provider_probe.rs:48-55 (house pattern),
// reqwest-0.12.28 blocking ClientBuilder::redirect and Error::without_url (vendored source).
let client = reqwest::blocking::Client::builder()
    .timeout(std::time::Duration::from_secs(10))
    .redirect(reqwest::redirect::Policy::none())
    .build()?;
let mut key = reqwest::header::HeaderValue::from_str(&self.api_key)?;
key.set_sensitive(true);
let resp = client.get(url_without_key).header("X-Api-Key", key).send()
    .map_err(|e| format!("Failed to fetch from News API: {}", e.without_url()))?;
```

### Pattern: S3 code allowlist (whole-token shape check, then return)
```rust
// Recommendation (not in tree). Drops a non-conforming token instead of slicing it.
fn s3_error_code(body: &str) -> String {
    body.split_once("<Code>").and_then(|(_, r)| r.split_once("</Code>")).map(|(c, _)| c)
        .filter(|c| (1..=64).contains(&c.len())
            && c.starts_with(|ch: char| ch.is_ascii_alphabetic())
            && c.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.')))
        .map(str::to_string)
        .unwrap_or_else(|| "unknown".to_string())
}
```

### Anti-Patterns to Avoid
- **Flipping the worker to `http.auth.enabled: false`** (D-06 rejects it; the worker still binds a listener and mounts `/v1` routes).
- **Weakening `build_auth_config` for every role** to let the worker boot; the fail-closed test must keep passing for the API role.
- **Wiring the new gates into `check-gates`/CI before the conversions land**; the tree goes red mid-phase.
- **Changing `Trigger::new` to return `Result`** (breaks `paladin-ai-core` and all callers); enforce at `validate()`, `matches_event`, `start_processing` and registration.
- **A substring `grep paladin-server-secrets`** in the D-08 gate (matches comments) or a prefix match (would flag `paladin-secrets`).
- **Sharing a `serial` key to "fix" env races** (rejected by D-09, and the named-key group at `run_api_wiring.rs:1767` shows why it fails).

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Stripping URLs from HTTP errors | String surgery on `Display` | `reqwest::Error::without_url()` | Exact, built in, verified in vendored source |
| Body redaction before bound | A second redactor | `paladin_llm::redaction::{redact_credentials, bounded_excerpt, diagnostic_excerpt}` where `paladin-llm` is already a dependency (CLI probes); shape-validate a short code where it is not (storage) | One tested implementation of the redact-then-bound ordering |
| Env map injection into the loader | A bespoke env parser for `Settings::new` | `config::Environment::with_prefix("APP").source(Some(map))` | Already supported by the pinned `config` 0.15.23 |
| Env override type for new overlays | A new trait | Extend `EnvOverridable` with provided methods | Keeps 33 impls and external implementors compiling |
| Gate scaffolding | A new test harness | Copy `check-first-log-line.sh` + `tests/scripts/check-first-log-line_test.sh` + the `check-key-shapes.allowlist` format | The house shape; `make test-shell-guards` discovers it |
| YAML structure checks in the D-08 gate | `grep`/`sed` over manifests | PyYAML (already a CI dependency of two gates) | Comments and block scalars break text matching |

**Key insight:** every fix here has an existing in-tree precedent (`Policy::none()` + `diagnostic_excerpt` in `provider_probe.rs`, `EnvLookup` in `paladin-llm`, the `${` refusal in `agents.rs`, the allowlist-with-staleness gate). The risk is not invention, it is applying them across 42 files without a shared type and without racing the gate wiring.

## Common Pitfalls

### Pitfall 1: Worker config boots only after a code change
**What goes wrong:** the worker Secret omits `http.auth`, the pod crash-loops with "authentication is enabled but no credentials".
**Why:** the worker is `paladin-server` and `AuthConfig::default().enabled` is `true`.
**How to avoid:** land the worker-role code change in the same plan as the manifests; the D-08 gate proves the manifests, a unit test on the role path proves the boot.
**Warning signs:** `build_auth_config` unit test still expecting the failure for the API role is correct and must remain green.

### Pitfall 2: Allowance cross-check refuses the worker, or silently drops enforcement
**What goes wrong:** a worker config with `treasurer.allowance.api_keys.*` but no `http.auth.api_keys` fails `validate_against`; dropping the allowance to make it boot disables spend caps for scheduled runs.
**How to avoid:** decide Open Question 1 before planning HYG-04.

### Pitfall 3: The refusal for D-02 fires on the wrong value
**What goes wrong:** validating at deserialisation (before the overlay) refuses the documented "placeholder in file, real secret in env" pattern.
**How to avoid:** check in `AllowanceConfig::resolve`, reached post-overlay via `get_treasurer_config().validate()`; test the YAML-placeholder + env-real case boots.

### Pitfall 4: Converting tests but leaving a hidden env reader
**What goes wrong:** a test passes a map, but the code under test still calls `std::env::var` (13 direct readers listed in F4), so the test reads the real environment and the gate is green while the race remains.
**How to avoid:** for each converted test add an assertion that an ambient variable with a conflicting value is ignored (set nothing; pass a map that disagrees with a variable you can reason about), and grep the module for residual `env::var` / `read_env(` outside `process_env`.

### Pitfall 5: `config` crate and cwd
**What goes wrong:** `Settings::new()` reads `APP_*` and `./config.*` from the process; the round-trip test mutates the cwd and still depends on ambient env.
**How to avoid:** a path-taking and lookup-taking `Settings` constructor; the test passes the fixture path and an empty map.

### Pitfall 6: Gate that scans nothing
**What goes wrong:** the D-10 script's glob matches no files after a layout change and exits 0.
**How to avoid:** `PROBE_TARGET_MISSING` for `src/`, `tests/` and `crates/` roots exactly like `check-first-log-line.sh`.

### Pitfall 7: Doc and example drift after typed refusals
**What goes wrong:** `crates/doc-examples/src/orchestration.rs:196` advertises `cooldown_seconds`; `docs/src/user-guides/orchestration.md:266-268` lists payload conditions and cooldown as working.
**How to avoid:** edit both in the HYG-09 plan; `check-doc-examples` compiles the example.

### Pitfall 8: Server-binary tests are feature-gated
`paladin-server` requires feature `web-server` (`Cargo.toml:511`); CI's `cargo test --workspace --lib --bins` (job `test`, `ci.yml:469-500`) uses default features, so the bin's tests (`OverlayEnvGuard`, `build_auth_config_*`) run only where `--features web-server` is set. Run them with `cargo test --features web-server --bin paladin-server`.

## Runtime State Inventory

Not a rename/refactor/migration phase in the data sense. Explicit answers for the Secret split (HYG-04), the one runtime-state-bearing item:

| Category | Items Found | Action Required |
|----------|-------------|------------------|
| Stored data | None — no datastore key or collection embeds the changed strings (verified: the phase touches config validation, a Secret name and test code; none writes `paladin-server-secrets` into a database) | none |
| Live service config | Deployed clusters already have a `paladin-server-secrets` Secret mounted by running worker pods | Operators must create `paladin-worker-secrets` and re-apply the worker Deployment before upgrading (MIGRATION row); the old Secret is untouched |
| OS-registered state | None — verified: no systemd/launchd/Task Scheduler artefact references these names (`git grep` over `k8s/`, `docker/`, `scripts/`) | none |
| Secrets/env vars | `APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET` keeps its name; its empty-value semantics change (D-01). The worker Deployment's `OPENAI_API_KEY` env now sources from the new Secret (D-07) | MIGRATION row for both |
| Build artifacts | None — no package rename; `Dockerfile.dev` re-pin takes effect on the next devcontainer rebuild | none |

## Code Examples

### Treasurer overlay fix (HYG-03)
```rust
// Source: src/config/treasurer.rs:985-991 (current), changed per D-01.
if let Some(webhook) = self.allowance.webhook.as_mut()
    && let Some(v) = read_env_from::<String>(env, "APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET")
        .filter(|s| !s.is_empty())
{
    webhook.secret = Some(v);
}
```

### Placeholder refusal (HYG-02), mirror of `agents.rs:240`
```rust
// Source: src/config/agents.rs:240-246 (message shape). Place in AllowanceConfig::resolve beside the url check.
if let Some(webhook) = &self.webhook
    && webhook.secret.as_deref().is_some_and(|s| s.contains("${"))
{
    return Err("treasurer.allowance.webhook.secret is an unexpanded '${…}' placeholder -- \
                the server does not expand environment variables in it; set the literal value \
                or supply APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET".into());
}
```

### Trigger validation (HYG-09), additive
```rust
// Recommendation. #[non_exhaustive] so later variants are not breaking.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum TriggerConditionError {
    #[error("payload conditions are not implemented: a trigger carrying them would match every event")]
    PayloadConditionsUnsupported,
    #[error("time_conditions.cooldown_seconds is not implemented: no last-execution tracking exists")]
    CooldownUnsupported,
}
impl TriggerCondition {
    pub fn validate(&self) -> Result<(), TriggerConditionError> { /* ... */ }
}
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Credential in URL query | Credential in a header on a no-redirect client with URL-stripped errors | Phases 15-25 for LLM adapters; HYG-01 for News API | The News API fetcher is the last outlier |
| `std::env::set_var` in tests under `#[serial]` | Injected lookup | `paladin-llm` already; this phase for `paladin-ai` | `set_var` is `unsafe` in edition 2024 and races un-annotated readers |
| `Settings::new()` reading process env | Env map through `config::Environment::source` | n/a | Removes the last implicit env reader in the loader |

**Deprecated/outdated:** `OverlayEnvGuard` (`paladin-server.rs:859-893`) becomes dead after D-09; `.planning` references to "324 calls in 34 files".

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | News API accepts the `X-Api-Key` header (newsapi.org unreachable this session; CONTEXT also names it) | HYG-01 | Fetcher gets 401 in production; verify against one live or recorded response before release |
| A2 | `run_api_wiring.rs` and `e2e_platform_api_test.rs` can drop their `OPENAI_API_KEY` env by setting a literal `llm.openai.api_key` (and `base_url`) in the test `Settings` | Allowlist table | If a code path reads the env var regardless, those 32+ calls move to the allowlist or need a lookup threaded through `paladin_port_from_settings`; run a Wave 0 spike on one test |
| A3 | A required-to-provided trait-method change plus a new provided method is classified non-breaking by `cargo-semver-checks` | D-11 trait design | If flagged, add a `semver-checks-allowlist.toml` row and a MIGRATION §12.2 row (`check-migration-allowlist` requires set equality), or use the separate-trait alternative |
| A4 | PyYAML is available in the CI job that runs the offline gates (two existing gates already import it there) | Gate wiring | If not, install it in the step like `docs.yml:67` does |
| A5 | `ENVIRONMENT` set in `tests/lib.rs:96` has no reader and can be deleted | Allowlist table | Allowlist it with a reason instead |
| A6 | The mutual-default `EnvOverridable` methods cannot recurse infinitely for any in-repo impl (each in-repo impl will override `apply_env_overrides_from`) | D-11 trait design | An impl that overrides neither would overflow the stack; add a doc test and a compile-time test of each impl |

## Open Questions

1. **How does a worker pod enforce allowances without `http.auth.api_keys`?** (blocks the HYG-04 plan)
   - Known: `validate_against` couples `treasurer.allowance.api_keys.*` to `http.auth.api_keys` names; scheduled runs are admitted on the worker pod against the creator's allowance; D-05 says the worker Secret holds no `http.auth.api_keys`.
   - Unclear: whether the worker role should (a) skip the cross-check and still load `treasurer.allowance` (so enforcement stays on), (b) load allowance entries with key *names* only, or (c) accept that allowance enforcement for scheduled runs is not provided on worker pods and document it.
   - Recommendation: (a), implemented by the same worker-role switch as F1 option 1, with a unit test that a worker-role boot with allowance entries and no keys succeeds and that the scheduled-run admission still sees the policy. Needs the owner's confirmation because it changes which pod enforces spend.
2. **What does "enabling notifications" mean when `enabled` defaults to `true`?** (blocks HYG-09 D-15)
   - Recommendation: F2 option (a), refuse only on an explicit opt-in (`Some(enabled: true)` as loaded, or the env var parsed true), and tell the owner that `Settings::default()` itself will refuse under `setup_and_run` in feature-on builds (`test_setup_and_run_with_default_config` tolerates either result).
3. **Is `Trigger::start_processing`/`matches_event` behaviour change acceptable in `paladin-ai-core`?** D-13 says "refused when built or validated"; the only airtight enforcement points change two existing signatures' behaviour (not their types). Confirm, or accept registration-time refusal only (leaves literal/serde-built triggers able to match everything).
4. **Examples in D-10 scope?** CONTEXT scopes the gate to `src`, `tests`, `crates`; 15 calls in 5 `examples/` files remain. Recommendation: exclude `examples/` explicitly in the script, with the reason in its header.
5. **Where does the worker role signal live?** An env var (recommended in F1) is new operator-visible surface; confirm the name and that a MIGRATION row is acceptable under "no new capability".

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| Rust / cargo | all code plans | ✓ | 1.97.1 (offline registry works: targeted tests ran) | — |
| python3 + PyYAML | D-08 gate, test harnesses | ✓ | PyYAML 6.0.1 | stdlib scanner |
| mockito | HYG-01 tests | ✓ | 1.7.0 (dev-dep) | — |
| network (newsapi.org) | verifying `X-Api-Key` | ✗ | — | A1 stays `[ASSUMED]`; allow the host to verify |
| crates.io index | version check | ✓ | `cargo-release` 1.1.7 listed | — |
| docs.rs | n/a | not needed (vendored sources used) | — | — |
| kubectl / a cluster | HYG-04 | ✗ not needed | — | The D-08 gate parses manifests offline |

Baselines run this session: `cargo test -p paladin-content --features news-api --lib news_api_fetcher --offline` = 16 passed; `cargo test -p paladin-ai --lib config::treasurer --offline` = 55 passed.

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust `cargo test` (threads in one process, not nextest) + bash shell-guard harnesses |
| Config file | none for Rust; `tests/scripts/*_test.sh` auto-discovered by `make test-shell-guards` |
| Quick run command | `cargo test -p paladin-content --features news-api --lib news_api_fetcher --offline`; `cargo test -p paladin-ai --lib config::treasurer --offline`; `./tests/scripts/check-env-mutation_test.sh` |
| Full suite command | `cargo test --workspace --lib --bins` (CI `test` job) plus `cargo test --features web-server --bin paladin-server --test config_example_roundtrip` and `make test-shell-guards check-gates api-surface` |

### Phase Requirements -> Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| HYG-01 | Header sent, no `apiKey` in request line; 302 not followed (second server sees nothing); error text and `Debug` omit key | unit (mockito) | `cargo test -p paladin-content --features news-api --lib news_api_fetcher --offline` | file ✅, tests ❌ Wave 0 |
| HYG-02 | `${` in secret refused post-overlay; placeholder in YAML + real env boots; env placeholder refused | unit | `cargo test -p paladin-ai --lib config::treasurer --offline` | ✅ (rewrite 2, add 3) |
| HYG-03 | Empty env keeps YAML secret; empty env + no YAML = `None` | unit | same | ✅ rewrite |
| HYG-04 | Worker manifests reference no `paladin-server-secrets`; worker example has no `http.auth.api_keys`; worker-role boot with no `http.auth` succeeds; API role still fail-closed | shell gate + bin unit | `./tests/scripts/check-worker-secrets_test.sh`; `cargo test --features web-server --bin paladin-server` | ❌ Wave 0 |
| HYG-05 | Odd `<Code>` shapes become `unknown`; real codes preserved | unit | `cargo test -p paladin-storage --lib minio --offline` | ✅ extend |
| HYG-06 | Success line only at zero failures and at least one validated | unit on pure summary fn | `cargo test -p paladin-ai --lib onboarding --offline` | ❌ Wave 0 |
| HYG-07 | No `set_var`/`remove_var` outside allowlist; env overlays read the injected lookup; roundtrip test independent of ambient `APP_*` | gate + unit + integration | `./tests/scripts/check-env-mutation_test.sh`; `cargo test -p paladin-ai --lib config:: --offline`; `cargo test --test config_example_roundtrip` | ❌ Wave 0 |
| HYG-08 | Dockerfile pin equals `release.toml` version | shell/grep (optionally in a gate) | `grep -n "version 1.1.7 cargo-release" .devcontainer/Dockerfile.dev` | ✅ |
| HYG-09 | `validate()` refuses payload condition and cooldown; registration and `create_trigger` return typed errors; `matches_event` false; notification enabled returns typed setup error, disabled unchanged | unit | `cargo test -p paladin-ai-core --lib trigger --offline`; `cargo test -p paladin-ai --lib orchestration --offline`; `cargo test -p paladin-ai --lib config::setup --offline` | ✅ extend |

Red-first protocol per house rule: each new gate and each refusal gets a planted-failure fixture run that is shown red before the fix and green after, recorded in the plan's SUMMARY (`tests/scripts/*_test.sh` for the gates; a `#[test]` that fails on the old code for the Rust changes).

### Sampling Rate
- **Per task commit:** the quick run command for the touched crate plus `cargo fmt --check` and `cargo clippy -p <crate> -- -D warnings`.
- **Per wave merge:** `cargo test --workspace --lib --bins`, `make test-shell-guards`, `make check-gates`.
- **Phase gate:** full suite green, `make api-surface` (refresh with `make api-surface-update` for the additive trait methods), `make check-semver` if crates.io is reachable, `make security`, then `/gsd-verify-work`.

### Wave 0 Gaps
- [ ] `crates/paladin-content` News API tests with a base-URL seam (header, redirect, error, Debug)
- [ ] `tests/scripts/check-env-mutation_test.sh` and `check-worker-secrets_test.sh` plus fixtures
- [ ] A pure `validation_summary` for onboarding
- [ ] An A2 spike: one `run_api_wiring` test with a literal provider key and no env
- [ ] A worker-role boot test in `paladin-server.rs` tests

## Security Domain

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | yes | API-key header on a no-redirect client; worker role builds deny-all auth, never open (`require_authentication`) |
| V3 Session Management | no | In-process bearer-token store untouched |
| V4 Access Control | yes | Allowance/tenant cross-check must not silently disable on worker pods (Open Question 1); worker mounts no admin key |
| V5 Input Validation | yes | Allowlist shape check on server-controlled `<Code>` and News API `status`; `${` refusal on the webhook secret |
| V6 Cryptography | no | No new crypto; the HMAC `X-Paladin-Signature` path is unchanged (do not re-serialise) |
| V7 Error Handling and Logging | yes | `without_url()`, manual redacting `Debug`, redact-before-bound |
| V14 Configuration | yes | Fail closed on placeholder or empty override; separate Secrets; no admin keys on workers |

### Known Threat Patterns

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Credential in a URL (logs, proxies, referers, error `Display`) | Information Disclosure | Header transport + `without_url()` |
| Credential header forwarded across a redirect | Information Disclosure | `redirect::Policy::none()`; reqwest strips only standard auth headers (verified) |
| Server-controlled text embedded in an error or log | Tampering / Information Disclosure | Strict shape allowlist, drop on miss, no truncation boundary |
| `Debug` of a type carrying a key | Information Disclosure | Manual redacting `Debug`; unit test that the key is absent |
| Placeholder accepted as a secret (signs with a literal `${...}`) | Spoofing | Boot-time refusal on the final value |
| Empty override wipes a configured secret (fail-open to unsigned notices) | Tampering | Treat empty as unset |
| Over-broad Secret mount on worker pods | Elevation of Privilege | Separate Secret, offline manifest gate |
| DNS rebinding on the operator webhook | Spoofing | Known, documented limitation (`security.instructions.md`); unchanged by this phase |

### Manual credential-handling review (to record in the phase, per roadmap scope note)
Checklist from `.github/instructions/security.instructions.md`, to be answered in the phase SUMMARY with file:line evidence for: (1) response bodies redacted before truncation (HYG-05, HYG-01 `status`); (2) no log statement interpolates a key and no key-carrying type is `Debug`-formatted (`NewsApiFetcher`, `AllowanceWebhookConfig` already redacts at `treasurer.rs:462-468`); (3) the header-sending client does not follow redirects (HYG-01); (4) webhook path unchanged (SSRF guard, `Policy::none()`, sign-once). CodeQL alert 54 text updated. `make security` and `cargo clippy -- -D warnings` on touched crates.

## Verification of CONTEXT.md `<code_context>` references

| Reference | Status |
|-----------|--------|
| `agents.rs:237` | Moved: the `contains("${")` check is at `src/config/agents.rs:240` |
| `env_utils.rs:52` `read_env` | Holds |
| `paladin-server.rs:848` `OVERLAY_PREFIXES` | Holds (`OverlayEnvGuard` struct at :859) |
| `news_api_fetcher.rs :54, :66, :146, :299` | All hold (:146 is the `map_err` that formats the reqwest error; `.get(&url)` is :143) |
| `minio.rs:154` `s3_error_code` "4 call sites" | Definition holds; call sites: `:172`, `:1183` (production), `:1360` (test) |
| `treasurer.rs :987-991` overlay | Holds (987-990); `:1770` holds; `:1826` is now the doc comment start, the test fn is `:1828` |
| `worker-deployment.yaml :69, :118, :145-154` | Shifted: `paladin-secrets` at `:82`, `:93`; `paladin-server-secrets` at `:119` (secretKeyRef) and `:150` (volume); volumes block `:145-154` holds |
| `onboarding.rs:338` | Holds |
| `config_example_roundtrip.rs :22, :364` | Hold |
| `Dockerfile.dev:129` | Holds (`1.1.2`); `release.toml:49` records `1.1.7` |
| `trigger.rs :216, :261`; `service_runner.rs:601`; `council_service.rs:734` | All hold |
| "324 calls in 34 files" | Does not reproduce: 396 / 42 (381 / 37 excluding `examples/`) |
| "`read_env` the single env read helper most overlays go through" | Inaccurate: see F4 |
| "Heaviest set_var files" | `run_api_wiring.rs` 36, `tests/unit/settings_config_test.rs` 33 (omitted from CONTEXT), `treasurer.rs` 32 (not 35), `engine.rs` 24, `file_storage.rs` 24, `env_utils.rs` 23, `agent_runtime.rs` 20; the "paladin-llm adapters" have no calls (doc-comment mentions only); `paladin-eval/src/runner.rs` 3 |

## Sources

### Primary (HIGH confidence)
- Repository tree read this session: every file:line cited above.
- Vendored `~/.cargo/registry/src/*/reqwest-0.12.28/src/{redirect,error}.rs`, `blocking/client.rs`; `config-0.15.23/src/env.rs`; `http-1.4.1/src/header/value.rs`.
- crates.io index (`index.crates.io/ca/rg/cargo-release`, `cargo search`): `cargo-release` 1.1.7.
- Baseline test runs this session (16 and 55 passed).

### Secondary (MEDIUM confidence)
- `.planning/phases/69-credential-config-hygiene/69-CONTEXT.md`, `.planning/REQUIREMENTS.md`, `.github/instructions/security.instructions.md`.

### Tertiary (LOW confidence / unverified)
- newsapi.org header documentation (host unreachable): A1.

Context7 and the `gsd-tools` research-plan seam were not used: the phase touches no external library API beyond reqwest/config/http, which were read from the vendored sources pinned in `Cargo.lock`.

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — no new dependency; versions read from `Cargo.lock`.
- Architecture: HIGH for HYG-01/02/03/05/06/08 and the gate shape; MEDIUM for HYG-04, HYG-09 D-13..D-15 and the trait design, which depend on Open Questions 1-3 and assumption A3.
- Pitfalls: HIGH — each traced to a cited line.

**Research date:** 2026-12-15
**Valid until:** 2027-01-14 (30 days; line numbers drift with every merge to `src/config`, re-run the counts at plan time).
