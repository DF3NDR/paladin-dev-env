---
phase: 62-base-layer-retirement
plan: 01
subsystem: decisions
tags: [adr, base-layer, entity-06, option-c, x-03-supersession]

requires:
  - phase: 55-correctness-fixes-test-hygiene-lint-bar
    provides: 55-BASE-LAYER-REVIEW.md (Options A, B and C; keep-and-fence record)
provides:
  - ADR-0067 (Accepted) recording Option C and the ENTITY-06 confirmation
  - PROMOTION.md index row 0067 and next-free advance to 0068
  - ADR-0060 (g) pointer and PROJECT.md Key Decisions row for ADR-0067
affects: [62-02, 62-03, 62-04, 62-05, 62-06, 62-07, 62-08, 63]

tech-stack:
  added: []
  patterns:
    - "Decision record committed Rust-free before any removal commit (D-05 ordering)"

key-files:
  created:
    - .planning/decisions/0067-base-layer-retirement.md
  modified:
    - .planning/decisions/PROMOTION.md
    - .planning/decisions/0060-base-entity-rename.md
    - .planning/PROJECT.md

key-decisions:
  - "Option C chosen at scoping (Phase 59 D-03, D-00a): Field and element retired, CollectionType/Item and both versioning services kept"
  - "FieldName/FieldSpec on Battlefield are a successor concept, not a drop-in replacement for Field<T> (D-04)"
  - "X-03 superseded for Phase 62 only; no shim, serde read-alias on FieldVersion.entity_id is the single carve-out (D-00b, D-03, D-07)"
  - "content_lists DDL, get_stats zero, RepositoryStats.total_content_lists and RepositoryError::ContentListError left untouched in Phase 62"

patterns-established:
  - "ADR commit SHA recorded in SUMMARY for a later git merge-base --is-ancestor check"

requirements-completed: [ENTITY-06]

coverage:
  - id: D1
    description: "ADR-0067 exists, Accepted, names FieldName/FieldSpec as successor concept (not drop-in), records Option C, X-03 supersession, renames, content-crate scope, guard scope, register shape and ordering"
    requirement: ENTITY-06
    verification:
      - kind: other
        ref: "plan 62-01 Task 1 <verify> command and acceptance greps (headings, tokens, D-ids, register-reading sentence)"
        status: pass
    human_judgment: false
  - id: D2
    description: "PROMOTION.md has one 0067 row, next-free reads 0068, dated note present; ADR-0060 (g) pointer and PROJECT.md Key Decisions row added"
    requirement: ENTITY-06
    verification:
      - kind: other
        ref: "plan 62-01 Task 2 <verify> command; awk range check of ADR-0060 (g)/(h); git show --name-only on the ADR commit for *.rs"
        status: pass
    human_judgment: false

duration: not measured (checkpointed session)
completed: 2026-12-07
status: complete
---

# Phase 62 Plan 01: ADR-0067 Base-Layer Retirement Summary

**ADR-0067 records Option C for the unfinished base layer, names Battlefield's FieldName/FieldSpec as the successor concept (not a drop-in) for Field and element, and supersedes X-03 for Phase 62's listed removals only, committed before any Rust is touched.**

## Performance

- **Duration:** not measured; the run was split by the tracer checkpoint
- **Completed:** 2026-12-07
- **Tasks:** 2 (1 tracer, 1 auto)
- **Files modified:** 4 (1 created, 3 modified)

## ADR commit

`1223088c98361a18cd3e208bb2dfcc700009e8b0`

This is the commit that added `.planning/decisions/0067-base-layer-retirement.md`. It touches no `.rs` path (verified with `git show --name-only --format= <sha> -- '*.rs'`, which prints nothing). Plan 62-08 uses it for the `git merge-base --is-ancestor` check against the first removal commit (D-05, T-62-01).

## Accomplishments

