---
phase: 62-base-layer-retirement
verified: 2026-12-07T00:00:00Z
status: passed
score: 3/3 roadmap success criteria verified (13/13 merged truths)
behavior_unverified: 0
overrides_applied: 0
re_verification: false
advisory_warnings:
  - "WR-02 (62-REVIEW): guard rules 6 and 8 catch the historical paths and files only; a directory-module, grouped-import or in-another-file `pub struct Field<T>` reintroduction is not caught"
  - "WR-01 (62-REVIEW): crate-wide semver allows on paladin-ai-core / paladin-ports blind the semver job to unrelated breaks until the next baseline re-pin"
  - "WR-03 (62-REVIEW): rule 7 silently skips unreadable / non-UTF-8 / symlinked base files"
ci_only_not_locally_measured:
  - "82% workspace line-coverage floor (ADR-0006, `coverage` CI job)"
  - "CI `Semver Checks` job (cargo-semver-checks 0.50.0 was run locally per crate, see below)"
---

# Phase 62: Base-Layer Retirement Verification Report

**Phase Goal:** The unfinished content / general-data base layer is retired under Option C: the dead `Field` and `element` surface and the fenced content repositories are gone, what stays is named, and the entity-sense names are cleaned up, all before `sqlx` touches the repositories that carried them.
**Verified:** 2026-12-07
**Status:** passed
**Re-verification:** No, initial verification

Method: the SUMMARY claims were not trusted. Each truth was checked against the tree at `HEAD` (`2636feb`), the git history from the phase base (`b5fdc93`, parent of the ADR-0067 commit; `ca778e2` for range queries), and targeted test re-runs. The full workspace test suite was not re-run, per instruction.

## Goal Achievement

