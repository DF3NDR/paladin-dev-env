# Phase 62 semver measurement (plan 62-06)

Measurement record for the Phase 62 base-layer breaks (ENTITY-07, ENTITY-08, D-00c).
Every lint id, `Y` / `N` marker and allowlist entry written by plan 62-06 is taken from this file.

## Tree

- HEAD: `6493f462402ac7aedc2a902d8a56f33e93751938` (`docs(62-05): complete docs and CHANGELOG plan`)
- `PHASE_BASE`: `b5fdc9316b4e6aae4f90578e82ba2dac3fa1461f`
- Range precondition (`git log --no-merges ... "$PHASE_BASE"..HEAD -- '*.rs' crates Cargo.lock MIGRATION.md .cargo`
  filtered for non-`62-NN` subjects): printed nothing, so no foreign-phase commit is inside the range.
- `git diff --stat "$PHASE_BASE"..HEAD -- crates/ src/` (exit 0) touches only these crates, 21 files,
  508 insertions and 551 deletions, and no `src/` path:
  - `paladin-core` (published as `paladin-ai-core`)
  - `paladin-ports`
  - `paladin-storage`
  - `paladin-content`
- Measured package set: `paladin-ai-core`, `paladin-ports`, `paladin-storage`, `paladin-content`, plus the
  root `paladin-ai` (as a control; the facade re-exports none of the removed items).
- `cargo check --workspace --all-features --all-targets`: exit 0.
- `./scripts/check-migration-allowlist.sh` before any Phase 62 row: exit 0 (the Phase 61 rows
  `paladin-eval | RunStatusValue` and `paladin-ports | RunRepositoryPort` reconcile with the allowlist, and every
  crate-wide allow is mirrored).
- Disk before any build: 25G available.

## Root crate

`make api-surface` (toolchain `nightly-2026-09-20`): exit 0, 4331 items, "API surface unchanged". The root
`paladin-ai` surface is unchanged, matching RESEARCH A5.

## Tool

