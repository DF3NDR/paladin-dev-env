---
phase: 62-base-layer-retirement
plan: 04
subsystem: paladin-ports / paladin-content / paladin-storage content surface
tags: [rust, semver, base-layer, option-c, ports, storage]

requires:
  - phase: 62-base-layer-retirement
    provides: ADR-0067 (Option C decision, plan 62-01)
provides:
  - "`ContentIngestionPort` declares only `fetch_content`; `ingest_content` and its only implementation, refusal constant and refusal test are deleted"
  - "`ContentListRepository` trait, both storage impls, their refusal helpers and two refusal tests are deleted"
  - "The content-list schema, `from_pool`, stats and error fields are untouched for Phase 63"
affects: [62-05, 62-06, 62-07, 62-08, 63]

tech-stack:
  added: []
  patterns:
    - "Remove a trait method together with its only impl in one commit; remove impls before the trait so every commit compiles"

key-files:
  created: []
  modified:
    - crates/paladin-ports/src/input/content_input_port.rs
    - crates/paladin-content/src/adapters/input/file_content_fetcher.rs
    - crates/paladin-storage/src/sqlite_content_repository.rs
    - crates/paladin-storage/src/mysql_content_repository.rs
    - crates/paladin-storage/src/lib.rs
    - crates/paladin-ports/src/output/repository_port.rs

key-decisions:
  - "Nothing replaces the removed refusals: no default method, no stub, no new trait (T-62-10)"
  - "The two `ContentList` intra-doc links in repository_port.rs became full-path links so the unused import could be dropped without a broken link"

requirements-completed: [ENTITY-07]

duration: 2 sessions (tracer checkpoint in between)
completed: 2026-12-07
status: complete
---

# Phase 62 Plan 04: Content surface removal Summary

**`ingest_content` and the whole `ContentListRepository` surface (trait, two storage impls, refusal helpers, refusal tests) are deleted with no replacement and no schema change; the fetch pipeline and the workspace still build and pass.**

## First removal commit

`c53f0cd` is the first removal commit for plan 62-04 (`refactor(62-04): remove ingest_content from ContentIngestionPort and FileContentFetcher`). Plan 62-08 uses the earliest such SHA of plans 62-02 and 62-04 for the D-05 ancestry check.

## Accomplishments

- Task 1 (tracer), `c53f0cd`: `ContentIngestionPort` keeps its name and now declares only `fetch_content`; its doc example is a compiled fetch-only example under `# Examples`. `FileContentFetcher` lost the ingestion method, its refusal constant and its refusal test. `get_video_duration`, `get_audio_duration` and `get_image_dimensions` are unchanged (D-12). The tracer checkpoint was approved by the user before Task 2.
- Task 2, commit A `88511ff`: removed the `ContentListRepository` impls on `SqliteStore` and `MySqlContentRepository`, the `unfinished_content_list` helpers, `assert_refused` and both refusal tests; trimmed the two module doc lines in `paladin-storage/src/lib.rs`.
- Task 2, commit B `c8dcfba`: removed the `ContentListRepository` trait from `paladin-ports`; the import is now `ContentListError` only and the two doc links use the full `ContentList` path.

## Task Commits

| Task | Commit | Message |
|------|--------|---------|
| 1 (tracer) | c53f0cd | refactor(62-04): remove ingest_content from ContentIngestionPort and FileContentFetcher |
| 2 (A) | 88511ff | refactor(62-04): delete the content-list port impls and refusals from paladin-storage |
| 2 (B) | c8dcfba | refactor(62-04): delete the ContentListRepository port |

## Verification

- `cargo check --workspace --all-features --all-targets` green after each commit
- `cargo test -p paladin-ports --doc` (231 passed, 94 ignored), `cargo test -p paladin-content --lib` (74 passed), `cargo test -p paladin-storage --features sqlite --lib` (531 passed), `cargo test --features content-processing --test content_ingestion_pipeline` (1 passed, 1 ignored)
- `cargo clippy -p paladin-ports -p paladin-storage -p paladin-content --all-targets --all-features -- -D warnings` clean; `cargo fmt --check` clean; `RUSTDOCFLAGS='-D warnings' cargo doc -p paladin-ports --no-deps --all-features` clean
- Negative greps: no `ContentListRepository` in `crates src tests`; no `ingest_content` or `INGEST_CONTENT_UNFINISHED` under `crates`; the root crate's own `ingest_content` is untouched (2 matches)
- Kept as required: `from_pool` (1 per adapter), `CREATE TABLE IF NOT EXISTS content_lists` (1 per adapter), `RepositoryStats.total_content_lists`, `RepositoryError::ContentListError`, the `ContentList` type; the `$PHASE_BASE` diff over DDL / stats lines and over the three media-metadata helpers prints nothing; the range precondition printed nothing
- Not run: the full-workspace `cargo test`, `make api-surface` and `make security`; the plan's verification list does not include them. `make api-surface` and the CHANGELOG entry belong to plans 62-05 and 62-06.

## Deviations from Plan

None - plan executed exactly as written. `cargo fmt` reflowed one import list after the edit; the two storage module doc lines were joined onto one line each.

## Known Stubs

None. Nothing replaces the removed refusals.

## Threat Flags

None. No new network, auth or file surface; the change deletes surface only (T-62-10, T-62-11 mitigated as planned).

## Self-Check: PASSED

- Commits c53f0cd, 88511ff and c8dcfba exist on `claude/inspiring-rubin-pf3kvg`
- All six modified files exist and compile
