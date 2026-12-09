# Phase 62: Base-Layer Retirement - Research

**Researched:** 2026-12-07
**Domain:** Rust workspace API retirement (a deliberate clean break across four published crates), serde read-alias for one persisted key, std-only repository-scan guard, X-10 register / semver-allowlist bookkeeping
**Confidence:** HIGH on codebase facts (every path and line below was read in the live tree on 2026-12-07); MEDIUM on predicted `cargo-semver-checks` lint ids (the tool is not installed here, so they must be measured, see Open Questions)

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

**Carried forward (decided earlier, not re-opened)**
- **D-00a:** Base-layer Option C was chosen by the owner at scoping (Phase 59 D-03). Options A and B are closed for this milestone.
- **D-00b:** Clean break, no API shim (ADR-0059 / ADR-0060 (a)): no `#[deprecated]` bridge, no type alias, no re-export that keeps a removed name resolvable. The only carve-out is data: a serde read-alias.
- **D-00c:** Every deliberate break gets a `MIGRATION.md` section 12.2 row and, when the row is `Y`, a mirrored `.cargo/semver-checks-allowlist.toml` entry, set-equal in both directions (`make check-migration-allowlist`). Lints are measured by the semver diagnostic on the final tree, never guessed. Shape: removals first, register last, the rows and allowlist entries in one commit (ADR-0060 (j)). CI's `semver` job may be red on the intermediate commits.
- **D-00d:** House rules for guards (Phase 59 D-04): every guard change is proven red on a planted defect before it is shown green; guards are std-only and offline; a missing input is a named failure, never a silently-empty pass.
- **D-00e:** The graph-sense "node" vocabulary is frozen (ADR-0060 (i)). Graph `node_id` uses outside `crates/paladin-core/src/base/` (over a thousand, e.g. `paladin-battalion/src/engine/`) are not touched.

