# ADR-0067: The unfinished base layer is retired under Option C, what stays is named, and the entity-sense names are cleaned up

## Status

Accepted

**Date:** 2026-12-07

**Phase:** 62 (Base-Layer Retirement), plan 62-01; applied by plans 62-02 to 62-08

## Context

ADR-0060 (g) kept five base-layer items "retained pending review" because they have no consumer
outside `crates/paladin-core/src/base/`: `Field` (`base/entity/field.rs`), `CollectionType` and `Item`
(`base/entity/collection.rs`), the comment-only `element` module (`base/component/element.rs`),
`FieldVersionService` (`base/service/field_version_service.rs`) and `CollectionVersionService`
(`base/service/collection_versioning_service.rs`). The owner's reason (2026-10-13) was that they belong
to a content / general-data orchestration system that was started with the base layer and never finished.

The review that ADR-0060 (g) names was carried out in Phase 55 and recorded in
`.planning/milestones/v0.11.1-phases/55-correctness-fixes-test-hygiene-lint-bar/55-BASE-LAYER-REVIEW.md`.
It chose keep-and-fence for the time being and defined three options: Option A (finish the system),
Option B (retire every unneeded item) and Option C (retire the two items that carry no behaviour, keep
the rest and say plainly what they are). The owner chose Option C at scoping (Phase 59 D-03, D-00a in
this phase's context); Options A and B are closed for this milestone.

Corpus rule X-03 ("deprecations allowed, removals are not") still governs the tree. The `PROJECT.md`
Out of Scope entry says that a later removal records its own supersession and does not inherit an
earlier one. This ADR is that record for Phase 62.

Phase 63 moves the content repositories to `sqlx` 0.9, and `from_pool` lives in the two storage
repositories this phase trims, so the trim lands first.

Out of scope: finishing the content / general-data system (Option A, a feature milestone that needs a
PRD first), renaming `ContentIngestionPort` to a fetch-shaped name (D-11), and the three always-`None`
media metadata helpers of `FileContentFetcher` (D-12).

## Decision

### (a) X-03 is superseded for Phase 62 only (D-00a, D-00b, D-00d, D-00e, D-03)

**X-03 is superseded for Phase 62 only**, and exactly for the removals and renames recorded in
subsections (c), (e) and (f) below. Every other public API in the tree is still governed by X-03
exactly as written. A later removal records its own supersession; it does not inherit this one.
ADR-0051, ADR-0059 and ADR-0060 appear here only as the shape this record copies, never as its
licence (D-03), and no Phase 62 removal cites any of them as covering Phase 62.

**What still applies.**

- **D-00a.** Option C was chosen by the owner at scoping; Options A and B stay closed.
- **D-00b. No shim.** There is no `#[deprecated]` bridge, no type alias and no re-export that keeps a
  removed name resolvable. The single carve-out is data, not API: the serde read-alias on
  `FieldVersion.entity_id` in subsection (e). It is not a deprecation, it keeps no removed Rust name
  resolvable, and it is no reason for a downstream system to skip its migration of Rust code.
  `MIGRATION.md` 12.7 stays empty because nothing in this phase is deprecated.
- **D-00c.** Every deliberate break gets a `MIGRATION.md` 12.2 row and, when the row is `Y`, a mirrored
  allowlist entry; see subsection (h).
- **D-00d.** Guard house rules (Phase 59 D-04): every guard change is proven red on a planted defect
  before it is shown green, guards are std-only and offline, and a missing input is a named failure,
  never a silently empty pass.
- **D-00e.** The graph-sense "node" vocabulary is frozen (ADR-0060 (i)). The graph `node_id` uses
  outside `crates/paladin-core/src/base/` (over a thousand, for example in
  `crates/paladin-battalion/src/engine/`) are not touched.

### (b) The ENTITY-06 confirmation: a successor concept, not a drop-in replacement (D-04)

`FieldName` (`crates/paladin-core/src/platform/container/battlefield.rs:32`, a validated newtype) and
`FieldSpec` (`crates/paladin-core/src/platform/container/battlefield.rs:142`: name, dispatch rule,
default, required flag, cache marker) are where named, typed fields live in Paladin now, on graph state.
This is the confirmation ENTITY-06 asks for: they are the **successor concept** for the base-layer
`Field` and for the `element` placeholder.

It is a successor concept and **not a drop-in** or API replacement. `FieldSpec` is a graph-state schema
descriptor: it declares one field of a `Battlefield`'s schema, not a value attached to an entity. No
per-entity field value type is offered and no element / edge type is offered. A consumer that used
`Field<T>` models the value in its own `Entity<T>` payload; the `MIGRATION.md` row for `Field` says so
and names no replacement type. The owner's answers in the 2026-12-07 discussion are the confirmation
this ADR records, so it is written as Accepted.

### (c) Removed from `paladin-ai-core`

`Field<T>` (`crates/paladin-core/src/base/entity/field.rs`) and the comment-only `element` module
(`crates/paladin-core/src/base/component/element.rs`) are removed, with their `mod` declarations. The
`action` and `event` modules of `base/component` stay. `Field.nid` disappears with `Field`.

### (d) Kept, review closed (D-01, D-02)

`CollectionType` / `Item`, `FieldVersionService` and `CollectionVersionService` are kept under Option C
and the review is closed. They are in-memory only with no persistence, and finishing the content /
general-data system is a feature milestone. The "retained pending review" wording is replaced by "kept,
review closed" in `crates/paladin-core/src/base/mod.rs` and in their rustdoc; no further stability caveat
is added.

`FieldVersionService::create_field_version` takes the field id, the parent `entity_id` and `&value`
directly instead of `&Field<T>`; `restore_field_version` goes through the same path and no longer
constructs a `Field`. No new public input type is introduced (D-01). The Phase 55 fences stay as they
are: `VersioningError::EntityNotFound` for an unversioned field's history, and a purge of such a field
returns `Ok(0)`.

### (e) Renames (D-06, D-07)

`node_id` becomes `entity_id` on `FieldVersion`, `FieldVersionHistory` and `FieldVersionComparison`
(matching `EntityVersion.entity_id`, ADR-0060 (e)); `get_node_field_versions` becomes
`get_entity_field_versions` on `FieldVersionRepository` and on `FieldVersionService`. The new plain
parameter of `create_field_version` is also `entity_id`.

`FieldVersion.entity_id` carries `#[serde(alias = "node_id")]`, the Phase 48 pattern: a document with the
old or the new key loads, a document with both keys is rejected, and new writes emit only `entity_id`. A
fixture test in the shape of `crates/paladin-core/tests/entity_serde_compat.rs` pins it. Only
`FieldVersion` derives `Serialize` / `Deserialize`; `FieldVersionHistory` and `FieldVersionComparison`
derive only `Debug, Clone`, so the alias applies to `FieldVersion` alone. Graph-sense `node_id` outside
`crates/paladin-core/src/base/` is untouched (D-00e, ADR-0060 (i)).

### (f) Content crates (D-10, D-11, D-12)

- The `ContentListRepository` trait leaves `paladin-ports`
  (`crates/paladin-ports/src/output/repository_port.rs`) together with both impls (`SqliteStore` in
  `crates/paladin-storage/src/sqlite_content_repository.rs` and `MySqlContentRepository` in
  `crates/paladin-storage/src/mysql_content_repository.rs`), their refusal helpers and their two refusal
  tests (D-10). This goes one step past the roadmap's "impls" wording, by owner decision, so no impl-less
  port is left for Phase 63. The `ContentList` domain type stays: the fetchers and
  `content_aggregator_service` still use it.
- `ContentIngestionPort` (`crates/paladin-ports/src/input/content_input_port.rs`) loses `ingest_content`,
  keeps its name and keeps `fetch_content` (D-11). `FileContentFetcher`
  (`crates/paladin-content/src/adapters/input/file_content_fetcher.rs`) loses its `ingest_content`, the
  `INGEST_CONTENT_UNFINISHED` constant and the refusal test. The trait's doc example and the docs pages
  that describe the port are updated. The root crate's unrelated `ingest_content` in
  `src/application/services/content/content_ingestion_service.rs` is not touched.
- `FileContentFetcher`'s three media-metadata helpers (`get_video_duration`, `get_audio_duration`,
  `get_image_dimensions`) are left exactly as they are (D-12): private, behind the working
  `fetch_content` path, and not among Option C's named removals.

