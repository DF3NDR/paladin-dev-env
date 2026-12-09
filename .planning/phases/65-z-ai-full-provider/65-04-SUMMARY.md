---
phase: 65-z-ai-full-provider
plan: 04
subsystem: api-compat
tags: [cargo-semver-checks, migration-register, paladin-ai, llm-config]

requires:
  - phase: 65-z-ai-full-provider
    provides: "65-01 added LlmConfig.zai and the paladin-llm Y row, allowlist entry and crate-wide allow"
provides:
  - "Measured facade semver result for the LlmConfig.zai break (research assumption A1 resolved)"
  - "MIGRATION.md section 12.2 manual N row for paladin-ai | LlmConfig"
  - "Owner decision (A1) recorded in 65-SEMVER-MEASUREMENT.md"
affects: [65-z-ai-full-provider verification, ROADMAP Phase 65 SC1 wording, REQUIREMENTS ZAI-01 wording]

tech-stack:
  added: []
  patterns: ["A re-exported struct's field addition is registered on the defining crate; the facade gets a manual N row when its own semver run is clean"]

key-files:
  created: []
  modified:
    - .planning/phases/65-z-ai-full-provider/65-SEMVER-MEASUREMENT.md
    - MIGRATION.md

key-decisions:
  - "facade-n: manual N row for paladin-ai | LlmConfig, no allowlist entry, no root-manifest allow; owner chose to amend the ROADMAP/REQUIREMENTS 'both' wording"

requirements-completed: [ZAI-01]

duration: 25min
completed: 2026-12-09
status: complete
---

# Phase 65 Plan 04: Facade register for the LlmConfig.zai break Summary

**The facade `paladin-ai` measured clean (223 checks, 0 fail) with `LlmConfig.zai` in the tree, so the facade is recorded as a manual `N` row with no allowlist entry and no manifest allow, as the owner chose.**

## Performance

- **Duration:** about 25 min across the two executor sessions (Task 2 was an owner checkpoint)
- **Completed:** 2026-12-09
- **Tasks:** 3 of 3 (Task 2 was the owner decision)
- **Files modified:** 2

## Facade measurement

Task 1 (commit `da8ffb7`). `CARGO_INCREMENTAL=0 SEMVER_PRUNE_LOCAL_CACHE=1 ./scripts/check-semver.sh --package paladin-ai`
at HEAD `f295bd15` (clean tree), baseline `0.11.1`, `--release-type patch`, `--default-features`. The root `Cargo.toml` has
no cargo-semver-checks lints table, so nothing could hide a lint. Exit 0:

```
semver: paladin-ai: 223 checks: 223 pass, 31 skip
semver: 1 package(s) checked against 0.11.1 at --release-type patch; 0 failure(s)
```

The lint list is empty: no lint named `LlmConfig` or `zai`. Control: `paladin-llm` (same 223 checks) reported
`constructible_struct_adds_field` on `LlmConfig.zai` before its allow (65-01), so the tool sees the field on the defining
crate and not through the facade's `pub use` (`src/lib.rs:230`). Disk was 35G before and after; nothing under `target/` was
deleted apart from the tool's own scratch.

## Owner decision (A1)

Selected option id: `facade-n`, with the wording amended. The owner's answer, verbatim: "facade-n + amend, no lint fires so
no allow is needed". Reason: "no lint fires so no allow is needed".

ROADMAP Phase 65 success criterion 1 and REQUIREMENTS ZAI-01 say the break has "allowlist entries for both `paladin-llm` and
the facade". The owner chose to amend that wording instead of accepting the `N` row as meeting it. This plan edits neither
file. The orchestrator applies the wording change and ticks ZAI-01 after this plan; ZAI-01 is therefore not marked complete
in REQUIREMENTS.md by this plan.

## Register edit

Task 3 (commit `36375cc`, `chore(65-04): register the facade side of the LlmConfig.zai break`):

- `MIGRATION.md` section 12.2: one new row, Crate `paladin-ai`, Type `` `LlmConfig` `` (re-exported from `paladin-llm`;
  `src/lib.rs`), marker `N —` stating the facade's own run reported no lint, the break is registered on `paladin-llm`, and
  quoting the owner's decision of 2026-12-09.
- `.cargo/semver-checks-allowlist.toml`: no `paladin-ai` entry (python count prints 0).
- Root `Cargo.toml`: untouched, so no crate-wide allow was added for the facade.
- `65-SEMVER-MEASUREMENT.md`: new `## Owner decision (A1)` section quoting the option id, the answer and the reason.

Gates: `./scripts/check-migration-allowlist.sh` exits 0 (allowlist set-equal to the `Y` rows, every crate-wide allow
mirrored); `make api-surface` exits 0, 4331 items, "API surface unchanged". No facade semver re-run: the edit adds a manual
row only and changes no manifest, so the measured clean run stands.

## Task Commits

1. Task 1: measure the facade semver result: `da8ffb7`
2. Task 2: owner decision checkpoint: answered `facade-n` + amend (no commit)
3. Task 3: facade register row and Owner decision section: `36375cc`

## Deviations from Plan

None - plan executed exactly as written. The `## After the facade register edit` section was not written because the plan
makes it conditional on a facade-y edit; the gates listed above were re-run instead.

## Known Stubs

None.

## Threat Flags

None. T-65-13 (unmeasured allow) is mitigated: no facade allow was written. T-65-15 is mitigated: the option id and reason are
quoted here and in 65-SEMVER-MEASUREMENT.md.

## Self-Check: PASSED

- `da8ffb7` and `36375cc` are in `git log`.
- `MIGRATION.md` has exactly one `paladin-ai` | `LlmConfig` row, marker `N`.
- `## Owner decision (A1)` present in `65-SEMVER-MEASUREMENT.md`; `./scripts/check-migration-allowlist.sh` and `make api-surface` exit 0.
