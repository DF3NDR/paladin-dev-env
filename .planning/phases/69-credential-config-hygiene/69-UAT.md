---
status: testing
phase: 69-credential-config-hygiene
source: [69-VERIFICATION.md]
started: 2026-12-16T23:16:40Z
updated: 2026-12-18T02:55:00Z
---

## Current Test

number: 2
name: Apply the worker manifests to a cluster and inspect the running worker pod
expected: |
  Create paladin-worker-secrets from k8s/server/worker-secret.yaml.example, run
  kubectl apply --dry-run=server -f k8s/server/worker-deployment.yaml, apply it, and describe a
  worker pod. Volumes and env come only from paladin-worker-secrets (config volume,
  openai-api-key) and the paladin-secrets keys run-db-url and redis-url. Nothing references
  paladin-server-secrets. The worker answers 401 on /v1/* and 200 on /health and /ready.
awaiting: user response

## Tests

### 1. Confirm News API accepts the key in the X-Api-Key header (research assumption A1)
expected: One real fetch through NewsApiFetcher, or one curl to /v2/everything with the X-Api-Key header and no apiKey query parameter, using a real key, returns HTTP 200 and status ok. An HTTP 401 means the provider rejects the header and HYG-01 must be revisited.
result: skipped
reason: "skip, need to get a newsapi.org api key."

### 2. Apply the worker manifests to a cluster and inspect the running worker pod
expected: Create paladin-worker-secrets from k8s/server/worker-secret.yaml.example, run kubectl apply --dry-run=server -f k8s/server/worker-deployment.yaml, apply it, and describe a worker pod. Volumes and env come only from paladin-worker-secrets (config volume, openai-api-key) and the paladin-secrets keys run-db-url and redis-url. Nothing references paladin-server-secrets. The worker answers 401 on /v1/* and 200 on /health and /ready.
result: [pending]

### 3. Let the two new CI steps run (Check env mutation, Check worker secrets)
expected: Open a pull request or push the branch so .github/workflows/ci.yml runs. Both new steps are green on the real tree.
result: [pending]

### 4. Owner decision FA-69-09-a (review WR-02): Settings::default() counts as a notifications opt-in
expected: Decide whether Settings::default() (notifications Some(default) with enabled true) should stay an explicit opt-in that setup_and_run refuses in notifications-feature builds, or whether the default should change, for example to notifications None. Current behaviour is documented in MIGRATION M-B-94; no shipped config or binary path hits it.
result: [pending]

## Summary

total: 4
passed: 0
issues: 0
pending: 3
skipped: 1
blocked: 0

## Gaps
