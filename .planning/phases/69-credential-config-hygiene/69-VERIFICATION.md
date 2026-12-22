---
phase: 69-credential-config-hygiene
verified: 2026-12-16T23:40:00Z
status: human_needed
score: 5/5 roadmap success criteria verified in code (3 items need a live provider, a cluster or CI that this container lacks)
behavior_unverified: 0
overrides_applied: 0
re_verification: false
gaps: []
human_verification:
  - test: "Confirm News API accepts the key in the X-Api-Key header (research assumption A1)"
    expected: "Run one real fetch through NewsApiFetcher (or one curl to the /v2/everything endpoint with the X-Api-Key header and no apiKey query parameter) using a real key. Expect HTTP 200 and status ok. An HTTP 401 means the provider rejects the header and HYG-01 must be revisited (the failure is safe: the key is never leaked, the fetch just errors)."
    why_human: "newsapi.org is blocked by this container's proxy, so the provider-side acceptance cannot be exercised. Code and mock tests prove the key is in the header, not the URL, and is never echoed; they cannot prove the vendor honours the header."
  - test: "Apply the worker manifests to a cluster (or a kind/minikube cluster) and inspect the running worker pod"
    expected: "Create paladin-worker-secrets from k8s/server/worker-secret.yaml.example, then run kubectl apply --dry-run=server -f k8s/server/worker-deployment.yaml, apply it, and run kubectl describe pod on a worker. The pod must show volumes and env sourced only from paladin-worker-secrets (config volume, openai-api-key) and paladin-secrets keys run-db-url and redis-url. It must not reference paladin-server-secrets. GET /health and /ready return 200 on the pod, and GET /v1/<any route> returns 401."
    why_human: "No kubectl, helm or kustomize here. The manifests are plain YAML (no template layer), and this verification parsed them independently with yq and the repo gate parsed them with PyYAML, but nothing was applied to an API server or run as a pod. scripts/check-worker-secrets.sh is negative-only (review IN-03)."
  - test: "Let the two new CI steps run (Check env mutation, Check worker secrets) in .github/workflows/ci.yml"
    expected: "Open a pull request or push the branch. Both steps are green on the real tree."
    why_human: "The workflow edits from plan 69-16 have never been executed; only the workflow-guard scripts and a YAML parse have seen them."
  - test: "Owner decision FA-69-09-a / review WR-02: Settings::default() counts as a notifications opt-in"
    expected: "Decide whether Settings::default() (notifications: Some(default) with enabled: true) should be an explicit opt-in refused under setup_and_run in notifications-feature builds, or whether the default should change (for example notifications: None). The current behaviour is documented in MIGRATION M-B-94 and no shipped config or binary path hits it."
    why_human: "Product/API decision recorded as open by the plan; not a code defect against the roadmap criteria."
    resolution: "Decided 2026-12-22 as D-22 (Settings::default() now has notifications: None), implemented by 69-19. Only the Settings::default() half of WR-02 closed; the other half, the refusal firing after live services have started, stays open. See the post-verification note."
---

# Phase 69: Credential & Config Hygiene Verification Report

**Phase Goal:** No credential or secret reaches a URL, an error message or a pod that should not carry it, and configuration fails closed on a placeholder or an empty override.
**Verified:** 2026-12-16
**Status:** human_needed
**Re-verification:** No (initial verification)
**HEAD:** 0604fe4b, tree clean before and after this report (only this file written).

I did not take the SUMMARYs as evidence. Each criterion below was traced in source, and the load-bearing behaviours were re-run with the feature flags the plans' filtered commands need (a filtered run that reports 0 tests proves nothing; every run below reports a non-zero count).

## Goal Achievement

