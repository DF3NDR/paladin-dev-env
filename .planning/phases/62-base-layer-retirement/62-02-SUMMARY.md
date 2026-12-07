---
phase: 62-base-layer-retirement
plan: 02
subsystem: paladin-core base layer
tags: [rust, semver, base-layer, versioning, option-c]

requires:
  - phase: 62-base-layer-retirement
    provides: ADR-0067 (Option C decision, plan 62-01)
provides:
  - "`Field<T>` and the comment-only `element` module removed from paladin-ai-core with no shim"
  - "`FieldVersionService::create_field_version` on plain parameters, restore path reworked and tested"
  - "Base-layer docs relabelled to 'kept under Option C (Phase 62, ADR-0067)'"
affects: [62-03, 62-05, 62-06, 62-07, 62-08]

tech-stack:
  added: []
  patterns:
    - "Plain-parameter service methods in place of single-use value objects"

key-files:
  created: []
  modified:
    - crates/paladin-core/src/base/entity/mod.rs
    - crates/paladin-core/src/base/service/field_version_service.rs
    - crates/paladin-core/src/base/component/mod.rs
    - crates/paladin-core/src/base/mod.rs
    - crates/paladin-core/src/base/entity/collection.rs
    - crates/paladin-core/src/base/service/collection_versioning_service.rs
    - crates/paladin-core/src/lib.rs
  deleted:
    - crates/paladin-core/src/base/entity/field.rs
    - crates/paladin-core/src/base/component/element.rs

key-decisions:
  - "create_field_version parameter order: field_id, entity_id, value, change_type, created_by, change_summary (D-01)"
  - "base::component::mod.rs keeps action and event; only element removed"

requirements-completed: [ENTITY-07]

duration: ~40min
completed: 2026-12-07
status: complete
---

# Phase 62 Plan 02: Retire Field and element Summary

**`Field<T>` and the `element` module are deleted from paladin-ai-core with no shim, `FieldVersionService` now takes plain `(field_id, entity_id, value, ...)` parameters with a tested restore path, and the kept base items are documented as kept under Option C (ADR-0067), in-memory only.**

## First removal commit

`2ed6e0c765bba61096ec4fe0fc07f9cb13fb08d0` (Task 1, `refactor(62-02): retire Field and take plain parameters in FieldVersionService`). Plan 62-08 uses the earliest such SHA of plans 62-02 and 62-04 for the D-05 ancestry check.

## Accomplishments

- Task 1 (tracer): deleted `base/entity/field.rs`, dropped its `pub mod`, changed `create_field_version` to plain parameters, reworked `restore_field_version` to call it directly with the stored version's value and parent id, added a compiled doctest and the restore tests (restored copy with `ChangeType::Restored` and `Restored from version N`; missing version gives `VersionNotFound`). Phase 55 fence tests unchanged.
- Task 2: deleted `base/component/element.rs` and its `pub mod`; rewrote `base/mod.rs` docs with a `# Kept under Option C` section (in-memory only, no persistence adapter, finishing it would be a feature milestone, `Battlefield`'s `FieldName` / `FieldSpec` named as a successor concept, not a drop-in); relabelled rustdoc on `Item`, `CollectionType`, `CollectionVersionService` and `FieldVersionService`; updated the `base` summary in `lib.rs`.

## Task Commits

1. Task 1 (tracer): `2ed6e0c765bba61096ec4fe0fc07f9cb13fb08d0`
2. Task 2: `5604795` (`refactor(62-02): retire the element module and relabel the kept base items`)

## Verification

- `cargo check --workspace --all-features --all-targets`: green
- `cargo fmt --check`: clean
- `cargo clippy -p paladin-ai-core --all-targets --all-features -- -D warnings`: clean
- `RUSTDOCFLAGS='-D warnings' cargo doc -p paladin-ai-core --no-deps --all-features`: clean
- `cargo test -p paladin-ai-core --lib base::`: 59 passed
- `cargo test --test entity_rename_guard`: 8 passed
- No `#[deprecated]`, alias or re-export for the removed items; no "pending review" text left under `crates/paladin-core/src`

## Deviations from Plan

None - plan executed as written.

One note: a code comment in `collection_versioning_service.rs` (around line 428) still cites `55-BASE-LAYER-REVIEW.md` as the historical origin of the count-only decision. It is a provenance reference, not a "retained pending review" statement, so it was left alone.

## Deferred / Out of Scope (for later plans)

- `make api-surface` baseline (`.project/current-exports.txt`), CHANGELOG entry and CI `semver` job are intentionally not refreshed here; the public-surface break is registered by plan 62-06 (D-00c).
- `docs/src/api-reference/stable-api.md` and `docs/src/architecture/domain-model.md` still list `Field<T>` (plan 62-05).
- `FieldVersion.node_id` still carries its old name (plan 62-03).
- `tests/entity_rename_guard.rs` is not yet extended to ban the removed paths (plan 62-07).

## Known Stubs

None.

## Threat Flags

None. No new network, auth or file surface introduced.

## Self-Check: PASSED

- `field.rs` and `element.rs` absent; commits `2ed6e0c` and `5604795` present in `git log`.
