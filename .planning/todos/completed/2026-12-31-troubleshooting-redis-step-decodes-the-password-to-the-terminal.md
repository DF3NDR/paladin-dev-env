---
completed: 2026-12-31
created: 2026-12-31T00:00:00Z
title: "A troubleshooting step decodes the Redis password to the terminal"
area: docs
severity: warning
files:
  - docs/src/operations/troubleshooting.md
owner: unassigned
found_by: quick task 261231-2ia (found while fixing WR-14; listed in 261231-2ia-SUMMARY.md)
---

## Problem

`docs/src/operations/troubleshooting.md:501` runs
`kubectl get secret redis-auth -o jsonpath='{.data.password}' | base64 -d` under "Or check
authentication". It prints the password in clear text. It also lacks `-n paladin`, as does the
`rollout restart statefulset redis` two lines above it.

## Evidence

Confirmed by reading; not run on a cluster. No file in `k8s/` defines a `redis-auth` secret or a
`redis` StatefulSet; Phase 70 `deferred-items.md` already records that and the missing `-n paladin`.
`k8s/deployment.yaml` reads the Redis password from `paladin-secrets` as `REDIS_PASSWORD` (see todo
`2026-12-30-k8s-deployment-passes-redis-password-paladin-does-not-read`).

## What to do

Settle with the deferred item, since the step names objects that do not exist. Once the real secret
and key are known, replace the decode with a check that does not print the value: confirm the key is
present (`kubectl describe secret <name> -n paladin`), or test authentication from the pod. Add
`-n paladin` to both commands in the block.

## Resolution

Resolved on 2026-12-31 in commit `541b3b1d`. The Solutions block under "Redis Connection Failed" no
longer decodes a password. It restarts `deployment/paladin-redis` (the name in `k8s/redis.yaml`) and
runs `kubectl -n paladin describe secret paladin-secrets`, which lists key names and sizes only; both
commands carry `-n paladin`. A sentence says the shipped Redis asks for no password and that
`REDIS_PASSWORD` is an optional key. Checked with `tests/scripts/doc-secret-commands_test.sh` and
`scripts/check-doc-env.sh`. Not run on a cluster.

Still open under the Phase 70 deferred item: the Diagnosis line of the same section
(`redis-cli -h redis`, no `-n paladin`) and lines 187-200 and 211 of the page still name a `redis`
host, service and StatefulSet that `k8s/` does not define.