### Observable Truths (ROADMAP success criteria)

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | News API key goes in a header, not the URL; no error text can echo it; `s3_error_code` sanitises server-controlled text | VERIFIED (provider acceptance of the header is a human item) | `news_api_fetcher.rs:109-128` builds the request with a sensitive `X-Api-Key` header; the URL (`:135-143`) holds only `q`, `pageSize`, `page`. Client uses `redirect::Policy::none()` (`:94`) and a 3xx is returned before the body is read (`:219-225`). Transport and parse errors use `without_url()` (`:216`, `:232`); the server `status` is embedded only when whole-value ASCII alphanumeric and at most 32 bytes (`:79-81`, `:236-240`). Manual `Debug` prints `<redacted>` (`:32-41`). Empty or non-header-safe keys are refused before a request exists (`:118-122`). No other `NewsApiFetcher` caller exists outside the doc example. `minio.rs:180-190` `s3_error_code` returns the `<Code>` token only when the WHOLE token matches `[A-Za-z][A-Za-z0-9_.-]*`, is at most 64 bytes, and is not access-key-id-shaped; else `unknown`; nothing is truncated after the check. Both call sites (`:213`, `:1224`) go through it. Re-run: `cargo test -p paladin-content --features news-api --lib news_api_fetcher` = 25 passed; `cargo test -p paladin-storage --features s3 --lib s3_error_code` = 8 passed. |
| 2 | A `${...}` placeholder in the Treasurer webhook secret is refused at boot; an empty `APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET` does not wipe a YAML secret | VERIFIED | `treasurer.rs:593-608` (`AllowanceConfig::resolve`) refuses any secret containing `${` on the FINAL value, message never echoes it. Reached from boot: `paladin-server.rs:155-159` calls `get_treasurer_config_from(env).validate_from(env)`, which calls `allowance_policy()` -> `resolve` (`treasurer.rs:994`, `:1031-1032`). Empty env override is `.filter(\|s\| !s.is_empty())` before assignment (`:1069-1073`). Re-run: `cargo test -p paladin-ai --lib config::treasurer` = 59 passed (includes the refusal table, the env-sourced placeholder case, and `empty_env_operator_webhook_secret_is_treated_as_absent`); `--test shipped_config_boot_test` = 7 passed. |
| 3 | Worker pods mount only the configuration they use, no admin API keys, shown by the rendered manifests; onboarding does not print "All API keys validated successfully!" after a failed validation | VERIFIED structurally (cluster apply is a human item) | `git show 1dab126b:k8s/server/worker-deployment.yaml` mounted `paladin-server-secrets` (volume and key ref); HEAD does not. Independent `yq` enumeration of every `secretName`, `secretKeyRef` and `envFrom` in the worker Deployment gives exactly: `paladin-secrets` keys `run-db-url` and `redis-url`, `paladin-worker-secrets` key `openai-api-key`, and a config volume from `paladin-worker-secrets` projecting only `config.yml`; no `envFrom`. `k8s/server/worker-secret.yaml.example` has no `http` block. `paladin-secrets` (`k8s/secret.yaml.example`) holds provider and object-store credentials, not Paladin's `http.auth.api_keys`, and the worker takes only two keys from it. Role code: `ServerRole::from_env_value` (exact `api`/`worker`, unknown refuses boot), `auth_for_role` builds deny-all for Worker; `paladin-server.rs:173`. Re-run: `cargo test -p paladin-ai --features web-server --bin paladin-server` = 39 passed (incl. `worker_auth_answers_401_on_every_v1_route_and_keeps_health_open`); `--lib run_api_wiring` = 70 passed. Gate: `scripts/check-worker-secrets.sh` STATUS OK; I planted a server-secret volume ref and a wrong role in a copy of the manifests (via `WORKER_SECRETS_ROOT`) and it failed each time with the right code. Onboarding: `validation_summary(validated, failed)` in `onboarding.rs:~290-320` yields success only when `failed == 0 && validated > 0`; the step uses local counters; `--features cli --lib onboarding` = 15 passed, 3 ignored (pre-existing network probes). |
| 4 | Env-mutating tests cannot race concurrent env readers; the round-trip test no longer claims an `APP_*` independence it lacks; Dockerfile pins the same `cargo-release` as the release process | VERIFIED with a residual warning (below) | Independent grep of `src crates tests benches` finds `set_var` only at `tests/lib.rs:95` (`RUST_BACKTRACE`) and `tests/cli/mod.rs:52` (`NO_COLOR`); the 10 `agent_runtime.rs` writes deferred by 69-07 are gone (`LlmProviderFactory::*_with_env` added in `paladin-llm`). Every one of the 36 production `EnvOverridable` impls overrides `apply_env_overrides_from`; the only direct process-env read left in `src/config` is the `process_env` seam (`settings.rs:144`). `scripts/check-env-mutation.sh` = `STATUS: OK, 844 files, 0 mutations (allowlisted: 2)`; both shell guard suites pass (35 and 19 assertions); gate is in `make check-gates` (`Makefile:301`) and CI (`ci.yml:214,222`). Round-trip: `config_example_roundtrip.rs` loads the full fixture through `Settings::new_with` with an empty map; `load_from_file` is a plain file source and never reads `APP_*`, so the module-doc claim (line 20) is now true; 16 tests passed. Dockerfile: `.devcontainer/Dockerfile.dev:131` `cargo install --locked --version 1.1.7 cargo-release`; `release.toml:49` records 1.1.7. |
| 5 | Each feature-stub TODO in `trigger.rs` and `service_runner.rs` is implemented, refused with a typed error, or removed | VERIFIED | No `TODO` remains in either file (HEAD grep empty; base had three). `TriggerCondition::validate` returns `TriggerConditionError::{PayloadConditionsUnsupported, CooldownUnsupported}`; `matches_event` is false and `start_processing` returns `Err` for such a condition; workflow listener creation refuses it (`orchestration/mod.rs:~892-901`). `NotificationSetupError::ChannelAdaptersNotWired` refuses an explicit opt-in (`service_runner.rs:598-599`). Re-run: `cargo test -p paladin-ai-core --lib trigger` = 20 passed; `--features notifications` setup tests were run by 69-17 (30 passed) and the typed error is `#[non_exhaustive]`. |

