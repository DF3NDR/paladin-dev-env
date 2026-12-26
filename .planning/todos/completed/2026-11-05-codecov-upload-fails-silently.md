---
created: 2026-11-05T00:00:00Z
title: "Codecov upload fails silently (no CODECOV_TOKEN, fail_ci_if_error unset) and sweeps non-coverage JSON files"
area: ci
severity: minor
files:
  - .github/workflows/ci.yml
owner: repo maintainer
recheck_by: 2026-11-09
dispositioned_by: Phase 58 plan 58-06 (R-72)
resolves_phase: 70
---

## Problem

Codecov upload fails silently (no CODECOV_TOKEN, fail_ci_if_error unset) and sweeps non-coverage JSON files.

Carried into the v0.11.1 pre-tag audit register as R-72; it is not fixed in v0.11.1 (the milestone is a no-new-features patch).

## What is already true

Re-proof recorded by plan 58-05 on head 9eba21d9b: read STATE.md and .github/workflows/ci.yml on 9eba21d9b: the decision to supply CODECOV_TOKEN and set fail_ci_if_error, or drop the step, is still open; the 82 percent floor gate (cargo llvm-cov --fail-under-lines) is unaffected

## What to do

supply CODECOV_TOKEN and set fail_ci_if_error, or drop the step.

Re-check by 2026-11-09 (the maintainer's `DATE`, plan 58-05, `58-CI-EVIDENCE.md` `## Maintainer decisions (58-05)`); owner repo maintainer.

## Source

- Finding: STATE Blockers/Concerns (v0.11.0 close); 47-CI-EVIDENCE Findings
- Register row: R-72 in `.planning/phases/58-crate-release/58-AUDIT-DISPOSITIONS.md`

## Resolution

Resolved by Phase 70 plan 70-10 on 2026-12-26 (CIREL-11, D-01 to D-06). The step was kept and authenticated
(D-01, D-02): it passes `CODECOV_TOKEN` and sets `fail_ci_if_error: true`. It is skipped on fork pull requests
and Dependabot runs (D-03), sends only `lcov.info` with the file search off (D-04), and Codecov's statuses stay
informational (D-06). One green authenticated upload is recorded in `70-CI-EVIDENCE.md`, "Codecov upload
(CIREL-11)" (D-05): run 51990232074, job 160746723226, commit `189830c1`.
