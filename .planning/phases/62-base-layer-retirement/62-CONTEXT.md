# Phase 62: Base-Layer Retirement - Context

**Gathered:** 2026-12-07
**Status:** Ready for planning

<domain>
## Phase Boundary

Retire the unfinished content / general-data base layer under Option C of
`55-BASE-LAYER-REVIEW.md` (ENTITY-06, ENTITY-07, ENTITY-08):

- Confirm in writing, before anything is removed, that `Battlefield`'s `FieldName` / `FieldSpec`
  are the successor to the base-layer `Field` and `element`.
- Remove `Field<T>` and the comment-only `component::element` module from `paladin-core`; delete
  the fenced `ContentListRepository` surface and `ingest_content` in the same break.
- Keep `CollectionType` / `Item`, `FieldVersionService` and `CollectionVersionService`, and say
  plainly what they are.
- Rename the entity-sense identifiers on what remains and add a repository-scan guard rule that
  fails when a retired name returns.

All of this lands before Phase 63 (`sqlx` 0.9), because `from_pool` lives in the content
repositories this phase trims. Finishing the content system (Option A) is a feature milestone and
out of scope. The removals span four published crates: `paladin-ai-core` (`crates/paladin-core`),
`paladin-ports`, `paladin-content`, `paladin-storage`.

</domain>

<decisions>
## Implementation Decisions

### Carried forward (decided earlier, not re-opened)
- **D-00a:** Base-layer Option C was chosen by the owner at scoping (Phase 59 D-03). Options A
  and B are closed for this milestone.
- **D-00b:** Clean break, no API shim (ADR-0059 / ADR-0060 (a)): no `#[deprecated]` bridge, no
  type alias, no re-export that keeps a removed name resolvable. The only carve-out is data: a
  serde read-alias.
- **D-00c:** Every deliberate break gets a `MIGRATION.md` section 12.2 row and, when the row is
  `Y`, a mirrored `.cargo/semver-checks-allowlist.toml` entry, set-equal in both directions
  (`make check-migration-allowlist`). Lints are measured by the semver diagnostic on the final
  tree, never guessed. Shape: removals first, register last, the rows and allowlist entries in
  one commit (ADR-0060 (j)). CI's `semver` job may be red on the intermediate commits.
- **D-00d:** House rules for guards (Phase 59 D-04): every guard change is proven red on a
  planted defect before it is shown green; guards are std-only and offline; a missing input is a
  named failure, never a silently-empty pass.
- **D-00e:** The graph-sense "node" vocabulary is frozen (ADR-0060 (i)). Graph `node_id` uses
  outside `crates/paladin-core/src/base/` (over a thousand, e.g. `paladin-battalion/src/engine/`)
  are not touched.

### Field-version service without `Field`
- **D-01:** `FieldVersionService` is kept and reworked to plain parameters.
  `create_field_version` takes the field id, the parent entity id and `&value` directly instead of
  `&Field<T>`; `restore_field_version` goes through the same path and no longer constructs a
  `Field`. No new public input type is introduced. The Phase 55 fences stay as they are (the
  typed `VersioningError::EntityNotFound` refusal for an unversioned field's history; a purge of
  such a field returning `Ok(0)`). — **Reversibility:** costly — a public signature change on a
  published crate; undoing it is a second break with its own 12.2 row.
- **D-02:** What stays is relabelled as "kept, review closed". Rewrite the
  `# Retained pending review` section of `crates/paladin-core/src/base/mod.rs` and the rustdoc on
  `CollectionType` / `Item`, `FieldVersionService` and `CollectionVersionService` to say: kept
  under Option C (Phase 62, ADR-0067), in-memory only with no persistence, and finishing the
  content system would be a feature milestone. The "pending review" wording goes. No stability
  caveat beyond that is added.

### ENTITY-06 confirmation
- **D-03:** The written confirmation is a new **ADR-0067** in `.planning/decisions/`. It records
  Option C, the `FieldName` / `FieldSpec` confirmation, and this phase's own supersession of
  corpus rule X-03 ("deprecations allowed, removals are not") for the removals listed here; a
  later removal records its own supersession and does not inherit an earlier one (`PROJECT.md`
  Out of Scope entry, ADR-0060 context). ADR-0060 (g) gets a one-line pointer to it.
