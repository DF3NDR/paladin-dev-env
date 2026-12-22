---
status: partial
phase: 69-credential-config-hygiene
source: [69-VERIFICATION.md]
started: 2026-12-16T23:16:40Z
updated: 2026-12-22T18:51:30Z
---

## Current Test

[testing paused — 1 items outstanding]

## Tests

### 1. Confirm News API accepts the key in the X-Api-Key header (research assumption A1)
expected: One real fetch through NewsApiFetcher, or one curl to /v2/everything with the X-Api-Key header and no apiKey query parameter, using a real key, returns HTTP 200 and status ok. An HTTP 401 means the provider rejects the header and HYG-01 must be revisited.
result: skipped
reason: "skip, need to get a newsapi.org api key."

### 2. Apply the worker manifests to a cluster and inspect the running worker pod
expected: Create paladin-worker-secrets from k8s/server/worker-secret.yaml.example, run kubectl apply --dry-run=server -f k8s/server/worker-deployment.yaml, apply it, and describe a worker pod. Volumes and env come only from paladin-worker-secrets (config volume, openai-api-key) and the paladin-secrets keys run-db-url and redis-url. Nothing references paladin-server-secrets. The worker answers 401 on /v1/* and 200 on /health and /ready.
result: blocked
blocked_by: other
reason: "We don't have a machine setup to run this."

### 3. Let the two new CI steps run (Check env mutation, Check worker secrets)
expected: Open a pull request or push the branch so .github/workflows/ci.yml runs. Both new steps are green on the real tree.
result: issue
reported: "Observed by Claude from CI run 50213155349 (push, commit 5dff849a), not reported by the user: ci.yml failed. The two new steps never ran - Code Quality stopped at 'Check documentation (all features, -D warnings)' with rustdoc::redundant-explicit-links on [`process_env`](crate::config::env_utils::process_env) at src/application/cli/commands/graph.rs:99 and run.rs:191, so steps 9+ were skipped. Docker Integration Tests also failed: all 7 tests in tests/shipped_config_boot_test.rs (added in 69-15) panic with 'k8s/server/secret.yaml.example should be readable: No such file or directory' inside the test container. Both gate scripts exit 0 when run locally. main's last ci.yml run (d7b3bcbb) was green."
severity: blocker

### 4. Owner decision FA-69-09-a (review WR-02): Settings::default() counts as a notifications opt-in
expected: Decide whether Settings::default() (notifications Some(default) with enabled true) should stay an explicit opt-in that setup_and_run refuses in notifications-feature builds, or whether the default should change, for example to notifications None. Current behaviour is documented in MIGRATION M-B-94; no shipped config or binary path hits it.
result: issue
reported: "Change the default to `notifications: None`"
severity: major

## Summary

total: 4
passed: 0
issues: 2
pending: 0
skipped: 1
blocked: 1

## Gaps

- gap_id: G-69-3
  truth: "ci.yml runs on the branch and both new steps (Check env mutation, Check worker secrets) are green on the real tree"
  status: failed
  reason: "Observed from CI run 50213155349: Code Quality fails at the all-features rustdoc step (redundant explicit link targets in graph.rs:99 and run.rs:191) before the two new steps run; Docker Integration Tests fails because tests/shipped_config_boot_test.rs cannot read k8s/server/secret.yaml.example in the test container"
  severity: blocker
  test: 3
  artifacts: []  # Filled by diagnosis
  missing: []    # Filled by diagnosis
- gap_id: G-69-4
  truth: "Settings::default() is not a notifications opt-in: it carries notifications None, so a programmatic default Settings boots under setup_and_run in a notifications-feature build (owner decision FA-69-09-a, review WR-02)"
  status: failed
  reason: "User reported: Change the default to `notifications: None`"
  severity: major
  test: 4
  artifacts: []  # Filled by diagnosis
  missing: []    # Filled by diagnosis