### (g) The guard (D-08, D-09)

`tests/entity_rename_guard.rs` is extended; no new guard file is created (D-08). The "retained items, not
banned" carve-out (`retained_item_uses()` and the clean-tree fixtures that write it) becomes a ban, which
closes the bounded exception of ADR-0060 (g); the fixtures that proved "not banned" flip to planted
reintroductions shown red.

Banned (D-09): `get_node_field_versions` workspace-wide; `node_id` and `nid` in code inside
`crates/paladin-core/src/base/` only, file-scoped so the graph sense is untouched, with string literals
and comments exempt so that the serde alias strings and their compat tests stay allowed
(`#[serde(alias = "node_id")]` in `entity_version_service.rs` and in `field_version_service.rs`, and the
`"node_id"` literals in their tests); and the paths `base::entity::field` and `base::component::element`,
with the two retired files required absent. The content-crate removals (`ContentListRepository`,
`ingest_content`) are not guarded; they are left to the compiler and the API-surface gate.

### (h) The register (D-00c)

One `MIGRATION.md` 12.2 row per `crate | first backticked identifier` pair, because the set-equality
gate keys a row on the first backticked identifier of its Type cell. The mirrored entries live in
`.cargo/semver-checks-allowlist.toml`, and `make check-migration-allowlist` proves the two sets equal
in both directions. Lint ids are measured by the semver diagnostic on the final tree, never guessed.
The shape is the Phase 44 and Phase 48 one: removals first, register last, with the rows, the allowlist
entries and any crate-wide `allow` lines in one commit; CI's `semver` job may be red on the intermediate
commits.

