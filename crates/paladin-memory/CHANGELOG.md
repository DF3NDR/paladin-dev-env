# Changelog

All notable changes to `paladin-memory` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project follows lockstep workspace versioning.

## [Unreleased]

### Changed

- sqlx moves from 0.8.6 to 0.9.1 with `sqlite-bundled` and `sqlite-unlock-notify`; the MSRV is 1.94
  (SEC-10, SEC-11, MIGRATION 12.3).
- The `sqlite` feature declares `libsqlite3-sys >= 0.39.0` (RUSTSEC-2026-0459), and the workspace bans
  older versions (SEC-11, MIGRATION 12.3).
- `SqliteGarrison` and `SqliteVault` databases created on sqlx 0.8.6 open unchanged under 0.9, with no
  schema change and no operator step (MIGRATION 12.4, SEC-12).

- `MemoryExtractionService` asks for `gpt-4o-mini` (it asked for `gpt-4`) (MODEL-01; MIGRATION 12.1 M-B-80). The Garrison `tokenizer` default stays `gpt-4`: it is a tiktoken encoding selector (`cl100k_base`), not a model id, so token budgets do not move (D-23).

## [0.11.1] - 2026-11-06

### Fixed

- Correction to the `[0.11.0]` entry: 0.11.0 was not a no-op for this crate. `FileCitadel` now writes the Paladin payload under `paladin.data` (v0.10 wrote `paladin.node`) and reads either spelling, never both in one document. The change is one-way: a v0.10 binary cannot read a snapshot v0.11 wrote. Back up Citadel state before upgrading, and upgrade every reader before any writer (`MIGRATION.md` section 10.1 `M-B-12`; FIRST-05).

## [0.11.0] - 2026-10-26

No functional change; version bumped in lockstep with the workspace.

## [0.10.1] - 2026-09-21

Patch release carried by the workspace-wide version bump (0.10.0 -> 0.10.1). No source
change in this crate — see the root `CHANGELOG.md`'s `[0.10.1]` section for the two
release-pipeline defects this patch fixes.

## [0.10.0] - 2026-09-18

### Added
- `TokenCounterPort` implementations: `HeuristicTokenCounter` (no new dependency) and
  `TiktokenCounter` (rides the pre-existing `content-processing` feature) (RT-03, RT-FR-10).
- `VaultPort` implementations: `InMemoryVault` (passes the nine-case `VaultPort` contract
  suite), `SqliteVault` (persistent backing, `sqlite` feature), and `SemanticVault` (composes
  `VaultPort` + `SanctumPort` + `EmbeddingPort`, ungated — it holds only trait objects) (RT-04,
  RT-FR-13, RT-FR-14, RT-FR-15, RT-FR-16, D-18…D-24).
- New table `vault_records` (`ns`, `key`, `value`, `created_at`, `updated_at`, primary key
  `(ns, key)`) via migration `003_create_vault_tables.sql`, bounded by the Vault's own
  `max_value_bytes` cap (default 64 KiB per value); no automatic pruning (RT-04, D-18, D-23).

### Changed
- The Garrison/Vault SQLite migrator was consolidated into one shared embedded `MIGRATOR`
  (`crates/paladin-memory/src/migrations.rs`) covering all three migration files, so
  `SqliteGarrison` and `SqliteVault` share a single `_sqlx_migrations` numbering sequence
  (harmless, documented — a database that only ever constructed one of the two gains an empty
  table for the other via `IF NOT EXISTS`, D-23).

See root `MIGRATION.md` §9.4 for migration details and storage-growth guidance.

## [0.9.0] - 2026-09-01

## [0.8.1-rc.5] - 2026-08-31

## [0.8.1-rc.4] - 2026-08-29

### Added
- Crate-level release artifacts for Epic 4 API stabilization.
- Changelog tracking for Garrison and Sanctum adapter evolution.

### Changed
- Memory API stability documentation aligned with crate-tier stability expectations.

### Fixed
- Crate metadata and README linkage validated for crates.io release preparation.
