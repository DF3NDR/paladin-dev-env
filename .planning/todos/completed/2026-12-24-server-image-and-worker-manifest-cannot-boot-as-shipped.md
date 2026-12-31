---
created: 2026-12-24T15:00:00Z
title: "Shipped server image and worker manifest cannot boot together as documented"
area: deployment
severity: warning
files:
  - Dockerfile.server
  - k8s/server/worker-deployment.yaml
  - k8s/README.md
  - scripts/check-worker-secrets.sh
owner: unassigned
dispositioned_by: phase 69 UAT test 2 (owner ran the worker manifests on a kind cluster, 2026-12-24)
---

## Problem

Following `k8s/README.md` for the worker replicas does not produce a running worker. Found while
running phase 69 UAT test 2 on a kind cluster. Both defects predate phase 69, and in both cases
the server refused to boot with a clear message, so nothing ran misconfigured.

1. `Dockerfile.server` builds `paladin-server` with `--features web-server` only.
   `k8s/server/worker-deployment.yaml` sets `APP_RUN_STORE_BACKEND=postgres` and
   `APP_RUN_QUEUE_BACKEND=redis`, which need `storage-postgres` and `redis-queue`. Boot error:
   "run_store.backend is configured as 'postgres' ... but this binary was built without the
   'storage-postgres' feature".
2. The worker manifest sets a run store but no waypoint store. Boot error: "run_store.backend is
   configured but no waypoint store is wired: set waypoint_store.backend".
3. Minor: the README example uses `redis-url=redis://redis:6379`, but the Service in
   `k8s/redis.yaml` is named `paladin-redis`. The repository ships no Postgres manifest either.

## What worked in the UAT run

- Image built with `--features web-server,storage-postgres,redis-queue`.
- `APP_WAYPOINT_STORE_BACKEND=postgres` and `APP_WAYPOINT_STORE_POSTGRES_URL_ENV=PALADIN_RUN_DB_URL`
  added to the worker Deployment (no new Secret reference).
- `redis-url=redis://paladin-redis:6379`.

With those, the worker rolled out, `/health` and `/ready` returned 200 and `/v1/agents` returned 401.

## Not checked

- Whether `k8s/server/deployment.yaml` (the API replicas) has the same gaps once a run store is set.
- Whether CI could catch this: the Kubernetes smoke test applies `k8s/deployment.yaml` with a
  placeholder command, not the worker manifests.

## Resolution

Resolved by Phase 70.1 plan 70.1-02 on 2026-12-31 (HYG-14, HYG-15).

1. `Dockerfile.server` builds with `--features web-server,storage-postgres,redis-queue`.
2. `k8s/server/worker-deployment.yaml` sets `APP_WAYPOINT_STORE_BACKEND=postgres` and
   `APP_WAYPOINT_STORE_POSTGRES_URL_ENV=PALADIN_RUN_DB_URL`.
3. `k8s/README.md` uses `redis://paladin-redis:6379`, says that no Postgres manifest ships, and gives a
   merge patch for a cluster that already has `paladin-secrets`.

`tests/k8s_manifest_test.rs` holds the three in place. It failed on each of the three defects before the files
were corrected.

On the two points of "Not checked": `k8s/server/deployment.yaml` sets no run store, so it has neither gap, and its
`/v1/runs` routes answer 501; `k8s/README.md` now documents the eight variables that opt it in, and whether it
should be wired by default has not been answered by the owner (FA-70.1-02-a). CI still builds no server image and
applies no worker manifest; the new test covers the configuration, not a running pod.

Not run for this change: a build of `Dockerfile.server` and a boot on a cluster. The phase 69 UAT booted this
feature and variable set on kind.