Reading of ROADMAP Phase 62 success criterion 2 and ENTITY-07 (D-00c): every removal has a 12.2 row; every Y row has a mirrored allowlist entry; an N row has none.

The reason: an `N` row names an item the semver tool cannot see (feature-gated off under default
features, or `#[doc(hidden)]`), the allowlist gate keys on `Y` rows only, and an entry for a lint that
did not fire would have no row to reconcile against. Which rows are `Y` and which are `N` is measured in
plan 62-06, not predicted here.

### (i) Ordering (D-05)

This ADR is plan 62-01, its commit touches no Rust source, and every removal plan depends on it. Plan
62-08 cites this commit's SHA as an ancestor of the first removal commit
(`git merge-base --is-ancestor`).

## Considered Options

- **Option A, finish the system** (persisted content lists, a real `ingest_content`, per-item collection
  diffs, platform-wide revisioning). A feature milestone that needs a PRD first and has no design record;
  rejected for this milestone.
- **Option B, retire every unneeded item.** Closed by the owner at scoping (D-00a).
- **Keeping an impl-less `ContentListRepository` trait** (rejected, D-10: it would hand Phase 63 a port
  with no implementation to move).
- **Renaming `ContentIngestionPort` to a fetch-shaped name** (deferred, D-11; a candidate for whichever
  milestone next breaks the content ports).
- **A new public input type for `create_field_version`** (rejected, D-01: plain parameters need no new
  public type).
- **A custom `Deserialize` instead of the serde alias** (rejected: more code and more failure modes than
  one attribute, which already rejects a document carrying both keys).
- **Describing `FieldSpec` as a replacement for `Field<T>`** (rejected, D-04: it is a graph-state schema
  descriptor and would overstate).
- **A new guard file** (rejected, D-08: the harness, rule families and positive controls already exist in
  `tests/entity_rename_guard.rs`).
- **Guarding the content-crate removals** (rejected, D-09: the compiler and the API-surface gate already
  catch them).

## Consequences

- **Reversibility.** The trait and signature decisions are **costly** to undo: D-01 (a public signature
  change on a published crate; undoing it is a second break with its own 12.2 row), D-06 (public field and
  method names), D-10 (a removed public trait) and D-11 (a removed required trait method). D-07 is
  **one-way**: the JSON key of a serialisable public type changes, the read-alias is the migration, and
  dropping it later would strand any document written with `node_id`. A v0.11.x reader cannot read a
  document that a v0.12 build writes with `entity_id`.
- **Downstream.** A consumer of `Field<T>` models the value in its own `Entity<T>` payload; there is no
  replacement type (subsection (b)). A consumer of `ContentListRepository` or `ContentIngestionPort::ingest_content`
  loses them with no substitute; `fetch_content` stays.
- **Open Question 1 of the Phase 62 research, resolved: out of this phase's scope, deferred to a later
  phase.** The `content_lists` / `content_list_items` DDL in both storage `migrate()` functions,
  `is_up_to_date()`'s check for them, `get_stats`' `total_content_lists: 0`, the public
  `RepositoryStats.total_content_lists` and `RepositoryError::ContentListError` are left untouched in
  Phase 62, because D-10 scopes the deletion to the trait, its impls, helpers and tests. No schema
  changes. Phase 63 or a later phase decides what becomes of them; `MIGRATION.md` 12.4 says so.
