---
completed: 2026-12-24
created: 2026-11-05T00:00:00Z
title: "Stale CodeQL line anchors in CODEQL-DISMISSALS.md rows 40 and 49 (D-52-03-03)"
area: security-docs
severity: info
files:
  - CODEQL-DISMISSALS.md:154
owner: v0.12.0 Phase 1
recheck_by: 2026-11-09
dispositioned_by: Phase 58 plan 58-06 (R-12)
resolves_phase: 70
---

## Problem

Stale CodeQL line anchors in CODEQL-DISMISSALS.md rows 40 and 49 (D-52-03-03).

Carried into the v0.11.1 pre-tag audit register as R-12; it is not fixed in v0.11.1 (the milestone is a no-new-features patch).

## What is already true

Re-proof recorded by plan 58-05 on head 9eba21d9b: read CODEQL-DISMISSALS.md:154 and :258 on 9eba21d9b: the anchors still read rag_retrieval_service.rs:106 and paladin-server.rs:387; the statements now sit at rag_retrieval_service.rs:360 and paladin-server.rs:522

## What to do

refresh the two anchors when the files are next touched (D-14 froze the rows in Phase 52).

Re-check by 2026-11-09 (the maintainer's `DATE`, plan 58-05, `58-CI-EVIDENCE.md` `## Maintainer decisions (58-05)`); owner v0.12.0 Phase 1.

## Source

- Finding: 52 deferred-items.md D-52-03-03; STATE Blockers/Concerns (Phase 52 close)
- Register row: R-12 in `.planning/phases/58-crate-release/58-AUDIT-DISPOSITIONS.md`

## Resolution

Resolved by Phase 70 plan 70-01 on 2026-12-24 (DOCS-14, D-20, D-21). The drift was wider than this todo recorded: 19 of the 45 rows (alerts 40, 43, 44, 49, 65 to 69, 79 to 81 and 94 to 100) named a line that no longer held the dismissed statement, and all 19 were repointed. Every row now carries an `anchor` copied from its statement (D-21), and `scripts/check-codeql-dismissals.sh` fails CI when line N of a row's `path` does not contain it (`CLAUSE_ANCHOR`, D-20). Row 49 now points at `src/bin/paladin-server.rs:581` and row 40 at `rag_retrieval_service.rs:360`.