- **D-04:** The ADR claims a **successor concept, not a drop-in replacement**. It states that
  `FieldName` / `FieldSpec` (`crates/paladin-core/src/platform/container/battlefield.rs`) are
  where named, typed fields live in Paladin now, on graph state; that they are not an API
  replacement for `Field<T>`; and that no per-entity field value type and no element / edge type
  is offered. The `MIGRATION.md` row for `Field` says there is no replacement type and that a
  consumer models the value in its own `Entity<T>` payload. The owner's answers in this
  discussion (2026-12-07) are the confirmation the ADR records, so it is written as Accepted.
- **D-05:** Ordering is provable: ADR-0067 is plan 62-01, its commit touches no Rust source, and
  every removal plan depends on it. Verification cites the ADR commit's SHA as an ancestor of the
  first removal commit.

### Rename targets and persisted keys
- **D-06:** `node_id` becomes `entity_id` on `FieldVersion`, `FieldVersionHistory` and
  `FieldVersionComparison`; `get_node_field_versions` becomes `get_entity_field_versions` on both
  `FieldVersionRepository` and `FieldVersionService`. This matches `EntityVersion.entity_id`
  (ADR-0060 (e)). The new plain parameter of `create_field_version` (D-01) is also `entity_id`.
  `Field.nid` disappears with `Field`. — **Reversibility:** costly — public field and method
  names on a published crate.
- **D-07:** `FieldVersion.entity_id` carries `#[serde(alias = "node_id")]`, the Phase 48 pattern:
  a document with the old or the new key loads, a document with both is rejected, new writes
  emit only `entity_id`. A fixture test in the shape of
  `crates/paladin-core/tests/entity_serde_compat.rs` pins it. — **Reversibility:** one-way —
  the JSON key of a serialisable public type changes; the read-alias is the migration, and
  dropping it later would strand any document written with `node_id`.
- **D-08:** The guard rule extends `tests/entity_rename_guard.rs`; no new guard file. The
  "retained items, not banned" carve-out (`retained_item_uses()` and the clean-tree fixtures that
  write it) becomes a ban, which closes the bounded exception of ADR-0060 (g). The fixtures that
  proved "not banned" flip to planted reintroductions shown red.
- **D-09:** Banned set: `get_node_field_versions` workspace-wide; `node_id` and `nid` inside
  `crates/paladin-core/src/base/` only (file-scoped, so the graph sense is untouched); the paths
  `base::entity::field` and `base::component::element`, with the two files required absent.
  The content-crate removals (`ContentListRepository`, `ingest_content`) are **not** guarded;
  they are left to the compiler and the API-surface gate.
  Constraint the planner must honour: the base-scoped `node_id` ban has to keep allowing the
  serde read-alias strings and their compat tests, i.e. `#[serde(alias = "node_id")]` in
  `entity_version_service.rs` (existing) and `field_version_service.rs` (new, D-07), and the
  `"node_id"` literals in their tests.

### Ports deletion depth
- **D-10:** The `ContentListRepository` trait is deleted from `paladin-ports`
  (`crates/paladin-ports/src/output/repository_port.rs`) together with both impls
  (`SqliteStore`, `MySqlContentRepository`), their refusal helpers and their two refusal tests.
  This goes one step past the roadmap's "impls" wording, by owner decision, so no impl-less port
  is left for Phase 63. The `ContentList` domain type stays: the fetchers and
  `content_aggregator_service` still use it. — **Reversibility:** costly — a removed public
  trait on a published crate.
- **D-11:** `ingest_content` is removed from the `ContentIngestionPort` trait; the port keeps
  `fetch_content` only and keeps its name. `FileContentFetcher` drops its `ingest_content`
  method, the `INGEST_CONTENT_UNFINISHED` constant and the refusal test. The trait's doc example
  (`content_input_port.rs`) and the docs pages that describe the port are updated. The root
  crate's unrelated `ingest_content` in
  `src/application/services/content/content_ingestion_service.rs` is not touched. —
  **Reversibility:** costly — a removed required trait method on a published crate.
- **D-12:** `FileContentFetcher`'s `get_video_duration`, `get_audio_duration` and
  `get_image_dimensions` (always `None`, folded to `0` / `(0, 0)` by the `create_*_content`
  callers) are left exactly as they are. They are private, sit behind the working `fetch_content`
  path, and are not part of Option C's named removals.

