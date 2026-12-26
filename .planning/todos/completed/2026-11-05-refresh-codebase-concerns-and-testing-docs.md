---
completed: 2026-12-26
created: 2026-11-05T00:00:00Z
title: "Refreshing .planning/codebase/CONCERNS.md and TESTING.md (dated 2026-07-30, stale on the commander tests)"
area: planning-docs
severity: minor
files:
  - .planning/codebase/CONCERNS.md
owner: repo maintainer
recheck_by: 2026-11-09
dispositioned_by: Phase 58 plan 58-06 (R-24)
resolves_phase: 70
---

## Problem

Refreshing .planning/codebase/CONCERNS.md and TESTING.md (dated 2026-07-30, stale on the commander tests).

Carried into the v0.11.1 pre-tag audit register as R-24; it is not fixed in v0.11.1 (the milestone is a no-new-features patch).

## What is already true

Re-proof recorded by plan 58-05 on head 9eba21d9b: read .planning/codebase/CONCERNS.md and TESTING.md on 9eba21d9b: both still carry 'Analysis Date: 2026-07-30'

## What to do

run /gsd-map-codebase at the next milestone open.

Re-check by 2026-11-09 (the maintainer's `DATE`, plan 58-05, `58-CI-EVIDENCE.md` `## Maintainer decisions (58-05)`); owner repo maintainer.

## Source

- Finding: 55 deferred-items.md Deferred by CONTEXT
- Register row: R-24 in `.planning/phases/58-crate-release/58-AUDIT-DISPOSITIONS.md`

## Resolution

Closed by Phase 70 plan 70-09 (DOCS-14, D-19). `gsd-codebase-mapper` re-mapped
`.planning/codebase/CONCERNS.md` and `.planning/codebase/TESTING.md` from the tree at `948302af`; both
carry `Analysis Date: 2026-12-26` and that commit as `last_mapped_commit`. The commander tests are
described as they are: no `#[ignore]` attribute, and their failure cases are covered in
`tests/integration/commander_error_paths_test.rs`. The disposition of each old concern is in
`70-09-SUMMARY.md`. The other five maps under `.planning/codebase/` are unchanged.