**Score:** 5/5 roadmap criteria verified in code. `behavior_unverified`: 0. No FAILED truth, no stub, no unwired key link.

### Required Artifacts / Key Links

| Artifact | Status | Details |
|----------|--------|---------|
| `crates/paladin-content/src/adapters/input/news_api_fetcher.rs` | VERIFIED | Header, no-redirect client, URL-free errors, redacting Debug, wired to the only call path (`ContentListFetchingService`). |
| `crates/paladin-storage/src/minio.rs` (`s3_error_code`) | VERIFIED | Whole-token shape check; wired into `s3_err_summary` and the multipart-complete path. |
| `src/config/treasurer.rs` | VERIFIED | Refusal in `resolve`, reached from `validate_from` from `check_boot`. |
| `k8s/server/worker-deployment.yaml`, `worker-secret.yaml.example` | VERIFIED (static) | See truth 3. |
| `src/infrastructure/web/run_api_wiring.rs` (`ServerRole`) and `src/bin/paladin-server.rs` | VERIFIED | Role read once at the outermost caller and passed as a value. |
| `scripts/check-env-mutation.sh`, `scripts/check-worker-secrets.sh` (+ tests) | VERIFIED | Run green on the real tree; worker gate re-proven red on planted defects; wired in Makefile and CI. |
| `crates/paladin-core/.../trigger.rs`, `src/config/setup/service_runner.rs` | VERIFIED | Typed refusals. |
| `.devcontainer/Dockerfile.dev` | VERIFIED | Pinned 1.1.7. |