### Claude's Discretion
- Exact parameter order and names of the reworked `create_field_version`, beyond `entity_id`.
- Whether the `component::element` removal also removes anything else left empty in
  `base/component/mod.rs` (only the `element` declaration is in scope; `action` and `event` stay).
- How the removal and rename plans are split and sequenced across the four crates, within D-05
  and D-00c.
- The exact mechanism by which the guard exempts serde alias strings (D-09 constraint).
- CHANGELOG entry wording per crate, and which docs pages need the port and vocabulary edits.

### Folded Todos
- **"Retiring or partially retiring the base-layer items (todo options B/C, MIGRATION 12.2 rows,
  allowlist entries, a guard rule) and the entity-sense identifier renames"**
  (`.planning/todos/pending/2026-11-05-retire-base-layer-items.md`, register row R-18,
  `resolves_phase: 62`). This phase is that todo: Option C, the rows, the allowlist entries, the
  guard rule and the renames. Close it when the phase verifies.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Scope and requirements
- `.planning/ROADMAP.md` — Phase 62 entry: goal, three success criteria, scope notes (the
  ENTITY-08 discuss-phase flag; land before Phase 63).
- `.planning/REQUIREMENTS.md` — ENTITY-06, ENTITY-07, ENTITY-08.
- `.planning/todos/pending/2026-11-05-retire-base-layer-items.md` — the folded todo (R-18).

### The review and the vocabulary rule
- `.planning/milestones/v0.11.1-phases/55-correctness-fixes-test-hygiene-lint-bar/55-BASE-LAYER-REVIEW.md`
  — the per-item table (design intent, current state, fences, evidence lines), the caller
  re-check, and "Next-minor candidates" where Option C is defined.
- `.planning/decisions/0060-base-entity-rename.md` — (a) the no-shim rule and X-03 supersession
  pattern; (e) the `entity_id` precedent; (g) the bounded exception this phase closes; (i) the
  frozen graph vocabulary; (j) the register shape (one row per `crate | first backticked
  identifier`, removals first, register last).
- `.planning/phases/59-owner-decisions-gate-repair/59-CONTEXT.md` — D-03 (Option C at scoping),
  D-04 (guard house rules), GATE-01 / GATE-02 (the allowlist gate reads section 12.2).

### Registers and gates
- `MIGRATION.md` section 12.2 — the X-10 register the rows go into (section 11 is frozen).
- `.cargo/semver-checks-allowlist.toml` — the mirrored allowlist.
- `scripts/check-migration-allowlist.sh` (`make check-migration-allowlist`) — the set-equality
  gate.
- `scripts/check-semver.sh`, `scripts/check-api-surface.sh` (`make api-surface`,
  `make api-surface-update`), `.project/current-exports.txt` — the semver diagnostic and the
  public-surface baseline.
- `scripts/check-no-stub-panics.sh` — stays green; no `todo!` / `unimplemented!` returns.

### Guard
- `tests/entity_rename_guard.rs` — the guard to extend; `retained_item_uses()` (around line 993)
  and the clean-tree fixtures (around lines 1020-1027) hold the carve-out that becomes a ban.
- `tests/legacy_removal_guard.rs` — the shape the guard follows (std only, `concat!`-assembled
  forbidden strings, positive controls over temporary trees, file-scoped rules that report a
  missing target).

### Serde precedent
- `crates/paladin-core/tests/entity_serde_compat.rs` and
  `crates/paladin-core/tests/fixtures/pre_rename/` — the read-alias fixture tests to mirror for
  `FieldVersion`.

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `tests/entity_rename_guard.rs`: scratch-tree harness, rule families and positive controls
  already exist; the new rules are additions and a carve-out reversal, not a new harness.
- `crates/paladin-core/src/base/service/entity_version_service.rs:48-49`: the existing
  `#[serde(alias = "node_id")]` on `entity_id`, with its key-absence test near line 654, is the
  exact pattern for D-07.
- `crates/paladin-core/src/platform/container/battlefield.rs`: `FieldName` (line 32, validated
  newtype), `FieldSpec` (line 142: name, dispatch rule, default, required, cache marker). ADR-0067
  cites these.

