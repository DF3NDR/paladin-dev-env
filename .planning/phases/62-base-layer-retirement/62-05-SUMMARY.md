---
phase: 62-base-layer-retirement
plan: 05
subsystem: docs / CHANGELOGs
tags: [docs, changelog, semver, base-layer, option-c]

requires:
  - phase: 62-base-layer-retirement
    provides: ADR-0067 (plan 62-01); Field/element retirement (62-02); identifier renames (62-03); content-surface removal (62-04)
provides:
  - "Docs pages and the convention file no longer name the retired field module path, the retired element module path or the old per-entity field-version method name (prerequisite of plan 62-07's guard)"
  - "stable-api.md and domain-model.md list no Field<T> row, describe CollectionType / Item as kept under Option C (ADR-0067), in-memory only, and describe ContentIngestionPort as fetch-only"
  - "[Unreleased] CHANGELOG entries in the root, paladin-core, paladin-ports, paladin-storage and paladin-content, each citing ADR-0067 and MIGRATION 12.2"
affects: [62-06, 62-07, 62-08]

tech-stack:
  added: []
  patterns:
    - "One plan owns stable-api.md so plans touching it never collide"
    - "CHANGELOG break entries end with 'Breaking; see MIGRATION 12.2 (REQ-ID)' and state the replacement or its absence"

key-files:
  created: []
  modified:
    - docs/src/api-reference/stable-api.md
    - docs/src/architecture/domain-model.md
    - docs/src/user-guides/content-processing.md
    - docs/src/appendix/design-and-architecture.md
    - .github/copilot-instructions.md
    - CHANGELOG.md
    - crates/paladin-core/CHANGELOG.md
    - crates/paladin-ports/CHANGELOG.md
    - crates/paladin-storage/CHANGELOG.md
    - crates/paladin-content/CHANGELOG.md

key-decisions:
  - "Field entry says 'no replacement type' and calls FieldName / FieldSpec a 'successor concept' on graph state, never a drop-in replacement (D-04, T-62-13)"
  - "CHANGELOG changes are additions inside [Unreleased] only; no released section touched (T-62-14)"

patterns-established:
  - "Docs pages carry no literal retired path, so the 62-07 guard can ban them without exemptions beyond CHANGELOGs, MIGRATION.md and the two upgrade guides"

requirements-completed: [ENTITY-07, ENTITY-08]

coverage:
  - id: D1
    description: "Docs pages and copilot-instructions.md free of the retired paths and method name; Field<T> rows deleted; kept items relabelled; port described as fetch-only"
    requirement: "ENTITY-07"
    verification:
      - kind: other
        ref: "grep -rn 'base::entity::field\\b\\|base::component::element\\|get_node_field_versions' docs .github README.md CLAUDE.md --include=*.md (excluding the two upgrade guides) prints nothing"
        status: pass
    human_judgment: false
  - id: D2
    description: "Five [Unreleased] CHANGELOG entries pointing at MIGRATION 12.2 and ADR-0067, stating replacement or its absence"
    requirement: "ENTITY-08"
    verification:
      - kind: other
        ref: "make check-changelogs; awk over each [Unreleased] block greps ADR-0067 and MIGRATION 12.2"
        status: pass
    human_judgment: false

duration: 25min
completed: 2026-12-07
status: complete
---

# Phase 62 Plan 05: Docs and CHANGELOGs for the base-layer retirement Summary

**The docs pages and five CHANGELOGs now describe the post-Phase-62 surface truthfully: no `Field<T>` rows, kept items labelled Option C and in-memory only, the ingestion port fetch-only, and every break recorded under `[Unreleased]` with a MIGRATION 12.2 pointer and an explicit "no replacement type" for `Field`.**

## Performance

- **Duration:** ~25 min (including the continuation after the tracer checkpoint)
- **Tasks:** 2 of 2
- **Files modified:** 10 (no `.rs` changes)

## Accomplishments

- Task 1 (tracer, approved by the user): deleted the `Field<T>` rows from `stable-api.md` and `domain-model.md`, relabelled `CollectionType` / `Item` as "kept under Option C (ADR-0067), in-memory only", described `ContentIngestionPort` as fetch-only, fixed the Entities bullet and the fetcher paragraph, and removed the `field.rs` tree-sketch line from `.github/copilot-instructions.md`.
- Task 2: added `[Unreleased]` entries. `paladin-core` gets `### Changed` (the `FieldVersionService` signature, the `node_id` to `entity_id` and `get_node_field_versions` to `get_entity_field_versions` renames, the JSON read-alias behaviour, the Option C relabel) and `### Removed` (`Field<T>` and the element module, no replacement type, `FieldName` / `FieldSpec` a successor concept). `paladin-ports` removes `ContentListRepository` and `ContentIngestionPort::ingest_content`. `paladin-storage` removes the two `ContentListRepository` impls and states no schema change. `paladin-content` removes `FileContentFetcher::ingest_content`. The root gets one `### Changed` entry and one `### Removed` subsection (before `### Fixed`) with one entry per crate.

## Task Commits

1. **Task 1 (tracer): docs pages** - `fcc7201` (docs)
2. **Task 2: CHANGELOG entries** - `ba425cb` (docs)

## Verification

- `make check-changelogs`: pass (11 publishable crates).
- Task 1 negative grep over `docs`, `.github`, `README.md`, `CLAUDE.md` (excluding the two upgrade guides): prints nothing; `Field<T>` absent from `stable-api.md` and `domain-model.md`; `fetch-only` present in `stable-api.md`.
- Per-file `[Unreleased]` awk check: `ADR-0067` and `MIGRATION 12.2` present in all five files; root has exactly one `### Removed`; `paladin-core` block contains `no replacement type`, `successor concept`, `entity_id`, `get_entity_field_versions`.
- Diff of Task 2 is additions only (54 lines added, 0 deleted), all inside `[Unreleased]` blocks.
- `cargo test --test entity_rename_guard`: 8 passed.

## Deviations from Plan

None - plan executed exactly as written.

## Out-of-scope observation

`docs/src/contributing/testing-guide.md:406` carries a generic `app.ingest_content(content)` example. It is a generic testing illustration, not a reference to `ContentIngestionPort::ingest_content` or the retired surface, and is outside this plan's file list, so it was left untouched. Not logged as a defect.

## Known Stubs

None.

## Threat Flags

None. Docs and CHANGELOG text only.

## Issues Encountered

None.

## Self-Check: PASSED

- FOUND: commits `fcc7201` and `ba425cb`
- FOUND: all ten modified files, no `.rs` file in either commit