### Observable Truths (ROADMAP success criteria, then plan truths)

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| SC1 | A written confirmation, committed before anything is removed, names `FieldName` / `FieldSpec` as the replacement for `Field` and `element` | VERIFIED | `.planning/decisions/0067-base-layer-retirement.md`, Status `Accepted`, subsection (b) cites `battlefield.rs:32` / `:142` and words it as "a successor concept ... not a drop-in". Commit `1223088` touches only the ADR and `PROMOTION.md` (no `.rs`). `git merge-base --is-ancestor 1223088 2ed6e0c` exits 0, and `2ed6e0c` is the first commit touching `crates/` since the base. PROMOTION has the `0067` row and `Next free ADR number: 0068`. |
| SC2a | `Field` and `element` are removed | VERIFIED | `crates/paladin-core/src/base/entity/` holds only `collection, message, mod, wrapper`; `base/component/` holds only `action, event, mod`. `entity/mod.rs` and `component/mod.rs` declare no `field` / `element` module. `git grep` for `base::entity::field` / `base::component::element` hits only `.planning/` history, the ADR and the semver allowlist justification text. |
| SC2b | `CollectionType` / `Item` and the two versioning services remain | VERIFIED | `collection.rs`, `collection_versioning_service.rs`, `field_version_service.rs` present. `base/mod.rs` carries the "Kept under Option C (Phase 62, ADR-0067)" docs. A grep for "pending review" under `crates/paladin-core/src` returns nothing. |
| SC2c | Fenced `ContentListRepository` impls and `ingest_content` deleted in the same break | VERIFIED | `git grep` finds no `ContentListRepository` in Rust source. `ContentIngestionPort` declares only `fetch_content`. `FileContentFetcher` has no `ingest_content`, no refusal constant. The only remaining `ingest_content` is on the unrelated root-crate `ContentIngestionService`, outside the plan's scope. `get_video_duration`, `get_audio_duration` and `get_image_dimensions` show no diff lines since the base (D-12). |
| SC2d | Schema and Phase 63 inputs untouched | VERIFIED | `content_lists` / `content_list_items` DDL, `total_content_lists: 0`, `RepositoryStats.total_content_lists`, `RepositoryError::ContentListError` and `from_pool` all still present in both repositories. `git diff --stat ca778e2..HEAD -- Cargo.lock` is empty. |
| SC2e | `cargo check --workspace --all-features --all-targets` green | VERIFIED | Closeout sweep on `5fd3213` (only `.planning/` changed since); the targeted test builds here compiled cleanly. |
| SC2f | Every removal has a MIGRATION 12.2 row and a mirrored allowlist entry that the gate reconciles | VERIFIED (with a recorded reading) | `./scripts/check-migration-allowlist.sh` re-run: exit 0. 12.2 rows exist for Field, element, FieldVersionService, FieldVersionRepository, FieldVersion, FieldVersionHistory, FieldVersionComparison, ContentListRepository, ContentIngestionPort, SqliteStore, MySqlContentRepository and FileContentFetcher. Allowlist entries mirror the 9 `Y` rows plus the two Phase 61 rows, and every crate-wide allow is mirrored. SqliteStore, MySqlContentRepository and FileContentFetcher are `N` rows with no allowlist entry (see Notes). |
| SC3a | Entity-sense identifiers renamed (`node_id` fields, `get_node_field_versions`) | VERIFIED | `FieldVersion`, `FieldVersionHistory` and `FieldVersionComparison` expose `entity_id`. The only `node_id` left under `base/` is the `#[serde(alias)]` read-alias, doc comments and test strings. `get_node_field_versions` appears only in `.planning/` and the ADR. `get_entity_field_versions_returns_only_that_entitys_versions` passes. `git diff --stat ca778e2..HEAD -- crates/paladin-battalion crates/paladin-core/src/platform` is empty (graph-sense `node_id` untouched, D-00e). |
| SC3b | The rename reaching a persisted key is handled by a read-alias, with compat tests | VERIFIED | `#[serde(alias = "node_id")]` on `FieldVersion.entity_id` (`field_version_service.rs:25`). Re-ran `cargo test -p paladin-ai-core --test entity_serde_compat`: 15/15 pass, including `pre_rename_field_version_json_still_loads`, `field_version_carrying_both_entity_keys_is_rejected`, `field_version_without_an_entity_key_is_rejected` and `new_field_version_writes_only_entity_id`. The fixture commit `0cdfb3a` touches only `field_version.json` and precedes the rename commits `526db90` and `58562ac`. |
| SC3c | A repository-scan guard fails when a retired name returns, shown red on planted reintroductions | VERIFIED | Re-ran `cargo test --test entity_rename_guard`: 9/9 pass, including `scanner_reports_planted_entity_rename_violations`, `scanner_reports_a_base_layer_without_rust_source` and `entity_surfaces_are_renamed_in_the_tree` (real tree green). Red-before-green commit pairs exist: `3f4f1fd`/`63d4174` (rule 8), `450a9d9`/`a711159` (rule 6), `8acfadb`/`07c3f5b` (rule 7). |
| P1 | `FieldVersionService::restore_field_version` reuses plain-parameter `create_field_version`, with restore semantics | VERIFIED (behavioural) | Source read: `restore_field_version` calls `self.create_field_version(field_id, version_to_restore.entity_id, &value, ChangeType::Restored, restored_by, Some("Restored from version N"))` and returns `VersionNotFound` when missing. Re-ran the 9 `field_version` unit tests: `restore_field_version_writes_a_restored_copy_of_the_old_value`, `restoring_a_missing_field_version_is_version_not_found`, `field_version_history_of_an_unversioned_field_is_entity_not_found` and `purging_an_unversioned_field_purges_nothing` all pass. |
| P2 | Ordering: ADR commit first, fixture before rename, register last, scoped commits, no deprecation shim | VERIFIED | Commit order from `git log`: `1223088` (ADR), `2ed6e0c`..`c8dcfba` (removals), `0cdfb3a` (fixture), `526db90` / `58562ac` (rename), `ba425cb` (CHANGELOGs), `49abe51` (register: MIGRATION, allowlist, crate-wide allows). No `crates/` commit follows `49abe51`. Every commit since the base touching `crates`, `MIGRATION.md` or `.cargo` carries a `(62-NN)` scope; the only unscoped commit, `032d5b5`, touches `.planning/STATE.md` only. No `#[deprecated]` added. |
| P3 | Docs and CHANGELOGs reflect the breaks | VERIFIED | `docs/src/api-reference/stable-api.md` marks `ContentIngestionPort` fetch-only; `Field<T>` appears only in the CHANGELOG removal note and the retired-name context. `make check-changelogs` passes. MIGRATION 12.1 (M-B-59 key change), 12.4 (no schema change) and 12.8 (upgrade steps 7 and 8) are present. |
| P4 | ADR-0067 Code Conformance measured; VALIDATION flags set | VERIFIED | `## Code Conformance` section present with verdict `conforms`. `62-VALIDATION.md` has `nyquist_compliant: true` and `wave_0_complete: true`; `status: draft` is deliberately left to `/gsd-validate-phase 62` step 6, as the plan and file lifecycle comment say. |

**Score:** 13/13 truths verified, 0 present-but-behavior-unverified.

### Requirements Coverage

| Requirement | Source Plans | Description | Status | Evidence |
|-------------|--------------|-------------|--------|----------|
| ENTITY-06 | 62-01, 62-08 | `FieldName` / `FieldSpec` confirmed in writing as the replacement before removal | SATISFIED | ADR-0067 (b), committed first without any `.rs` file. REQUIREMENTS.md line 88 `[x]`, traceability "Complete". |
| ENTITY-07 | 62-02, 62-04, 62-05, 62-06, 62-08 | `Field` and `element` removed; `CollectionType` / `Item` and versioning services kept; `ContentListRepository` impls and `ingest_content` deleted, each with a 12.2 row and allowlist entry | SATISFIED (per ADR-0067 (h) reading, see Notes) | SC2a to SC2f above. |
| ENTITY-08 | 62-03, 62-05, 62-06, 62-07, 62-08 | Entity-sense identifiers renamed; repository-scan guard stops the retired names returning | SATISFIED | SC3a to SC3c above. |

