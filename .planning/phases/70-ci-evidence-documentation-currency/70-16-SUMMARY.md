---
phase: 70-ci-evidence-documentation-currency
plan: 16
subsystem: docs
tags: [kubernetes, secrets, troubleshooting, shell-guards, docs-parity, gap-closure]

requires:
  - phase: 70-ci-evidence-documentation-currency
    provides: "UAT gap G-70-8-WR06 and the review finding behind it"
provides:
  - "troubleshooting.md: three merge patches of named paladin-secrets keys, each followed by a rollout restart"
  - "tests/scripts/doc-secret-commands_test.sh: the page's secret commands checked against k8s/deployment.yaml and k8s/rustfs.yaml"
affects: [phase-70-verification, 70-18]

tech-stack:
  added: []
  patterns:
    - "A docs kubectl command is checked by reading the allowed secret keys and Deployment names from the shipped manifests, so a rename there fails CI until the page follows"

key-files:
  created:
    - tests/scripts/doc-secret-commands_test.sh
  modified:
    - docs/src/operations/troubleshooting.md

key-decisions:
  - "The page writes paladin-secrets only by merge patch of named keys in namespace paladin, followed by a rollout restart; it no longer uses create or apply"
  - "The harness takes key and Deployment names from the two manifests; no list of them is kept in the script"
  - "The k8s/server secrets are outside the gap and were not changed; they are recorded in deferred-items.md"

requirements-completed: [DOCS-11]

coverage:
  - id: D1
    description: "The three writing commands on the troubleshooting page are merge patches of keys the manifests read, in namespace paladin, followed by the restart"
    requirement: DOCS-11
    verification:
      - kind: integration
        ref: "tests/scripts/doc-secret-commands_test.sh"
        status: pass
    human_judgment: false
  - id: D2
    description: "The prose beside the commands: other key names, a missing secret, shell history, and the data loss on a store restart"
    requirement: DOCS-11
    verification:
      - kind: manual_procedural
        ref: "git diff c9a5fc8a~1 c9a5fc8a -- docs/src/operations/troubleshooting.md, compared with k8s/deployment.yaml and k8s/rustfs.yaml"
        status: pass
    human_judgment: true
    rationale: "No test compares the prose with the manifests"
  - id: D3
    description: "On a cluster, the patch leaves every other key of paladin-secrets in place and the restarted pod sees the new value"
    requirement: DOCS-11
    verification:
      - kind: manual_procedural
        ref: "70-16-PLAN.md human-check: first pair of commands, then kubectl get secret paladin-secrets -o jsonpath='{.data}'"
        status: unknown
    human_judgment: true
    rationale: "No kubectl and no cluster on this host; nothing was run against an API server"

duration: 4min
completed: 2026-12-30
status: complete
---

# Phase 70 Plan 16: Secret commands that repair the shipped deployment Summary

**The troubleshooting page's three `paladin-secrets` commands are now merge patches of named keys followed by a
rollout restart, and a shell harness compares them with the shipped manifests.**

**No command was run on a cluster.** `kubectl` is not installed and no cluster is reachable. The merge-patch and
`--patch-file` behaviour rests on the plan's reading of the Kubernetes documentation source (FA-70-16-b).

## Performance

- **Duration:** about 4 min for the task; the close-out ran after the tracer gate
- **Started:** 2026-12-30T19:28:56Z
- **Completed:** task committed and verified 2026-12-30T19:33Z; close-out 2026-12-30T19:39Z
- **Tasks:** 1 of 1
- **Files modified:** 2

## Accomplishments

- "Invalid API Key" and "Missing Environment Variables" patch `OPENAI_API_KEY`; "Object Store (RustFS/S3)
  Errors" patches `MINIO_ACCESS_KEY` and `MINIO_SECRET_KEY`. Each restarts `deployment/paladin`.
- The page says which key names it uses, what to do with other names or a missing secret, that a typed value
  stays in shell history, and that restarting the shipped store deletes its objects.
- The new harness runs under `make test-shell-guards` and fails on create, apply, an unknown key, a missing
  namespace, `--type merge` or restart.

## Task Commits

1. **Task 1 (tracer): the page's secret commands repair the shipped deployment** - `c9a5fc8a` (docs)

The plan prescribes one commit for the task, so the RED state was not committed separately.

