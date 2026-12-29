# Changelog

All notable changes to `paladin-content` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project follows lockstep workspace versioning.

## [Unreleased]

### Security

- `NewsApiFetcher` sends the News API key in a sensitive `X-Api-Key` header instead of an `apiKey`
  query parameter, builds its client with a 10 s timeout and `redirect::Policy::none()` (a 3xx is an
  error and the key is never forwarded to a redirect target), formats transport errors without the
  request URL, shape-checks the server-supplied `status` before embedding it, refuses an empty key or
  one that is not a valid header value before any request, and prints `<redacted>` for the key in
  `Debug`. The type is `#[doc(hidden)]`; no public signature changes (HYG-01).

### Changed

- `LlmContentAnalysisConfig::default()` sets `llm_config.model` to `gpt-4o-mini` (it was `gpt-3.5-turbo`) (MODEL-01; MIGRATION 12.1 M-B-81).

### Removed

- `FileContentFetcher::ingest_content` and its unfinished-ingestion refusal (ADR-0067, D-11), because
  `ContentIngestionPort::ingest_content` is gone. `fetch_content` is unchanged. Breaking; see
  MIGRATION 12.2 (ENTITY-08)

## [0.11.1] - 2026-11-06

### Fixed

- Correction to the `[0.11.0]` entry: this crate's own code did not change, but the `ContentItem` JSON it builds through `paladin-ai-core` now carries the entity under `entity` with its payload under `data` (v0.10 wrote `node`), one way. Anything that stores or exchanges that JSON must back up first and upgrade readers before writers (`MIGRATION.md` section 10.1 `M-B-12`; FIRST-05).

### Removed

- `services/content_filtering_service.rs`: a file that was commented out of the module tree and never compiled, holding six `todo!()` bodies. It exported nothing, so no consumer is affected (FIXES-01, Phase 55 plan 55-01).

### Changed

- `FileContentFetcher::ingest_content` returns an `Err` saying ingestion is unfinished and nothing was stored (after its per-type URL validation), where it returned `Ok(())` for an ingestion it never performed. No shipped caller of `ContentIngestionPort::ingest_content` exists (`MIGRATION.md` section 11.1 `M-B-33`; FIXES-02, Phase 55 plan 55-06).

## [0.11.0] - 2026-10-26

No functional change; version bumped in lockstep with the workspace.

## [0.10.1] - 2026-09-21

Patch release carried by the workspace-wide version bump (0.10.0 -> 0.10.1). No source
change in this crate — see the root `CHANGELOG.md`'s `[0.10.1]` section for the two
release-pipeline defects this patch fixes.

## [0.10.0] - 2026-09-18

No functional changes; lockstep version bump (see root `CHANGELOG.md`). The only commits
touching this crate between the `v0.9.0` tag and this release raise the workspace MSRV floor
(now `1.88`, §9.3) — no source file under `src/` changed.

## [0.9.0] - 2026-09-01

## [0.8.1-rc.5] - 2026-08-31

## [0.8.1-rc.4] - 2026-08-29

### Added
- Crate-level release artifacts for Epic 4 API stabilization.
- Feature-flag release notes tracking for content adapters (`pdf`, `web-scraping`, `rss`, `news-api`, `tiktoken`, `llm`).

### Changed
- Content API stability documentation aligned with crate-tier stability expectations.

### Removed
- The `pdf` feature flag. It gated no dependency (`pdf-extract` was always an unconditional
  dependency of this crate) and no code (no `#[cfg(feature = "pdf")]` site existed anywhere in
  `src/`). PDF extraction is unaffected and remains unconditional in every build of
  `paladin-content`. **Consumer-visible cost:** `cargo build -p paladin-content --features pdf`
  begins to fail where it previously succeeded and did nothing. See
  [ADR-0032](../../.planning/decisions/0032-pdf-extraction-capability.md).

### Fixed
- Crate metadata and README linkage validated for crates.io release preparation.
