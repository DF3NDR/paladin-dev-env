---
phase: 69-credential-config-hygiene
plan: 05
subsystem: cli-onboarding
tags: [onboarding, validation-summary, devcontainer, cargo-release, hygiene]

requires:
  - phase: 69-credential-config-hygiene
    provides: plans 69-01..69-04 (independent; this plan touches no shared file)
provides:
  - Honest onboarding validation summary (pure `validation_summary` + private `ValidationSummary`)
  - Devcontainer `cargo-release` pin equal to the release process (1.1.7)
  - Stale council_service TODO removed
affects: [69-17 (CHANGELOG entry and MIGRATION row for HYG-06, requirement ticking)]

tech-stack:
  added: []
  patterns:
    - "Decide user-facing success wording from a pure function over counters, unit-tested"

key-files:
  created: []
  modified:
    - src/application/cli/commands/onboarding.rs
    - .devcontainer/Dockerfile.dev
    - crates/paladin-battalion/src/council_service.rs

key-decisions:
  - "Summary wording: success only at failed == 0 and validated >= 1; partial failure uses formatter.warning, nothing validated uses formatter.info"
  - "Per-provider failure lines in the loop are kept unchanged; exactly one summary line prints after the loop"

requirements-completed: [HYG-06, HYG-08, HYG-09]

coverage:
  - id: D1
    description: "Onboarding no longer prints 'All API keys validated successfully!' after a failed validation or when nothing was validated"
    requirement: "HYG-06"
    verification:
      - kind: unit
        ref: "cargo test -p paladin-ai --features cli --lib onboarding (validation_summary_* x4)"
        status: pass
    human_judgment: false
  - id: D2
    description: "Dockerfile.dev installs cargo-release 1.1.7 with --locked, matching release.toml"
    requirement: "HYG-08"
    verification:
      - kind: other
        ref: "grep -q -- '--locked --version 1.1.7 cargo-release' .devcontainer/Dockerfile.dev && grep -q 1.1.7 release.toml"
        status: pass
    human_judgment: false
  - id: D3
    description: "Stale 'Add registry parameter to service constructor' TODO deleted (one line, nothing else)"
    requirement: "HYG-09"
    verification:
      - kind: unit
        ref: "cargo test -p paladin-battalion --lib council_service (10 passed); git diff --stat shows 1 deletion"
        status: pass
    human_judgment: false

duration: 15min
completed: 2026-12-16
status: complete
---

# Phase 69 Plan 05: Honest onboarding summary and aligned cargo-release pin Summary

**Onboarding counts validated and failed provider keys and prints the success line only when none failed and at least one validated; the devcontainer now installs the same `cargo-release` 1.1.7 that `release.toml` records.**

## Performance

- **Duration:** ~15 min
- **Tasks:** 2 of 2
- **Files modified:** 3

## Accomplishments

- HYG-06: `ApiValidationStep::execute` keeps local `validated` / `failed` counters (providers without a key count in neither, and a second run starts from zero). After the per-provider lines it prints exactly one line chosen by the pure `validation_summary(validated, failed)`: `AllValidated` through `formatter.success`, `PartialFailure` (`<failed> of <validated + failed> API key validations failed; setup continues`) through `formatter.warning`, `NothingValidated` (`No API keys were validated`) through `formatter.info`. The step still returns `Ok(StepResult::Continue)`.
- HYG-08: `.devcontainer/Dockerfile.dev` pins `cargo install --locked --version 1.1.7 cargo-release`; the comment names `release.toml` as the source and says to change both together.
- HYG-09 / D-16: the stale `// TODO: Add registry parameter to service constructor` line in `council_service.rs` is deleted (1 deletion, 0 insertions).

## Task Commits

1. **Task 1 (tracer): onboarding validation summary** - `5445ffee` (fix)
2. **Task 2: cargo-release pin and stale TODO** - `8f35261c` (chore)

## TDD

- **RED** (before `validation_summary` existed), `cargo test -p paladin-ai --features cli --lib onboarding`:
  `error[E0425]: cannot find function 'validation_summary' in this scope` and
  `error[E0433]: cannot find type 'ValidationSummary' in this scope` (8 errors, lib test did not compile).
- **GREEN:** 15 passed, 0 failed, 3 ignored (the ignored three are pre-existing network probes), including the four new tests:
  `validation_summary_all_validated_is_success`, `validation_summary_one_validated_one_failed_is_partial_failure`,
  `validation_summary_only_failures_is_never_success`, `validation_summary_nothing_attempted_is_not_success`.

Tracer gate pre-approved by user. Tracer `<verify>` re-run after the commit: 15 passed, 0 failed.

## Verification Run

| Command | Result |
|---|---|
| `cargo test -p paladin-ai --features cli --lib onboarding --offline` | pass (15 passed, 0 failed, 3 ignored) |
| `cargo clippy -p paladin-ai --features cli --all-targets --offline -- -D warnings` | pass, no warnings |
| `cargo fmt --check` (paladin-ai, paladin-battalion) | pass |
| `grep -q -- '--locked --version 1.1.7 cargo-release' .devcontainer/Dockerfile.dev && grep -q 1.1.7 release.toml` | pass |
| `cargo test -p paladin-battalion --lib council_service --offline` | pass (10 passed) |
| `grep -c -- '--version 1.1.2' .devcontainer/Dockerfile.dev` | 0 |
| `grep -c 'Add registry parameter to service constructor' council_service.rs` | 0 |
| `scripts/check-key-shapes.sh` | OK, 0 credential key shapes |

Not run: a devcontainer image build (the pin is a one-token change to an already-used dev tool; no Docker in scope).

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Plan verify command ran 0 tests**
- **Found during:** Task 1 RED
- **Issue:** `cargo test -p paladin-ai --lib onboarding --offline` reported `running 0 tests (1515 filtered out)`: `application::cli` is behind the `cli` feature, so the plan's verify passed vacuously.
- **Fix:** ran every Task 1 cargo command with `--features cli` (tests and clippy); the clippy run with `--all-targets` also lints the previously ungated-out CLI code.
- **Files modified:** none (command only)
- **Commit:** n/a

**2. [Minor] Acceptance grep count**
- `grep -c 'fn validation_summary'` prints 5 rather than 1 because the four test names begin with `validation_summary_`; `grep -c 'fn validation_summary('` prints 1 (the function itself). The literal `All API keys validated successfully!` appears once outside tests (line 301, inside `ValidationSummary::message`).

## Known Stubs

None.

## Threat Flags

None. T-69-13 mitigated (success only at zero failures and at least one validated, pure function unit-tested); T-69-14 mitigated (`--locked` plus exact version equal to `release.toml`).

## Follow-ups for later plans

- 69-17: root CHANGELOG entry and MIGRATION row for the HYG-06 user-visible wording change; tick HYG-06, HYG-08, HYG-09 in REQUIREMENTS.md (not ticked here by instruction).
- FA-69-05-a unchanged: unpinned `cargo install cargo-release` in `Makefile:101` and two docs pages still install latest (1.1.7 today).

## Self-Check: PASSED

- FOUND: src/application/cli/commands/onboarding.rs, .devcontainer/Dockerfile.dev, crates/paladin-battalion/src/council_service.rs
- FOUND commits: 5445ffee, 8f35261c
