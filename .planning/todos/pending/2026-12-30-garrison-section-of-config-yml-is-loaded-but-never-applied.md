---
created: 2026-12-30T00:00:00Z
title: "The garrison section of config.yml is loaded but never applied, and pages offer it as a memory fix"
area: docs
severity: warning
files:
  - docs/src/operations/troubleshooting.md
  - docs/src/deployment/docker.md
  - docs/src/getting-started/configuration.md
  - docs/src/user-guides/garrison-memory.md
  - src/config/settings.rs
owner: unassigned
found_by: phase 70 code review, finding WR-10 (70-REVIEW.md, re-run 2026-12-30)
settle_before: phase 71 (maintainer ruling on 70-UAT.md test 9, 2026-12-30)
---

## Problem

Nothing outside `settings.rs` calls `get_garrison_config` or reads `Settings::garrison`, and
`APP_GARRISON_*` has no effect in the binary either. The troubleshooting and Docker pages still tell an
operator with an out-of-memory pod to lower `max_entries` and `max_tokens`. The gap closure made these
blocks load, which makes the advice look verified.

## Evidence

Confirmed by the reviewer by searching `src` and `crates`; not shown by a run. Also recorded in
`deferred-items.md` under 70-17. The verifier notes that a library function does read the variables.

## What to do

Decide between wiring the section into the application and documenting it as not yet applied. The fix
proposed in `70-REVIEW.md` (WR-10) is the second: say so on each page and remove the two "reduce the
Garrison limits" remedies. The "GarrisonConfig" table in `garrison-memory.md` also gives wrong defaults
for `eviction_strategy` and `max_tokens` (`deferred-items.md`).