Data-flow (Level 4): not applicable beyond the above; none of the artifacts renders dynamic UI data.

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| News API fetcher | `cargo test -p paladin-content --features news-api --lib news_api_fetcher` | 25 passed | PASS |
| S3 code sanitiser | `cargo test -p paladin-storage --features s3 --lib s3_error_code` | 8 passed | PASS |
| Trigger fail-closed | `cargo test -p paladin-ai-core --lib trigger` | 20 passed | PASS |
| Treasurer config | `cargo test -p paladin-ai --lib config::treasurer` | 59 passed | PASS |
| Onboarding | `cargo test -p paladin-ai --features cli --lib onboarding` | 15 passed, 3 ignored | PASS |
| Round trip and shipped configs | `cargo test -p paladin-ai --test config_example_roundtrip --test shipped_config_boot_test` | 16 and 7 passed | PASS |
| Server bin, worker role | `cargo test -p paladin-ai --features web-server --bin paladin-server` | 39 passed | PASS |
| Run-API wiring | `cargo test -p paladin-ai --features web-server --lib run_api_wiring` | 70 passed | PASS |
| Env-mutation gate and its test | `./scripts/check-env-mutation.sh`; `bash tests/scripts/check-env-mutation_test.sh` | OK; 35 assertions | PASS |
| Worker-secrets gate and its test | `./scripts/check-worker-secrets.sh`; `bash tests/scripts/check-worker-secrets_test.sh` | OK; 19 assertions | PASS |
| Key-shape gate | `./scripts/check-key-shapes.sh` | 0 shapes | PASS |
| Planted defects in worker manifests (copy) | `WORKER_SECRETS_ROOT=<copy> ./scripts/check-worker-secrets.sh` | `WORKER_REFS_SERVER_SECRET`, then `WORKER_ROLE_MISSING`, exit 1 each | PASS |

I did not re-run the whole workspace suite, `make security`, `make check-semver` or `make api-surface`; I rely on the orchestrator's observation (6146 passed, `make check-gates` exit 0) and on 69-17's reported results for those, and re-ran the scoped, feature-flagged checks that bear on each criterion. Probe execution: the phase declares no `probe-*.sh`; none run.

### Requirements Coverage

Every ID appears in at least one PLAN `requirements:` field (69-01..69-17) and in REQUIREMENTS.md; no orphaned HYG ID.

| Requirement | Source Plans | Status | Evidence |
|-------------|--------------|--------|----------|
| HYG-01 | 69-03, 69-17 | SATISFIED in code; provider acceptance NEEDS HUMAN | Truth 1; human item 1. |
| HYG-02 | 69-10, 69-11, 69-15, 69-17 | SATISFIED | Truth 2; `shipped_config_boot_test` shows every shipped config boots and a planted placeholder fires. |
| HYG-03 | 69-10, 69-17 | SATISFIED | Truth 2. |
| HYG-04 | 69-06, 69-11, 69-15, 69-16, 69-17 | SATISFIED statically; cluster apply NEEDS HUMAN | Truth 3; human item 2. |
| HYG-05 | 69-03, 69-17 | SATISFIED | Truth 1. |
| HYG-06 | 69-05, 69-17 | SATISFIED | Truth 3. |
| HYG-07 | 69-01, 69-02, 69-07..69-14, 69-16, 69-17 | SATISFIED with residual warning | Truth 4. |
| HYG-08 | 69-05, 69-17 | SATISFIED | Truth 4. |
| HYG-09 | 69-04, 69-05, 69-09, 69-17 | SATISFIED (open owner decision WR-02) | Truth 5. |

### Anti-Patterns Found

Added lines across the phase diff contain no `TBD`, `FIXME`, `XXX` or new `TODO`. The only `PLACEHOLDER` hits are test fixtures that deliberately plant a `${...}` secret. No stub return reaches a user-visible path.

### Judgments on the specific items the orchestrator asked about

