---
completed: 2026-12-31
created: 2026-12-31T00:00:00Z
title: "The debug-bundle script saves Secrets into a tarball meant to be shared"
area: docs
severity: warning
files:
  - docs/src/operations/troubleshooting.md
owner: unassigned
found_by: quick task 261231-2ia (found while fixing WR-14; listed in 261231-2ia-SUMMARY.md)
---

## Problem

The `debug-bundle.sh` script at `docs/src/operations/troubleshooting.md:566-590` runs
`kubectl get all,cm,secrets -n $NAMESPACE -o yaml > resources.yaml` (line 579) and tars the result. The
section that follows is "Open an Issue", so the bundle is meant to be attached to a report. A Secret's
`data` is base64-encoded, not encrypted, so the tarball carries every key in the namespace.

## Evidence

Confirmed by reading against `k8s/deployment.yaml`, which reads `OPENAI_API_KEY`, `DEEPSEEK_API_KEY`,
`ANTHROPIC_API_KEY`, `REDIS_PASSWORD`, `APP_MINIO_ACCESS_KEY` and `APP_MINIO_SECRET_KEY` from
`paladin-secrets`. Not run on a cluster. Same class as WR-14 (todo
`2026-12-30-troubleshooting-step-prints-api-key-values`, completed), and more serious: the output is
written to a file made for sharing. Not judged by `tests/scripts/doc-secret-commands_test.sh`, which
only checks commands that write the secret.

## What to do

Drop `secrets` from the `get` (`kubectl get all,cm -n $NAMESPACE -o yaml`). If the bundle should show
which keys exist, add names only, for example `kubectl describe secret -n $NAMESPACE`, which prints key
names and byte counts but no values. Add a line telling the reader to look through the bundle before
attaching it; pod logs can hold sensitive text too. Run `tests/scripts/doc-secret-commands_test.sh` and
`scripts/check-doc-env.sh` afterwards. Settle together with the `production.md` backup-command todo of
the same date, which has the same `get`.

## Resolution

Resolved on 2026-12-31 in commit `565c14ad`. The debug-bundle script now saves `all,cm` without
`secrets`, adds a names-only `kubectl describe secrets` listing, and the page tells the reader to read
the bundle before attaching it. Checked by running the page's script with stub `kubectl` and `curl`
(no `secrets` in the `get`), plus `tests/scripts/doc-secret-commands_test.sh` and
`scripts/check-doc-env.sh`. Not run on a cluster. The `production.md` backup command with the same
`get` is still open under its own todo.
