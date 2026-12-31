---
phase: quick-261231-2ia
plan: 01
quick_id: 261231-2ia
status: complete
subsystem: docs
tags: [docs, kubernetes, secrets, troubleshooting]
requires: []
provides:
  - Names-only diagnosis command under "Missing Environment Variables" on the troubleshooting page
affects: []
tech-stack:
  added: []
  patterns: []
key-files:
  created:
    - .planning/todos/completed/2026-12-30-troubleshooting-step-prints-api-key-values.md (moved from pending/)
  modified:
    - docs/src/operations/troubleshooting.md
key-decisions:
  - "Values are stripped inside the container (the whole pipeline is inside sh -c), so they never reach the operator's machine"
requirements-completed: [WR-14]
completed: 2026-12-31
---

# Quick Task 261231-2ia: Troubleshooting step no longer prints API key values

**The "Missing Environment Variables" diagnosis now lists the names of the key variables set in the
`paladin` deployment and none of their values.**

## Commits

| Task | Commit     | What                                                                  |
| ---- | ---------- | --------------------------------------------------------------------- |
| 1    | `45014120` | Names-only command in namespace `paladin`, with a new comment above it |
| 2    | `173b362e` | WR-14 todo moved to `completed/` with a Resolution section            |

## Verification

| Check                                                         | Result                                                                                  |
| ------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| Stub `kubectl` with fake keys, page as it stood before        | exit 1: both fake values printed                                                        |
| Stub `kubectl` with fake keys, page after the change          | exit 0: prints `APP_MINIO_SECRET_KEY` and `OPENAI_API_KEY` only; `-n paladin exec` passed |
| `./tests/scripts/doc-secret-commands_test.sh`                 | exit 0: `OK: all 16 assertions passed`                                                  |
| `./scripts/check-doc-env.sh`                                  | exit 0: `OK: 99 docs file(s), 168 name(s) documented, 704 name(s) read by code, 35 allowlist entr(ies)` |
| Todo moved, dated, has `## Resolution`, one final newline     | exit 0                                                                                  |

Nothing was run against a cluster. No Rust code changed, so no cargo build or test was run.

## Open findings, not changed by this task

No todo exists for these. They are for the maintainer to rule on. The first is the largest: its
output is meant to be shared, so it exposes more than the step fixed here.

| Place                                              | What it does |
| -------------------------------------------------- | ------------ |
| `docs/src/operations/troubleshooting.md:579`       | The debug-bundle script saves `kubectl get all,cm,secrets -o yaml` into a tarball, just above "Open an Issue". Secret values are only base64-encoded there. |
| `docs/src/operations/troubleshooting.md:501`       | Decodes the `redis-auth` password to the terminal. No file in `k8s/` defines that secret (already in the Phase 70 `deferred-items.md`). |
| `docs/src/deployment/kubernetes.md:976`            | `kubectl get secret paladin-secrets -o yaml` prints every value base64-encoded. |
| `docs/src/appendix/cli-setup-check.md:208`         | `env \| grep -i proxy` on the user's own machine; a proxy URL can hold a password. |
| `docs/src/deployment/production.md:587`            | Not in the plan's list, found while checking its line numbers: a backup command writes `kubectl get all,cm,secrets -n paladin -o yaml` to a local file, secret values base64-encoded. |

Accepted risk (plan T-2ia-02): `cut` passes a line with no `=` through whole, so a continuation line
of a multi-line value containing "key" would print. `k8s/deployment.yaml` sets no multi-line value.

## Deviations from Plan

The two tasks were done as written. Two process points:

- **Commit trailer:** the launching instruction gave a `Co-Authored-By` line naming a different model.
  Both commits carry the line from the executing session's attribution instruction (Claude Sonnet 5.6),
  with the requested `Claude-Session` line.
- **Tracer gate:** Task 1 is `type="tracer"` and auto mode is off in `.planning/config.json`. There was
  no pause for human verification after it, because the launching instruction was to execute all tasks
  and the plan is `autonomous: true`. The Task 1 checks passed before Task 2 started.

## Known Stubs

None.

## Self-Check: PASSED

- FOUND: `docs/src/operations/troubleshooting.md`
- FOUND: `.planning/todos/completed/2026-12-30-troubleshooting-step-prints-api-key-values.md`
- FOUND: commit `45014120`
- FOUND: commit `173b362e`
