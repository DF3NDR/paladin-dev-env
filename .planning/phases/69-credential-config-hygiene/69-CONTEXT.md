# Phase 69: Credential & Config Hygiene - Context

**Gathered:** 2026-12-15
**Status:** Ready for planning

<domain>
## Phase Boundary

Nine hygiene fixes (HYG-01..HYG-09) so that no credential or secret reaches a URL, an error message
or a pod that should not carry it, and configuration fails closed on a placeholder or an empty
override:

- HYG-01: the News API key leaves the URL (header), and no error text can echo it.
- HYG-02 / HYG-03: the Treasurer webhook secret refuses a `${...}` placeholder at boot, and an empty
  `APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET` no longer wipes a YAML secret.
- HYG-04: worker pods mount only the configuration they use, with no admin API keys.
- HYG-05: `s3_error_code` sanitises server-controlled text before embedding it.
- HYG-06: onboarding does not claim all keys validated after a failed validation.
- HYG-07: env-mutating tests cannot race env readers; the config round-trip test's `APP_*` claim is
  made true.
- HYG-08: `.devcontainer/Dockerfile.dev` pins the `cargo-release` version the release process uses.
- HYG-09: each feature-stub TODO in `trigger.rs` and `service_runner.rs` is implemented, refused
  with a typed error, or removed.

No new capability is added. The JSONPath payload matching, trigger cooldown and notification
channel features themselves are **not** built here (see D-15..D-17 and Deferred Ideas).

</domain>

<decisions>
## Implementation Decisions

### Carried forward (locked earlier, not re-decided)
- House rules from Phases 52-58 (Phase 59 D-04) apply unchanged: every guard change is proven red on
  a planted failure before it is trusted, and a behaviour change in a published crate gets a
  MIGRATION row and a CHANGELOG entry; an intentional public-surface change is refreshed with
  `make api-surface-update`.
- `.github/instructions/security.instructions.md` governs HYG-01 and HYG-05: a client sending a
  credential header does not follow redirects; text is redacted/sanitised **before** it is bounded.
  The manual credential-handling review is performed and recorded in the phase (roadmap scope note).
- Phase 54 D-01: any `${` in an `http.auth.api_keys` key is refused as an unexpanded placeholder
  (`src/config/agents.rs:237`). HYG-02 follows the same rule (D-02).
- Phase 63 (MSRV literal rewrite of `.devcontainer`) is complete, so HYG-08 is unblocked.

### Treasurer webhook secret (HYG-02, HYG-03)
- **D-01:** An `APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET` that is set but empty is treated as **not
  set**: a YAML-configured secret is kept. No boot refusal and no warning line. The 41-REVIEW WR-05
  intent still holds (an empty value never becomes `Some("")`); only the wipe of an existing YAML
  secret goes. The test `empty_env_operator_webhook_secret_is_treated_as_absent`
  (`src/config/treasurer.rs:1826`) currently asserts `None` and must be rewritten to assert the YAML
  secret survives. This is a behaviour change in a published crate: MIGRATION row + CHANGELOG entry.
- **D-02:** The webhook secret is refused at boot when it **contains `${` anywhere** (exact,
  embedded or partial), the same rule as Phase 54 D-01. One rule for both secrets.
- **D-03:** The refusal is checked on the **final value after the env overlay**, whichever source it
  came from. A `${...}` left in YAML but overridden by a real value in the env variable boots; a
  `${...}` arriving from the env variable is refused. The test `yaml_env_placeholder_is_not_expanded`
  (`src/config/treasurer.rs:1770`) pins today's literal load and must change with this.
- **D-04:** A test pins that **every shipped example config boots clean**: `config.example.yml` and
  the config embedded in `k8s/server/secret.yaml.example` (plus the new worker example from D-05)
  load through the real validation with no placeholder refusal for the webhook secret or the
  `http.auth` keys. The researcher lists any other shipped file that carries a config.

### Worker pod configuration (HYG-04)
- **D-05:** Workers get a **separate Secret object** (working name `paladin-worker-secrets`) holding
  a worker `config.yml` with no `http.auth.api_keys`. `k8s/server/worker-deployment.yaml` mounts
  only that. Documenting the exposure instead was rejected.
