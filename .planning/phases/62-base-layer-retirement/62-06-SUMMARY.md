---
phase: 62-base-layer-retirement
plan: 06
subsystem: semver register / migration guide
tags: [semver, cargo-semver-checks, migration, allowlist, base-layer, option-c]
status: complete

requires:
  - phase: 62-base-layer-retirement
    provides: ADR-0067 (62-01); Field/element retirement (62-02); identifier renames (62-03); content-surface removal (62-04); docs and CHANGELOGs (62-05)
provides:
  - "62-SEMVER-MEASUREMENT.md: per-crate cargo-semver-checks 0.50.0 results on the final tree (lint ids, items, check lines), the register mapping, and the post-register diagnostic"
  - "MIGRATION.md 12.2: 12 Phase 62 rows (9 Y, 3 N), 12.1 M-B-59, 12.4 bullets, 12.8 steps 6 to 8"
  - ".cargo/semver-checks-allowlist.toml: 15 ENTITY-07 / ENTITY-08 entries mirroring the 9 Y rows; Phase 61 entries unchanged"
  - "Crate-wide allows: 8 lints on paladin-ai-core (new table), trait_method_missing and trait_missing added to the paladin-ports table"
  - "Semver diagnostic green (exit 0, at least 215 checks) for paladin-ai-core, paladin-ports, paladin-storage, paladin-content and the root paladin-ai"
affects: [62-07, 62-08]

tech-stack:
  added: []
  patterns:
    - "Measure first, register second: the lint set in manifests, allowlist and 12.2 is a subset of the lint ids in the recorded logs"
    - "A crate-wide lints table is lifted for the measurement run and restored byte-for-byte (sha256 checked) so an earlier phase's allow cannot hide a later lint"

key-files:
  created:
    - .planning/phases/62-base-layer-retirement/62-SEMVER-MEASUREMENT.md
  modified:
    - MIGRATION.md
    - .cargo/semver-checks-allowlist.toml
    - crates/paladin-core/Cargo.toml
    - crates/paladin-ports/Cargo.toml

key-decisions:
  - "Measurement source: local install of cargo-semver-checks 0.50.0 (`cargo install ... --locked`), chosen at the blocking-human Task 2 checkpoint; version and name taken from the CI pin at .github/workflows/ci.yml line 460. Cargo.lock stayed byte-identical to the phase base and no manifest gained a dependency."
  - "Y/N markers follow the measurement, not the RESEARCH prediction: SqliteStore, MySqlContentRepository and FileContentFetcher are N because the tool saw nothing (feature off under default features, or doc(hidden)); paladin-storage and paladin-content manifests are not edited."
  - "A rename of a required trait method is reported as one added plus one removed method, so FieldVersionRepository carries both trait_method_added and trait_method_missing, and paladin-ai-core gains a crate-wide trait_method_added allow (T-62-16, accepted)."

patterns-established:
  - "12.2 cells never contain a literal pipe: cross-crate references are written 'the X row of crate Y'"

requirements-completed: [ENTITY-07, ENTITY-08]

duration: ~1h (including the install checkpoint)
completed: 2026-12-07
---

# Phase 62 Plan 06: Semver measurement and register Summary

