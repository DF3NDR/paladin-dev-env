---
created: 2026-12-26T22:00:00Z
title: "lcov.info is tracked in git, so a failed coverage run leaves an old report to be read or uploaded"
area: ci
severity: major
files:
  - lcov.info
  - .gitignore
  - .github/workflows/ci.yml
owner: unassigned
dispositioned_by: phase 70 plan 70-11 (CIREL-12)
---

## Problem

`lcov.info` is committed (`9786e62c`, 2026-08-13) although `.gitignore` lists it. Every checkout therefore
holds a report from August 2026 before any test runs.

## Evidence

- `git ls-files lcov.info` names it. Its `LF:`/`LH:` sum is `23182/33944 = 68.29%`.
- On the bare-host walk of 2026-12-26 two `make coverage` runs failed and the file stayed unmodified, so the
  guide's figure snippet would have printed the old figure and `test -f lcov.info` passed.
- Read from `.github/workflows/ci.yml`, not observed in a run: in the `coverage` job the upload step runs
  `always()`, so after a failed `Measure coverage` it has the committed file to send to Codecov under the
  new commit's SHA. `Coverage summary` is skipped in that case.

## What to do

`git rm --cached lcov.info` (the `.gitignore` entry already covers it). Then check that nothing reads the
committed copy, and simplify the two sentences in the testing guide that warn about it ("Reading the output"
and "Codecov behaviour"). With the file gone, an upload after a failed test run fails for want of a file, which
is what the guide said before plan 70-11.

## Resolution

Resolved by Phase 70 plan 70-13 on 2026-12-27 (CIREL-11). `lcov.info` is no longer tracked (`.gitignore` already
listed it; history is not rewritten). `scripts/coverage.sh` deletes any earlier file before its service probes,
so the file exists afterwards only if that run wrote it. `Upload coverage to Codecov` runs on `!cancelled()` and
`hashFiles('lcov.info') != ''`, with the fork and Dependabot clauses and every input unchanged.
`tests/scripts/coverage_test.sh` pins all three. Nothing read the committed copy: `ci.yml`, the script and the
testing guide's snippet each want the run's own file, and `.pre-commit-config.yaml` only excludes the name. The
guide's two warnings are replaced.

The CI skip after a failed run is shown by the harness and by reading the workflow. It has not been observed in
a failing run.
