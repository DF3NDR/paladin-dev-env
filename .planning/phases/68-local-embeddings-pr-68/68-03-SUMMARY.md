---
phase: 68-local-embeddings-pr-68
plan: 03
subsystem: docs
tags: [rustdoc, feature-flags, local-embeddings, docs]
status: complete

requires: []
provides:
  - "cargo doc -p paladin-llm green under -D warnings with --all-features, and warning-free with default features"
  - "local-embeddings listed (with platform, telemetry and opt-in scope) in the paladin-llm crate feature table, feature-flags.md, installation.md (two tables), the paladin-llm README and the crate map"
  - "Both `full` rows and the Default vs Full table state that `full` excludes local-embeddings"
affects: [68-04, 68-08]

key-files:
  modified:
    - crates/paladin-llm/src/sampling.rs
    - crates/paladin-llm/src/lib.rs
    - docs/src/api-reference/feature-flags.md
    - docs/src/getting-started/installation.md
    - crates/paladin-llm/README.md
    - docs/src/architecture/crate-map.md

key-decisions:
  - "lib.rs names the adapter in plain code spans, not intra-doc links, because the module is feature-gated and a link would warn in the default-features doc build (openai-embeddings precedent)."
  - "The feature-flags.md `full` row's 'All optional features' phrase was also reworded (to 'Broad aggregate'), since it contradicted the exclusion and the plan requires zero occurrences."
  - "EMBED-09 left Pending in REQUIREMENTS.md: this plan delivers the doc bar and the lists, but the --all-features clippy half of the requirement is not verified here; the phase verifier settles it."

requirements-completed: []

duration: n/a
completed: 2026-12-14
---

# Phase 68 Plan 03: Doc bar and feature lists for local-embeddings Summary

The Phase 67 unresolved intra-doc links are fixed so `cargo doc -D warnings` is green for paladin-llm, and `local-embeddings` now appears, once each and directly after `openai-embeddings`, in every feature list with its opt-in, Linux x86_64 and `ORT_DISABLE_TELEMETRY=1` scope.

Tracer gate pre-approved by user (Task 1 is the tracer; execution continued straight into Task 2).

## Tasks

| Task | Name | Commit | Files |
|------|------|--------|-------|
| 1 (tracer) | Fix sampling doc links; crate feature table row | 498cf84 | crates/paladin-llm/src/sampling.rs, crates/paladin-llm/src/lib.rs |
| 2 | Feature docs, README, crate map | 63e4db3 | docs/src/api-reference/feature-flags.md, docs/src/getting-started/installation.md, crates/paladin-llm/README.md, docs/src/architecture/crate-map.md |

## Pre-fix red bar (reproduced at HEAD before the change)

`RUSTDOCFLAGS="-D warnings" cargo doc -p paladin-llm --all-features --no-deps --locked` failed with:

```
error: unresolved link to `MAX_TOKENS_REQUESTED_METADATA_KEY`
  = note: no item named `MAX_TOKENS_REQUESTED_METADATA_KEY` in scope
  = note: `-D rustdoc::broken-intra-doc-links` implied by `-D warnings`

error: unresolved link to `MAX_TOKENS_EFFECTIVE_METADATA_KEY`
  = note: no item named `MAX_TOKENS_EFFECTIVE_METADATA_KEY` in scope

error: could not document `paladin-llm`
```

After the fix (links rewritten to the `crate::sampling::` qualified form), the all-features `-D warnings` build exits 0 and the default-features doc build prints 0 `warning:` lines.

## Verification

- `cargo fmt --all --check`: clean
- `RUSTDOCFLAGS="-D warnings" cargo doc -p paladin-llm --all-features --no-deps --locked`: exit 0
- `cargo doc -p paladin-llm --no-deps --locked`: 0 warnings
- Row counts: feature-flags.md 1, installation.md 2, README 1 bullet, lib.rs 1; `local-embeddings` sits directly after `openai-embeddings` in each
- `full` rows (feature-flags.md, installation.md): `local-embeddings` appears only after "excludes", not in the member list; it is not added to the `full` dependency tree
- `make check-doc-config check-doc-models check-version-strings`: all pass (no MSRV phrase written)
- `grep -c 'Linux x86_64' docs/src/architecture/crate-map.md` = 2; `memory-management.md#local-embedder-offline` linked from feature-flags.md and installation.md (anchor written by plan 68-08)

## Deviations from Plan

**1. [Rule 1 - Bug] Remaining "All optional features" wording in the `full` row of feature-flags.md.** After the Default vs Full table was fixed, the `full` flag row still began "All optional features for development/testing", which contradicts the exclusion list and failed the zero-occurrence acceptance check. Reworded to "Broad aggregate for development/testing." Included in commit 63e4db3.

Otherwise none; plan executed as written.

## Known Stubs

None. The links to `memory-management.md#local-embedder-offline` point at a heading plan 68-08 writes; until then the anchor does not resolve (intended ordering, noted in the plan).

## Threat Flags

None.

## Requirements

EMBED-09 deliberately left Pending (shared across plans; the `--all-features` clippy half is outside this plan).

## Self-Check: PASSED

- 498cf84 and 63e4db3 present in `git log`; all six files_modified paths changed as listed.
