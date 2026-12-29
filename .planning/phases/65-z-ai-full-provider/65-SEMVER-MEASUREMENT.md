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

Measured in plan 65-04, resolving research assumption A1 (does the facade report the re-exported
`LlmConfig.zai` break?).

- HEAD: `f295bd15dc394b6adc8fc8155fc0596034376461` (`docs(phase-65): keep ZAI-01/02/05/06 pending until their closing plans land`),
  working tree clean (`git status --short` empty), so the paladin-llm field and its register edit from plan 65-01 are
  both in the tree.
- Disk: 35G available before and 35G after (`df -BG --output=avail`); nothing under `target/` was deleted by this task
  other than the tool's own `semver-checks/local-*` scratch via `SEMVER_PRUNE_LOCAL_CACHE=1`.
- Baseline `0.11.1`, `--release-type patch`, `--default-features` (the script's fixed arguments).
- Command: `CARGO_INCREMENTAL=0 SEMVER_PRUNE_LOCAL_CACHE=1 ./scripts/check-semver.sh --package paladin-ai`.
- `Cargo.toml` (root) has no `[package.metadata.cargo-semver-checks.lints]` table, so no allow could hide a lint.
- Exit status: 0. Check line, verbatim:

  ```
  semver: paladin-ai: 223 checks: 223 pass, 31 skip
  ```

  Closing verdict line: `semver: 1 package(s) checked against 0.11.1 at --release-type patch; 0 failure(s)`.

| Lint id | Items named |
|---|---|
| (none: 0 fail, 0 warn) | none |

No lint named `LlmConfig` or `zai`; no lint named anything. The check count (223) is non-zero, so the run executed.
Control from the same tree and tool version: `paladin-llm` (same 223 checks) reported
`constructible_struct_adds_field` on `LlmConfig.zai` before its allow (see `## paladin-llm`), so the tool does see
the field on the defining crate and does not see it through the facade's `pub use paladin_llm::config::llm::{LlmConfig, ...}`
(`src/lib.rs:230`). Why the facade does not surface it was not investigated here (the likely cause is that the facade's
rustdoc JSON carries only a re-export stub for a dependency's struct, not its fields); the measured fact is the clean run.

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

## Owner decision (A1)

Asked at the plan 65-04 decision checkpoint after the `## paladin-ai (facade)` measurement above (0 failures, no lint
naming `LlmConfig` or `zai`). Selected option id: `facade-n`, with the roadmap wording to be amended.

Owner's answer, verbatim: "facade-n + amend, no lint fires so no allow is needed".

- `facade-n`: a manual `N` row for `paladin-ai | LlmConfig` in `MIGRATION.md` section 12.2; no `.cargo/semver-checks-allowlist.toml`
  entry for `paladin-ai`; no `[package.metadata.cargo-semver-checks.lints]` table in the root `Cargo.toml`.
- `amend`: ROADMAP Phase 65 success criterion 1 and REQUIREMENTS ZAI-01 say "allowlist entries for both `paladin-llm` and the
  facade". The owner chose to amend that wording rather than accept the `N` row as meeting it. Plan 65-04 edits neither file;
  the orchestrator applies the wording change (and ticks ZAI-01) after this plan.
- Reason (owner's words): "no lint fires so no allow is needed". This matches the plan's prohibition: no facade allow without a
  measured facade lint.

Register mapping after this decision:

| Row key | Marker | Lint | Allowlist entry | Manifest allow |
|---|---|---|---|---|
| `paladin-llm \| LlmConfig` | `Y` | `constructible_struct_adds_field` | yes | `crates/paladin-llm/Cargo.toml` |
| `paladin-ai \| LlmConfig` | `N` | none measured | no | none |

Gates after the edit: `./scripts/check-migration-allowlist.sh` exit 0 (allowlist set-equal to the section 12.2 `Y` rows;
every crate-wide allow mirrored); `make api-surface` exit 0, "API surface unchanged". No facade semver re-run was needed:
the register edit adds a manual row only and changes no manifest, so the measured clean run stands.