- ADR-0067 written and Accepted, with decision subsections (a) to (i): X-03 supersession for Phase 62 only, the ENTITY-06 confirmation, `Field<T>` and `element` removal, the kept items with the review closed, the `node_id` to `entity_id` rename with the one-way serde read-alias, the content-crate trims, the guard scope, the register reading and the ordering rule.
- The ROADMAP success criterion 2 / ENTITY-07 reading is stated on one line: every removal has a 12.2 row; every Y row has a mirrored allowlist entry; an N row has none.
- PROMOTION.md indexes 0067, the next-free line advances to 0068, and a dated note records the advance.
- ADR-0060 (g) gets a one-line pointer closing its bounded exception, and PROJECT.md gets the Key Decisions row.
- Tracer verified: the `<verify>` command and every acceptance grep for Task 1 pass.

## Task Commits

1. **Task 1 (tracer): ADR-0067 record, PROMOTION.md row, next-free to 0068** - `1223088c98361a18cd3e208bb2dfcc700009e8b0` (docs)
2. **Task 2: ADR-0060 (g) pointer and PROJECT.md Key Decisions row** - `099e403` (docs)

**Plan metadata:** recorded in the final `docs(62-01): complete ADR-0067 plan` commit.

## Files Created/Modified

- `.planning/decisions/0067-base-layer-retirement.md` - the ADR (new)
- `.planning/decisions/PROMOTION.md` - 0067 index row, next-free 0068, dated note
- `.planning/decisions/0060-base-entity-rename.md` - one pointer line at the end of (g), 2 inserted lines, 0 deleted
- `.planning/PROJECT.md` - one Key Decisions row

## Decisions Made

- Followed the plan as specified. The decisions recorded are the owner's from the 2026-12-07 discussion (D-00a to D-12); none were re-asked.
- Assumption delta: no-change. The detector fired on "chosen" in "Option C ... was chosen by the owner at scoping", which records an owner decision, not a derived value becoming configurable. `node_id` to `entity_id` is a vocabulary rename of one parent id, not a second variant of any identity, and the old JSON key survives only as a serde read-alias (D-07). Plan 62-03's persisted-key compat tests already pin both spellings.
- Flagged assumption (edge probe, ENTITY-06, category unclassified, status unresolved): the probe could not classify an edge for this documentation-only requirement. No behavioural edge is asserted beyond the file, index and ordering checks. Surfaced, not dropped.
- RESEARCH Open Question 1 resolved as out of scope: the `content_lists` / `content_list_items` DDL, `get_stats`' zero, `RepositoryStats.total_content_lists` and `RepositoryError::ContentListError` stay untouched in Phase 62. ADR-0067 says so in its Consequences; plan 62-06 repeats it in MIGRATION.md 12.4.

## Deviations from Plan

Procedural only; no code deviation.

- Task 2's commit (`099e403`) was made by the orchestrator at the tracer checkpoint, because a Stop hook required committing. Its content matches the plan, its message is Rust-free, and the acceptance criteria for Task 2 were re-verified against the tree in this continuation without change.
- Task 1 and Task 2 were committed separately, which the plan allows ("unless Task 1 was already committed, in which case commit Task 2 on its own").

**Total deviations:** 0 auto-fixed. **Impact on plan:** none.

## Issues Encountered

None.

## Known Stubs

None.

## Threat Flags

None. Documentation-only plan; no new network, auth, file-access or schema surface.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- The ADR commit is on record and Rust-free, so removal plans 62-02 and 62-04 can proceed; each must descend from `1223088c98361a18cd3e208bb2dfcc700009e8b0`.
- No blockers.

## Self-Check: PASSED

- ADR-0067 file, ADR commit `1223088` and Task 2 commit `099e403` all exist.
- ADR commit contains no `.rs` path.
- PROMOTION.md: one `| 0067 ` row, one `**Next free ADR number: 0068**`, one dated note.
- ADR-0060 pointer sits inside (g); PROJECT.md has one 0067 row.

---
*Phase: 62-base-layer-retirement*
*Completed: 2026-12-07*