## RED output

The harness against the page as it was before `c9a5fc8a`. Reproduced at close-out on a copy in the scratch
directory (`c9a5fc8a~1` page, current manifests and harness); 1 of 16 assertions failed:

```text
FAIL: troubleshooting.md repairs paladin-secrets without replacing it
  | BAD_COMMAND: line 92: NOT_A_PATCH: 'create secret' can replace or remove the secret
  | BAD_COMMAND: line 397: NOT_A_PATCH: 'create secret' can replace or remove the secret
  | BAD_COMMAND: line 506: NOT_A_PATCH: 'create secret' can replace or remove the secret
  | 3 writing command(s), 3 unsafe; keys read: ANTHROPIC_API_KEY, DEEPSEEK_API_KEY, MINIO_ACCESS_KEY, MINIO_SECRET_KEY, OPENAI_API_KEY, REDIS_PASSWORD, RUSTFS_ACCESS_KEY, RUSTFS_SECRET_KEY
```

## Verification

Run at close-out on the tree at `c9a5fc8a`, each exit 0:

- `./tests/scripts/doc-secret-commands_test.sh` (16 of 16 assertions)
- `shellcheck -S warning tests/scripts/doc-secret-commands_test.sh`
- `./scripts/check-doc-config.sh` (161 YAML blocks, 0 failed)
- `./scripts/check-doc-env.sh`
- `./scripts/check-key-shapes.sh` (0 credential key shapes)
- the page holds `patch secret paladin-secrets --type merge` 3 times; `git diff --name-only HEAD~1 -- k8s` is
  empty
- `make test-shell-guards` (names the new harness) and `make check-gates`

Read at close-out: the `secretKeyRef` entries of `k8s/deployment.yaml` and `k8s/rustfs.yaml` (the keys and
required or optional status match the plan's description) and the `emptyDir` in `k8s/rustfs.yaml`.

Not run: `cargo test`, `make api-surface` and `make security` (no Rust file and no dependency changed), and the
mdBook build (`mdbook` is not installed, so the new link to
`../deployment/kubernetes.md#configmaps-and-secrets` was checked against the file and heading only).

## Tracer gate

The previous executor stopped after Task 1 at the human-verify gate. The repository owner answered
"Approve 70-16" on 2026-12-30. No task follows Task 1. The approval does not stand in for the cluster check
below.

## Outstanding human check

For the end of the phase: on a cluster with the `k8s/` manifests and a secret made from
`k8s/secret.yaml.example`, run the first pair of commands with a throwaway value, then
`kubectl -n paladin get secret paladin-secrets -o jsonpath='{.data}'`. Expected: all eight keys are still
there, only `OPENAI_API_KEY` changed, and the new pod starts.

## Decisions Made

See `key-decisions` above.

## Deviations from Plan

No auto-fixed issues. Choices slightly beyond the plan:

- The harness also checks `--type merge`, that the restart follows the patch, a `paladin-rustfs` restart when a
  `RUSTFS_*` key is patched, a manifest with a renamed key, a manifest with no key, and a page whose only
  command is a `get`.
- The lead sentence says "The `paladin-secrets` commands on this page", because the page also has `redis-auth`
  and `ghcr-secret` commands.

## Issues Encountered

None.

## Known Stubs

None. The angle-bracket values in the commands are stand-ins the reader replaces, as the plan asks.

## Next Phase Readiness

`deferred-items.md` has two items under "From plan 70-16": the page's commands do not repair the two
`k8s/server/` deployments, and the worker's shared secret has the same name as `k8s/secret.yaml.example` with
other keys. Plan 70-18 already records the other commands on this page (FA-70-16-a covers the lower-case key
names in the deployment guides).

State notes: `requirements mark-complete DOCS-11` applied nothing (the checkbox was already ticked, and the
traceability row still reads `Gaps Found`). `.planning/WINDOWS.md` was not appended to: there is no stub or
skipped test, the automated verify ran, and the cluster check is a planned end-of-phase human check.

---
*Phase: 70-ci-evidence-documentation-currency*
*Completed: 2026-12-30*

## Self-Check: PASSED

Commit `c9a5fc8a`, `tests/scripts/doc-secret-commands_test.sh` and
`docs/src/operations/troubleshooting.md` were found.
