---
phase: 68-local-embeddings-pr-68
plan: 04
subsystem: ci
tags: [coverage, ci, tripwire, adr-0006, local-embeddings]
status: complete

requires: []
provides:
  - "CI Coverage summary step fails if any lcov.info SF: record names paladin-llm/src/local/"
  - "scripts/coverage.sh comment block explaining why local-embeddings is outside the gated feature list"
  - "testing-guide scope paragraph and ADR-0006 Phase 68 amendment stating the D-09 treatment"
affects: [68-09]

key-files:
  modified:
    - .github/workflows/ci.yml
    - scripts/coverage.sh
    - docs/src/contributing/testing-guide.md
    - .planning/decisions/0006-coverage-gate.md

key-decisions:
  - "D-09 is enforced by the existing feature-list scope plus an lcov tripwire; no #[coverage(off)] (E0658 on stable) and no filename regex."
  - "The 82 % floor, COVERAGE_FLOOR default and the integration-tests,llm-all feature list are untouched."
  - "ADR-0006 Phase 68 amendment is placed after the Phase 15 amendment and before Considered Options, where the in-place amendments live."

requirements-completed: []

duration: n/a
completed: 2026-12-14
---

# Phase 68 Plan 04: Coverage treatment of the local embedder (D-09) Summary

CI's `Coverage summary` step now fails with `::error::local-embeddings entered the gated coverage scope` if `lcov.info` ever names a file under `paladin-llm/src/local/`. The testing guide and ADR-0006 state the treatment and say where the phase's re-measured figure comes from.

Tracer gate pre-approved by user (Task 1 is the tracer; execution continued straight into Task 2).

## Tripwire proof

The step's Python was extracted from `ci.yml` (same awk/sed as the plan's verify command) and run with `python3 -I`, each case in its own directory.

Clean `lcov.info` (exit 0):

```
Scope: --workspace --features integration-tests,llm-all (the gated measurement)
Lines:     9/10 = 90.00%
Functions: 2/2 = 100.00%
```

Planted `lcov.info` with `SF:/w/crates/paladin-llm/src/local/embedding.rs` (exit 1):

```
::error::local-embeddings entered the gated coverage scope (D-09, ADR-0006 Phase 68 amendment): SF:/w/crates/paladin-llm/src/local/embedding.rs
```

`make check-workflow-suppressions check-workflow-triggers lint-shell` and `make check-version-strings check-doc-config` all pass. `ci.yml` still parses as YAML. The `scripts/coverage.sh` diff adds comment lines only; `FLOOR="${COVERAGE_FLOOR:-82}"` and the two `--features integration-tests,llm-all` mentions are unchanged.

## Tasks

| Task | Commit | Notes |
| ---- | ------ | ----- |
| 1 (tracer) | 1efff9b | tripwire in ci.yml, comment block in coverage.sh |
| 2 | 05de074 | testing-guide paragraph, ADR-0006 Phase 68 amendment |

## Deviations from Plan

None - plan executed exactly as written.

## Verification notes

- A real coverage run was not possible here (`cargo-llvm-cov` absent, Redis/RustFS needed), so the tripwire was proven on synthetic `lcov.info` input, as the plan specifies. The phase's own `Lines:` figure still has to be read from the phase PR's `Coverage` job and recorded in `68-HUMAN-EVIDENCE.md` (plan 68-09).
- EMBED-10 left Pending in REQUIREMENTS.md: this plan delivers only the coverage-treatment half; the real-weights run is recorded by a person and settled by the phase verifier.

## Known Stubs

None.

## Threat Flags

None. T-68-05 mitigated as planned.

## Self-Check: PASSED

- ci.yml, coverage.sh, testing-guide.md, 0006-coverage-gate.md modified and committed
- Commits 1efff9b and 05de074 exist
