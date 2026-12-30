---
created: 2026-12-30T00:00:00Z
title: "The Sentinel page's agent run commands and flags are rejected by the CLI"
area: docs
severity: warning
files:
  - docs/src/appendix/sentinel.md
owner: unassigned
found_by: phase 70 code review, finding WR-11 (70-REVIEW.md, re-run 2026-12-30)
settle_before: phase 71 (maintainer ruling on 70-UAT.md test 9, 2026-12-30)
---

## Problem

`sentinel.md` (429-475) shows `agent run` with a positional agent name and `--task`, which exist in no
build. It also says to pass files with `--image` and `--document` without naming the Cargo features:
`--image` exists only with `vision`, and `--document` returns an error without `content-processing`.

## Evidence

The reviewer ran the built `paladin-cli`: `unexpected argument '--image' found` and
`unexpected argument 'vision_analyzer' found`. The positional form predates phase 70 and is in
`deferred-items.md` under 70-15. Related, from reading the code: `agent run` checks the agent file's
`images:` and `documents:` but never sends them.

## What to do

The fix proposed in `70-REVIEW.md` (WR-11): state the build once
(`--features cli,vision,content-processing`) and use the real form,
`paladin-cli agent run -c <file> -i <prompt> --image <path>`.