**Field-version service without `Field`**
- **D-01:** `FieldVersionService` is kept and reworked to plain parameters. `create_field_version` takes the field id, the parent entity id and `&value` directly instead of `&Field<T>`; `restore_field_version` goes through the same path and no longer constructs a `Field`. No new public input type is introduced. The Phase 55 fences stay as they are (the typed `VersioningError::EntityNotFound` refusal for an unversioned field's history; a purge of such a field returning `Ok(0)`). Reversibility: costly (a public signature change on a published crate; undoing it is a second break with its own 12.2 row).
- **D-02:** What stays is relabelled as "kept, review closed". Rewrite the `# Retained pending review` section of `crates/paladin-core/src/base/mod.rs` and the rustdoc on `CollectionType` / `Item`, `FieldVersionService` and `CollectionVersionService` to say: kept under Option C (Phase 62, ADR-0067), in-memory only with no persistence, and finishing the content system would be a feature milestone. The "pending review" wording goes. No stability caveat beyond that is added.

**ENTITY-06 confirmation**
- **D-03:** The written confirmation is a new **ADR-0067** in `.planning/decisions/`. It records Option C, the `FieldName` / `FieldSpec` confirmation, and this phase's own supersession of corpus rule X-03 ("deprecations allowed, removals are not") for the removals listed here; a later removal records its own supersession and does not inherit an earlier one (`PROJECT.md` Out of Scope entry, ADR-0060 context). ADR-0060 (g) gets a one-line pointer to it.
- **D-04:** The ADR claims a **successor concept, not a drop-in replacement**. It states that `FieldName` / `FieldSpec` (`crates/paladin-core/src/platform/container/battlefield.rs`) are where named, typed fields live in Paladin now, on graph state; that they are not an API replacement for `Field<T>`; and that no per-entity field value type and no element / edge type is offered. The `MIGRATION.md` row for `Field` says there is no replacement type and that a consumer models the value in its own `Entity<T>` payload. The owner's answers in this discussion (2026-12-07) are the confirmation the ADR records, so it is written as Accepted.
- **D-05:** Ordering is provable: ADR-0067 is plan 62-01, its commit touches no Rust source, and every removal plan depends on it. Verification cites the ADR commit's SHA as an ancestor of the first removal commit.

**Rename targets and persisted keys**
- **D-06:** `node_id` becomes `entity_id` on `FieldVersion`, `FieldVersionHistory` and `FieldVersionComparison`; `get_node_field_versions` becomes `get_entity_field_versions` on both `FieldVersionRepository` and `FieldVersionService`. This matches `EntityVersion.entity_id` (ADR-0060 (e)). The new plain parameter of `create_field_version` (D-01) is also `entity_id`. `Field.nid` disappears with `Field`. Reversibility: costly (public field and method names on a published crate).
- **D-07:** `FieldVersion.entity_id` carries `#[serde(alias = "node_id")]`, the Phase 48 pattern: a document with the old or the new key loads, a document with both is rejected, new writes emit only `entity_id`. A fixture test in the shape of `crates/paladin-core/tests/entity_serde_compat.rs` pins it. Reversibility: one-way (the JSON key of a serialisable public type changes; the read-alias is the migration, and dropping it later would strand any document written with `node_id`).
- **D-08:** The guard rule extends `tests/entity_rename_guard.rs`; no new guard file. The "retained items, not banned" carve-out (`retained_item_uses()` and the clean-tree fixtures that write it) becomes a ban, which closes the bounded exception of ADR-0060 (g). The fixtures that proved "not banned" flip to planted reintroductions shown red.
- **D-09:** Banned set: `get_node_field_versions` workspace-wide; `node_id` and `nid` inside `crates/paladin-core/src/base/` only (file-scoped, so the graph sense is untouched); the paths `base::entity::field` and `base::component::element`, with the two files required absent. The content-crate removals (`ContentListRepository`, `ingest_content`) are **not** guarded; they are left to the compiler and the API-surface gate. Constraint the planner must honour: the base-scoped `node_id` ban has to keep allowing the serde read-alias strings and their compat tests, i.e. `#[serde(alias = "node_id")]` in `entity_version_service.rs` (existing) and `field_version_service.rs` (new, D-07), and the `"node_id"` literals in their tests.

**Ports deletion depth**
- **D-10:** The `ContentListRepository` trait is deleted from `paladin-ports` (`crates/paladin-ports/src/output/repository_port.rs`) together with both impls (`SqliteStore`, `MySqlContentRepository`), their refusal helpers and their two refusal tests. This goes one step past the roadmap's "impls" wording, by owner decision, so no impl-less port is left for Phase 63. The `ContentList` domain type stays: the fetchers and `content_aggregator_service` still use it. Reversibility: costly (a removed public trait on a published crate).
- **D-11:** `ingest_content` is removed from the `ContentIngestionPort` trait; the port keeps `fetch_content` only and keeps its name. `FileContentFetcher` drops its `ingest_content` method, the `INGEST_CONTENT_UNFINISHED` constant and the refusal test. The trait's doc example (`content_input_port.rs`) and the docs pages that describe the port are updated. The root crate's unrelated `ingest_content` in `src/application/services/content/content_ingestion_service.rs` is not touched. Reversibility: costly (a removed required trait method on a published crate).
- **D-12:** `FileContentFetcher`'s `get_video_duration`, `get_audio_duration` and `get_image_dimensions` (always `None`, folded to `0` / `(0, 0)` by the `create_*_content` callers) are left exactly as they are. They are private, sit behind the working `fetch_content` path, and are not part of Option C's named removals.

### Claude's Discretion
- Exact parameter order and names of the reworked `create_field_version`, beyond `entity_id`.
- Whether the `component::element` removal also removes anything else left empty in `base/component/mod.rs` (only the `element` declaration is in scope; `action` and `event` stay).
- How the removal and rename plans are split and sequenced across the four crates, within D-05 and D-00c.
- The exact mechanism by which the guard exempts serde alias strings (D-09 constraint).
- CHANGELOG entry wording per crate, and which docs pages need the port and vocabulary edits.

### Deferred Ideas (OUT OF SCOPE)
- Finishing the content / general-data system (Option A: persisted content lists, a real `ingest_content`, per-item collection diffs, platform-wide revisioning). A feature milestone that needs a PRD first; no design record exists.
- Renaming `ContentIngestionPort` to a fetch-shaped name now that it only fetches. Considered and not taken (D-11); a candidate for whichever milestone next breaks the content ports.
- Removing the three always-`None` media metadata helpers in `FileContentFetcher`, or giving the content types an "unknown" representation instead of `0` / `(0, 0)`. Left as is (D-12).
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| ENTITY-06 | `Battlefield`'s `FieldName` / `FieldSpec` are confirmed in writing as the replacement for the base-layer `Field` and `element` before anything is removed | ADR-0067 is the next free ADR number (PROMOTION.md says "Next free ADR number: 0067", `ls` confirms 0066 is the highest). `FieldName` is at `battlefield.rs:32` (validated newtype, `#[serde(transparent)]`), `FieldSpec` at `battlefield.rs:142` (name, dispatch, default, required, cache). ADR shape, index row, "next free" bump and dated note follow ADR-0066 / ADR-0060 precedent (see Architecture Patterns, Pattern 1). |
| ENTITY-07 | `Field` and `element` removed (Option C); `CollectionType` / `Item` and the two versioning services kept; fenced `ContentListRepository` impls and `ingest_content` deleted in the same break; each with a MIGRATION 12.2 row and allowlist entry | Complete file/line inventory of every site in the four crates plus docs (Standard Stack and Architecture sections), the per-crate semver expectation (which rows will be `Y` and which `N`), and the register mechanics of `scripts/check-migration-allowlist.sh`. |
| ENTITY-08 | Entity-sense identifier renames done on what remains (`node_id` fields, `get_node_field_versions`) and a repository-scan guard rule stops the retired names returning | Rename inventory with line numbers, the serde read-alias recipe (Phase 48 precedent, verified `duplicate field` rejection), and a concrete guard design reusing `blank_non_code`, `occurs` and `ScratchTree` from `tests/entity_rename_guard.rs`. |
</phase_requirements>

## Summary

This is a pure removal-and-rename phase: no new dependency, no new runtime behaviour, no network. All edits are in code the project already owns. The work divides into five independent concerns: (1) a docs-only ADR that must land first; (2) `paladin-ai-core` (`crates/paladin-core`): delete `Field` and the comment-only `element` module, rework `FieldVersionService::create_field_version` / `restore_field_version` to plain parameters, rename `node_id` to `entity_id` with a serde read-alias, rename `get_node_field_versions`, and rewrite the "retained pending review" wording; (3) `paladin-ports` / `paladin-storage` / `paladin-content`: delete the `ContentListRepository` trait with both impls and the `ingest_content` trait method with its one impl; (4) the register (MIGRATION 12.2 rows, allowlist entries, crate-wide semver allows, CHANGELOGs); (5) the guard (`tests/entity_rename_guard.rs`) flipping its carve-out into a ban.

Three findings matter beyond the CONTEXT.md inventory. First, only the **`paladin-ai-core` and `paladin-ports` rows can be `Y`**: `paladin-storage`'s content repositories are behind the non-default `sqlite` / `mysql` features and `SqliteStore` / `MySqlContentRepository` / `FileContentFetcher` are `#[doc(hidden)]`, and `scripts/check-semver.sh` runs `--default-features`, so cargo-semver-checks cannot see those removals. The gate keys on `Y` rows only (an allowlist entry for an `N` row fails set-equality), so those rows follow the `paladin-ai | MCPClient::server_capabilities` precedent (`N`, no allowlist entry). Success criterion 2's phrase "every removal has a row and a mirrored allowlist entry" must therefore be verified as "every row has a row; every `Y` row has an entry". Second, both storage `migrate()` functions still create `content_lists` and `content_list_items` tables and `is_up_to_date()` still checks for them; nothing in D-10 removes them and dropping them would be a schema change, so they stay (flagged in Open Questions). Third, the new guard ban reaches **docs**: `docs/src/api-reference/stable-api.md:616` and `docs/src/architecture/domain-model.md:212` contain the literal `paladin_core::base::entity::field` and will turn the real-tree guard red unless edited in the same change set; neither is in CONTEXT.md's list.

The guard design is straightforward because the harness already has everything needed: `blank_non_code` empties comments and string literals, so a base-scoped `node_id` / `nid` ban run over blanked code needs no special alias exemption at all (the alias string and every `"node_id"` test literal are blanked automatically). The two files being "required absent" is a new existence check.

**Primary recommendation:** Land ADR-0067 as a Rust-free first commit; remove and rename in two parallel crate groups (core; ports+storage+content) with `cargo check --workspace --all-features --all-targets` green at every commit; measure the semver lints once on the final tree with cargo-semver-checks 0.50.0 (the CI pin), write the rows, allowlist entries and crate-wide allows in one register commit; extend the existing guard last, proving each new rule red on a planted defect before green.

## Architectural Responsibility Map

This phase has no browser, SSR, CDN or HTTP tier. Tiers here are the hexagonal layers.

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| `Field<T>` / `element` removal, `FieldVersion*` rework and rename | Core domain (`paladin-ai-core`, `base/`) | none | Base-layer primitives; no consumer outside `base` (re-verified, see Verified Inventory). |
| `ContentListRepository` trait deletion | Ports (`paladin-ports`) | none | Application-layer port trait; its only implementors are the two storage adapters. |
| `ContentListRepository` impl + refusal test deletion | Infrastructure adapter (`paladin-storage`) | none | Adapters implement ports; dependency flows inward, so impls go with or before the trait. |
| `ingest_content` removal | Ports (`ContentIngestionPort`) | Infrastructure adapter (`paladin-content`, `FileContentFetcher`) | Trait method and its sole implementor must change in the same commit (a trait cannot lose a method its impl block still lists). |
| ADR-0067 written confirmation | Planning docs (`.planning/decisions/`) | none | Docs-only; must precede every removal commit (D-05). |
| Register (MIGRATION 12.2, allowlist, crate-wide allows) | Release-gate tooling (`MIGRATION.md`, `.cargo/`, crate manifests) | none | Machine-checked by `scripts/check-migration-allowlist.sh`. |
| Retired-name guard | Repository-scan test (`tests/entity_rename_guard.rs`, root package) | none | std-only integration test over the source tree. |

## Standard Stack

No external package is added, removed or upgraded. `Cargo.lock` should be byte-identical at the end of the phase (a phase-level check worth running: `git diff --exit-code -- Cargo.lock`).

### Core (tools the phase relies on, all already project-sanctioned)
| Tool | Version | Purpose | Why Standard |
|------|---------|---------|--------------|
| `cargo` / `rustc` | 1.97.1 (pinned by `rust-toolchain.toml`) | build, test, clippy, fmt | [VERIFIED: `cargo --version`, `rust-toolchain.toml`] |
| `serde` `#[serde(alias = "...")]` | workspace serde | read-alias for the renamed persisted key | [VERIFIED: used at `entity_version_service.rs:48-49` and `wrapper.rs:61`; both-key rejection (`duplicate field`) pinned by the existing test `entity_version_rejects_both_key_spellings` near `entity_version_service.rs:640-675`] |
| `cargo-semver-checks` | CI pins `0.50.0` (`.github/workflows/ci.yml:460`); latest on crates.io is 0.52.0 | measure which lints fire per crate | [VERIFIED: ci.yml; `cargo search` shows 0.52.0]. Not installed locally. Use 0.50.0 so the measurement matches CI. |
| `scripts/check-migration-allowlist.sh` | n/a | set-equality gate: 12.2 `Y` rows vs allowlist entries, plus crate-wide allow mirror | [VERIFIED: ran it, green on the current tree] |
| `nightly-2026-09-20` | pinned | `make api-surface` baseline (`.project/current-exports.txt`) | [VERIFIED: `rustup toolchain list`] |
| `cargo-audit`, `cargo-deny` | installed | `make security` | [VERIFIED: `~/.cargo/bin`] |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| `blank_non_code` + identifier-bounded match for the base-scoped ban | An explicit allowlist of the alias lines | Rejected: brittle, needs editing whenever a compat test is added; blanking exempts strings and comments by construction. |
| New `FieldVersionInput` struct for `create_field_version` | Plain parameters | Locked out by D-01 (no new public input type). |
| Dropping the empty `content_lists` / `content_list_items` DDL | Leaving it | Dropping is a schema change, not a code removal; out of D-10's stated scope (see Open Question 1). |

**Installation:** none for the project. To measure semver (needed once, in the register plan): `cargo install cargo-semver-checks --version 0.50.0 --locked` (long compile; see Environment Availability for the disk constraint).

## Package Legitimacy Audit

No external package is installed, added to a manifest or changed in `Cargo.lock` by this phase, so there is nothing to run `gsd-tools query package-legitimacy check` against. `cargo-semver-checks` is a developer tool already installed in CI by version pin (`taiki-e/install-action`-style `tool: cargo-semver-checks@0.50.0`) [CITED: `.github/workflows/ci.yml:457-460`]; installing it locally mirrors CI and adds nothing to the dependency graph.

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none

## Architecture Patterns

### System Architecture Diagram

```
                    ADR-0067 (docs only, plan 62-01)            <- must be an ancestor of every
                    Accepted: Option C + FieldName/FieldSpec        removal commit (D-05)
                    successor concept + X-03 supersession
                              |
        +---------------------+----------------------+
        |                                            |
  paladin-ai-core (crates/paladin-core)        paladin-ports <-- paladin-storage (sqlite, mysql)
  base/                                        |                  \-- paladin-content
  - rm entity/field.rs, component/element.rs   ContentListRepository: delete trait,
  - FieldVersionService: plain params          then both impls + refusal helpers + 2 tests
  - node_id -> entity_id (+ serde alias)       ContentIngestionPort: delete ingest_content
  - get_node_field_versions ->                 AND FileContentFetcher::ingest_content,
      get_entity_field_versions                INGEST_CONTENT_UNFINISHED, refusal test
  - rewrite "retained pending review" docs      (same commit: trait and its impl)
        |                                            |
        +---------------------+----------------------+
                              |
        docs + CHANGELOGs (4 crates + root): stable-api.md, domain-model.md,
        content-processing.md, lib.rs docs, port doc example
                              |
        measure semver on FINAL tree (cargo-semver-checks 0.50.0, --default-features,
        --release-type patch, baseline 0.11.1, crate-wide allows off)
                              |
        REGISTER commit: MIGRATION 12.2 rows (Y and N), allowlist entries (Y only),
        crate-wide allows in paladin-core / paladin-ports Cargo.toml, 12.8 checklist
                              |
        tests/entity_rename_guard.rs: carve-out -> ban (red-first on planted defects)
                              |
        closeout: gates, ADR Code Conformance, todo R-18 closed, requirements ticked
```

### Recommended Plan Structure (planner has discretion, D-05 / D-00c fix only the ends)

| Plan | Wave | Content | Depends on |
|------|------|---------|-----------|
| 62-01 | 1 | ADR-0067, `PROMOTION.md` index row + "Next free: 0068" + dated note, one-line pointer in ADR-0060 (g). **No `.rs` file.** | none |
| 62-02 | 2 | `paladin-ai-core`: capture the pre-rename `FieldVersion` fixture first (commit 1), then remove `Field` / `element` and rework signatures (commit 2), then rename + alias + new compat tests + D-02 docs (commit 3). | 62-01 |
| 62-03 | 2 (parallel with 62-02; disjoint files) | Ports + storage + content removals, trait and impl in the same commit per pair. | 62-01 |
| 62-04 | 3 | Docs and CHANGELOGs (all of `stable-api.md`, `domain-model.md`, `content-processing.md`, `design-and-architecture.md:95`, `crates/paladin-core/src/lib.rs:11`). One plan owns `stable-api.md` (it carries both the line 519 and line 615-616 edits) to avoid a merge conflict between 62-02 and 62-03. | 62-02, 62-03 |
| 62-05 | 4 | Register: measure, then one commit with 12.2 rows, allowlist entries, crate-wide allows. | 62-04 |
| 62-06 | 4 | Guard extension (red-first, then green on the real tree). May run beside 62-05 (disjoint files). | 62-02..62-04 |
| 62-07 | 5 | Closeout: full gate run, ADR Code Conformance section, close todo R-18, tick ENTITY-06..08. | all |

Keep `cargo check --workspace --all-features --all-targets` green at every commit; only CI's `semver` job may be red before 62-05 (D-00c).

### Verified Inventory (live tree, 2026-12-07)

CONTEXT.md's `<code_context>` line references all confirmed (small offsets noted). **`paladin-core` = `crates/paladin-core`, published as `paladin-ai-core`.**

**paladin-ai-core**
- Delete `crates/paladin-core/src/base/entity/field.rs` (36 lines) and `crates/paladin-core/src/base/component/element.rs` (30 lines, comment-only). Remove `pub mod field;` from `base/entity/mod.rs` and `pub mod element;` from `base/component/mod.rs` (the `action` and `event` declarations stay). [VERIFIED: read]
- `base/service/field_version_service.rs` (658 lines): import of `Field` at line 12; `node_id` at lines 24 (`FieldVersion`), 54 (`FieldVersionHistory`), 394 (`FieldVersionComparison`); also `node_id` uses at 85-86 (trait param), 213, 277-280 (service method), 311, 337, 509, 513 (history construction), 521-532 (in-memory repo), 639 and 644 (test panic messages); `get_node_field_versions` at lines 84, 276, 280, 521; `create_field_version(&Field<T>)` at 171-177; `Field { fid, nid, value }` literal in `restore_field_version` at 335-339; tests using `Field::new`, `field.fid`, `field.nid` at 590-627. Comment at 275 ("for a specific node") and 506 ("inventing a `node_id`") also need rewording. Doc comment at 100-108 carries the "retained pending the ADR-0060 (g) review" text (D-02). [VERIFIED: read]
- `FieldVersion<T>` derives `Serialize, Deserialize`; `FieldVersionHistory<T>` and `FieldVersionComparison<T>` derive only `Debug, Clone`. The alias applies to `FieldVersion` alone. [VERIFIED: read]
- `base/mod.rs`: module docs at lines 1-26 incl. the `# Retained pending review` section (D-02). [VERIFIED: read]
- **Missed by CONTEXT.md, same D-02 wording:** `base/entity/collection.rs:7` and `:24`, `base/service/collection_versioning_service.rs:108` ("retained pending the ADR-0060 (g) review"). `crates/paladin-core/src/lib.rs:11` lists `Field` in the `base` module summary. [VERIFIED: grep]
- No other file under `crates/`, `src/`, `tests/`, `examples/`, `benches/` references `base::entity::field`, `component::element`, `FieldVersion*` or `get_node_field_versions` (apart from the guard's own fixture strings). `nid` / `node_id` under `base/` outside `field.rs` and `field_version_service.rs` occurs only in `entity_version_service.rs` (alias at 49, doc/comment at 17 and 48, test literals at 654 and 658). [VERIFIED: grep]

**paladin-ports**
- `crates/paladin-ports/src/output/repository_port.rs`: trait at 84-122 with its doc at 80-83. After deletion, `ContentList` (imported at line 10 alongside `ContentListError`) is referenced only in doc-comment intra-links (lines 41 and 163), which rustc reports as an **unused import**: link with the full path or drop the name from the `use`. `ContentListError` stays used by `RepositoryError::ContentListError`. `DateTime, Utc` and `ContentItem` stay used. `RepositoryStats.total_content_lists` and `RepositoryError::ContentListError` remain (no decision removes them). [VERIFIED: read; the unused-import behaviour is [ASSUMED: rustc lint semantics], confirm with the compile]
- `crates/paladin-ports/src/input/content_input_port.rs`: trait at 23-28, doc example at 12-22 calls `source.ingest_content(fetched)` and must become fetch-only (it is a compiled doctest, gated by `check-api-examples`). [VERIFIED: read]

**paladin-storage** (features `sqlite`, `mysql`; no default features)
- `sqlite_content_repository.rs`: import of `ContentListRepository` (line 8) and `ContentList` (line 6; also only used by the impl and the test); helper `unfinished_content_list` at 648-654; impl at 656-711; test helper `assert_refused` at 826-836 and test `content_list_repository_refuses_every_method_on_sqlite` at 838-881. [VERIFIED: read]
- `mysql_content_repository.rs`: same shape: helper at 625-632, impl at 640+, `assert_refused` ~797-806, test ~809+ (`connect_lazy` pool). `MySqlPoolOptions` stays used by `with_config` (line 71). [VERIFIED: read]
- `lib.rs:53` and `:66` doc lines name `ContentListRepository`. [VERIFIED]
- `from_pool` at line 62 (sqlite) and 66 (mysql) stays for Phase 63. [VERIFIED]
- **Missed by CONTEXT.md:** both `migrate()` functions create `content_lists` and `content_list_items` tables (sqlite 577-616, mysql 562-590) and `is_up_to_date()` requires them (sqlite 625, mysql 603); `get_stats` hard-codes `total_content_lists: 0` (sqlite 730, mysql 706). See Open Question 1.

**paladin-content**
- `adapters/input/file_content_fetcher.rs`: constant at 16 (doc at 15), `ingest_content` at 165-196 (doc 152-164), refusal test at 313-337. After removal, `use url::Url` in the test module is still used by the other tests (lines 215, 247). `ContentItem` import stays used by `fetch_content`. File header comment (line 4) still accurate. [VERIFIED: read]
- `FileContentFetcher` is the only implementor of `ContentIngestionPort`; the only caller of the port is `tests/content_ingestion_pipeline.rs`, which imports the trait and calls `fetch_content` only. [VERIFIED: grep]

**Root crate / facade**
- `src/application/services/content/content_ingestion_service.rs` has its own unrelated `ingest_content` (trait + impl, lines 198, 536); untouched (D-11). [VERIFIED]
- `.project/current-exports.txt`, `api_surface_current.txt`, `final-api.txt` hold **only the root `paladin` crate's surface**: they mention `ingest_content` only for the root's own `ContentIngestionService`, and contain no `FieldVersion`, `field::Field`, `element`, `ContentListRepository` or `content_input_port` item (the facade does not re-export `paladin_core::base`; `src/lib.rs:172` says to import from the crates directly). `make api-surface` is therefore expected to stay green with no baseline refresh; run it to confirm. `.project/Milestone_4-.../current-exports.txt` is a historical artifact, not gated. [VERIFIED: grep; the "unchanged" outcome is [ASSUMED] until `make api-surface` is run]

**Docs naming the trimmed surface**
- `docs/src/user-guides/content-processing.md:70` ("it implements `ContentIngestionPort` ... its `fetch_content` takes ...", already fetch-only in substance; adjust wording only if it implies ingestion). `docs/src/api-reference/stable-api.md:519` (port description "Content ingestion use cases"), `:615` (CollectionType "retained pending review") and `:616` (the `Field<T>` row: **delete**). `docs/src/architecture/domain-model.md:211` (reword) and `:212` (`Field<T>` row: **delete**; this literally contains `paladin_core::base::entity::field` and will fail the new ban). `docs/src/appendix/design-and-architecture.md:95` ("Entities: Node, Collection, Field, Message"). `.github/copilot-instructions.md:55` (tree sketch line `field.rs  # Field definitions`; `.github/` is scanned by the guard but this form is not a banned path; optional tidy). [VERIFIED: grep]
- Frozen history, do not edit: `MIGRATION.md` section 11 (M-B-30, M-B-33, M-B-34 mention these items), existing `CHANGELOG.md` entries (root line 58 and 382, `crates/paladin-core/CHANGELOG.md:31,145`, `crates/paladin-content/CHANGELOG.md:22`, `crates/paladin-storage/CHANGELOG.md:31`). The guard skips every `CHANGELOG.md`, `MIGRATION.md`, the allowlist and the two upgrade guides. [VERIFIED: guard `HISTORY_FILES`, `skip_file`]
- `scripts/check-no-stub-panics.sh:7` mentions `ContentListRepository` in a comment only; no change needed and it stays green (no `todo!` / `unimplemented!` is introduced). [VERIFIED]

### Pattern 1: ADR-0067 (docs-only first plan)
**What:** A single ADR, status Accepted, dated 2026-12-07, phase 62 plan 62-01, with headings `Status`, `Context`, `Decision` (lettered subsections as in ADR-0059/0060), `Considered Options`, `Consequences`, `Code Locations`. Content: Option C and its reason; the `FieldName` / `FieldSpec` statement worded as a **successor concept, not a drop-in replacement** (D-04), citing `battlefield.rs:32` and `:142`; the X-03 supersession for this phase's listed removals only (D-03), copying ADR-0060's wording ("A later removal records its own supersession; it does not inherit this one"); the no-shim rule with the serde read-alias as the sole carve-out; the rename list and the one-way note for the alias; the closing of ADR-0060 (g)'s bounded exception; the `ContentListRepository` depth decision (D-10) and the kept `ContentList`. Reversibility lines per decision as the CONTEXT file rates them.
**Index mechanics** (read from `.planning/decisions/PROMOTION.md`): append a `| 0067 | base-layer-retirement | ... |` row after the 0066 row, change "**Next free ADR number: 0067**" to 0068, add a dated note in the same style as the 2026-12-02 notes ("`ls .planning/decisions/0067-*.md` confirmed no other file held the number"), and add a one-line pointer to ADR-0067 at the end of ADR-0060 (g). The ADR cannot truthfully include a measured "Code Conformance" section when written first; use `Code Locations` now and let the closeout plan append a measured `Code Conformance` section (ADR-0059/0060 pattern: "measured at the closeout").
**Verifiability of D-05:** `git log --diff-filter=... -- '*.rs'` on the ADR commit is empty; `git merge-base --is-ancestor <adr-sha> <first-removal-sha>` exits 0.

### Pattern 2: Serde read-alias for `FieldVersion.entity_id` (D-07)
**What:** `#[serde(alias = "node_id")] pub entity_id: Uuid,` exactly as `EntityVersion` does it.
**Fixture order matters:** `crates/paladin-core/tests/fixtures/pre_rename/*.json` "were committed once from the unmodified tree and never hand-edited" (header of `entity_serde_compat.rs`). Capture the `FieldVersion<String>` v0.11 JSON **before** the rename commit by serializing a real value on the unrenamed tree (a throwaway test), commit it as `pre_rename/field_version.json`, then rename. The compat test then asserts: old-key document loads and re-serializes to the same JSON with only `node_id` renamed to `entity_id`; new-key document loads; a document carrying both keys is rejected with an error containing `duplicate field`; new writes contain `entity_id` and not `node_id`. Reuse the file's existing `rename_key`, `reserialized` and `fixture` helpers.
**Example (shape to mirror, from the existing test):**
```rust
// Source: crates/paladin-core/src/base/service/entity_version_service.rs (existing pattern)
let error = serde_json::from_str::<FieldVersion<String>>(&doubled_text)
    .err()
    .ok_or("a record with both `node_id` and `entity_id` was accepted")?;
assert!(error.to_string().contains("duplicate field"));
```

### Pattern 3: Reworked `create_field_version` (D-01)
```rust
// Recommended shape (Claude's discretion on order; entity_id is fixed by D-06).
pub fn create_field_version(
    &self,
    field_id: Uuid,
    entity_id: Uuid,
    value: &T,
    change_type: ChangeType,
    created_by: Option<String>,
    change_summary: Option<String>,
) -> Result<FieldVersion<T>, VersioningError>
```
`self` + six parameters is seven, which stays at clippy's `too_many_arguments` default threshold (warns above seven) [ASSUMED: clippy counts `self`; confirm with `cargo clippy`]. `restore_field_version` becomes `self.create_field_version(field_id, version_to_restore.entity_id, &version_to_restore.field_value, ChangeType::Restored, restored_by, Some(...))`, no `Field` literal. The existing tests need ids (`Uuid::new_v4()`), and **there is currently no test of `restore_field_version`**: add one (it now has a distinct code path and the coverage floor is a workspace figure).

### Pattern 4: Guard extension (D-08, D-09)
All reuse of existing helpers in `tests/entity_rename_guard.rs` [VERIFIED: read]:
1. **`get_node_field_versions` workspace-wide:** add to `generic_hits` (applies to every scanned `.rs/.md/.toml/.yaml/.yml`, skip set unchanged): `occurs(line, "get_node_field_versions", true, true)`. Assemble with `concat!`/`[..].concat()` like the other forbidden strings so the guard file never contains the whole name (the guard file is skipped by name, but the house rule is run-time assembly).
2. **Banned paths `base::entity::field` and `base::component::element`:** add to the rule-1 path list with `occurs(line, path, false, true)` (end boundary so `base::entity::fields` would not match). This is what flags `stable-api.md:616` and `domain-model.md:212` until they are edited.
3. **Two files required absent:** new existence check for `crates/paladin-core/src/base/entity/field.rs` and `.../component/element.rs` (a present file is a named violation).
4. **`node_id` and `nid` inside `crates/paladin-core/src/base/` only:** walk every `.rs` file under that directory (directory-scoped, so a new file is covered), pass the content through `blank_non_code`, and match `occurs(line, "node_id", true, true)` and `occurs(line, "nid", true, true)`. Because `blank_non_code` empties string literals and drops comments, `#[serde(alias = "node_id")]`, the compat tests' `"node_id"` literals and doc text are exempt by construction, which satisfies the D-09 constraint without a special case. The directory missing, or holding no `.rs` file, is a named failure (house rule).
5. **Carve-out flip:** `retained_item_uses()` (line 995) and its two `clean_tree` writes (the `field.rs` and `field_version_service.rs` writes around 1020-1027) must go; the clean tree must write neither retired file. The strings in `retained_item_uses()` become planted violations in `plant_one_violation_per_rule()`. Add a clean-tree look-alike proving the alias passes: a base file containing `#[serde(alias = "node_id")] pub entity_id: u8,` and a test literal `"node_id"`, expecting no report. Keep the existing graph-sense look-alike `let node_id = 1;` in `src/look_alikes.rs` (outside `base/`, not reported).
6. Rewrite the header doc comment (it says "five rules" and lines 8 and 46-48 say the retained items are not banned) and `all_targets()` / `expected_reports_for_removal()` if a new scoped target is added.
7. Red-first evidence (D-00d): commit the planted-defect controls first, run `cargo test --test entity_rename_guard` and record the failure, then add the rules and record green. Planted cases to show red: a base file declaring `pub node_id: Uuid`, `pub nid: Uuid`, a call `get_node_field_versions(` in a `.md` and a `.rs`, a restored `field.rs` / `element.rs`, a doc mentioning `base::entity::field`.

### Pattern 5: Register commit (D-00c; ADR-0060 (j))
**Mechanics read from `scripts/check-migration-allowlist.sh`:** a row is keyed `crate | first backticked identifier of the Type cell`; the crate cell is the published package name; a `Y` marker is found by scanning fields 6..NF for `Y` or `Y` followed by space, em dash or hyphen; the allowlist side keys on `migration_row = "crate | type"` (dedup), and every lint allowed crate-wide in a crate's `[package.metadata.cargo-semver-checks.lints]` must appear in at least one allowlist entry for that crate. Avoid a literal `|` inside a backticked cell (the script documents a precedent row it had to work around). Ids shape: `crate = "paladin-ai-core"`, `lint = "..."`, `migration_row = "paladin-ai-core | Field"`, `requirement_id = "ENTITY-07"`, `justification = "..."` (see the current two entries in `.cargo/semver-checks-allowlist.toml`).

**Expected rows (key per `crate | identifier`; lint ids are predictions to be replaced by the measurement):**

| Crate | Type cell identifier | Break | Expected Y/N | Expected lint ids [ASSUMED until measured] |
|-------|----------------------|-------|--------------|--------------------------------------------|
| `paladin-ai-core` | `Field` | struct and its module removed; no replacement type, model the value in your own `Entity<T>` payload (D-04) | Y | `struct_missing`, `module_missing` |
| `paladin-ai-core` | `element` | comment-only module removed | Y | `module_missing` |
| `paladin-ai-core` | `FieldVersionService` | `create_field_version` takes plain parameters; `get_node_field_versions` becomes `get_entity_field_versions` | Y | `method_parameter_count_changed`, `inherent_method_missing` |
| `paladin-ai-core` | `FieldVersionRepository` | trait method renamed | Y | `trait_method_missing`, `trait_method_added` |
| `paladin-ai-core` | `FieldVersion` | `node_id` becomes `entity_id` (JSON read-alias keeps old documents loading) | Y | `struct_pub_field_missing`, `constructible_struct_adds_field` |
| `paladin-ai-core` | `FieldVersionHistory` | `node_id` becomes `entity_id` | Y | same two |
| `paladin-ai-core` | `FieldVersionComparison` | `node_id` becomes `entity_id` | Y | same two |
| `paladin-ports` | `ContentListRepository` | trait removed | Y | `trait_missing` |
| `paladin-ports` | `ContentIngestionPort` | required method `ingest_content` removed | Y | `trait_method_missing` |
| `paladin-storage` | `SqliteStore` | `ContentListRepository` impl and refusals removed (feature `sqlite`) | N | none visible: feature-gated, doc-hidden |
| `paladin-storage` | `MySqlContentRepository` | same (feature `mysql`) | N | none visible |
| `paladin-content` | `FileContentFetcher` | `ingest_content` and its refusal removed | N | none visible: `#[doc(hidden)]` |

Lint ids seen in this repo's history for comparable breaks: `struct_missing`, `module_missing`, `trait_missing`, `struct_pub_field_missing`, `inherent_method_missing`, `method_parameter_count_changed`, `constructible_struct_adds_field` [VERIFIED: `git show 9e4fb90:.cargo/semver-checks-allowlist.toml`; ADR-0060 (h)]. `trait_method_missing` and `trait_method_added` are expected from the tool's catalogue but are not in this repo's history: [ASSUMED].

**Crate-wide allows:** `crates/paladin-core/Cargo.toml` has no `[package.metadata.cargo-semver-checks.lints]` table today (create it, with the comment convention used in `crates/paladin-ports/Cargo.toml` and `crates/paladin-eval/Cargo.toml`); `crates/paladin-ports/Cargo.toml` already allows `trait_method_added` (Phase 61) and gains whichever of `trait_missing` / `trait_method_missing` the measurement reports. Every allowed lint needs an allowlist entry for that crate. Existing Phase 61 entries and rows stay untouched (the gate must still list `paladin-ports | RunRepositoryPort` and `paladin-eval | RunStatusValue`).

Also record in the register commit: a 12.8 upgrade-checklist item per consumer-facing break, and (optional) a 12.1 or 12.4 note that the Phase 55 refusal behaviours (11.1 M-B-30, M-B-33) no longer exist because the methods are gone, and that the empty `content_lists` tables are left in place (12.4). Section 11 rows are frozen and are only cross-referenced, never edited.

### Anti-Patterns to Avoid
- **A deprecated bridge, type alias or re-export** for any removed name (D-00b). The serde alias is the single carve-out and keeps no Rust name resolvable.
- **Guessing lint ids** in rows or allowlist entries (D-00c); an allowlist entry for an `N` row (or for a lint that does not fire) breaks set-equality.
- **Renaming graph-sense `node_id`** anywhere outside `crates/paladin-core/src/base/` (D-00e). The `node_id` on `NodeError` (`platform/container/node_error.rs:126`), the engine and the trace types stay.
- **Editing the guard to pass instead of fixing the source** ("A hit is fixed at its source; it is never silenced by growing that set", guard header). Do not extend `HISTORY_FILES` or `SKIPPED_DOT_DIRECTORIES` to hide the two docs lines.
- **Removing a trait method and its impl in separate commits** (does not compile). Per pair: either impls first then trait (`ContentListRepository`, impl removal compiles while the trait still exists), or both together (`ContentIngestionPort::ingest_content`).
- **Re-serialising the fixture by hand.** Capture it from the unrenamed tree.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Old-key JSON compatibility | A custom `Deserialize` or JSON pre-rewriter | `#[serde(alias = "node_id")]` | Already the project's decision (ADR-0060 Considered Options); serde rejects a document with both keys with `duplicate field`, which is exactly the required behaviour. |
| Exempting alias strings from the new ban | A hard-coded list of allowed lines | `blank_non_code` over each base file | Exists in the guard; strings and comments are blanked by construction. |
| Walking the tree, scratch trees, positive controls | A second harness | `scan`, `ScratchTree`, `clean_tree`, `plant_one_violation_per_rule` in `tests/entity_rename_guard.rs` | D-08: extend, no new guard file. |
| Which semver lints fire | Reasoning about lint ids | `cargo semver-checks check-release --package <pkg> --default-features --baseline-version 0.11.1 --release-type patch` on the final tree | The tool is the only authority; Phase 48 measured the same way. |
| Register consistency | Eyeballing rows against entries | `./scripts/check-migration-allowlist.sh` (`make check-migration-allowlist`) | Offline, set-equal both directions, plus crate-wide allow mirror. |

**Key insight:** every mechanism this phase needs already exists in the repository from Phases 44, 48, 59 and 61; the work is applying them, not inventing new ones.

## Runtime State Inventory

This is a removal / rename phase, so each category is answered explicitly.

| Category | Items Found | Action Required |
|----------|-------------|------------------|
| Stored data | `FieldVersion` has **no persistence adapter in the tree** (only `InMemoryFieldVersionRepository`) [VERIFIED: read], but `FieldVersion<T>` derives `Serialize` / `Deserialize`, so an external consumer may have written JSON with the key `node_id`. Content lists were **never persisted** (every method refused, M-B-30). The SQLite and MySQL schemas do contain `content_lists` and `content_list_items` tables created by `migrate()` (always empty) | The serde read-alias on `FieldVersion.entity_id` is the data migration (one-way, D-07); no data migration for lists. **Code edit, not data migration:** none for the empty tables because they are untouched (Open Question 1). |
| Live service config | None. No external service, UI-held configuration, workflow or dashboard references `Field`, `element`, `ContentListRepository`, `ingest_content` or the renamed identifiers (the removed items never had a config surface). | None, verified by grep over `crates`, `src`, `docs`, `.github`, `scripts`, `docker`, `k8s`. |
| OS-registered state | None. No scheduled task, systemd unit, launchd plist or pm2 entry embeds these names. | None. |
| Secrets / env vars | None. No env var or secret key is named after the retired items. | None. |
| Build artifacts / installed packages | `target/` (56 GB) holds stale compiled artifacts; nothing installed globally carries the names. The generated rustdoc and `.project/current-exports.txt` carry **root-crate surface only** and mention none of the removed items. `.project/Milestone_4-.../current-exports.txt` lists `Field` / `element` but is a historical file the gate does not read. | None required; run `make api-surface` once to confirm the baseline stays unchanged. |

**The canonical question** (after every file is updated, what runtime systems still carry the old string?): only (a) any externally persisted `FieldVersion` JSON with `node_id` (handled by the alias) and (b) the two empty content-list tables in existing SQLite / MySQL databases (deliberately retained).

## Common Pitfalls

### Pitfall 1: `unused_imports` after the trait deletion
**What goes wrong:** `cargo clippy -D warnings` fails after the removals. In `paladin-ports/src/output/repository_port.rs` `ContentList` is imported but now only named in doc intra-links; in both storage files the `ContentList` and `ContentListRepository` imports go unused.
**Why it happens:** rustc does not count intra-doc link use as use [ASSUMED: lint semantics].
**How to avoid:** in the ports file, either link with the full path (`[`ContentList`](paladin_core::platform::container::content_list::ContentList)`) or drop the name from the `use` and keep `ContentListError`; in storage, remove `ContentList` (sqlite line 6, mysql line 6) and `ContentListRepository` (line 8 of each) from the imports. `DateTime`, `Utc`, `Uuid`, `ContentItem`, `TextContent`, `MySqlPoolOptions` all remain used.
**Warning signs:** `unused import` on the first `cargo check -p paladin-ports -p paladin-storage --all-features`.

### Pitfall 2: The new guard turns docs red
**What goes wrong:** the guard scans `.md` files, so `docs/src/api-reference/stable-api.md:616` and `docs/src/architecture/domain-model.md:212` fail the real-tree test as soon as the path ban lands.
**How to avoid:** delete those two rows (and reword the adjacent `CollectionType` rows, D-02) in the same change set or earlier than the guard plan; do not add the files to the skip set.

### Pitfall 3: Fixture captured after the rename
**What goes wrong:** a `field_version.json` fixture produced from the renamed tree proves nothing about old documents.
**How to avoid:** capture it in a commit that precedes the rename and touches only the fixture file; reference that commit in the plan summary.

### Pitfall 4: Allowlist entry for an `N` row, or an `N` where the tool fires
**What goes wrong:** `make check-migration-allowlist` fails ("entry has no matching Y row" or "Y row has no entry"), or CI's `semver-checks` stays red after the register commit.
**How to avoid:** measure per crate on the final tree; mark `Y` only where a lint fires (expected: `paladin-ai-core`, `paladin-ports`); `paladin-storage` and `paladin-content` rows are `N` with a justification stating feature-gated / doc-hidden, no allowlist entry. If the tool surprises (for example it does flag `paladin-content`), follow the measurement.

### Pitfall 5: Renaming too much
**What goes wrong:** a workspace-wide replace of `node_id` rewrites graph-sense identifiers in `paladin-battalion` and `platform/container/node_error.rs` (D-00e).
**How to avoid:** edit only `field_version_service.rs` (and the prose in it); the base-scoped guard and the compiler catch the rest.

### Pitfall 6: Phase 63 inheritance
**What goes wrong:** `from_pool` is still in the two storage files (lines 62 and 66) and must stay; a careless "delete the content repository half" over-deletes. `ContentRepository`, `MigrationManager`, `SqlStore`, `TransactionManager` impls all stay.
**How to avoid:** the deletion set per storage file is exactly: helper fn, `impl ContentListRepository`, `assert_refused`, and the one refusal test, plus the two imports.

### Pitfall 7: Disk space
**What goes wrong:** the workspace is on a volume with ~151 MB free (`/dev/vda` 100% used, `target/` is 56 GB). An `--all-features --all-targets` build or a `cargo install cargo-semver-checks` can fail with ENOSPC mid-run and leave partial artifacts.
**How to avoid:** the executor should free space first (for example `cargo clean -p <crate>` of stale outputs, or prune `target/semver-checks/`), and set `SEMVER_PRUNE_LOCAL_CACHE=1` when running `scripts/check-semver.sh` (documented in the Makefile).

## Code Examples

### Reworked restore path (no `Field` literal)
```rust
// Source: derived from crates/paladin-core/src/base/service/field_version_service.rs:322-347
pub fn restore_field_version(
    &self,
    field_id: Uuid,
    version_number: u32,
    restored_by: Option<String>,
) -> Result<FieldVersion<T>, VersioningError> {
    let version_to_restore = self
        .repository
        .get_field_version(field_id, version_number)?
        .ok_or_else(|| VersioningError::VersionNotFound(format!("{}:{}", field_id, version_number)))?;
    self.create_field_version(
        field_id,
        version_to_restore.entity_id,
        &version_to_restore.field_value,
        ChangeType::Restored,
        restored_by,
        Some(format!("Restored from version {}", version_number)),
    )
}
```

### Fetch-only port doc example
```rust
// Source: derived from crates/paladin-ports/src/input/content_input_port.rs:14-22
/// ```rust
/// use paladin_ports::input::content_input_port::ContentIngestionPort;
/// use paladin_core::platform::container::content::ContentItem;
///
/// fn fetch(source: &dyn ContentIngestionPort, item: ContentItem) -> Result<ContentItem, String> {
///     source.fetch_content(item)
/// }
/// ```
```

### Measuring the semver lints (register plan; once, on the final tree)
```bash
# Matches scripts/check-semver.sh (baseline 0.11.1, patch, default features); crate-wide allows
# temporarily removed so every lint shows. One crate at a time; set SEMVER_PRUNE_LOCAL_CACHE=1
# on a small disk.
cargo semver-checks check-release --package paladin-ai-core --default-features \
    --baseline-version 0.11.1 --release-type patch
cargo semver-checks check-release --package paladin-ports   --default-features \
    --baseline-version 0.11.1 --release-type patch
cargo semver-checks check-release --package paladin-storage --default-features \
    --baseline-version 0.11.1 --release-type patch   # expected: nothing fires (features off)
cargo semver-checks check-release --package paladin-content --default-features \
    --baseline-version 0.11.1 --release-type patch   # expected: nothing fires (doc-hidden)
```
(The tool is not installed here, so the flags are copied from the header of `scripts/check-semver.sh`. Do not trust the "expected" comments; they are predictions.)

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Base-layer items "retained pending review" (ADR-0060 (g)) | Option C: `Field` / `element` retired, the rest "kept, review closed" (ADR-0067) | This phase | Docs wording and the guard carve-out flip. |
| Fenced stubs returning typed refusals (Phase 55, M-B-30 / M-B-33) | Deleted outright (trait, impls, method) | This phase | Frozen section-11 rows become history; section 12 carries the breaks. |
| X-10 register read from section 11.2 | Read from section 12.2 only (Phase 59 GATE-01 / GATE-02) | Phase 59 | Rows go in `## 12.2`; the heading contract is enforced. |

**Deprecated / outdated:** `.cargo/semver-checks-allowlist.toml` is currently two entries (Phase 61); the header comment says "Phase 61 adds entries..." and will need one sentence for Phase 62.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | The expected lint ids (`trait_method_missing`, `trait_method_added`, and the exact set per crate) | Pattern 5 | Wrong allowlist / crate-wide allow entries; mitigated because D-00c requires measuring and the gate fails loudly. |
| A2 | `paladin-storage` and `paladin-content` removals produce no semver-checks lint (feature-gated, `#[doc(hidden)]`), so their rows are `N` | Summary, Pattern 5 | If the tool does fire, those rows become `Y` and need entries; measurement settles it. |
| A3 | rustc reports an import used only by intra-doc links as unused | Pitfall 1 | Harmless either way; the fix (use full-path links) is safe in both cases. |
| A4 | clippy's `too_many_arguments` threshold counts `self`, so seven is fine | Pattern 3 | One `#[allow]`-free alternative: group nothing (D-01 forbids an input type), so a lint hit would need an explicit `#[allow(clippy::too_many_arguments)]` with a reason. |
| A5 | `make api-surface` stays unchanged (root-crate surface only) | Verified Inventory | If it moves, `make api-surface-update` plus a CHANGELOG entry (CLAUDE.md rule). |
| A6 | cargo-semver-checks 0.50.0 (CI pin) is installable here on the available disk | Environment Availability | Fall back to CI's `Semver Checks` job output as the measurement source. |

## Open Questions (RESOLVED)

1. **The empty `content_lists` / `content_list_items` tables.** RESOLVED: left untouched in Phase 62 (the DDL in both `migrate()` functions, `is_up_to_date()`'s check, `get_stats`' `total_content_lists: 0`, `RepositoryStats.total_content_lists` and `RepositoryError::ContentListError`), recorded in ADR-0067 Consequences (plan 62-01) and MIGRATION.md 12.4 (plan 62-06); Phase 63 or a later phase decides. Plan 62-04 asserts the DDL and stats lines are unchanged; plan 62-08 re-checks it from history.
   - What we know: both `migrate()` functions still create them and `is_up_to_date()` requires them; `get_stats` reports `total_content_lists: 0`; `RepositoryStats.total_content_lists` and `RepositoryError::ContentListError` are public.
   - What's unclear: whether the owner wants the DDL and the stats field retired too. D-10 deletes the trait, impls, helpers and tests only; dropping tables is a persistence change (12.4) and a data decision.
   - Recommendation: leave all of it untouched in Phase 62, say so in the ADR consequences and the 12.4 section ("no schema change; two empty tables remain"), and let Phase 63 (which migrates what remains) or a later phase decide. Confirm with the owner only if the planner wants it removed.
2. **Does the semver tool flag `FileContentFetcher` / the storage types?** RESOLVED: measured in plan 62-06 on the final tree, per D-00c; the measured result, not prediction A2, decides each row's `Y` / `N`. Predicted no (A2); settled by the measurement in plan 62-06. If disk or network blocks a local run, take the numbers from CI's `Semver Checks` job on the register commit.
3. **Does anything compile `ContentIngestionPort` implementors outside the workspace?** RESOLVED: by the register row's mitigation text. The `paladin-ports | ContentIngestionPort` MIGRATION.md 12.2 row (plan 62-06) tells implementors to delete their method. Not knowable; the register row's mitigation tells implementors to delete the method.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| `cargo` / `rustc` | everything | yes | 1.97.1 | none needed |
| `nightly-2026-09-20` | `make api-surface` | yes | pinned | none needed |
| `cargo-semver-checks` | register measurement (D-00c) | **no** | latest 0.52.0 on crates.io, CI pins 0.50.0 | `cargo install cargo-semver-checks --version 0.50.0 --locked`, or read CI's `Semver Checks` job on the register commit |
| `cargo-audit`, `cargo-deny` | `make security` | yes | installed | none needed |
| `cargo-llvm-cov` | coverage floor (82% workspace) | no | n/a | CI's `coverage` job gates it; not runnable locally |
| `python3` + `tomllib` | `check-migration-allowlist.sh` | yes | `/usr/local/bin/python3` | none needed |
| `awk`, `comm`, `grep` | same | yes | system | none needed |
| Free disk space | builds, semver install | **marginal** | 151 MB free on a 252 GB volume (`target/` is 56 GB) | clean stale `target/` content before `--all-features --all-targets` and before installing the tool |
| Docker services (Redis, MinIO) | not needed by this phase | n/a | n/a | n/a |

**Missing dependencies with no fallback:** none.
**Missing dependencies with fallback:** `cargo-semver-checks` (install or use CI output); `cargo-llvm-cov` (CI-only).

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust built-in test harness (`cargo test`), plus offline shell / awk / python gate scripts |
| Config file | `Cargo.toml` per crate; root integration tests under `tests/`; no extra framework config |
| Quick run command | `cargo test -p paladin-ai-core --lib base::service::field_version_service` |
| Full suite command | `cargo test --workspace` then `make check-gates` |

### Phase Requirements to Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| ENTITY-06 | ADR-0067 exists, status Accepted, names `FieldName` and `FieldSpec` as a successor concept, committed before any removal and touching no `.rs` | scripted check | `test -f .planning/decisions/0067-*.md && grep -q 'FieldSpec' .planning/decisions/0067-*.md && grep -q '^Accepted' .planning/decisions/0067-*.md`; ordering: `git merge-base --is-ancestor <adr-sha> <first-removal-sha>`; no Rust: `git show --name-only --format= <adr-sha> -- '*.rs'` prints nothing | Wave 0: ADR file new |
| ENTITY-07 | `Field` and `element` gone; files absent | integration (guard) + compiler | `cargo test --test entity_rename_guard` ; `test ! -e crates/paladin-core/src/base/entity/field.rs && test ! -e crates/paladin-core/src/base/component/element.rs` | extends existing guard |
| ENTITY-07 | workspace builds with every feature after the break | build | `cargo check --workspace --all-features --all-targets` | existing |
| ENTITY-07 | `FieldVersionService` works with plain parameters; restore preserves `entity_id` and fences hold | unit | `cargo test -p paladin-ai-core --lib base::service::field_version_service` | tests exist, rewrite + add restore test (Wave 0) |
| ENTITY-07 | `ContentListRepository` and `ingest_content` gone, `fetch_content` still works | build + integration | `cargo check -p paladin-ports -p paladin-storage -p paladin-content --all-features --all-targets` ; `cargo test -p paladin-content --lib` ; `cargo test --features content-processing --test content_ingestion_pipeline` ; `cargo test -p paladin-ports --doc` | existing; two refusal tests and one fetcher refusal test deleted |
| ENTITY-07 | rows and entries reconcile | gate | `./scripts/check-migration-allowlist.sh` | existing |
| ENTITY-07 | semver diagnostic matches the register (after register commit) | gate | `./scripts/check-semver.sh --package paladin-ai-core` (and `paladin-ports`, `paladin-storage`, `paladin-content`) | existing; needs the tool |
| ENTITY-07 | public-surface baseline unchanged (or refreshed with CHANGELOG) | gate | `make api-surface` | existing |
| ENTITY-08 | old `node_id` key loads, new key loads, both rejected, new writes emit only `entity_id` | integration + unit | `cargo test -p paladin-ai-core --test entity_serde_compat` ; `cargo test -p paladin-ai-core --lib base::service::field_version_service` | `fixtures/pre_rename/field_version.json` and new tests: Wave 0 |
| ENTITY-08 | guard fails when a retired name returns, shown red on planted reintroductions | integration | `cargo test --test entity_rename_guard` (planted-defect controls red first, then green) | extends existing guard |
| ENTITY-08 | graph-sense `node_id` untouched | build + guard | `cargo check --workspace --all-features --all-targets` ; `git diff --stat -- crates/paladin-battalion crates/paladin-core/src/platform` shows no change | existing |

### Sampling Rate
- **Per task commit:** the matching quick command above for the crate touched, plus `cargo fmt --check`.
- **Per wave merge:** `cargo check --workspace --all-features --all-targets`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --test entity_rename_guard`.
- **Phase gate:** `make clean-code`, `cargo test --workspace` (known baseline: two sandbox-dependent failures were recorded in Phase 48, `run_api_wiring::tests::build_run_api_persists_*`; compare against the pre-phase baseline, do not count them as regressions), `make doc-check`, `make check-api-examples`, `make check-gates` (includes `check-migration-allowlist` and `check-no-stub-panics`), `make api-surface`, `make security` (needs `cargo-audit` / `cargo-deny`, installed), `git diff --exit-code -- Cargo.lock`.

### Wave 0 Gaps
- [ ] `crates/paladin-core/tests/fixtures/pre_rename/field_version.json`: captured from the unrenamed tree in its own commit.
- [ ] Tests in `crates/paladin-core/tests/entity_serde_compat.rs` (old key loads and round-trips, new key loads, both keys rejected, new write has no `node_id`) and an inline both-keys test in `field_version_service.rs` like `entity_version_rejects_both_key_spellings`.
- [ ] A `restore_field_version` test (none exists) and rewritten `test_field_version_creation` / `test_field_version_history` using plain ids.
- [ ] Guard planted-defect controls for each new rule (red before the rules exist), plus the clean-tree alias look-alike.
- [ ] The ADR file and its `PROMOTION.md` row.
No framework install is needed.

## Security Domain

`security_enforcement` is not set to `false` in `.planning/config.json`, so this section applies. The phase removes code and renames identifiers; it adds no network surface, credential handling, cryptography or parsing of untrusted input beyond one serde attribute.

### Applicable ASVS Categories
| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | n/a |
| V3 Session Management | no | n/a |
| V4 Access Control | no | n/a |
| V5 Input Validation | marginal | `FieldVersion` deserialisation stays a typed serde derive; the alias adds no custom parsing and a document with both keys is rejected (`duplicate field`) rather than merged, so there is no ambiguity to exploit. |
| V6 Cryptography | no | `FieldVersionService` hashes content with `sha2` / `blake3` / std `DefaultHasher` for change detection only (existing code, unchanged, not a security control). |

### Known Threat Patterns for this change
| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Ambiguous old/new key in a persisted document (data confusion) | Tampering | serde `alias` rejects both-keys documents; pinned by test (D-07). |
| Guard silently passing because its input is missing | Repudiation of a gate | Named failure when the base directory or a target is absent (D-00d). |
| A removed refusal path replaced by silent success | Integrity | Nothing replaces the removed methods; there is no code left that could return `Ok(())` for an unperformed ingestion (the original FIXES-02 hazard). |

Project controls still apply: run `make security` and `cargo clippy -- -D warnings` on the changed code; the manual credential-handling review in `.github/instructions/security.instructions.md` has nothing to review here (no key, response body or redirect handling is touched). There is no Rust SAST that gates a merge (CodeQL advisory only; Snyk must not be reintroduced).

## Project Constraints (from CLAUDE.md)

- TDD red-green-refactor; **82% workspace line coverage floor** (ADR-0006, CI `coverage` job, not runnable locally); all public APIs need doc tests (the reworked `FieldVersionService` example and the fetch-only `ContentIngestionPort` example must compile).
- Dependencies flow inward only (core, then ports, then adapters): removals must not introduce an import from an outer layer.
- Ubiquitous language: Medieval Military terms in code and docs; `Entity<T>` is deliberately generic; **"node" means only a WarGraph / Campaign vertex (ADR-0060)**, which is precisely why the `node_id` entity-sense identifiers are being renamed.
- Before committing a parent task: `cargo test`, `cargo fmt --check`, `cargo clippy`, `make api-surface` (refresh with `make api-surface-update` plus a CHANGELOG entry only for an intentional public-surface change). Conventional-commit messages; stop after each major task and wait for go-ahead.
- No `unwrap()` / `expect()` / `panic!` in library code (existing test code may keep them); prefer borrowing over cloning (note `create_field_version` takes `&T`).
- Security: `make security` and `cargo clippy -- -D warnings`; CodeQL advisory-only; do not reintroduce Snyk.
- `scripts/check-no-stub-panics.sh` must stay green (no `todo!` / `unimplemented!`).
- Commits end with the attribution lines supplied by the harness.

## Sources

### Primary (HIGH confidence)
- Live tree reads and greps on 2026-12-07: `crates/paladin-core/src/base/**`, `crates/paladin-ports/src/{input,output}/*`, `crates/paladin-storage/src/{sqlite,mysql}_content_repository.rs` and `lib.rs`, `crates/paladin-content/src/adapters/input/file_content_fetcher.rs`, `tests/entity_rename_guard.rs`, `crates/paladin-core/tests/entity_serde_compat.rs`, `scripts/check-migration-allowlist.sh`, `scripts/check-semver.sh`, `.cargo/semver-checks-allowlist.toml`, `MIGRATION.md` 12.x, `crates/paladin-{ports,eval}/Cargo.toml`, `Makefile`, `.github/workflows/ci.yml`.
- `.planning/decisions/0059`, `0060`, `0066`, `PROMOTION.md`; `.planning/milestones/v0.11.1-phases/55-.../55-BASE-LAYER-REVIEW.md` (Option C definition and caller re-check).
- `./scripts/check-migration-allowlist.sh` run on the current tree: green.
- `cargo search cargo-semver-checks`: 0.52.0 on the registry.

### Secondary (MEDIUM confidence)
- Lint-id history from `git show 9e4fb90:.cargo/semver-checks-allowlist.toml` and ADR-0060 (h) (Phase 48 measurement with cargo-semver-checks 0.50.0).

### Tertiary (LOW confidence)
- A partial GitHub listing of the `cargo-semver-checks` lint catalogue (first page only; the API listing was blocked in this session). Lint ids not seen in this repo's history are marked [ASSUMED].

Note: no Context7 or web research was needed for library behaviour; every API touched (serde `alias`, std) is already exercised in-tree, and the one tool that could not be run (cargo-semver-checks) is flagged for measurement. The research-plan / research-store seam was not used because no external documentation lookup was performed.

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH, no new packages; tooling versions read from the repo and `rustup`.
- Architecture / inventory: HIGH, every path and line read in the live tree.
- Semver row classification (Y vs N and the exact lint ids): MEDIUM, predicted from lint semantics and repo history, must be measured.
- Pitfalls: HIGH for the repo-specific ones (guard scanning docs, fixture ordering, disk), MEDIUM for compiler-lint nuances (A3, A4).

**Research date:** 2026-12-07
**Valid until:** about 30 days for the structure; re-verify line numbers if Phase 60, 61 follow-ups or Phase 63 touch `paladin-storage` or `tests/entity_rename_guard.rs` first.