### Established Patterns
- The base items being removed have no consumer outside `crates/paladin-core/src/base/`
  (review's caller re-check); `ContentListRepository` has no caller outside the two adapters and
  `paladin-storage/src/lib.rs` doc lines; `FileContentFetcher` is the only implementor of
  `ContentIngestionPort`.
- `FieldVersion<T>` derives `Serialize` / `Deserialize`; `FieldVersionHistory<T>` and
  `FieldVersionComparison<T>` derive only `Debug, Clone`, so the read-alias applies to
  `FieldVersion` alone.
- Phase 44 / Phase 48 break shape: removal commits first, then one commit carrying the 12.2 rows,
  the allowlist entries and any crate-wide `allow` lines from one diagnostic on the final tree.

### Integration Points
- `crates/paladin-core/src/base/entity/field.rs` (36 lines) and
  `crates/paladin-core/src/base/component/element.rs` (30 lines, comment-only): deleted, with
  their `mod` declarations in `base/entity/mod.rs` and `base/component/mod.rs`.
- `crates/paladin-core/src/base/service/field_version_service.rs`: `use ...::field::Field` (line
  12), `create_field_version(&Field<T>)` (line 171), `restore_field_version` building a `Field`
  (lines 336-340), `node_id` fields (lines 24, 54, 394), `get_node_field_versions` (lines 84,
  276, 521), tests reading `field.nid` (line 627).
- `crates/paladin-core/src/base/mod.rs`: the module docs and the `# Retained pending review`
  section (D-02).
- `crates/paladin-ports/src/output/repository_port.rs:84-122`: the `ContentListRepository` trait.
- `crates/paladin-ports/src/input/content_input_port.rs:15-28`: `ContentIngestionPort`, its doc
  example calls `ingest_content`.
- `crates/paladin-storage/src/sqlite_content_repository.rs` (helper near line 650, impl at 663,
  test near 839) and `crates/paladin-storage/src/mysql_content_repository.rs` (627, 640, 809);
  `crates/paladin-storage/src/lib.rs:53,66` doc lines. `from_pool` (lines 62 and 66 of the two
  files) stays for Phase 63.
- `crates/paladin-content/src/adapters/input/file_content_fetcher.rs`: const at line 16,
  `ingest_content` at 165, refusal test at 314.
- Docs that name the trimmed surface: `docs/src/user-guides/content-processing.md:70`,
  `docs/src/api-reference/stable-api.md:519`; the naming tables in `CLAUDE.md` and
  `.github/copilot-instructions.md` already describe `Entity` and the node rule and need a check
  for stale `Field` / `element` mentions; `crates/doc-examples/src/support.rs` uses `ContentList`.
- `tests/content_ingestion_pipeline.rs` uses `ContentIngestionPort::fetch_content` and must stay
  green.

</code_context>

<specifics>
## Specific Ideas

- The confirmation must not overstate: `FieldSpec` is a graph-state schema descriptor, and the
  ADR says so in as many words (D-04).
- "Like Phase 48" is the reference for both the serde read-alias (D-07) and the register shape
  (D-00c).
- Phase success is checked with `cargo check --workspace --all-features --all-targets` green,
  per the roadmap's success criterion 2.

</specifics>

<deferred>
## Deferred Ideas

- Finishing the content / general-data system (Option A: persisted content lists, a real
  `ingest_content`, per-item collection diffs, platform-wide revisioning). A feature milestone
  that needs a PRD first; no design record exists.
- Renaming `ContentIngestionPort` to a fetch-shaped name now that it only fetches. Considered and
  not taken (D-11); a candidate for whichever milestone next breaks the content ports.
- Removing the three always-`None` media metadata helpers in `FileContentFetcher`, or giving the
  content types an "unknown" representation instead of `0` / `(0, 0)`. Left as is (D-12).

### Reviewed Todos (not folded)
- The other `todo.match-phase` hits (Codecov upload, OpenAI Responses API, setup-check output,
  the 54 / 56 / 57 review items and the rest) matched on generic keywords only (`paladin`,
  `crates`, `phase`, `owner`). None concerns the base layer; each keeps its own `resolves_phase`.

</deferred>

---

*Phase: 62-Base-Layer Retirement*
*Context gathered: 2026-12-07*
