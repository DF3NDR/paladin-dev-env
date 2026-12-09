---
phase: 61-durable-runtime-correctness
plan: 06
subsystem: eval-harness
tags: [paladin-eval, run-status, cancelled, semver-break, migration-register, FIXES-04]

requires:
  - phase: 61
    provides: "plan 61-01 first phase-61 MIGRATION 12.2 row and allowlist entry (paladin-ports | RunRepositoryPort)"
provides:
  - "RunStatusValue::Cancelled (serialised cancelled) and its run_status_matches arm"
  - "Refreshed docs/schemas/eval-scenario.schema.json carrying cancelled"
  - "MIGRATION 12.2 Y row, mirrored semver-checks allowlist entry and crate-wide enum_variant_added allow for paladin-eval"
  - "eval-harness guide run_status row and paladin-eval CHANGELOG entry"
affects: [61-08 (retire the crate-wide enum_variant_added allow at the 0.12.0 baseline re-pin)]

tech-stack:
  added: []
  patterns:
    - "Three-artifact break in one commit: MIGRATION 12.2 row + allowlist entry + crate-wide lint allow, checked by scripts/check-migration-allowlist.sh"

key-files:
  created: []
  modified:
    - crates/paladin-eval/src/scenario.rs
    - crates/paladin-eval/src/assertion.rs
    - crates/paladin-eval/Cargo.toml
    - docs/schemas/eval-scenario.schema.json
    - MIGRATION.md
    - .cargo/semver-checks-allowlist.toml
    - docs/src/user-guides/eval-harness.md
    - crates/paladin-eval/CHANGELOG.md

key-decisions:
  - "RunStatusValue stays exhaustive (not #[non_exhaustive]); that is a deferred idea in CONTEXT, so the break is registered instead of avoided"
  - "Cancelled is asserted at the assertion level only: the eval runner has no cancel seam (61-RESEARCH Open Question 6)"

patterns-established: []

requirements-completed: [FIXES-04]

duration: two sessions (tracer f47597c, then this continuation)
completed: 2026-12-04
status: complete
---

# Phase 61 Plan 06: run_status cancelled in paladin-eval Summary

**An eval scenario can now assert `run_status: cancelled`: `RunStatusValue::Cancelled` is paired with `RunFinishStatus::Cancelled`, the schema golden carries it, and the deliberate break is registered, mirrored and allowed in one commit.**

## Performance

- **Tasks:** 2 of 2 (Task 1 was the tracer, approved at the feedback gate)
- **Task commit:** f47597c080a674a95cf22670090db93fc3a2ae61 (Task 1)
- **Task 2 commit:** f105576e343d689b2f114cb269be2ab2ab049113
- **Files modified:** 8

## Accomplishments

- `RunStatusValue::Cancelled` added after `AwaitingInput`; `run_status_matches` has the explicit `(RunFinishStatus::Cancelled, RunStatusValue::Cancelled)` arm, so a Completed run fails a `cancelled` assertion (T-61-22).
- Rustdoc on `RunStatusValue` and `run_status_matches` rewritten: it mirrors every `RunFinishStatus`, with no remaining "deferred to the next minor" wording.
- Schema golden refreshed; `cargo test --offline -p paladin-eval` passes without `UPDATE_EVAL_SCHEMA`.
- Break register (D-15, D-17): MIGRATION 12.2 Y row for `paladin-eval | RunStatusValue` (FIXES-04), mirrored `enum_variant_added` allowlist entry, and crate-wide `enum_variant_added = "allow"` in `crates/paladin-eval/Cargo.toml`; `./scripts/check-migration-allowlist.sh` exits 0 with both phase-61 pairs.
- User guide `run_status` row lists all five values including `cancelled`; paladin-eval CHANGELOG `[Unreleased]` has an `Added` entry flagging the downstream exhaustive-match break.

## Task commits

Task commit: f47597c080a674a95cf22670090db93fc3a2ae61 (Task 1, tracer)
Task commit: f105576e343d689b2f114cb269be2ab2ab049113 (Task 2)

## RED evidence

Before the variant existed, `cargo test --offline -p paladin-eval --lib run_status_cancelled` failed with `could not compile paladin-eval (lib test) due to 3 previous errors`, each E0599 `no variant named Cancelled found for enum scenario::RunStatusValue`, at assertion.rs:1373, assertion.rs:1380 and scenario.rs:1073. The two tests (`run_status_cancelled_deserialises_from_yaml`, `run_status_cancelled_passes_on_a_cancelled_run_and_fails_on_a_completed_one`) were not committed in that state.

## Deviations from Plan

**1. [Wire shape] Assertion YAML is `run_status: cancelled`, not `{ kind: run_status, status: cancelled }`**
- **Found during:** Task 1
- **Issue:** `Assertion` is externally tagged, so the plan's `kind:`/`status:` form does not deserialise.
- **Fix:** The scenario test and the guide row use `run_status: cancelled`. The test name and intent are unchanged.
- **Commits:** f47597c, f105576

**2. [Schema diff wider than "only adds cancelled"]**
- **Found during:** Task 1
- **Issue:** Three description strings in the generated schema changed because they mirror the rewritten rustdoc.
- **Fix:** Accepted; the golden is regenerated from the rustdoc, so this is the intended consequence of the rustdoc rewrite.
- **Commit:** f47597c

**3. [Task 2] The run_status example cell was changed, not kept**
- **Issue:** The plan said to keep the example cell, but its `{ kind: run_status, status: completed }` form is invalid for the same reason as deviation 1.
- **Fix:** The row's example is `run_status: cancelled`.
- **Commit:** f105576

## Deferred Issues

The other eleven rows of the "twelve assertions" table in `docs/src/user-guides/eval-harness.md` (and the YAML example at lines 35-36) use the same invalid `kind:` form. Pre-existing and out of scope for this plan; not fixed here.

## Verification

- `cargo test --offline -p paladin-eval`: 58 unit, 12 integration, 1 schema_golden, 4 doc passed (rerun after Task 2).
- `./scripts/check-migration-allowlist.sh` exit 0; clippy `-D warnings` and `cargo fmt --all --check` clean (Task 1 run).
- `make api-surface`: "API surface unchanged" (4331 items); no CHANGELOG/surface refresh needed.
- No mdbook target in the Makefile, so the docs build was not run; grep checks passed instead.

## Threat Flags

None. T-61-22 mitigated by the explicit match arm and the Completed-run failure test; T-61-23 mitigated by the three-artifact commit, with retirement of the crate-wide allow listed for plan 61-08.

## Known Stubs

None.

## Self-Check: PASSED

Commits f47597c and f105576 exist; all eight modified files exist; working tree clean after Task 2.
