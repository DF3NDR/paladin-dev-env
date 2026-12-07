# Phase 62: Base-Layer Retirement - Pattern Map

**Mapped:** 2026-12-07
**Files analyzed:** 27 (2 deleted, 14 modified source/test/docs, 5 new or extended registers, 1 new ADR, 1 new fixture and test, 4 docs)
**Analogs found:** 14 / 14 files that need an analog (deletions need none)

Most of this phase is deletion, so many files have no analog and need no excerpt. The files that do
need one are listed below. Line numbers were read in the live tree on 2026-12-07.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|---|---|---|---|---|
| `.planning/decisions/0067-base-layer-retirement.md` (new) | decision record | docs | `.planning/decisions/0066-*.md`, `0060-base-entity-rename.md` | exact |
| `.planning/decisions/PROMOTION.md` (index row, next free 0068, dated note) | index | docs | its own 0066 row and 2026-12-02 notes | exact |
| `crates/paladin-core/src/base/entity/field.rs` (delete) | model | none | n/a | n/a |
| `crates/paladin-core/src/base/component/element.rs` (delete) | module | none | n/a | n/a |
| `crates/paladin-core/src/base/service/field_version_service.rs` (rework, rename, alias) | service | CRUD (in-memory) | same file; `entity_version_service.rs` for the alias | exact |
| `crates/paladin-core/src/base/mod.rs` (docs rewrite) | module docs | docs | its own `# Retained pending review` section | exact |
| `crates/paladin-core/src/base/entity/collection.rs`, `service/collection_versioning_service.rs` (docs) | model, service | docs | same files, same D-02 wording | exact |
| `crates/paladin-core/tests/entity_serde_compat.rs` + `tests/fixtures/pre_rename/field_version.json` (new) | test | file-I/O, transform | `entity_serde_compat.rs` itself | exact |
| `crates/paladin-ports/src/output/repository_port.rs` (delete trait) | port | CRUD | trait being deleted | n/a |
| `crates/paladin-ports/src/input/content_input_port.rs` (drop method, fix doctest) | port | request-response | same file | exact |
| `crates/paladin-storage/src/sqlite_content_repository.rs`, `mysql_content_repository.rs` (delete impl) | adapter | CRUD | the sqlite file for both (mysql has the same shape) | exact |
| `crates/paladin-content/src/adapters/input/file_content_fetcher.rs` | adapter | request-response | same file | exact |
| `MIGRATION.md` section 12.2, `.cargo/semver-checks-allowlist.toml`, `crates/paladin-core/Cargo.toml`, `crates/paladin-ports/Cargo.toml` | register, config | batch | Phase 61 rows and entries; `paladin-ports/Cargo.toml` lints table | exact |
| `tests/entity_rename_guard.rs` | test (repo scan) | batch | itself; `tests/legacy_removal_guard.rs` for file-scoped rules | exact |
| CHANGELOGs (4 crates + root), docs pages | docs | docs | existing entries | role-match |

## Pattern Assignments

### `.planning/decisions/0067-base-layer-retirement.md` (decision record, docs)

**Analog:** `.planning/decisions/0066-*.md` (header shape) and ADR-0060 (lettered Decision subsections, the X-03 supersession wording, the "a later removal records its own supersession" sentence).

**Header shape** (0066 lines 1-9):
```markdown
# ADR-0066: <title>

## Status

Accepted

**Date:** 2026-12-02

**Phase:** 59 (Owner Decisions & Gate Repair), plan 59-01; applied by Phase 60.
```
Then `## Context`, `## Decision` (numbered or lettered), `## Considered Options`, `## Consequences`, `## Code Locations`. For 0067 use date 2026-12-07 and phase "62, plan 62-01". The closeout plan (62-07) appends a measured `Code Conformance` section. Copy the X-03 supersession sentence from ADR-0060 verbatim in form. State `FieldName` / `FieldSpec` (`battlefield.rs:32`, `:142`) as a successor concept, not a drop-in replacement (D-04). The commit must touch no `.rs` file (D-05).

**PROMOTION.md:** append a `| 0067 | base-layer-retirement | ... |` row after the 0066 row, bump "**Next free ADR number: 0067**" to 0068, and add a dated note in the 2026-12-02 style. Add a one-line pointer at the end of ADR-0060 (g).

