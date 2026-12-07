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

Pending (Task 2 checkpoint: package legitimacy and measurement source for cargo-semver-checks 0.50.0).
CI pin to measure with: `.github/workflows/ci.yml` line 460, `tool: cargo-semver-checks@0.50.0`.
`cargo semver-checks` is not installed on this host.

## Per-crate results

Pending.

### paladin-ai-core

Pending.

### paladin-ports

Pending.

### paladin-storage

Pending.

### paladin-content

Pending.

### paladin-ai

Pending.

## Register mapping

Pending.