- **HYG-01 / A1:** the code does everything it can control; the vendor's acceptance of `X-Api-Key` is unconfirmed here. If rejected, requests fail with a clear HTTP error and leak nothing, so the failure mode is safe. Kept as human item 1; do not untick, but do confirm before release.
- **HYG-04 / "rendered manifests":** the manifests have no template layer (no kustomization, no Helm chart), so the files read are what a cluster would receive. My independent `yq` enumeration agrees with the gate. The remaining gap is a real apply and pod inspection (human item 2). The gate is negative-only (IN-03): a differently named Secret holding admin keys would pass it. Not a phase-goal failure today because the shipped worker Secret has no `http` block, but the gate gives less assurance than its name suggests.
- **Env-mutation allowlist and criterion 4:** the allowlist reasons are factual. The `NO_COLOR` reason is measured (deleting the write fails `test_emoji_fallback`). The `RUST_BACKTRACE` reason (std's panic hook reads the process environment) is true but the write is a convenience, not a necessity. Both are `Once`-guarded constant-value writes, and D-10 explicitly permits a reasoned allowlist, so criterion 4 is met as the plan defined it: no test mutates a value that another reader could observe changing, and a new mutation fails the gate. It is not a literal "zero setenv calls" claim, and a libc `setenv` against a concurrent `getenv` in another test thread is a theoretical hazard that remains for these two writes. I record it as a warning, not a gap.
- **WR-02 / M-B-94:** confirmed in code: `Settings::default()` has `enabled: true` and `notifications_opted_in` treats it as an opt-in. No binary path or shipped config hits it (`main.rs` loads from a file; `config.example.yml` has no notifications block). Note a wording mismatch: M-B-94 says the refusal occurs "before any service is built", but the check runs after the Redis queue adapter, MinIO adapter and `MessageService` are constructed (`service_runner.rs:170`), leaving `message_service` running on refusal. Owner decision item 4.

## Warnings (non-blocking)

1. **WR-01 (review): `create_workflow` can leave orphaned queues and listeners.** `create_workflow_listener` can now fail (`orchestration/mod.rs:327-329`) after queues were created and earlier listeners registered; the workflow is never stored. The typed refusal itself is correct; the cleanup on this newly reachable error path is not. Validate all listener conditions before any side effect.
2. **WR-02 (review):** notifications opt-in check runs after live resources start, and `Settings::default()` counts as an opt-in (see above).
3. **WR-03 (review):** `Trigger::matches_event` fails closed with no log line; a persisted trigger with a cooldown or payload condition silently stops firing after upgrade. M-B-93 should say persisted or deserialised triggers are affected.
4. **WR-04 (review):** the two `EnvOverridable` default methods call each other; an impl overriding neither recurses until stack overflow. All 36 in-repo impls override `_from`, so no live bug.
5. **Residual env writes:** `RUST_BACKTRACE` and `NO_COLOR` (see criterion 4 judgment). Also `src/application/cli/commands/onboarding.rs:765,792` (`test_generate_sample_configs`) calls `set_current_dir` with no `#[serial]`. It predates this phase and is working-directory, not environment state, so the env gate does not cover it, but it is a process-global mutation that can race tests using relative paths.
6. **FA-69-05-a:** `Makefile:101` still installs `cargo-release` without a version; the Dockerfile pin matches `release.toml`, so HYG-08 as worded is met.
7. **Info items IN-01..IN-06 from the review** stand as written (shape denylist covers one credential family; doctests and trailing-comment snippet matching are gate gaps; worker serves docs routes if `http.docs.enabled` is copied in; worker allowance not cross-checked with the API config; `shipped_config_boot_test` reads files outside the crate `include` list). None blocks a roadmap criterion.
8. `src/config/setup/mod.rs` tests (`assert!(result.is_err() || result.is_ok())`) are vacuous, so no existing test drives `setup_and_run(Settings::default())` through the new refusal.

## Gaps Summary

No gaps. All five roadmap criteria and all nine HYG requirements are delivered in the code; the scoped, feature-flagged tests I re-ran all execute real tests and pass. The phase is held at `human_needed` only for evidence this container cannot produce (live News API, a cluster, CI) and for one open owner decision. None of the review warnings contradicts the phase goal, but WR-01 and WR-02 are worth a follow-up before the typed refusals are relied on in production.

---

_Verified: 2026-12-16_
_Verifier: Claude (gsd-verifier)_

---

## Post-verification note (2026-12-22)

Added by plan 69-19, after the verification above. The status, the score and the body above are the
verifier's and are unchanged.

- **Closed:** the `Settings::default()` half of review WR-02 (owner decision FA-69-09-a) is decided as
  D-22 and implemented by 69-19. `Settings::default()` now has `notifications: None`, so it is not an
  opt-in and notification setup does not refuse it.
- **Still open:** the other half of WR-02. The opt-in refusal still fires after live services have
  started (the Redis queue and object-store adapters when their features are on, the message service
  and the event service), and a refused start does not shut them down. It is not planned in this phase.
- MIGRATION M-B-94 now describes that start-up order; its earlier "before any service is built" wording
  is gone.