---

### `crates/paladin-core/src/base/service/field_version_service.rs` (service, in-memory CRUD)

**Analog:** itself (rework) and `entity_version_service.rs` (alias and its test).

**Current signature to replace** (lines 171-185), `Field` use to remove, and `field.fid` / `field.value` become plain parameters:
```rust
pub fn create_field_version(
    &self,
    field: &Field<T>,
    change_type: ChangeType,
    created_by: Option<String>,
    change_summary: Option<String>,
) -> Result<FieldVersion<T>, VersioningError> {
    let current_version_number = match self.repository.get_current_field_version(field.fid)? {
```
Target shape (RESEARCH Pattern 3): `(&self, field_id: Uuid, entity_id: Uuid, value: &T, change_type, created_by, change_summary)`.

**Restore path to rewrite** (lines 335-346): replace the `Field { fid, nid, value }` literal with
`self.create_field_version(field_id, version_to_restore.entity_id, &version_to_restore.field_value, ChangeType::Restored, restored_by, Some(format!("Restored from version {}", version_number)))`. There is no existing test of `restore_field_version`; add one.

**Struct rename sites:** `FieldVersion` (derives `Serialize, Deserialize`, lines 20-31, `node_id` at 24), `FieldVersionHistory` (lines 51-58, `node_id` at 54, `Debug, Clone` only), `FieldVersionComparison` (about 394), trait method `get_node_field_versions` (lines 84-87), service method (about 276-280), in-memory repo (about 521).

**Serde read-alias pattern** (copy from `entity_version_service.rs:48-49`; apply to `FieldVersion.entity_id` only):
```rust
#[serde(alias = "node_id")]
pub entity_id: Uuid,
```

**Alias test pattern** (`entity_version_service.rs` lines 646-673; mirror it for `FieldVersion<String>`):
```rust
let value = serde_json::to_value(&version)?;
let record = value.as_object().ok_or("a version serializes to an object")?;
assert!(record.contains_key("entity_id"));
assert!(!record.contains_key("node_id"));
for (old, new) in [("node_id", "entity_id")] {
    let mut doubled = value.clone();
    let copy = doubled[new].clone();
    doubled.as_object_mut().ok_or("a version serializes to an object")?
        .insert(old.to_owned(), copy);
    let text = serde_json::to_string(&doubled)?;
    let error = serde_json::from_str::<FieldVersion<String>>(&text)
        .err()
        .ok_or_else(|| format!("a record with both `{old}` and `{new}` was accepted"))?;
    assert!(error.to_string().contains("duplicate field"), "unexpected error: {error}");
}
```

**D-02 docs:** the "retained pending the ADR-0060 (g) review" text is at lines 100-108 here, and also in `base/entity/collection.rs:7,24`, `service/collection_versioning_service.rs:108` and `base/mod.rs` lines 1-26. Replace with "kept under Option C (Phase 62, ADR-0067), in-memory only with no persistence; finishing the content system would be a feature milestone."

---

### `crates/paladin-core/tests/entity_serde_compat.rs` and `tests/fixtures/pre_rename/field_version.json` (test, file-I/O)

**Analog:** the same file; reuse its helpers rather than writing new ones.

**Helpers** (lines 23-64): `fixture(name)`, `fixture_value(name)`, `reserialized(&value)`, `rename_key(&mut value, pointer, from, to)`.

**Test shape** (lines 66-83, `pre_rename_paladin_json_still_loads`):
```rust
let captured = fixture_value("paladin")?;
let loaded: Paladin = serde_json::from_str(&fixture("paladin")?)?;
let mut expected = captured;
rename_key(&mut expected, "", "node", "data")?;
assert_eq!(reserialized(&loaded)?, expected);
```
For `FieldVersion<String>` use `rename_key(&mut expected, "", "node_id", "entity_id")`. Capture the fixture from the unrenamed tree in its own earlier commit (header says fixtures are "never hand-edited"). Imports follow lines 12-18. Type alias `type TestResult = Result<(), Box<dyn std::error::Error>>;` at line 20.

---

### `crates/paladin-ports/src/input/content_input_port.rs` (port, request-response)

