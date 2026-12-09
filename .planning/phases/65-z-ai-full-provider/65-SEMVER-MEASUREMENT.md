# Phase 65 semver measurement (plan 65-01)

Measurement record for the Phase 65 deliberate break `LlmConfig.zai` (ZAI-01).
Every lint id, `Y` marker and allowlist entry written by plan 65-01 is taken from this file.

## Tree

- HEAD: `75ef07d000ab909237494ac96f5cb748d97d8dbf` (`docs(phase-65): begin phase execution`)
- Measured working tree (`git status --short`) before the register edit, i.e. field added and nothing else of the register:

  ```
   M crates/paladin-llm/src/config/llm.rs
   M crates/paladin-llm/src/provider_factory.rs
  ```

- Disk before the run: 11G available (`df -BG --output=avail`).
- Baseline: `0.11.1` (from `scripts/check-semver.sh`), `--release-type patch`, `--default-features`.

## Tool

- `cargo semver-checks --version`: `cargo-semver-checks 0.50.0` (already installed; no install performed).
- Command, per package: `CARGO_INCREMENTAL=0 SEMVER_PRUNE_LOCAL_CACHE=1 ./scripts/check-semver.sh --package paladin-llm`.
  The script runs `cargo semver-checks check-release --package paladin-llm --default-features
  --baseline-version 0.11.1 --release-type patch`.
- `crates/paladin-llm/Cargo.toml` had no `[package.metadata.cargo-semver-checks.lints]` table at the time of this run,
  so no allow could hide a lint.

## paladin-llm

Exit 1 (lint failure, exit 100). Check line, verbatim:

```
semver: paladin-llm: 223 checks: 222 pass, 1 fail, 0 warn, 31 skip -- lint failure (exit 100)
```

| Lint id | Items named |
|---|---|
| `constructible_struct_adds_field` | field `LlmConfig.zai` (`crates/paladin-llm/src/config/llm.rs:278`; the tool prints the item twice) |

Exactly one lint and exactly one item, matching the roadmap's one accepted registered break. The stop condition
(any other lint, or any other item) did not trigger.

## paladin-ai (facade)

Measured in plan 65-04.

## Register mapping

| Row key | Marker | Lint |
|---|---|---|
| `paladin-llm \| LlmConfig` | `Y` | `constructible_struct_adds_field` |

Written in the same commit as the field: `MIGRATION.md` section 12.2 row, `.cargo/semver-checks-allowlist.toml`
`[[entry]]` (requirement `ZAI-01`), and `crates/paladin-llm/Cargo.toml`
`[package.metadata.cargo-semver-checks.lints]` (`constructible_struct_adds_field = "allow"`, crate-wide, retired when the
baseline re-pins at 0.12.0).

## After the register edit

- `CARGO_INCREMENTAL=0 SEMVER_PRUNE_LOCAL_CACHE=1 ./scripts/check-semver.sh --package paladin-llm`: exit 0.
  Check line, verbatim:

  ```
  semver: paladin-llm: 222 checks: 222 pass, 32 skip
  ```

  The non-zero check count (222) confirms the run executed; the one skip added over the pre-allow run is the
  suppressed lint.
- `./scripts/check-migration-allowlist.sh`: exit 0; printed pairs include `paladin-llm | LlmConfig`.
- `make api-surface`: exit 0, 4331 items, "API surface unchanged" (the facade snapshot collapses `LlmConfig` to a single
  `pub use` line, so the semver run, not the snapshot, is the evidence).
