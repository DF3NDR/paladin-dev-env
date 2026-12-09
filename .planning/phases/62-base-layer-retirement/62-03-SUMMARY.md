---
phase: 62-base-layer-retirement
plan: 03
subsystem: paladin-core base layer
tags: [rust, serde, semver, base-layer, versioning, read-alias]

requires:
  - phase: 62-base-layer-retirement
    provides: "plain-parameter FieldVersionService::create_field_version (plan 62-02)"
provides:
  - "FieldVersion.entity_id with #[serde(alias = \"node_id\")] read-alias, proven against a fixture captured from the unrenamed tree"
  - "FieldVersionHistory.entity_id and FieldVersionComparison.entity_id"
  - "get_entity_field_versions on FieldVersionRepository and FieldVersionService (ordering documented as unspecified)"
affects: [62-05, 62-06, 62-07, 62-08]

tech-stack:
  added: []
  patterns:
    - "Fixture-first serde migration: capture bytes from the unrenamed tree in a fixture-only commit, then rename with a read-alias"

key-files:
  created:
    - crates/paladin-core/tests/fixtures/pre_rename/field_version.json
  modified:
    - crates/paladin-core/tests/entity_serde_compat.rs
    - crates/paladin-core/src/base/service/field_version_service.rs

key-decisions:
  - "FieldVersion persisted key moves node_id -> entity_id; old key kept readable via serde alias (D-07, one-way)"
  - "A document carrying both keys is rejected with 'duplicate field', never merged; a document with neither is rejected with 'missing field'"
  - "Graph-sense node_id outside crates/paladin-core/src/base/ untouched (D-00e)"

requirements-completed: [ENTITY-08]

duration: ~35min
completed: 2026-12-07
status: complete
---

# Phase 62 Plan 03: Entity-sense Identifier Rename Summary

**`FieldVersion.node_id` becomes `entity_id` with a serde read-alias proven against a fixture captured from the unrenamed v0.11 tree; `FieldVersionHistory`, `FieldVersionComparison` and the per-entity lookup (`get_entity_field_versions`) follow, leaving no entity-sense `node_id` identifier in code under `crates/paladin-core/src/base/`.**

## Commit SHAs (D-07 ancestry)

- Fixture commit: `0cdfb3a` (`test(62-03): capture the v0.11 FieldVersion JSON fixture from the unrenamed tree`). Touches only `crates/paladin-core/tests/fixtures/pre_rename/field_version.json`.
- Rename commit: `526db90` (`refactor(62-03): rename FieldVersion.node_id to entity_id with a node_id read-alias`).
- `git merge-base --is-ancestor 0cdfb3a 526db90` exits 0. The fixture contains `"node_id"` and no `"entity_id"`. The throwaway capture test was never committed.

## Accomplishments

- Task 1 (tracer): captured the fixture from the real derive on the unrenamed tree, renamed `FieldVersion.node_id` to `entity_id` with `#[serde(alias = "node_id")]`, and added four compat tests in `entity_serde_compat.rs`: `pre_rename_field_version_json_still_loads`, `field_version_carrying_both_entity_keys_is_rejected`, `field_version_without_an_entity_key_is_rejected`, `new_field_version_writes_only_entity_id`. The user approved the tracer checkpoint.
- Task 2 (`58562ac`, `refactor(62-03): rename the entity-sense field-version identifiers`): renamed `FieldVersionHistory.node_id` and `FieldVersionComparison.node_id` to `entity_id`; renamed the per-entity lookup to `get_entity_field_versions` on the repository trait, the service and the in-memory implementation, with rustdoc stating the order of returned versions is unspecified; reworded the related comments. Added inline tests `field_version_rejects_both_key_spellings`, `get_entity_field_versions_returns_only_that_entitys_versions` and `history_and_comparison_report_the_parent_entity_id`. Tests were written first and failed to compile (red) before the rename (green).

## Task Commits

1. Task 1a (fixture): `0cdfb3a`
2. Task 1b (rename + alias + compat tests): `526db90`
3. Task 2: `58562ac`

## Verification

- `cargo test -p paladin-ai-core --lib base::service::field_version_service`: 9 passed
- `cargo test -p paladin-ai-core --test entity_serde_compat`: 15 passed
- `cargo check --workspace --all-features --all-targets`: green
- `cargo clippy -p paladin-ai-core --all-targets --all-features -- -D warnings`: clean
- `cargo fmt --check`: clean
- Old per-entity method name: `git grep` over the scanned tree (outside CHANGELOGs, MIGRATION.md, allowlist, `.planning`, the two upgrade guides, `tests/entity_rename_guard.rs`) prints nothing
- Range precondition (`git log --no-merges "$PHASE_BASE"..HEAD` filtered for non-`62-NN` commits): empty
- D-00e: `git diff --stat "$PHASE_BASE"..HEAD -- crates/paladin-battalion crates/paladin-core/src/platform`: empty (`PHASE_BASE` = `b5fdc9316b4e6aae4f90578e82ba2dac3fa1461f`)
- Remaining `node_id` text in `field_version_service.rs`: the serde alias string, its doc comment, and test string literals (allowed, D-09)

## Deviations from Plan

None - plan executed as written. One addition beyond the two named inline tests: `history_and_comparison_report_the_parent_entity_id`, which covers the third `<behavior>` bullet of Task 2.

## Deferred / Out of Scope (for later plans)

- `.project/current-exports.txt` refresh, CHANGELOG entry and MIGRATION rows for the renamed public items are registered by plan 62-06 (D-00c), not here.
- Docs listing the old identifiers are updated by plan 62-05; the guard test bans them in plan 62-07.
- `tests/entity_rename_guard.rs` still holds the old method name in a retained-item fixture string; plan 62-07 rewrites it.

## Known Stubs

None.

## Threat Flags

None. No new network, auth or file surface. T-62-07 (both-keys document) is mitigated and pinned by two tests; T-62-08 (fabricated fixture) is mitigated by the fixture-only commit that precedes the rename.

## Self-Check: PASSED

- `crates/paladin-core/tests/fixtures/pre_rename/field_version.json` present; `capture_field_version_fixture.rs` absent from the tree.
- Commits `0cdfb3a`, `526db90` and `58562ac` present in `git log`.