- **D-06:** The worker **ignores `http.auth`**: it serves no `/v1` routes, so it must not validate or
  require that block, and the shipped worker config omits it. If research finds the worker shares
  the server's auth validation, a small code change removes that dependency for the worker path.
  Shipping `http.auth.enabled: false` in the worker file was rejected.
- **D-07:** The worker Secret also carries **its own copy of the provider key**, so the worker
  Deployment references `paladin-server-secrets` nowhere (today `worker-deployment.yaml:118` reads
  `openai-api-key` from it by `secretKeyRef`). `k8s/README.md` is updated for the two-Secret setup.
- **D-08:** Proof is an **offline check in `make check-gates` and CI**: it fails if the worker
  Deployment references `paladin-server-secrets` in any form, or if the worker example config
  carries `http.auth.api_keys`. Proven red first (house rule). Recorded evidence alone was rejected.

### Env-mutation test races (HYG-07)
- **D-09:** The fix is to **inject the env source**: config overlay code takes an env lookup (a map
  or closure) and production passes the real process environment. Tests pass a map and stop calling
  `set_var` / `remove_var`. `serial_test` on readers and a separate test binary were rejected.
  — **Reversibility:** costly — touches every `apply_env_overrides` and the tests in 34 files.
- **D-10:** Scope is **all of it**: every `set_var` / `remove_var` in `src`, `tests` and `crates`
  (324 calls in 34 files at discussion time) is converted, and a check-gates script then fails on
  any new one outside an explicit, reasoned allowlist. Proven red first. This is several plans of
  mechanical work; the planner should split it by crate/module.
- **D-11:** Public API shape is **additive**: the existing `apply_env_overrides()` (and similar)
  methods stay and delegate to a new lookup-taking form. No semver break; the API-surface baseline
  is refreshed with a CHANGELOG entry.
- **D-12:** `tests/config_example_roundtrip.rs` has its claim **made true**: it loads through the
  injected lookup with an empty env, so no ambient `APP_*` variable can affect it and the module doc
  line (`:22`) stays as written. Correcting the doc instead was rejected.

### Feature-stub dispositions (HYG-09)
- **D-13:** `crates/paladin-core/src/platform/container/trigger.rs:216` (JSONPath payload matching):
  **typed refusal**. A trigger that carries a payload condition is refused with a typed error when it
  is built or validated, so it can never silently match everything. No JSONPath dependency enters
  `paladin-core`.
- **D-14:** `trigger.rs:261` (cooldown): **typed refusal**. A trigger with a cooldown set is refused
  with a typed error until last-execution tracking exists.
- **D-15:** `src/config/setup/service_runner.rs:601` (notification adapter wrappers): **typed
  refusal**. Enabling notifications in config returns a typed setup error saying channel adapters
  are not wired, instead of starting a service that delivers nothing. Disabled behaves as today.
- **D-16:** `crates/paladin-battalion/src/council_service.rs:734`: the stale test comment is
  **deleted** in this phase so the folded todo closes whole (the constructor already takes a
  registry).
- **D-17:** D-13..D-15 change behaviour for configs/triggers that set these fields: each needs a
  MIGRATION row and a CHANGELOG entry, in the fence-not-finish spirit of v0.11.1 Phase 55.

### Plan-phase owner decisions (2026-12-15, after research)
Research (`69-RESEARCH.md` §"Findings That Change the Plan") found premises above that the tree
contradicts. The owner decided these at plan-phase; where they differ from D-06, D-13, D-14 or D-15
as first written, these win.
- **D-18 (amends D-06):** The worker runs the full `paladin-server` binary and today refuses to boot
  without `http.auth` credentials. A **worker-role env var** marks the pod as a worker: that role
  skips `build_auth_config` and builds a deny-all auth config, so every `/v1` request on the worker
  answers 401. The API role stays fail-closed, unchanged. The new operator-visible variable is
  accepted under "no new capability" and gets a MIGRATION row and a CHANGELOG entry. Its name is the
  planner's call. Shipping `http.auth.enabled: false` stays rejected.
- **D-19:** In the worker role the Treasurer allowance **cross-check against `http.auth` key names
  is skipped, but `treasurer.allowance` is still loaded**, so allowance enforcement for scheduled
  runs stays on. A test pins that a worker-role boot with allowance entries and no keys succeeds and
  that scheduled-run admission still sees the policy.
- **D-20 (amends D-15):** `NotificationConfig::default().enabled` is `true`, so the typed refusal
  fires **only on an explicit opt-in** (the loaded config or the env variable explicitly sets
  enabled to true). A config with no `notifications:` block boots as today. The default is not
  flipped.
