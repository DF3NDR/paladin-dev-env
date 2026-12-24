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
