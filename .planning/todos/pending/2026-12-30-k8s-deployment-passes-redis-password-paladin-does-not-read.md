---
created: 2026-12-30T00:00:00Z
title: "k8s/deployment.yaml passes REDIS_PASSWORD, which Paladin does not read, and sets no service hosts"
area: deployment
severity: warning
files:
  - k8s/deployment.yaml
  - k8s/configmap.yaml
  - src/config/queue.rs
owner: unassigned
found_by: phase 70 code review, finding WR-05 (70-REVIEW.md)
settle_before: phase 71 (maintainer ruling in 70-UAT.md test 8, 2026-12-30)
---

## Problem

`k8s/deployment.yaml:114-119` passes `REDIS_PASSWORD`. The queue reads `APP_REDIS_PASSWORD`
(`src/config/queue.rs:64`), so an authenticated Redis would be contacted with no password.

The manifest also sets neither `APP_REDIS_HOST` nor `APP_MINIO_ENDPOINT`, and the ConfigMap's `redis:` and
`minio:` sections are not `Settings` fields (`queue` and `file_storage` are), so both addresses would default
to localhost.

## Evidence

Confirmed by reading; not deployed. The effect is latent today because the container command is a `sleep`
placeholder. The environment-variable gate does not catch it because `docker-compose.yml` expands
`${REDIS_PASSWORD}`. This is the defect plan 70-12 fixed for the two object-store names.

## What to do

The fix proposed in `70-REVIEW.md` (WR-05): pass `APP_REDIS_PASSWORD` from the secret, set `APP_REDIS_HOST`
and `APP_MINIO_ENDPOINT`, and move the ConfigMap sections to the `queue` and `file_storage` names. Check it
against todo `2026-12-24-server-image-and-worker-manifest-cannot-boot-as-shipped`, which covers the worker
manifest.
