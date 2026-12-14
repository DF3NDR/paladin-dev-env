---
phase: 67-model-registry-pricing-reasoning-budget
plan: 07
subsystem: cli
tags: [cli, templates, onboarding, muster, snapshots, gpt-4o-mini, model-registry]

requires:
  - phase: 67-04
    provides: "gpt-4o-mini is the single served default; wave 2 sweeps own the CLI"
provides:
  - "CLI generators (battalion/paladin templates, onboarding, muster, error hints) write gpt-4o-mini"
  - "CLI tests and help snapshots agree with the new text"
affects: [67-16, 67-17]

tech-stack:
  added: []
  patterns:
    - "Where one test or template needs two distinct OpenAI ids the second is gpt-5.4-mini"

key-files:
  created: []
  modified:
    - src/application/cli/commands/agent.rs
    - src/application/cli/commands/muster.rs
    - src/application/cli/commands/onboarding.rs
    - src/application/cli/commands/treasury.rs
    - src/application/cli/config/battalion_config.rs
    - src/application/cli/config/loader.rs
    - src/application/cli/config/paladin_config.rs
    - src/application/cli/error_impl.rs
    - src/application/cli/templates/battalion_template.rs
    - src/application/cli/templates/paladin_template.rs
    - tests/cli/ (environment, error_handling, formation, help_output, integration, paladin, phalanx, tool_integration tests)
    - tests/cli/snapshots/ (four help snapshots)
    - tests/cli_isolation_test.rs
    - tests/integration/cli_integration_test.rs

key-decisions:
  - "Every real-model token in the CLI becomes gpt-4o-mini; a second distinct id is gpt-5.4-mini (D-15, D-16)"

requirements-completed: []
requirements-contributed: [MODEL-01, MODEL-03]

duration: single session
completed: 2026-12-14
status: complete
---

# Phase 67 Plan 07: CLI sweep Summary

**The CLI's generated templates, onboarding defaults, muster YAML, error hints and every CLI test and help snapshot now name the served `gpt-4o-mini`; no retired or unseeded OpenAI id remains in the CLI source or tests.**

MODEL-01 and MODEL-03 are shared with other plans, so they are not ticked in REQUIREMENTS.md from this plan.

Tracer gate auto-approved by user instruction.

## Tasks and commits

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | Generated templates, onboarding and muster write a served id | 43df4dd |
| 2 | CLI integration tests and snapshots | b7c579a |

The plan suggested one combined commit subject; each task has its own commit (tracer committed alone per the brief).

## Register items for plan 67-16 (MIGRATION rows: generator defaults changed)

| File | Old id | New id |
|------|--------|--------|
| src/application/cli/templates/battalion_template.rs (formation/phalanx/chain/other templates, 15 lines) | gpt-4 | gpt-4o-mini |
| src/application/cli/templates/battalion_template.rs (conclave template, :318, :333, :348, :374) | gpt-4o | gpt-4o-mini |
| src/application/cli/templates/paladin_template.rs (`default_model` for openai and the fallback) | gpt-4 | gpt-4o-mini |
| src/application/cli/templates/paladin_template.rs (`# Examples:` comment) | gpt-4, gpt-4-turbo | gpt-4o-mini, gpt-5.4-mini |
| src/application/cli/commands/onboarding.rs:132, :135 (openai default and fallback) | gpt-4 | gpt-4o-mini |
| src/application/cli/commands/muster.rs:337 (generated muster YAML) | gpt-4 | gpt-4o-mini |
| src/application/cli/error_impl.rs:86, :165 (error hint YAML) | gpt-4 | gpt-4o-mini |
| CLI help text (test-built, mirrored in the two `cli__` snapshots): `--model` default | gpt-4 | gpt-4o-mini |
| CLI help text example `paladin execute -m ...` | gpt-3.5-turbo | gpt-5.4-mini |
| CLI help text `default_model` in the configuration help | gpt-4 | gpt-4o-mini |

## D-22 list (tests that name an unseeded or unpriced id on purpose)

None. No test needed `gpt-3.5-turbo`; the former `gpt-3.5-turbo` help example and `gpt-4-turbo` non-default fixtures became `gpt-5.4-mini`.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Treasury spend tracer test lost its second distinct model**
- **Found during:** Task 1 verify (`treasury_spend_tracer_reads_settlements_from_sqlite_ledger` failed).
- **Issue:** The test settles two rows (gpt-4 at 0.0450 USD and gpt-4o-mini at 0.0015 USD) and asserts both appear in the spend-by-model table. Sweeping gpt-4 to gpt-4o-mini merged them into one row (0.0465 USD).
- **Fix:** The first settlement, its message and its two asserts use `gpt-5.4-mini` (the plan's second-distinct-id rule).
- **Files modified:** src/application/cli/commands/treasury.rs
- **Commit:** 43df4dd

**2. [Plan gap] The plan's grep does not catch `gpt-4-turbo`**
- The acceptance pattern `gpt-4(?![A-Za-z0-9._-])` excludes `gpt-4-turbo`. The test files still carried it (paladin_execution_test.rs:252, :281; environment_tests.rs:1119, :1137) and also `gpt-3.5-turbo` in `help_output_test.rs:68` and the two `cli__`/`lib__cli__` snapshots. All became `gpt-5.4-mini` (they stand for a distinct, non-default model). No unseeded OpenAI id remains in the CLI source or tests (`rg 'gpt-4(?![A-Za-z0-9._-])|gpt-4o(?!-mini)|gpt-4-turbo|gpt-3\.5'` over both trees prints nothing).

No file outside this plan's files_modified was touched.

## Verification results

- `cargo test -p paladin-ai --features cli --lib cli::`: 220 passed, 0 failed, 6 ignored (listed count non-zero).
- `cargo test -p paladin-ai --features cli --test cli`: 130 passed (130 listed).
- `cargo test -p paladin-ai --test cli_isolation`: 9 passed (built without the feature).
- `cargo test -p paladin-ai --features cli --test lib cli_integration`: 26 passed (26 listed).
- `cargo clippy -p paladin-ai --features cli --all-targets -- -D warnings`: clean. `cargo fmt --all --check`: clean.
- `rg -c -P 'gpt-4(?![A-Za-z0-9._-])'` over `src/application/cli`, `tests/cli`, `tests/cli_isolation_test.rs`, `tests/integration/cli_integration_test.rs`: no matches.
- Snapshots: both `cli__help_output_test__*` files contain `gpt-4o-mini` (1 each). The orphaned `lib__cli__*` copies were edited for text completeness only; they prove nothing about behaviour.
- `--all-targets` was used only for clippy (compiles benches only); no test run used it. The `config_benchmarks` bench was not run.

## Known Stubs

None.

## Threat Flags

None. T-67-20 mitigated by the register above.

## Self-Check: PASSED

Commits 43df4dd and b7c579a are in `git log`; all listed files exist.
