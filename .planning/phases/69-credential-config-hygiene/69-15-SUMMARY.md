---
phase: 69-credential-config-hygiene
plan: 15
subsystem: k8s-manifests
tags: [worker-secret, kubernetes, offline-gate, shipped-config, hygiene]

requires:
  - phase: 69-credential-config-hygiene
    provides: "69-06 worker server role (PALADIN_SERVER_ROLE=worker, deny-all auth); 69-10 Treasurer webhook-secret refusal"
provides:
  - "k8s/server/worker-secret.yaml.example: Secret paladin-worker-secrets (worker config.yml with no http block, own openai-api-key)"
  - "k8s/server/worker-deployment.yaml mounts and reads only paladin-worker-secrets and paladin-secrets, sets PALADIN_SERVER_ROLE=worker, names paladin-server-secrets nowhere"
  - "scripts/check-worker-secrets.sh (seam WORKER_SECRETS_ROOT) with codes WORKER_REFS_SERVER_SECRET, WORKER_CONFIG_HAS_API_KEYS, WORKER_CONFIG_HAS_HTTP_AUTH, WORKER_ROLE_MISSING, WORKER_CONFIG_UNREADABLE and status PROBE_TARGET_MISSING"
  - "tests/scripts/check-worker-secrets_test.sh: 19-assertion red-first harness"
  - "tests/shipped_config_boot_test.rs: five shipped configs boot clean under the placeholder refusals"
affects: [69-16 (wire check-worker-secrets into make check-gates and CI), 69-17 (CHANGELOG, MIGRATION row for the Secret split, requirement ticking)]

tech-stack:
  added: []
  patterns:
    - "Structural PyYAML walk of reference sites plus a scan of every parsed scalar for the exact name (comments never reach the parse)"
    - "Red-first shell harness: fixtures per rule, placeholder script run first, real tree last, git ls-files cksum to prove no mutation"
    - "Shipped-config test extracts a Secret's stringData[config.yml], writes a temp file and loads it through Settings::load_from_file with an empty lookup"

key-files:
  created:
    - k8s/server/worker-secret.yaml.example
    - scripts/check-worker-secrets.sh
    - tests/scripts/check-worker-secrets_test.sh
    - tests/shipped_config_boot_test.rs
  modified:
    - k8s/server/worker-deployment.yaml
    - k8s/README.md
    - docs/src/deployment/kubernetes.md
    - .gitignore
    - .planning/phases/69-credential-config-hygiene/69-14-SUMMARY.md

key-decisions:
  - "The worker example omits the http block entirely (D-06), not http.auth.enabled: false; the gate fails any http.auth block"
  - "The gate scans PARSED scalars (keys and values) for the exact Secret name rather than raw text, so a # comment is silent by construction and annotation values are caught"
  - "PALADIN_SERVER_ROLE must be the literal value worker on a container; a valueFrom or another value is WORKER_ROLE_MISSING"
  - "A worker config the gate cannot read is WORKER_CONFIG_UNREADABLE (fail closed), an addition to the plan's code list"

requirements-completed: []  # HYG-04 and HYG-02 contribution recorded below; plan 69-17 (phase gate) ticks every HYG requirement

duration: n/a
completed: 2026-12-16
status: complete
---

# Phase 69 Plan 15: Worker Secret without admin keys, gated, and shipped configs pinned Summary

**Worker pods now mount their own `paladin-worker-secrets` (a `config.yml` with no `http` block, plus their own provider key) and run with `PALADIN_SERVER_ROLE=worker`; an offline gate proven red first keeps the manifests free of any route to the API Secret, and a test pins that all five shipped configs boot clean under the new placeholder refusals.**

## Accomplishments

