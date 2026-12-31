---
completed: 2026-12-31
created: 2026-12-30T00:00:00Z
title: "A troubleshooting step prints API key values to the terminal"
area: docs
severity: warning
files:
  - docs/src/operations/troubleshooting.md
owner: unassigned
found_by: phase 70 code review, finding WR-14 (70-REVIEW.md, re-run 2026-12-30)
settle_before: phase 71 (maintainer ruling on 70-UAT.md test 9, 2026-12-30)
---

## Problem

`docs/src/operations/troubleshooting.md:405` runs `kubectl exec deployment/paladin -- env | grep -i key`,
which shows the secret values; they end up in scrollback or a pasted bug report. It also lacks
`-n paladin`.

## Evidence

Confirmed by reading against `k8s/deployment.yaml`, whose env holds `OPENAI_API_KEY`,
`APP_MINIO_SECRET_KEY` and others. Not run on a cluster. Predates phase 70.

## What to do

The fix proposed in `70-REVIEW.md` (WR-14): print names only,
`kubectl -n paladin exec deployment/paladin -- sh -c 'env | cut -d= -f1 | grep -i key'`. Run
`tests/scripts/doc-secret-commands_test.sh` afterwards.

## Resolution

Resolved by quick task 261231-2ia on 2026-12-31, in commit `45014120`. The "Missing Environment
Variables" diagnosis step now prints variable names only, in namespace `paladin`. Checked by running
the page's own command through a stub `kubectl` with fake keys (names printed, no value,
`-n paladin` passed), plus `tests/scripts/doc-secret-commands_test.sh` and
`scripts/check-doc-env.sh`. Not run on a cluster.