- **D-21 (amends D-13, D-14):** The trigger refusals **fail closed everywhere**: a
  `TriggerCondition::validate()` with a typed error, refusal at listener registration and in
  `create_trigger`, `Trigger::matches_event` returns false for a trigger carrying a payload
  condition or cooldown, and `start_processing` returns the typed error. This changes the behaviour
  (not the signatures) of two existing `paladin-ai-core` methods: MIGRATION row + CHANGELOG entry.
  The doc example at `crates/doc-examples/src/orchestration.rs:196` and
  `docs/src/user-guides/orchestration.md:266-268` are corrected in the same phase.

### UAT owner decision (2026-12-22)
- **D-22 (closes FA-69-09-a, adds to D-20):** `Settings::default()` carries no notifications block
  (`notifications: None`), so a programmatic default is not an opt-in. The owner's answer to UAT
  test 4: "Change the default to `notifications: None`". D-20's sentence "The default is not
  flipped" is about `NotificationConfig::default().enabled` and still holds. Implemented by 69-19.

### Claude's Discretion
- **D-10 scope:** `examples/` (15 `set_var`/`remove_var` calls in 5 files at research time) is
  excluded from the env-mutation gate as an explicit exclusion with the reason in the script
  header, per the research recommendation; the owner was not asked.
- **HYG-01:** key in an `X-Api-Key` header, client built with `redirect::Policy::none()`, the URL
  stripped from mapped `reqwest` errors (and redaction applied before any bound). The test at
  `news_api_fetcher.rs:299` that pins `apiKey=` in the URL is inverted. Exact error shape is the
  planner's call.
- **HYG-05:** an allowlist character filter in `s3_error_code`, applied before the 64-character
  bound. The exact allowlist (S3 codes are ASCII alphanumerics) is the planner's call.
- **HYG-06:** count validation failures and print the success line only at zero; wording of the
  partial-failure summary is the planner's call.
- **HYG-08:** align `.devcontainer/Dockerfile.dev:129` to `cargo-release` 1.1.7 (`release.toml:49`).
- Names of the new typed error variants, the new Secret, the lookup trait/closure type and the two
  new check-gates scripts.
- Where exactly the typed refusals for D-13/D-14 fire (constructor, builder or validate), provided
  no accepted trigger can carry an unevaluated condition.

### Folded Todos
All ten pending todos tagged `resolves_phase: 69` (`.planning/todos/pending/`):
- `2026-11-05-news-api-key-in-url-and-error-text.md` — HYG-01 (R-09).
- `2026-11-05-refuse-placeholder-in-treasurer-webhook-secret.md` — HYG-02 (R-10); D-02..D-04.
- `2026-11-05-empty-treasurer-webhook-secret-env-wipes-yaml-secret.md` — HYG-03 (R-02); D-01.
- `2026-11-05-worker-pods-mount-full-config-with-admin-keys.md` — HYG-04 (R-30); D-05..D-08.
- `2026-11-05-s3-error-code-embeds-unsanitised-server-text.md` — HYG-05 (R-07).
- `2026-11-05-onboarding-claims-keys-validated-after-failures.md` — HYG-06.
- `2026-11-05-serial-does-not-protect-env-readers.md` — HYG-07; D-09..D-11.
- `2026-11-05-config-roundtrip-test-claims-no-app-env-dependency.md` — HYG-07; D-12.
- `2026-11-05-dockerfile-dev-cargo-release-pin-drift.md` — HYG-08.
- `2026-11-05-feature-stub-todos-trigger-service-runner.md` — HYG-09; D-13..D-16.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Scope and requirements
- `.planning/ROADMAP.md` §"Phase 69: Credential & Config Hygiene" — goal, five success criteria,
  scope notes.
- `.planning/REQUIREMENTS.md` lines 68-76 — HYG-01..HYG-09.
- `.planning/phases/58-crate-release/58-AUDIT-DISPOSITIONS.md` — register rows R-02, R-07, R-09,
  R-10, R-30 behind the folded todos.

### Security rules
- `.github/instructions/security.instructions.md` — no redirects on a credential-bearing client,
  redact before bound, manual credential review (must be recorded in this phase).