**cargo-semver-checks 0.50.0 measured 8 lints on paladin-ai-core and 3 on paladin-ports (one of them Phase 61's); 12 MIGRATION 12.2 rows (9 Y, 3 N), 15 mirrored allowlist entries and the crate-wide allows landed in one commit, and the diagnostic is green for all four changed crates.**

## Measurement source

Task 2 (blocking-human) was answered "install". `cargo install cargo-semver-checks --version 0.50.0 --locked` ran from crates.io only (exit 0, `cargo-semver-checks 0.50.0`); afterwards `git diff --exit-code $PHASE_BASE -- Cargo.lock` exited 0 and `git status` showed no manifest change. Disk stayed at 25G free, so no cache was deleted. The paladin-ports `[package.metadata.cargo-semver-checks.lints]` table was commented out for its run only and restored byte-for-byte (sha256 `b81be52c...ef184` before and after).

## Commits

| Commit | Content |
|---|---|
| `6e8e254` | Task 1 (tracer, earlier session): measurement record opened, tree and root crate |
| `7dc69b7` | Measurement record filled: tool, per-crate results, register mapping |
| `49abe51` | The register, in one commit: MIGRATION.md, allowlist, paladin-core and paladin-ports manifests |
| `88ac8c1` | Post-register diagnostic recorded under `## After the register commit` |

No commit touching `crates/*/src` follows the register commit (`git log 49abe51..HEAD -- 'crates/*/src/*'` prints nothing).

## Measured results (cargo-semver-checks 0.50.0, baseline 0.11.1, `--release-type patch`, default features)

| Package | Before the register | After the register |
|---|---|---|
| `paladin-ai-core` | exit 1, `223 checks: 215 pass, 8 fail` | exit 0, `215 checks: 215 pass, 39 skip` |
| `paladin-ports` (table lifted) | exit 1, `223 checks: 220 pass, 3 fail` | exit 0, `220 checks: 220 pass, 34 skip` |
| `paladin-storage` | exit 0, `223 checks: 223 pass` | exit 0, `223 checks: 223 pass` |
| `paladin-content` | exit 0, `223 checks: 223 pass` | exit 0, `223 checks: 223 pass` |
| `paladin-ai` (root control) | exit 0, `223 checks: 223 pass` | exit 0, `223 checks: 223 pass` |

`make api-surface` (Task 1) reported the root surface unchanged, matching RESEARCH A5; the root control measurement agrees.

## Lint-set comparison (acceptance criterion: every written lint id appears in a recorded `--- failure` block)

| Where written | Lint ids | Subset of the measured set? |
|---|---|---|
| paladin-ai-core manifest table | `constructible_struct_adds_field`, `inherent_method_missing`, `method_parameter_count_changed`, `module_missing`, `struct_missing`, `struct_pub_field_missing`, `trait_method_added`, `trait_method_missing` | Equal to the 8 measured |
| paladin-ports manifest table | `trait_method_added` (Phase 61, already present; measured on `RunRepositoryPort::transition_with_outcome`), `trait_method_missing`, `trait_missing` | Equal to the 3 measured |
| Allowlist entries, 15 | the 8 core lints across 7 rows (13 entries) plus `trait_missing` and `trait_method_missing` on paladin-ports | Each (crate, lint, item) pair appears in a measured block |

Phase 62 adds no paladin-ports trait method: `git diff $PHASE_BASE..HEAD -- crates/paladin-ports/src | grep -c '^+.*fn '` prints 1, a doc-comment example line, not a method. The `trait_method_added` allowed on paladin-ports therefore stays the Phase 61 one.

## Register reading

Reading of ROADMAP Phase 62 success criterion 2 and ENTITY-07: every removal has a 12.2 row; every Y row has a mirrored allowlist entry; an N row has none (D-00c, ADR-0067 (h)).

| 12.2 row (`crate \| identifier`) | Marker | Allowlist entries (lint) or measured reason for N |
|---|---|---|---|
| `paladin-ai-core \| Field` | Y | `struct_missing`, `module_missing` |
| `paladin-ai-core \| element` | Y | `module_missing` |
| `paladin-ai-core \| FieldVersionService` | Y | `inherent_method_missing`, `method_parameter_count_changed` |
| `paladin-ai-core \| FieldVersionRepository` | Y | `trait_method_added`, `trait_method_missing` |
| `paladin-ai-core \| FieldVersion` | Y | `struct_pub_field_missing`, `constructible_struct_adds_field` |
| `paladin-ai-core \| FieldVersionHistory` | Y | `struct_pub_field_missing`, `constructible_struct_adds_field` |
| `paladin-ai-core \| FieldVersionComparison` | Y | `struct_pub_field_missing`, `constructible_struct_adds_field` |
| `paladin-ports \| ContentListRepository` | Y | `trait_missing` |
| `paladin-ports \| ContentIngestionPort` | Y | `trait_method_missing` |
| `paladin-storage \| SqliteStore` | N | No lint fired (223 of 223 pass). The module `sqlite_content_repository` is behind `#[cfg(feature = "sqlite")]` and the crate has no default feature, so it is absent from the default-features rustdoc. The break is carried by the `ContentListRepository` row. |
| `paladin-storage \| MySqlContentRepository` | N | No lint fired. The module `mysql_content_repository` is behind `#[cfg(feature = "mysql")]`, off under default features. Carried by the `ContentListRepository` row. |
| `paladin-content \| FileContentFetcher` | N | No lint fired. The type is `#[doc(hidden)]`, so it is not in the rustdoc the tool reads. Carried by the `ContentIngestionPort` row. |

So the roadmap's "every removal has a 12.2 row and a mirrored allowlist entry" holds as follows: all 12 removals and renames have a row; the 9 rows the tool can see have 15 entries between them; the 3 rows it cannot see have none, and an entry there would have no fired lint to justify it.

## Row wording confirmations

- `Field` row says "no replacement type", that a consumer models the value in its own `Entity<T>` payload, and that `FieldName` / `FieldSpec` are a "successor concept" and "not a drop-in" (D-04).
- `FieldVersionService` row gives the new `create_field_version` parameter list and the method rename; `FieldVersion` row names the serde read-alias; `ContentIngestionPort` row tells implementors to delete their method.
- 12.1 gets M-B-59 (the `FieldVersion` JSON key: new writes emit `entity_id`, old key still loads, both keys rejected, v0.11.x cannot read the new key). 12.4 replaces "No persistence or schema change is recorded yet" with the key-change bullet and a "no schema change" bullet naming `content_lists` / `content_list_items`, which stay empty. 12.8 gains steps 6 to 8.
- The two Phase 61 rows and entries (`RunRepositoryPort`, `RunStatusValue`) are unchanged and still count 1 each; the existing `paladin-ai | MCPClient::server_capabilities` row is untouched.

## Verification run

- `./scripts/check-migration-allowlist.sh` and `make check-migration-allowlist`: exit 0 (set-equal, every crate-wide allow mirrored).
- `cargo test --test entity_rename_guard`: 8 passed (the manifest comments contain none of the retired paths or the old method name).
- `git diff --exit-code b5fdc9316b4e6aae4f90578e82ba2dac3fa1461f -- Cargo.lock`: exit 0.
- Every acceptance grep from the plan: one row per required `crate | identifier` pair, 15 `ENTITY-07/08` entries (at least the 9 Y rows), one `[package.metadata.cargo-semver-checks.lints]` in paladin-core, `content_lists` in 12.4, no scanned manifest naming a retired path.

## Deviations from Plan

None - plan executed as written. One wording choice: the plan forbids a literal pipe inside a cell, so the N rows and 12.8 cite `paladin-ports | ...` rows as "the `X` row of `paladin-ports`" inside table cells.

## Auth gates

None. The blocking-human package-legitimacy checkpoint (Task 2) is a human verification gate, answered "install"; it is normal flow, not a deviation.

## Known Stubs

None.

## Threat Flags

None. The plan adds no endpoint, auth path, file access pattern or schema. T-62-SC mitigated (checkpoint, exact CI-pinned name and version, `--locked`, lock unchanged). T-62-15 mitigated (gate green, lint ids traced to logs). T-62-16 accepted as planned: the paladin-ai-core allows, including `trait_method_added`, are crate-wide until the 0.12.0 baseline re-pin.

## Self-Check: PASSED

- FOUND: `.planning/phases/62-base-layer-retirement/62-SEMVER-MEASUREMENT.md`, `MIGRATION.md`, `.cargo/semver-checks-allowlist.toml`, `crates/paladin-core/Cargo.toml`, `crates/paladin-ports/Cargo.toml`
- FOUND commits: `6e8e254`, `7dc69b7`, `49abe51`, `88ac8c1`