No orphaned requirements: REQUIREMENTS.md maps exactly ENTITY-06, -07 and -08 to Phase 62, and each is claimed by at least one plan.

### Key Link Verification

| From | To | Via | Status |
|------|----|-----|--------|
| `restore_field_version` | `create_field_version` | direct `self.create_field_version(` call | WIRED |
| `entity_serde_compat.rs` | `fixtures/pre_rename/field_version.json` | fixture loader plus key rename, test passes | WIRED |
| `.cargo/semver-checks-allowlist.toml` | MIGRATION 12.2 | set-equality gate, exit 0 | WIRED |
| ADR-0060 (g) / PROMOTION.md | ADR-0067 | pointer and index row | WIRED |
| `FileContentFetcher` | `ContentIngestionPort` | `impl ... fetch_content` only | WIRED |

### Behavioural Spot-Checks and Probes

| Behaviour | Command | Result | Status |
|-----------|---------|--------|--------|
| Guard rules 6-8 plus planted controls | `cargo test --test entity_rename_guard` | 9 passed, 0 failed | PASS |
| FieldVersion read-alias and compat | `cargo test -p paladin-ai-core --test entity_serde_compat` | 15 passed | PASS |
| Restore, history and purge semantics | `cargo test -p paladin-ai-core --lib field_version` | 9 passed | PASS |
| 12.2 register and allowlist reconcile | `./scripts/check-migration-allowlist.sh` | exit 0 | PASS |
| CHANGELOG coverage | `make check-changelogs` | all 11 crates covered | PASS |
| Semver diagnostic on final tree | `62-SEMVER-MEASUREMENT.md` (cargo-semver-checks 0.50.0, per crate) | before the register commit: ai-core 8 lints, ports 3 lints, storage and content 0; after: all exit 0 | PASS (recorded, not re-run) |
| Full gate sweep | closeout sweep on `5fd3213` (fmt, clippy -D warnings, check, 7,983 tests, doc-check, api-examples, check-gates, api-surface, security) | all pass; only `.planning/` changed since | PASS (as supplied; not re-run) |

No project `probe-*.sh` scripts are declared by the phase.

### Anti-Patterns Found

No `TBD` / `FIXME` / `XXX` debt markers or stubs were identified in the phase's source changes. The code review (`62-REVIEW.md`) reports 0 critical, 3 warnings and 5 info items, all advisory.

### Advisory Warnings (not blockers)

1. **WR-02, guard bypass routes.** The retired names are guarded as the module paths, the two files and the old method name. A reintroduction as a directory module (`field/mod.rs`), through a grouped import, or as `pub struct Field<T>` inside another file would pass rules 6 and 8. SC3 asks only that the guard fail when a retired name returns, and it does for the names it bans, shown red on plants. The hardening is worth a follow-up.
2. **WR-01, crate-wide semver allows.** `cargo-semver-checks` cannot allow per item, so 8 lints on `paladin-ai-core` and 2 on `paladin-ports` are allowed crate-wide. Unrelated breaks in those crates pass the semver job until the baseline is re-pinned. This is mirrored in the allowlist and gated, but it is a real blind spot.
3. **WR-03, rule 7 silent skips.** Unreadable, non-UTF-8 or symlinked base files are skipped without a violation. This is narrow.

### Notes

- **Register reading.** The ROADMAP text "every removal has a 12.2 row and a mirrored allowlist entry" is read as ADR-0067 (h) records it: every removal has a row, every `Y` row has a mirrored entry, and an `N` row has none. The allowlist gate is set-equal, so an entry without a firing lint would fail it. `SqliteStore`, `MySqlContentRepository` (feature-gated modules, absent from default-features rustdoc) and `FileContentFetcher` (`#[doc(hidden)]`) are `N` rows. The measured reason is in `62-SEMVER-MEASUREMENT.md`. The removed trait impls and trait method are reported on `paladin-ports`. I judge this reading sound and documented, not a gap.
- **CI-only items.** The 82% coverage floor and the CI `Semver Checks` job were not locally measured, as stated. They are not human-verification items, but they should be confirmed green on the PR.
- `62-VALIDATION.md` still reads `status: draft` by design.

## Gaps Summary

No gaps. The phase goal is achieved in the codebase: `Field` and `element` and the fenced content-list and `ingest_content` surfaces are gone; the kept items are named and documented; the entity-sense identifiers are renamed with a read-alias; the register, allowlist and guard are in place and reconcile; and the ADR-first, fixture-first and register-last ordering holds in the git history.

---

_Verified: 2026-12-07_
_Verifier: Claude (gsd-verifier)_
