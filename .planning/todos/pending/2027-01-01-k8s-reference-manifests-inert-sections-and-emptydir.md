---
created: 2027-01-01T00:00:00Z
title: "Kubernetes reference material: configmap sections the application does not read, troubleshooting names objects that do not ship, rustfs loses objects on restart"
area: k8s
severity: minor
owner: repo maintainer
dispositioned_by: owner, 2027-01-01, "Approve grouping" (phase 70.1 open-defect triage, group B, deferred to Phase 71)
---

## Problem

Logged during phase 70.1 and not changed there. Text as recorded in the phase's `deferred-items.md`:

- **`k8s/configmap.yaml` has `redis:` and `minio:` sections that `Settings` does not read** (found in 70.1-02). The fields are `queue` and `file_storage` (70-REVIEW WR-05). `k8s/deployment.yaml` now passes both addresses as `APP_*` variables, so they reach the application; the ConfigMap sections stay inert.
- **Troubleshooting names a Redis StatefulSet and Secret that do not ship** (found in 70.1-02). `docs/src/operations/troubleshooting.md`, the Redis block above the object-store section: `statefulset redis` and `secret redis-auth`, with no `-n paladin`. `k8s/redis.yaml` is a Deployment named `paladin-redis` with no auth Secret.
- **`kubectl rollout restart deployment/paladin-rustfs` discards stored objects** (found in 70.1-02). `k8s/rustfs.yaml` uses an `emptyDir` for `/data`. The troubleshooting block says so; a persistent volume is not part of the reference manifest.

## Not decided

How each is to be fixed. The owner deferred these to Phase 71; no design was chosen.