**Analog:** itself. Current trait (lines 23-28) loses `ingest_content`; the doctest at lines 14-22 calls it and must become fetch-only:
```rust
/// ```rust
/// use paladin_ports::input::content_input_port::ContentIngestionPort;
/// use paladin_core::platform::container::content::ContentItem;
///
/// fn fetch(source: &dyn ContentIngestionPort, item: ContentItem) -> Result<ContentItem, String> {
///     source.fetch_content(item)
/// }
/// ```
```
Also fix the "fetched from and ingested into" prose at lines 4-10 and the trait doc. The trait keeps its name (D-11).

### `crates/paladin-ports/src/output/repository_port.rs`

Delete the trait at lines 84-122 with its doc at 80-83. Watch the `ContentList` import at line 10: after deletion it is used only in doc links (lines 41, 163), so link by full path or drop it from the `use`. `ContentListError` stays (used by `RepositoryError::ContentListError`). Do not remove `RepositoryStats.total_content_lists`.

---

### `crates/paladin-storage/src/sqlite_content_repository.rs` and `mysql_content_repository.rs` (adapter, CRUD)

**Analog:** the sqlite file, lines 648-711 (mysql: helper about 625-632, impl 640+, test about 797-831). Delete exactly: the `unfinished_content_list` helper (648-654), the `impl ContentListRepository for SqliteStore` block (656-711), `assert_refused` (about 826-836), the test `content_list_repository_refuses_every_method_on_sqlite` (about 838-881), and the now-unused `ContentList` (line 6) and `ContentListRepository` (line 8) imports. Do not touch `from_pool` (sqlite line 62, mysql line 66), `migrate()` or `is_up_to_date()`; the `content_lists` DDL stays (RESEARCH Open Question 1). Also edit the doc lines at `crates/paladin-storage/src/lib.rs:53,66`. Remove the impl before the trait so each commit compiles.

---

### `crates/paladin-content/src/adapters/input/file_content_fetcher.rs` (adapter, request-response)

**Analog:** itself. Delete the `INGEST_CONTENT_UNFINISHED` constant (line 16, doc 15), `ingest_content` with its doc (lines 152-196) and the refusal test (about 313-337). Same commit as the trait change in `paladin-ports`, since a trait cannot lose a method while the impl still lists it. Check that `ContentType` and `url::Url` imports stay used by the remaining code and tests (`Url` is, at lines 215 and 247). Leave `get_video_duration`, `get_audio_duration`, `get_image_dimensions` untouched (D-12).

---

### Register: `MIGRATION.md` section 12.2, `.cargo/semver-checks-allowlist.toml`, crate manifests (config, batch)

**Analog:** Phase 61 rows and entries.

**Allowlist entry shape** (`.cargo/semver-checks-allowlist.toml` lines 37-42):
```toml
[[entry]]
crate = "paladin-ports"
lint = "trait_method_added"
migration_row = "paladin-ports | `RunRepositoryPort`"
requirement_id = "FIXES-07"
justification = "..."
```
Use `requirement_id = "ENTITY-07"` or `"ENTITY-08"`. Lint ids come from the measurement, not RESEARCH's predictions. Update the header sentence at lines 26-27 to mention Phase 62.

**12.2 row shape** (header at `MIGRATION.md:22-30`): columns `Crate | Type / Trait | Change | Mitigation | Deliberate-breaking? | Req`. The first backticked identifier of the Type cell forms the key `crate | identifier`. A `Y` row starts the fifth cell with `Y` followed by an em dash. The `N` precedent is the `paladin-ai | MCPClient::server_capabilities` row (`N: ... no allowlist entry`); use that form for the `paladin-storage` and `paladin-content` rows if the measurement shows nothing fires. Do not put a literal `|` inside a backticked cell. Rows go inside `## 12.2` only; section 11 is frozen.

**Crate-wide allow** (`crates/paladin-ports/Cargo.toml` lines 28-40; add the equivalent table to `crates/paladin-core/Cargo.toml`, which has none):
```toml
# FIXES-07 (Phase 61): ... (MIGRATION.md section 12.2, row `paladin-ports | RunRepositoryPort`, mirrored in
# `.cargo/semver-checks-allowlist.toml`). ...
[package.metadata.cargo-semver-checks.lints]
trait_method_added = "allow"
```
Every lint allowed here needs an allowlist entry for that crate.

