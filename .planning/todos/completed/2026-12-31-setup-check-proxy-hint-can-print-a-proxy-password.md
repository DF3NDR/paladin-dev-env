---
completed: 2026-12-31
created: 2026-12-31T00:00:00Z
title: "The setup-check proxy hint can print a proxy password"
area: docs
severity: info
files:
  - docs/src/appendix/cli-setup-check.md
owner: unassigned
found_by: quick task 261231-2ia (found while fixing WR-14; listed in 261231-2ia-SUMMARY.md)
---

## Problem

`docs/src/appendix/cli-setup-check.md:208` suggests `env | grep -i proxy`. A proxy URL can carry
credentials (`http://user:password@host:port`), so the command can put a password on the terminal and
into a pasted report.

## Evidence

Confirmed by reading. Low risk: it runs on the user's own machine and most proxy variables hold no
credentials.

## What to do

Either list names only (`env | cut -d= -f1 | grep -i proxy`), or keep the command, since the value is
what the reader needs to check, and add a clause telling them to remove any `user:password@` part
before sharing the output. Run `scripts/check-doc-env.sh` afterwards.

## Resolution

Resolved on 2026-12-31 in commit `be2455a1`. Neither option above was taken as written: the hint is now
a fenced command, `env | grep -i proxy | sed -E 's#//[^/]*@#//***@#'`, which still shows the proxy
address the reader needs but replaces any `user:password@` part with `***@`. Checked by piping
sample values through the `sed` (credentials masked, including a password that holds `@`; a URL
without credentials and a `NO_PROXY` list unchanged) and with `scripts/check-doc-env.sh`.
