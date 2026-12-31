---
created: 2026-12-31T00:00:00Z
title: "The Config issues step on the Kubernetes page prints the whole secret"
area: docs
severity: warning
files:
  - docs/src/deployment/kubernetes.md
owner: unassigned
found_by: quick task 261231-2ia (found while fixing WR-14; listed in 261231-2ia-SUMMARY.md)
---

## Problem

`docs/src/deployment/kubernetes.md:976` runs `kubectl get secret paladin-secrets -o yaml -n paladin`
under "Config issues". It prints every value base64-encoded, which ends up in scrollback or a pasted
bug report. The step is there to check that the secret exists and has the expected keys, which does not
need the values.

## Evidence

Confirmed by reading; not run on a cluster. Same class as WR-14.

## What to do

Replace it with a names-only command: `kubectl describe secret paladin-secrets -n paladin` (key names
and byte counts, no values). Check the result against the Phase 70 deferred item that says this page
and `production.md` use lower-case key names for `paladin-secrets`. Run
`tests/scripts/doc-secret-commands_test.sh` and `scripts/check-doc-env.sh` afterwards.