---

### `tests/entity_rename_guard.rs` (repo-scan test, batch)

**Analog:** itself; `tests/legacy_removal_guard.rs` for the file-scoped "required absent" rule shape.

**Helpers to reuse:** `occurs(haystack, needle, bound_start, bound_end)` (line 308), `generic_hits(line)` (line 318: add `get_node_field_versions` here, assembled with `concat!` or `[..].concat()`; path bans `base::entity::field` and `base::component::element` join the rule-1 path list with `occurs(line, path, false, true)`), `blank_non_code(content)` (line 393: run base-scoped `node_id` / `nid` over its output, so the serde alias string and test literals are exempt by construction), `all_targets()` (line 810), `clean_tree(label)` (line 1013), `plant_one_violation_per_rule()` (line 1058).

**Carve-out to flip** (lines 993-1009): `retained_item_uses()` holds the retained uses; its strings become planted violations, and `clean_tree` stops writing it:
```rust
tree.write("crates/paladin-core/src/base/entity/field.rs", &retained_item_uses())?;
tree.write("crates/paladin-core/src/base/service/field_version_service.rs", &retained_item_uses())?;
```
Replace these with a clean base file containing `#[serde(alias = "node_id")] pub entity_id: u8,` and a `"node_id"` literal that must not report. Keep the graph-sense look-alike in `src/look_alikes.rs`. Rewrite the header doc ("five rules", the retained-items-not-banned lines near 8 and 46-48). House rule (D-00d): commit the planted-defect controls first, record red, then add the rules and record green. Missing `base/` directory or no `.rs` files is a named failure. Do not grow `HISTORY_FILES` to hide hits; instead edit `docs/src/api-reference/stable-api.md:616` and `docs/src/architecture/domain-model.md:212`, which contain the banned path.

---

## Shared Patterns

### Clean break, no shim (D-00b)
**Apply to:** all removal files. No `#[deprecated]`, no alias type, no re-export. The serde read-alias on `FieldVersion.entity_id` is the only carve-out.

### Commit ordering (D-00c, D-05)
**Apply to:** all plans. ADR commit first and Rust-free; removals next (trait and impl together where required); register last in one commit (rows, allowlist entries, crate-wide allows). Keep `cargo check --workspace --all-features --all-targets` green on every commit. The disk is nearly full, so the orchestrator forbids builds here; the executor must free space first.

### Error handling and docs
**Apply to:** reworked `FieldVersionService`. Keep `VersioningError` (`EntityNotFound`, `VersionNotFound`, `StorageError`) from `entity_version_service.rs`; the Phase 55 fences stay. Public items keep rustdoc and doctests; no `unwrap()`/`expect()` in library code; tests return `Result` and use `?` (see the test excerpts above).

### Graph vocabulary frozen (D-00e)
**Apply to:** every rename. Only edit `node_id` inside `field_version_service.rs`. Never touch `platform/container/node_error.rs:126`, `paladin-battalion` or the engine.

## No Analog Found

| File | Role | Reason |
|---|---|---|
| `crates/paladin-core/src/base/entity/field.rs`, `base/component/element.rs` | deleted | Nothing to copy; also remove `pub mod field;` from `base/entity/mod.rs` and `pub mod element;` from `base/component/mod.rs` (leave `action` and `event`). |
| CHANGELOG entries (4 crates + root) | docs | Follow each file's own latest unreleased-section style; read the top of each file when planning. Not analysed here. |
| Docs pages (`stable-api.md:519,615,616`, `domain-model.md:211,212`, `content-processing.md:70`, `design-and-architecture.md:95`, `crates/paladin-core/src/lib.rs:11`, `.github/copilot-instructions.md:55`) | docs | Edits are deletions or rewording; one plan should own `stable-api.md`. |

## Metadata

**Analog search scope:** `crates/paladin-core`, `paladin-ports`, `paladin-storage`, `paladin-content`, `tests/`, `.cargo/`, `.planning/decisions/`, `MIGRATION.md`. RESEARCH.md was read only to line 431 of 535 (the remaining part covers validation and sources, which this map does not need).
**Files scanned:** about 14 read directly.
**Pattern extraction date:** 2026-12-07
