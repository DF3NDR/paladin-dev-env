---
status: complete
phase: 69-credential-config-hygiene
source: [69-VERIFICATION.md]
started: 2026-12-16T23:16:40Z
updated: 2026-12-24T15:00:00Z
---

## Current Test

[testing complete]

## Tests

### 1. Confirm News API accepts the key in the X-Api-Key header (research assumption A1)
expected: One real fetch through NewsApiFetcher, or one curl to /v2/everything with the X-Api-Key header and no apiKey query parameter, using a real key, returns HTTP 200 and status ok. An HTTP 401 means the provider rejects the header and HYG-01 must be revisited.
result: pass
evidence: "Run by the owner on 2026-12-23: curl to https://newsapi.org/v2/everything?q=rust&pageSize=20&page=1 with the key only in the X-Api-Key header returned HTTP 200, body status ok, totalResults 8600. Previously skipped for lack of a key."

### 2. Apply the worker manifests to a cluster and inspect the running worker pod
expected: Create paladin-worker-secrets from k8s/server/worker-secret.yaml.example, run kubectl apply --dry-run=server -f k8s/server/worker-deployment.yaml, apply it, and describe a worker pod. Volumes and env come only from paladin-worker-secrets (config volume, openai-api-key) and the paladin-secrets keys run-db-url and redis-url. Nothing references paladin-server-secrets. The worker answers 401 on /v1/* and 200 on /health and /ready.
result: pass
evidence: "Run by the owner on 2026-12-24 on a kind cluster (kind v0.20.0, node v1.27.3): server dry-run and apply of k8s/server/worker-deployment.yaml succeeded; the worker pods reference only paladin-secrets (run-db-url, redis-url) and paladin-worker-secrets (openai-api-key, config volume), nothing names paladin-server-secrets; /health 200, /ready 200, /v1/agents 401. Previously blocked for lack of a cluster."
deviations: "Two changes were needed to get the worker to boot, both outside what this test checks and both predating phase 69: (1) the image was built with --features web-server,storage-postgres,redis-queue, because Dockerfile.server builds web-server only and the manifest sets a postgres run store and a redis queue; (2) APP_WAYPOINT_STORE_BACKEND=postgres and APP_WAYPOINT_STORE_POSTGRES_URL_ENV=PALADIN_RUN_DB_URL were added with kubectl set env, because the manifest sets a run store but no waypoint store. Neither adds a Secret reference. Both refusals failed closed with a clear message. Recorded as a follow-up todo."

### 3. Let the two new CI steps run (Check env mutation, Check worker secrets)
expected: Open a pull request or push the branch so .github/workflows/ci.yml runs. Both new steps are green on the real tree.
result: pass
retest: "Re-checked by Claude after gap closure G-69-3 (plan 69-18): ci.yml run 51440159176 on 51acd93d concluded success. Original finding kept below."
original_result: issue
reported: "Observed by Claude from CI run 50213155349 (push, commit 5dff849a), not reported by the user. Corrected after diagnosis: the two new steps DID run and are green (License & Dependency Policy job, steps 17 HYG-07 and 18 HYG-04), so the literal expectation of this test holds. The issue is that ci.yml as a whole is red on the branch from two phase-69 regressions: Code Quality fails at 'Check documentation (all features, -D warnings)', and Docker Integration Tests fails in tests/shipped_config_boot_test.rs. main's last ci.yml run (d7b3bcbb) was green."
severity: blocker

### 4. Owner decision FA-69-09-a (review WR-02): Settings::default() counts as a notifications opt-in
expected: Decide whether Settings::default() (notifications Some(default) with enabled true) should stay an explicit opt-in that setup_and_run refuses in notifications-feature builds, or whether the default should change, for example to notifications None. Current behaviour is documented in MIGRATION M-B-94; no shipped config or binary path hits it.
result: pass
retest: "Re-checked by Claude after gap closure G-69-4 (plan 69-19): Settings::default() now sets notifications: None (src/config/settings.rs:705). Original finding kept below."
original_result: issue
reported: "Change the default to `notifications: None`"
severity: major

### 5. Rule on IN-07: the News API status shape check admits a key-sized value (HYG-01, SC1)
expected: Either accept it (add the override shown in 69-VERIFICATION.md), or fix it: allowlist the known status values, or refuse a status equal to the key, with a mockito test.
result: pass
note: "Owner answered pass: IN-07 accepted as is; override recorded in 69-VERIFICATION.md"

### 6. Review the prohibitions that are judgment-tier or have no wired test
expected: 69-20: notifications.rs and service_runner.rs unchanged and WR-05 not recorded as fixed. 69-16: tests not deleted or weakened. 69-19: WR-02 not recorded as fully resolved; run_services step order unchanged. 69-18: no change to docker, .dockerignore, workflows or entity_rename_guard. Note also the wording of 69-20 prohibition 1 against WR-08 (see 69-VERIFICATION.md).
result: pass

## Summary

total: 6
passed: 6
issues: 0
pending: 0
skipped: 0
blocked: 0

## Gaps

- gap_id: G-69-3
  truth: "ci.yml is green on the branch: the all-features rustdoc check and the Docker integration tests pass, alongside the two new gate steps (which already pass)"
  status: resolved
  resolved_by: 69-18-PLAN.md
  resolved_at: 2026-12-23
  reason: "Observed from CI run 50213155349: the two new gate steps pass, but Code Quality fails at the all-features rustdoc step and Docker Integration Tests fails in tests/shipped_config_boot_test.rs; both regressions come from phase 69"
  severity: blocker
  test: 3
  root_cause: "(A) Two rustdoc defects under RUSTDOCFLAGS=-D warnings cargo doc --workspace --all-features --no-deps: A1 redundant explicit link targets on process_env (plan 69-14); A2 dangling intra-doc links to build_run_api_with_cadence, which 69-06 replaced with build_run_api_for_role (masked behind A1 because the bin doc unit does not run once the lib doc fails). (B) tests/shipped_config_boot_test.rs (plan 69-15) reads five repo files via CARGO_MANIFEST_DIR with a panicking read(); the Docker test image carries only two of them (.dockerignore excludes k8s/, and docker/testserver/Dockerfile copies neither k8s/ nor scripts/), so every test dies building the eager config table."
  artifacts:
    - path: "src/application/cli/commands/graph.rs"
      issue: "line 99: redundant explicit link target on [`process_env`]"
    - path: "src/application/cli/commands/run.rs"
      issue: "line 191: redundant explicit link target on [`process_env`]"
    - path: "src/bin/paladin-server.rs"
      issue: "lines 633 and 694: intra-doc link to build_run_api_with_cadence, no longer in scope"
    - path: "src/infrastructure/web/run_api_wiring.rs"
      issue: "line 1771: same redundant-link shape on a private fn (latent, not failing)"
    - path: "tests/shipped_config_boot_test.rs"
      issue: "reads k8s/server/secret.yaml.example, k8s/server/worker-secret.yaml.example and scripts/sdk-smoke/smoke-config.yml, none of which exist in the Docker test image"
  missing:
    - "Use the bare [`process_env`] link at graph.rs:99 and run.rs:191 (and run_api_wiring.rs:1771)"
    - "Point paladin-server.rs:633 and :694 at [`build_run_api_for_role`] or de-link them"
    - "Verify with make doc-check (same command as the CI step)"
    - "Make tests/shipped_config_boot_test.rs tolerate the Docker-image tree shape with a printed notice, following tests/entity_rename_guard.rs is_docker_build_context, while a full checkout missing a file still fails; handle the two .find(..).expect(..) Secret-row lookups too"
    - "Confirm on the next CI run: Code Quality and Docker Integration Tests green (the container has not run 7 later test targets, the doctests or the file-storage contract suite since 69-15)"
  debug_session: .planning/debug/ci-red-phase69-gates-never-ran.md
- gap_id: G-69-4
  truth: "Settings::default() is not a notifications opt-in: it carries notifications None, so a programmatic default Settings is not refused by notification setup in a notifications-feature build (owner decision FA-69-09-a, review WR-02)"
  status: resolved
  resolved_by: 69-19-PLAN.md
  resolved_at: 2026-12-23
  reason: "User reported: Change the default to `notifications: None`"
  severity: major
  test: 4
  root_cause: "Settings::default() sets notifications: Some(NotificationConfig::default()) (enabled: true), and the 69-09 predicate notifications_opted_in treats a present, enabled block as an explicit opt-in; it cannot tell an operator-written block from the programmatic default, so init_notification_service_with returns ChannelAdaptersNotWired."
  artifacts:
    - path: "src/config/settings.rs"
      issue: "line 662: default is Some(NotificationConfig::default())"
    - path: "src/config/setup/service_runner.rs"
      issue: "lines 667-674 notifications_opted_in and 598-600 the refusal; no test names Settings::default() itself"
    - path: "MIGRATION.md"
      issue: "M-B-94 (line 56) and 12.8 item 42 (line 211) describe the default as an opt-in and an open owner decision; M-B-94 also says the refusal happens before any service is built, which the code contradicts"
    - path: "CHANGELOG.md"
      issue: "line 80 says a programmatic Settings::default() counts as an explicit opt-in"
  missing:
    - "Change settings.rs:662 to notifications: None; leave NotificationConfig::default() and the predicate unchanged (D-20 stays; record a new decision id)"
    - "Add notifications-feature tests that name Settings::default(): notifications is None; notifications_opted_in is false; init_notification_service_with succeeds; with APP_NOTIFICATIONS_ENABLED=true it is still refused"
    - "Update MIGRATION.md M-B-94 and 12.8 item 42 and CHANGELOG.md line 80, including the note that the raw field is now None for embedders reading it"
    - "Close out the open-decision records in 69-VERIFICATION.md, 69-09 plan/summary, 69-17 summary and STATE.md"
  debug_session: .planning/debug/settings-default-notifications-opt-in.md