- Task 1 (tracer): `worker-deployment.yaml` points its config volume and `OPENAI_API_KEY` at `paladin-worker-secrets`, still reads `run-db-url` and `redis-url` from `paladin-secrets`, sets `PALADIN_SERVER_ROLE=worker`, and the string `paladin-server-secrets` appears nowhere in it, comments included (`grep -c` prints 0 for both new and edited manifest). `worker-secret.yaml.example` carries the worker's `llm`, `server`, `timeouts`, `treasurer` (currency and empty pricing) and `agents` settings, no `http` block, `openai-api-key: "REPLACE_ME"`.
- `scripts/check-worker-secrets.sh` implements the D-08 rules. Reference sites walked structurally: volume `secret.secretName`, `secretKeyRef.name`, `envFrom[].secretRef.name`, projected-volume `secret.name`; every other parsed string (annotations included) is scanned for the exact name, with neighbours that are not name characters, so `paladin-secrets` and `paladin-server-secrets-archive` stay silent. Output carries paths and the Secret name only, never a config value.
- Task 2: `tests/shipped_config_boot_test.rs` (7 tests). The API Secret example fails only with `must not be empty`; `config.example.yml` is auth enabled with no keys and no bearer token (the documented precondition of the binary's no-credentials refusal, which lives in the bin and is not callable from an integration test); the worker example has no `http` block and validates; the smoke config and full fixture validate in full. `v0.9.0-config.example.yml` is excluded with its reason in the module doc.
- Docs: `k8s/README.md` replaces the "needs the server Secret" paragraph with the two-Secret setup, role marker, the 401-on-`/v1` behaviour and the apply order; `docs/src/deployment/kubernetes.md` names `PALADIN_SERVER_ROLE=worker` and `paladin-worker-secrets`.

Tracer gate pre-approved by user. After committing Task 1 the tracer `<verify>` (harness, gate, key-shapes, version-strings) was re-run and passed, so execution continued straight on.

## Task Commits

| Task | Name | Commit |
| ---- | ---- | ------ |
| (prep) | Drop an `sk-ant-` shaped literal from the 69-14 SUMMARY so `check-key-shapes` is green | d56b16ff |
| 1 (tracer) | Workers get their own Secret with no admin keys, gated | 328be86f |
| 2 | Every shipped config boots clean; document the worker Secret | 2b3aa3e8 |

## RED runs

**Task 1, harness against a placeholder script that printed `STATUS: OK` and exited 0** (`bash tests/scripts/check-worker-secrets_test.sh`): `FAILED: 11 of 19 assertion(s) failed`. Every firing case was red, for example `FAIL: expected non-zero exit for: (a) a volume secretName of paladin-server-secrets is red (got 0)`, the same for (b) to (g), (g2), (i), and `FAIL: expected exit 2 for: (h) a missing worker-secret.yaml.example is PROBE_TARGET_MISSING, exit 2 (got 0)`. The 8 passes were the silent look-alikes, the two no-leak checks, the vacuous real-tree check and the checksum check. After the real script: `OK: all 19 assertions passed` (8 firing cases plus 4 extra, 4 silent, 2 no-leak, real tree, checksum).

**Task 1, the gate against the old shipped worker manifests** (a copy of the pre-edit `worker-deployment.yaml` with the API Secret example standing in for the worker example): `STATUS: FAIL` with `WORKER_REFS_SERVER_SECRET` at `volumes[0].secret.secretName` and `containers[0].env[10].valueFrom.secretKeyRef.name`, `WORKER_ROLE_MISSING`, `WORKER_CONFIG_HAS_API_KEYS` and `WORKER_CONFIG_HAS_HTTP_AUTH`: 5 findings, exit 1.

**Task 2, planted placeholder** (the first test temporarily pointed at the planted copy, then reverted): `test every_shipped_config_loads_and_is_never_refused_as_an_unexpanded_placeholder ... FAILED`, `config.example.yml is refused as an unexpanded placeholder: treasurer.allowance.webhook.secret is an unexpanded '${…}' placeholder -- the server does not expand environment variables in it; set the literal value or supply APP_TREASURER_ALLOWANCE_WEBHOOK_SECRET`. The committed test `a_planted_placeholder_webhook_secret_is_refused_in_a_copy_of_every_shipped_config` asserts the refusal for all five configs and that the value is not echoed; its control test shows a literal secret is not refused. The seven tests otherwise passed on first run because the production refusals already existed (69-10); the red value here is that the check provably fires.

## Verification Run

| Command | Result |
|---|---|
| `bash tests/scripts/check-worker-secrets_test.sh` | pass (19 of 19) |
| `./scripts/check-worker-secrets.sh` | `STATUS: OK`, 2 manifests, 0 findings |
| `./scripts/check-key-shapes.sh` | `STATUS: OK`, 0 key shapes (needed the 69-14 fix below) |
| `./scripts/check-version-strings.sh` | OK |
| `cargo test -p paladin-ai --test shipped_config_boot_test --offline` | pass (7 passed, runs real tests: a root integration test needs no feature) |
| `cargo clippy -p paladin-ai --test shipped_config_boot_test --offline -- -D warnings` | pass |
| `make check-doc-config`, `make check-doc-models` | pass (164 YAML blocks, 0 failed; 0 deprecated model literals) |
| `cargo fmt --all --check` | pass |
| `bash tests/scripts/check-version-strings_test.sh`, `check-key-shapes_test.sh` | pass (67 and 40 assertions) |
| `grep -c 'paladin-server-secrets'` on the worker Deployment and worker example | 0 and 0 |
| `grep -c 'paladin-worker-secrets'` / `'PALADIN_SERVER_ROLE'` on the worker Deployment | 3 / 2 |
| Roadmap success criterion 3 (rendered manifests show no admin keys on workers) | The manifests are plain YAML with no templating, so there is nothing to render; `kubectl`, `helm` and `kustomize` are absent here. The gate parses the manifests structurally and reports 0 findings, which is the evidence; not checked against a live cluster. |

## Edge probe FA-69-06-a (HYG-04 concurrency, backstop)

The API and worker Deployments roll independently by construction: the worker references only `paladin-worker-secrets` and `paladin-secrets` (the gate proves no other Secret name appears), so rotating `paladin-server-secrets` neither restarts nor reconfigures workers, and a worker started before or after an API rollout boots under the same worker-role contract (`PALADIN_SERVER_ROLE=worker`, 69-06). Verified statically by the gate, not by a rolling update on a cluster.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] `check-key-shapes` was already red from plan 69-14**
- **Found during:** Task 1 verify
- **Issue:** `69-14-SUMMARY.md:151` quoted an `sk-ant-` shaped test literal, so `./scripts/check-key-shapes.sh` (part of this plan's verify chain) exited 1 before any of this plan's files were involved.
- **Fix:** replaced the quoted literal with a description ("the mock Anthropic key literal (an `sk-ant-` shaped test value)"); the gate is green again. No allowlist entry changed.
- **Files modified:** `.planning/phases/69-credential-config-hygiene/69-14-SUMMARY.md`
- **Commit:** d56b16ff

**2. [Rule 2 - Missing critical] A filled-in `worker-secret.yaml` was not gitignored**
- **Found during:** Task 2 docs
- **Issue:** the example and README tell operators to copy it to `k8s/server/worker-secret.yaml` and paste a provider key, but `.gitignore` only covered files named `secret.yaml`, so the filled-in copy could be committed (`git check-ignore` printed nothing).
- **Fix:** added `k8s/**/worker-secret.yaml` to `.gitignore`; `git check-ignore` now matches it and still leaves `worker-secret.yaml.example` trackable.
- **Commit:** 2b3aa3e8

**3. [Minor] Extra rule and extra harness cases**
- Added `WORKER_CONFIG_UNREADABLE` (no Secret with a readable `config.yml`, or it does not parse), so an unreadable worker config cannot silently skip the `http.auth` checks. Added harness cases (g2) role set to `api`, (h2) missing Deployment, (i) unparseable config, and a no-leak case; the plan's "8 firing and 3 silent" became 12 firing-style and 4 silent assertions plus real tree and checksum.

**4. [Minor] The worker example's `treasurer` section is currency and empty pricing**
- The plan said to copy run_store, run_queue, run_worker, schedules and treasurer settings from the server example. The server example holds none of the first four (they are `APP_*` variables set in the Deployments, already present in `worker-deployment.yaml`), and its treasurer section does not exist, so the worker example carries a minimal `treasurer` (USD, empty pricing) with a comment to mirror the API config's pricing and allowance.

**Total deviations:** 4 (1 blocking, 1 missing-critical, 2 minor). **Impact:** none on scope.

## Contribution to requirements (not ticked here)

- **HYG-04** (worker pods carry no admin API keys): manifests, role marker, gate and harness delivered; ticked by 69-17.
- **HYG-02** (placeholder refusals): every shipped config pinned to boot without an unexpanded-placeholder refusal; ticked by 69-17.

## Follow-ups for later plans

- 69-16: add `scripts/check-worker-secrets.sh` to `make check-gates` and CI (not wired here; `grep -c check-worker-secrets Makefile .github/workflows/ci.yml` is 0 and 0). `tests/scripts/check-worker-secrets_test.sh` is already picked up by `make test-shell-guards`.
- 69-17: CHANGELOG and MIGRATION entry for the new `paladin-worker-secrets` Secret (operators must create it before re-applying the worker Deployment; the reversibility is `costly`). `make api-surface` was not run or refreshed (no public Rust surface changed here).

## Known Stubs

None. `REPLACE_ME` in `worker-secret.yaml.example` is the shipped placeholder convention and is refused/empty by design.

## Threat Flags

None. No new endpoint, auth path or schema; the change narrows what worker pods can read (T-69-38).

## Self-Check: PASSED

- Files: `k8s/server/worker-secret.yaml.example`, `scripts/check-worker-secrets.sh`, `tests/scripts/check-worker-secrets_test.sh`, `tests/shipped_config_boot_test.rs` exist.
- Commits `d56b16ff`, `328be86f`, `2b3aa3e8` exist.