- `crates/paladin-llm/src/redaction.rs` — `redact_credentials`, `redact_secret_patterns`,
  `bounded_excerpt`, `diagnostic_excerpt`: the house redaction pattern.

### Prior findings
- `.planning/phases/54-first-run-usability/54-REVIEW.md` :160 (WR-04), :192 (IN-02).
- `.planning/phases/57-register-hygiene-close-out/57-REVIEW.md` :105 (WR-01), :174 (IN-04).
- `.planning/phases/59-owner-decisions-gate-repair/59-CONTEXT.md` — D-04 house rules; the
  key-shape scan and first-log-line credential probe in `check-gates` that this phase is checked by.

### Release and migration
- `release.toml` :44-50 — `cargo-release 1.1.7` is the version releases use.
- `MIGRATION.md`, `CHANGELOG.md` — rows required by D-01, D-11, D-17.
- `k8s/README.md` — worker Deployment setup text to update (D-05, D-07).

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `src/config/agents.rs:237` and its tests (`:1099` onward): the `${` placeholder refusal and
  message shape to mirror for the webhook secret.
- `crates/paladin-llm/src/redaction.rs`: redaction helpers for HYG-01/HYG-05.
- `src/config/env_utils.rs:52` `read_env`: the single env read helper most overlays go through; the
  natural seam for the injected lookup (D-09).
- `src/bin/paladin-server.rs:848` `OVERLAY_PREFIXES` / `OverlayEnvGuard`: the existing
  snapshot-and-restore guard that D-09 makes unnecessary.
- `make check-gates` (Makefile `check-first-log-line` and siblings): where the two new offline
  checks (D-08, D-10) join.

### Established Patterns
- Every LLM adapter client and the webhook client use `redirect::Policy::none()`; the News API
  fetcher (`news_api_fetcher.rs:54`, `reqwest::blocking::Client::new()`) is the outlier.
- Config overlays call `read_env` inside `apply_env_overrides`; tests use `unsafe { env::set_var }`
  under `#[serial]` (58 `#[serial]` attributes in `src/config` alone).
- Tests run with plain `cargo test` (threads in one process), not nextest, so the race is real.

### Integration Points
- `crates/paladin-content/src/adapters/input/news_api_fetcher.rs` :54, :66, :146, :299.
- `crates/paladin-storage/src/minio.rs:154` `s3_error_code` (4 call sites in the crate).
- `src/config/treasurer.rs` :987-991 (overlay), :1770, :1826 (tests to change).
- `k8s/server/worker-deployment.yaml` :69, :118, :145-154; `k8s/server/secret.yaml.example`.
- `src/application/cli/commands/onboarding.rs:338`.
- `tests/config_example_roundtrip.rs` :22, :364.
- `.devcontainer/Dockerfile.dev:129`.
- `crates/paladin-core/src/platform/container/trigger.rs` :216, :261;
  `src/config/setup/service_runner.rs:601`; `crates/paladin-battalion/src/council_service.rs:734`.
- Heaviest `set_var` files: `src/infrastructure/web/run_api_wiring.rs` (36),
  `src/config/treasurer.rs` (35), `src/config/engine.rs` (24), `src/config/file_storage.rs` (24),
  `src/config/env_utils.rs` (23), `src/config/agent_runtime.rs` (20); also the `paladin-llm`
  adapters and `crates/paladin-eval/src/runner.rs`.

</code_context>

<specifics>
## Specific Ideas

- The worker Deployment should reference `paladin-server-secrets` **nowhere**, and the check asserts
  exactly that.
- The documented pattern "placeholder in the file, real secret in the env variable" must keep
  booting (D-03).
- The env guard ends at **zero** `set_var` / `remove_var` outside a reasoned allowlist.

</specifics>

<deferred>
## Deferred Ideas

- JSONPath payload-condition matching for triggers (the feature behind D-13) — its own phase.
- Trigger cooldown with last-execution tracking (behind D-14) — its own phase.
- Notification channel adapter bridges, `NotificationDeliveryPort` → `NotificationChannelHandler`
  (behind D-15) — its own phase.

### Reviewed Todos (not folded)
The todo matcher returned all 33 pending todos. The 23 not tagged `resolves_phase: 69` belong to
other phases by their own tag (61: 7, 64: 2, 65: 1, 70: 12, 71: 1) and were left there.

</deferred>

---

*Phase: 69-credential-config-hygiene*
*Context gathered: 2026-12-15*