- Source: local install (Task 2 checkpoint answer "install"; package legitimacy confirmed by the user against
  the repository's own CI pin, `.github/workflows/ci.yml` line 460, `tool: cargo-semver-checks@0.50.0`).
- Command: `cargo install cargo-semver-checks --version 0.50.0 --locked` (crates.io only), exit 0.
- Version string: `cargo-semver-checks 0.50.0` (`cargo semver-checks --version`).
- After the install: `git diff --exit-code b5fdc9316b4e6aae4f90578e82ba2dac3fa1461f -- Cargo.lock` exit 0 (byte
  identical to the phase base) and `git status --short` empty (no manifest changed).
- Measurement command, per package: `SEMVER_PRUNE_LOCAL_CACHE=1 ./scripts/check-semver.sh --package <pkg>`
  with `CARGO_INCREMENTAL=0`; the script runs `cargo semver-checks check-release --package <pkg>
  --default-features --baseline-version 0.11.1 --release-type patch`. Disk stayed at 25G free throughout, so
  no cache was deleted.
- paladin-ports: its crate-wide `[package.metadata.cargo-semver-checks.lints]` table (`trait_method_added`)
  was commented out for the run so the Phase 61 allow could not hide a Phase 62 lint, then the manifest was
  restored (sha256 `b81be52c...ef184` before and after; `git diff --exit-code crates/paladin-ports/Cargo.toml`
  exit 0). `paladin-core`, `paladin-storage` and `paladin-content` have no lints table; `paladin-ai` (root) has
  none either.

## Per-crate results

### paladin-ai-core (crates/paladin-core)

Exit 1 (lint failure, exit 100). `223 checks: 215 pass, 8 fail, 0 warn, 31 skip`. Eight lints fired:

| Lint id | Items named |
|---|---|
| `constructible_struct_adds_field` | field `FieldVersionComparison.entity_id`, field `FieldVersionHistory.entity_id`, field `FieldVersion.entity_id` (field_version_service.rs) |
| `inherent_method_missing` | `FieldVersionService::get_node_field_versions` |
| `method_parameter_count_changed` | `FieldVersionService::create_field_version` (takes 4 parameters in 0.11.1) |
| `module_missing` | `mod paladin_core::base::component::element`, `mod paladin_core::base::entity::field` |
| `struct_missing` | `struct paladin_core::base::entity::field::Field` |
| `struct_pub_field_missing` | field `node_id` of struct `FieldVersionHistory`, of `FieldVersion`, of `FieldVersionComparison` |
| `trait_method_added` | trait method `FieldVersionRepository::get_entity_field_versions` |
| `trait_method_missing` | method `get_node_field_versions` of trait `FieldVersionRepository` |

### paladin-ports

Exit 1 (lint failure, exit 100), measured with the crate-wide table commented out.
`223 checks: 220 pass, 3 fail, 0 warn, 31 skip`. Three lints fired:

| Lint id | Items named |
|---|---|
| `trait_method_added` | `RunRepositoryPort::transition_with_outcome` (the Phase 61 FIXES-07 break, not a Phase 62 item) |
| `trait_method_missing` | method `ingest_content` of trait `ContentIngestionPort` |
| `trait_missing` | trait `paladin_ports::output::repository_port::ContentListRepository` |

Phase 62 adds no `paladin-ports` trait method: `git diff "$PHASE_BASE"..HEAD -- crates/paladin-ports/src |
grep -c '^+.*fn '` prints 1, and that line is a doc-comment example (`/// fn fetch(source: &dyn
ContentIngestionPort, ...)`), not a trait method. The only `trait_method_added` in the log is therefore the
Phase 61 one, which the existing crate-wide allow and the existing `RunRepositoryPort` entry already cover.

### paladin-storage

Exit 0. `223 checks: 223 pass, 31 skip`. No lint fired, so no `--- failure` block exists.

### paladin-content

Exit 0. `223 checks: 223 pass, 31 skip`. No lint fired, so no `--- failure` block exists.

### paladin-ai (root, control)

Exit 0. `223 checks: 223 pass, 31 skip`. No lint fired, matching `make api-surface` (unchanged) and RESEARCH A5.

## Why no lint fired on paladin-storage and paladin-content (read from the tree, not from the tool)

The tool evaluated all 223 checks on both crates and found nothing, so the rows for their items cannot be
`Y`. The reason each item is invisible to the default-features rustdoc, read from the source:

- `SqliteStore`, `MySqlContentRepository` (paladin-storage): `crates/paladin-storage/Cargo.toml` declares no
  `default` feature, and `src/lib.rs` gates `sqlite_content_repository` behind `#[cfg(feature = "sqlite")]`
  and `mysql_content_repository` behind `#[cfg(feature = "mysql")]`. Under `--default-features` neither module
  is in the rustdoc JSON. What Phase 62 removed there is also only the `impl ContentListRepository for ...`
  block, and the trait itself is reported removed on paladin-ports.
- `FileContentFetcher` (paladin-content): `file_content_fetcher.rs` declares it `#[doc(hidden)] pub struct
  FileContentFetcher;`, so rustdoc JSON omits it. What Phase 62 removed is the `ingest_content` method of its
  `impl ContentIngestionPort`, and the trait method is reported removed on paladin-ports.

## Register mapping

One 12.2 row per `crate | identifier`. `Y` exactly when a lint above names the item.

| Row key | Marker | Lints that name it (allowlist entries) |
|---|---|---|
| `paladin-ai-core \| Field` | Y | `struct_missing`, `module_missing` (the `base::entity::field` module) |
| `paladin-ai-core \| element` | Y | `module_missing` (the `base::component::element` module) |
| `paladin-ai-core \| FieldVersionService` | Y | `inherent_method_missing`, `method_parameter_count_changed` |
| `paladin-ai-core \| FieldVersionRepository` | Y | `trait_method_added`, `trait_method_missing` |
| `paladin-ai-core \| FieldVersion` | Y | `struct_pub_field_missing`, `constructible_struct_adds_field` |
| `paladin-ai-core \| FieldVersionHistory` | Y | `struct_pub_field_missing`, `constructible_struct_adds_field` |
| `paladin-ai-core \| FieldVersionComparison` | Y | `struct_pub_field_missing`, `constructible_struct_adds_field` |
| `paladin-ports \| ContentListRepository` | Y | `trait_missing` |
| `paladin-ports \| ContentIngestionPort` | Y | `trait_method_missing` |
| `paladin-storage \| SqliteStore` | N | none: feature `sqlite` off under default features |
| `paladin-storage \| MySqlContentRepository` | N | none: feature `mysql` off under default features |
| `paladin-content \| FileContentFetcher` | N | none: `#[doc(hidden)]` |

15 allowlist entries (13 for `paladin-ai-core`, 2 for `paladin-ports`). The crate-wide set for
`paladin-ai-core` is the eight lints above; for `paladin-ports` the table gains `trait_method_missing` and
`trait_missing` beside the existing `trait_method_added`. `paladin-storage` and `paladin-content` manifests
are not edited.

## After the register commit

Register commit: `49abe515c4a0bfae16dc323bd82af3b7aac96bfe` (MIGRATION.md, `.cargo/semver-checks-allowlist.toml`,
`crates/paladin-core/Cargo.toml`, `crates/paladin-ports/Cargo.toml`). No commit touching `crates/*/src` follows it.
The paladin-ports lints table is back in force (the measurement-time comment-out was restored byte-for-byte
before any commit). Same command as the measurement, `SEMVER_PRUNE_LOCAL_CACHE=1 ./scripts/check-semver.sh
--package <pkg>`, tool `cargo-semver-checks 0.50.0`:

| Package | Exit | Check line |
|---|---|---|
| `paladin-ai-core` | 0 | `215 checks: 215 pass, 39 skip` |
| `paladin-ports` | 0 | `220 checks: 220 pass, 34 skip` |
| `paladin-storage` | 0 | `223 checks: 223 pass, 31 skip` |
| `paladin-content` | 0 | `223 checks: 223 pass, 31 skip` |
| `paladin-ai` (root control) | 0 | `223 checks: 223 pass, 31 skip` |

The pass count for `paladin-ai-core` (215) and `paladin-ports` (220) equals the measured pass count before the
register commit; the 8 and 3 lints that failed are now skipped by the crate-wide allows, which is the intended
effect. `make check-migration-allowlist` exits 0 (allowlist set-equal to the 12.2 `Y` rows, every crate-wide
allow mirrored). `git diff --exit-code b5fdc9316b4e6aae4f90578e82ba2dac3fa1461f -- Cargo.lock` exits 0.