- **Gates.** The 82 percent workspace line-coverage floor (ADR-0006), `make clean-code`,
  `make api-surface` (with `make api-surface-update` and a CHANGELOG entry per crate for the intentional
  surface change), `make security`, `make check-migration-allowlist` and
  `cargo check --workspace --all-features --all-targets` apply unchanged.
- **CI.** The `semver` job may be red between the first removal commit and the register commit.

## Code Locations

- `crates/paladin-core/src/platform/container/battlefield.rs` (lines 32 and 142) - `FieldName` and `FieldSpec`, the successor concept.
- `crates/paladin-core/src/base/entity/field.rs` and `crates/paladin-core/src/base/entity/mod.rs` - `Field<T>`, removed with its `mod` declaration.
- `crates/paladin-core/src/base/component/element.rs` and `crates/paladin-core/src/base/component/mod.rs` - the `element` module, removed with its `mod` declaration.
- `crates/paladin-core/src/base/mod.rs` - the module docs and the section that becomes "kept, review closed".
- `crates/paladin-core/src/base/service/field_version_service.rs` - the reworked `create_field_version` / `restore_field_version`, the `entity_id` renames and `get_entity_field_versions`.
- `crates/paladin-core/src/base/service/collection_versioning_service.rs` and `crates/paladin-core/src/base/entity/collection.rs` - kept, rustdoc relabelled.
- `crates/paladin-core/tests/entity_serde_compat.rs` and `crates/paladin-core/tests/fixtures/pre_rename/` - the fixture-test shape the `FieldVersion` read-alias test mirrors.
- `crates/paladin-ports/src/output/repository_port.rs` - `ContentListRepository`, removed.
- `crates/paladin-ports/src/input/content_input_port.rs` - `ContentIngestionPort`, loses `ingest_content`.
- `crates/paladin-storage/src/sqlite_content_repository.rs`, `crates/paladin-storage/src/mysql_content_repository.rs` and `crates/paladin-storage/src/lib.rs` - the two impls, helpers and tests, and the doc lines.
- `crates/paladin-content/src/adapters/input/file_content_fetcher.rs` - `FileContentFetcher::ingest_content`, `INGEST_CONTENT_UNFINISHED` and the refusal test.
- `tests/entity_rename_guard.rs` and `tests/legacy_removal_guard.rs` - the guard to extend and the shape it follows.
- `MIGRATION.md` 12.2 and 12.4, `.cargo/semver-checks-allowlist.toml`, `.project/current-exports.txt`, `CHANGELOG.md` and the per-crate changelogs - the register, the allowlist, the API baseline and the changelogs.
- `docs/src/user-guides/content-processing.md`, `docs/src/api-reference/stable-api.md` and the naming tables in `CLAUDE.md` and `.github/copilot-instructions.md` - the pages that name the trimmed surface.
- `.planning/milestones/v0.11.1-phases/55-correctness-fixes-test-hygiene-lint-bar/55-BASE-LAYER-REVIEW.md` - the source review that defines Options A, B and C.
- `.planning/decisions/0060-base-entity-rename.md`, `.planning/decisions/PROMOTION.md` and `.planning/PROJECT.md` - the bounded exception this closes, the numbering index and the Key Decisions row.
- `.planning/phases/62-base-layer-retirement/62-CONTEXT.md` and `.planning/phases/62-base-layer-retirement/62-RESEARCH.md` - the sources of the decisions and the measurements.

## Downstream Consumers

- **Phase 63 (`sqlx` 0.9).** Moves the content repositories after this trim; `from_pool` stays in both
  storage files (`sqlite_content_repository.rs`, `mysql_content_repository.rs`) and is not touched here.
  The untouched `content_lists` DDL, `total_content_lists` and `ContentListError` of the Consequences
  section are Phase 63's to decide.
- **Plans 62-02 to 62-08.** Every removal and rename plan depends on this plan; plan 62-06 writes the
  12.2 rows and allowlist entries, and plan 62-08 appends the `## Code Conformance` section and the
  ancestry check.
- **The downstream system.** Reads the `MIGRATION.md` 12.2 rows and the changelog entries for the
  removed `Field`, `element`, `ContentListRepository` and `ContentIngestionPort::ingest_content`, and the
  renamed `entity_id` and `get_entity_field_versions`.
