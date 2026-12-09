# Phase 62: Base-Layer Retirement - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-07
**Phase:** 62-Base-Layer Retirement
**Areas discussed:** Field service sans Field, ENTITY-06 confirmation, Rename targets and keys, Ports deletion depth

---

## Field service sans Field

### What the kept service works on once `Field<T>` is removed

| Option | Description | Selected |
|--------|-------------|----------|
| Plain parameters (Recommended) | `create_field_version` takes field id, parent entity id and `&value` directly; restore goes through the same path; no new public type. | ✓ |
| Private input struct | A small non-exported struct inside `field_version_service.rs`; public signatures still change. | |
| Remove the service too | Delete `FieldVersionService` with `Field`; departs from the roadmap wording and would need ENTITY-07/08 amended. | |

**User's choice:** Plain parameters (Recommended)

### How what stays is labelled

| Option | Description | Selected |
|--------|-------------|----------|
| Kept, review closed (Recommended) | Rewrite `base/mod.rs` and item rustdoc: kept under Option C (Phase 62), in-memory only, finishing is a feature milestone; drop "pending review". | ✓ |
| Kept and marked unstable | Same, plus an explicit stability caveat. | |
| Minimal edit | Only delete the mentions of `Field` and `element`. | |

**User's choice:** Kept, review closed (Recommended)
**Notes:** Moved to the next area after two questions.

---

## ENTITY-06 confirmation

### Where the confirmation lives

| Option | Description | Selected |
|--------|-------------|----------|
| New ADR-0067 (Recommended) | New ADR recording Option C, the confirmation and the X-03 supersession; ADR-0060 (g) gets a pointer. | ✓ |
| Amend ADR-0060 (g) | A dated "review outcome" subsection in the accepted ADR. | |
| Phase file only | A phase-directory file in the style of `55-BASE-LAYER-REVIEW.md`; no ADR. | |

**User's choice:** New ADR-0067 (Recommended)

### What the ADR claims

| Option | Description | Selected |
|--------|-------------|----------|
| Successor concept (Recommended) | `FieldName` / `FieldSpec` are where named, typed fields live now (graph state); not a drop-in; no per-entity field value type and no element / edge type offered. | ✓ |
| Field only; element just dropped | Successor for `Field` alone; `element` removed with no successor. | |
| Literal replacement | The roadmap's words with no "not a drop-in" qualification. | |

**User's choice:** Successor concept (Recommended)

### Ordering evidence

| Option | Description | Selected |
|--------|-------------|----------|
| Own plan, own commit (Recommended) | ADR-0067 is plan 62-01, touches no Rust source, every removal plan depends on it; verification cites the SHA as an ancestor of the first removal. | ✓ |
| Commit plus your sign-off | Same, with the ADR "Proposed" until accepted at a checkpoint. | |
| Same PR is enough | Earlier in the same branch history only. | |

**User's choice:** Own plan, own commit (Recommended)
**Notes:** The owner's answers in this discussion are recorded as the confirmation, so the ADR is written as Accepted.

---

## Rename targets and keys

### New names

| Option | Description | Selected |
|--------|-------------|----------|
| entity_id (Recommended) | `node_id` → `entity_id`, `get_node_field_versions` → `get_entity_field_versions`; matches `EntityVersion.entity_id`. | ✓ |
| parent_id | `parent_id` / `get_field_versions_by_parent`. | |
| owner_id | `owner_id` / `get_owner_field_versions`. | |

**User's choice:** entity_id (Recommended)

### The serialised `node_id` key on `FieldVersion`

| Option | Description | Selected |
|--------|-------------|----------|
| Read-alias, like Phase 48 (Recommended) | `#[serde(alias = "node_id")]`; old or new key loads, both rejected, writes emit `entity_id`; fixture test. | ✓ |
| No alias, documented break | Rename the key outright and say so in the 12.2 row. | |

**User's choice:** Read-alias, like Phase 48 (Recommended)

### Where the guard rule lives

| Option | Description | Selected |
|--------|-------------|----------|
| Extend entity_rename_guard.rs (Recommended) | Turn the "retained item" carve-out into a ban in the existing guard. | ✓ |
| New base_layer_retirement_guard.rs | A separate std-only guard for this phase's names. | |

**User's choice:** Extend entity_rename_guard.rs (Recommended)

### Width of the banned set

| Option | Description | Selected |
|--------|-------------|----------|
| Base names + removed paths (Recommended) | `get_node_field_versions` workspace-wide; `node_id` / `nid` inside `base/` only; paths `base::entity::field` and `base::component::element`, files required absent. | ✓ |
| Also the content removals | The above plus `ContentListRepository` workspace-wide and file-scoped `ingest_content`. | |
| Renamed identifiers only | Only what ENTITY-08 names. | |

**User's choice:** Base names + removed paths (Recommended)
**Notes:** Recorded constraint: the base-scoped `node_id` ban must keep allowing the serde alias strings and compat tests.

---

## Ports deletion depth

### The `ContentListRepository` trait

| Option | Description | Selected |
|--------|-------------|----------|
| Delete the trait too (Recommended) | Remove the trait from `paladin-ports` with both impls; `ContentList` type stays. | ✓ |
| Keep the trait | Delete only the two impls, as the roadmap literally says. | |

**User's choice:** Delete the trait too (Recommended)

### How `ingest_content` goes

| Option | Description | Selected |
|--------|-------------|----------|
| Remove the method, keep the port (Recommended) | `ContentIngestionPort` keeps `fetch_content` only and its name. | ✓ |
| Remove the method and rename the port | Also rename to a fetch-shaped name. | |
| Keep the trait method, drop only the impl body's fence | Default body returning the refusal. | |

**User's choice:** Remove the method, keep the port (Recommended)

### The three media metadata helpers

| Option | Description | Selected |
|--------|-------------|----------|
| Leave them as they are (Recommended) | Private, not part of Option C's named removals; out of scope. | ✓ |
| Remove the helpers, keep the zeros | Delete the always-`None` helpers; callers write the zeros directly. | |

**User's choice:** Leave them as they are (Recommended)

---

## Claude's Discretion

- Parameter order and names of the reworked `create_field_version`, beyond `entity_id`.
- Plan split and sequencing across the four crates.
- How the guard exempts serde alias strings.
- CHANGELOG wording and which docs pages need edits.

## Deferred Ideas

- Finishing the content / general-data system (Option A), a feature milestone needing a PRD.
- Renaming `ContentIngestionPort` to a fetch-shaped name.
- Removing the always-`None` media helpers or adding an "unknown" representation.
