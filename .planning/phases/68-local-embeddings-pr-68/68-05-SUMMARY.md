---
phase: 68-local-embeddings-pr-68
plan: 05
subsystem: ports
tags: [embedding, semver, non-exhaustive, migration, serde-default]
status: complete

requires: ["68-01"]
provides:
  - "Embedding.truncated: bool (#[serde(default)]) on the paladin-ports port type"
  - "Embedding::with_truncated(bool) builder; Embedding is #[non_exhaustive]"
  - "MIGRATION 12.2 paladin-ports | Embedding row (Y), 12.8 step 35, mirrored allowlist entry, crate-wide allow"
affects: [68-06, 68-07]

tech-stack:
  added: []
  patterns:
    - "Deliberate break registered as a trio: MIGRATION 12.2 row, crate-wide allow in Cargo.toml, mirrored allowlist [[entry]]"
    - "Lints registered exactly as measured by check-semver.sh, not as predicted"

key-files:
  created: []
  modified:
    - crates/paladin-ports/src/output/embedding_port.rs
    - tests/unit/embedding_port_tests.rs
    - MIGRATION.md
    - .cargo/semver-checks-allowlist.toml
    - crates/paladin-ports/Cargo.toml
    - crates/paladin-ports/CHANGELOG.md
    - CHANGELOG.md

key-decisions:
  - "Only struct_marked_non_exhaustive is registered: it is the only lint cargo-semver-checks reported, so no constructible_struct_adds_field allow or entry was added (RESEARCH A4 predicted two; measurement showed one)"
  - ".project/current-exports.txt is untouched: Embedding is not in the facade baseline, so make api-surface reports unchanged and no refresh was needed"

requirements-completed: []
requirements-advanced: [EMBED-05]

duration: n/a
completed: 2026-12-14
---

# Phase 68 Plan 05: Embedding.truncated and the deliberate break Summary

`Embedding` now carries `truncated: bool` (`#[serde(default)]`), a `with_truncated` builder and `#[non_exhaustive]`; the one measured semver lint is registered in MIGRATION 12.2, the crate-wide allow and the allowlist, and the CHANGELOGs name the field, constructor, both builders and the break.

## Tasks and commits

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | Every embedding carries a truncated flag, and old JSON still loads | 54bf01c |
| 2 | Break measured, registered in MIGRATION 12.2, mirrored in the allowlist, recorded in CHANGELOGs | a3bf841 |

Tracer gate pre-approved by user; the plan continued straight into Task 2 without a checkpoint. The tracer `<verify>` (fmt, paladin-ports tests incl. doc tests, unit tests, `cargo check --workspace --all-targets --all-features --locked`) passed before commit.

TDD: RED was the four new tests failing to compile (`with_truncated` and `truncated` not found), then GREEN. New tests: `test_embedding_truncated_defaults_false`, `test_embedding_with_truncated`, `test_embedding_without_truncated_key_deserialises_false`, `test_embedding_truncated_round_trips` (tests/unit/embedding_port_tests.rs, 16 pass in that file). paladin-ports: 315 lib + 242 doc tests pass; the new `with_truncated` doc test is included.

## Semver measurement

Command: `./scripts/check-semver.sh --package paladin-ports` (cargo-semver-checks 0.50.0, baseline 0.11.1, `--release-type patch`), run with Task 1 committed and no new allow in place.

- Exit status: **1** (`lint failure (exit 100)`); `220 checks: 219 pass, 1 fail, 0 warn, 34 skip`.
- Lint ids reported: **`struct_marked_non_exhaustive`** only, on `struct Embedding` (embedding_port.rs:353). `constructible_struct_adds_field` was not reported: once the struct is `#[non_exhaustive]` the added field is not a literal-construction break the tool flags.
- After the allow and allowlist entry: exit 0, `219 checks: 219 pass, 35 skip`.

Registered exactly one lint: one `struct_marked_non_exhaustive = "allow"` in crates/paladin-ports/Cargo.toml, one `[[entry]]` with `migration_row = "paladin-ports | \`Embedding\`"` and `requirement_id = "EMBED-05"`, one MIGRATION 12.2 `Y` row.

## Gates

- `./scripts/check-semver.sh --package paladin-ports`: exit 0
- `./scripts/check-migration-allowlist.sh`: exit 0 (row and crate-wide lint sets equal)
- `make api-surface`: green, `API surface unchanged` (4346 items). The 68-01 methods `Embedding::new` / `with_token_count` and this plan's `with_truncated` / field are all on `paladin-ports::Embedding`, which the facade baseline does not contain (`grep` finds no `Embedding` type item in `.project/current-exports.txt`), so the baseline needs no refresh and `make api-surface-update` was not run. The root CHANGELOG bullet states this and names the constructor and both builders.
- `make check-changelogs`, and the whole `make check-gates`: pass
- `cargo clippy -p paladin-ports --all-targets --all-features --locked -- -D warnings`: clean; `cargo fmt --all --check`: clean

## Deviations from Plan

### Auto-fixed Issues

None to code. One documented difference from the plan's expectation:

**1. [Measurement, not a deviation in behaviour] Plan expected two lints, one was reported**
- **Found during:** Task 2 step 1
- **Issue:** RESEARCH A4 expected `constructible_struct_adds_field` and `struct_marked_non_exhaustive`; only the latter fired.
- **Fix:** Registered exactly the measured lint, per the plan's own rule "no more and no fewer". The Cargo.toml comment, MIGRATION row and allowlist entry say why the field alone is not reported.
- **Files modified:** crates/paladin-ports/Cargo.toml, .cargo/semver-checks-allowlist.toml, MIGRATION.md
- **Commit:** a3bf841

Acceptance-grep note: `grep -c '#\[non_exhaustive\]' embedding_port.rs` prints 2 (the attribute plus the required doc sentence naming it), and `EmbeddingError` has none (D-01), so "one higher than before" holds only as the attribute itself; the intent (struct is non-exhaustive, `EmbeddingError` untouched) holds.

## Requirements

EMBED-05 is left Pending in REQUIREMENTS.md by instruction: this plan delivers the `truncated` carrier on the port type, but 68-07's real token count is also needed. `requirements-completed` is empty on purpose.

## Known Stubs

None.

## Threat Flags

None. T-68-06 mitigated (lint measured, registered in 12.2, mirrored, set-equality gate green); T-68-07 mitigated (`#[serde(default)]` plus a test deserialising JSON without the key).

## Issues Encountered

None.

## Self-Check: PASSED

Commits 54bf01c and a3bf841 present on HEAD; all seven modified files changed; `.project/current-exports.txt` intentionally untouched.
