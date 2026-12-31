---
completed: 2026-12-31
created: 2026-12-31T00:00:00Z
title: "The production backup command writes Secrets to a plain local file"
area: docs
severity: warning
files:
  - docs/src/deployment/production.md
owner: unassigned
found_by: quick task 261231-2ia (found while fixing WR-14; listed in 261231-2ia-SUMMARY.md)
---

## Problem

`docs/src/deployment/production.md:587` gives
`kubectl get all,cm,secrets -n paladin -o yaml > backup-$(date +%Y%m%d).yaml` as the "Configuration
backups" step. The file holds every Secret in the namespace, base64-encoded only, and the page says
nothing about where the file may be kept or who may read it.

## Evidence

Confirmed by reading; not run on a cluster. A backup may legitimately need the secrets, so this is
different in kind from the debug bundle: the defect is the missing warning and the unprotected file, not
the fact that secrets are read.

## What to do

Maintainer decision first: either split the step (back up `all,cm` to a plain file, and secrets
separately to an encrypted or access-controlled destination), or keep one command and say plainly that
the file holds the keys and must be stored encrypted and never committed. Then change the page to
match. Run `scripts/check-doc-env.sh` afterwards.

## Resolution

Resolved on 2026-12-31 in commit `7b5c4ce8`. Maintainer decision (2026-12-31): split the step. Step 3
now backs up `all,cm` to the plain file; a new step 4 pipes `kubectl get secrets` through
`gpg --symmetric --cipher-algo AES256`, so the values are encrypted before they reach the disk. A
paragraph says why, where to keep the file, and to back up in the external secrets manager instead
when one is used. Checked by encrypting and decrypting sample input with the same `gpg` flags (the
value is not readable in the output file), plus `scripts/check-doc-env.sh` and
`tests/scripts/doc-secret-commands_test.sh`. Not run on a cluster.
