---
phase: 59-owner-decisions-gate-repair
plan: 05
subsystem: testing
tags: [bash, release, errexit, gate, GATE-05]
requires: []
provides:
  - "release_body_fit_for_create returns 1 with `ERROR: release_body_fit_for_create: cannot write <path>` when the original-fits copy fails"
  - "_frb_fit_composed_body_in checks the curated scratch write, the captured fit log read and the fitted file read, each with a named error"
  - "compose_release_body returns 1 with `ERROR: compose_release_body: cannot write <path>` when its output redirect fails, and the recompose call propagates it"
affects: [phase-59-verification, release workflow]
tech-stack:
  added: []
  patterns:
    - "Explicit `if ! cmd; then echo ERROR ... >&2; return 1; fi` on every write or read that runs under suppressed errexit"
    - "Probe harness that wraps release_body_fit after the real fit to remove or replace a file mid-run, so a silent failure can be planted without chmod"
key-files:
  created: []
  modified:
    - scripts/release-body-fit.sh
    - scripts/finalize-release-body.sh
    - tests/scripts/release-body-fit_test.sh
    - tests/scripts/create-or-reuse-release_test.sh
    - tests/scripts/finalize-release-body_test.sh
key-decisions:
  - "The fitted file read is `cat -- file && printf x` inside `if !`; the old `cat file; printf x` let the trailing printf mask a failed cat"
  - "compose_release_body names its own write failure; the recompose call site only propagates with `|| return 1` so the error is printed once"
  - "Failure class in scope is an unwritable or vanished target only; disk-full and partial-write behaviour are not asserted (flagged assumption in the plan)"
requirements-completed: [GATE-05]
status: complete
duration: 20min
completed: 2026-12-02
---

# Phase 59 Plan 05: Release-body size-fit write checks Summary

**A failed write or read anywhere in the release-body size-fit path now returns non-zero with a named `ERROR:` line, instead of being swallowed where errexit is off.**

## Tasks

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | release_body_fit_for_create write check through the create-or-reuse caller | e56cb36 |
| 2 | Checked writes and reads in `_frb_fit_composed_body_in` and `compose_release_body` | b05458b |

### Task 1: release_body_fit_for_create (tracer)

- The original-fits branch now runs `if ! cp -- in out; then echo "ERROR: release_body_fit_for_create: cannot write ${out_file}" >&2; return 1; fi`. The over-limit branch needed no change: the python helper path (`sizes=$(...) || return 1`) and `release_body_length` are already checked.
- New case in `release-body-fit_test.sh` (Case L): the library is sourced through `RELEASE_BODY_FIT_LIB_ONLY=1`, the function is called inside `if !`, and the output sits under a nonexistent directory.
- New case in `create-or-reuse-release_test.sh` (case 15): a `mktemp` shim on PATH hands the script a fitted-body path under a nonexistent directory. The script's `mktemp` is the only thing that picks that path.
- Red first, against the unmodified script: 2 of 88 assertions failed in the fit harness (the call exited 0 and printed no named error) and 1 of 51 failed in the caller harness.
- Green after the fix: 88 of 88 and 51 of 51.
- Tracer gate (auto mode): both `<verify>` harnesses were re-run after the commit and passed, so expansion went ahead.

### Task 2: finalize-release-body.sh

- `_frb_fit_composed_body_in`: the curated `printf >` write, the `cat err_file >&2` relay and the fitted file read each fail with `ERROR: _frb_fit_composed_body_in: cannot write|read <path>`.
- `compose_release_body`: the brace group's `> "${output}"` redirect is followed by `|| { echo "ERROR: compose_release_body: cannot write ..." >&2; return 1; }`. The recompose call in `_frb_fit_composed_body_in` now ends `|| return 1`.
- New cases 30a to 30e in `finalize-release-body_test.sh`, all called inside `if !` through `FINALIZE_RELEASE_BODY_LIB_ONLY=1`:
  - 30a curated scratch file under a nonexistent work directory
  - 30b recomposed body whose output path became a directory after the first compose
  - 30c `compose_release_body` called directly with an output under a nonexistent directory
  - 30d fitted file removed before it is read back
  - 30e captured fit log removed before it is relayed
- Red first, against the Task 1 script: 5 of 134 assertions failed. Cases 30d and 30e exited **0** (a real silent failure: with the fitted file gone, the old read produced an empty curated section and the run reported success). Cases 30a to 30c exited 1, but only because a later length read tripped over the missing file; the named write error was absent.
- Green after the fix: 134 of 134.
- `make test-shell-guards` exits 0. `bash -n` is clean on both scripts.

## Deviations from Plan

**1. [Rule 1 - Bug] Fitted read masked by trailing printf**
- **Found during:** Task 2
- **Issue:** `fitted="$(cat "${fitted_file}"; printf x)"` takes the status of `printf x`, so a failed `cat` is invisible even with errexit on. Merely appending `|| return 1` would not have caught it.
- **Fix:** `if ! fitted="$(cat -- "${fitted_file}" && printf x)"; then ... return 1; fi`.
- **Commit:** b05458b

**2. Harness technique for case 30b to 30e (not a plan deviation, recorded for reviewers)**
The sandbox user is root, so permission-based failures are unavailable. Cases 30b, 30d and 30e wrap `release_body_fit` after the real fit has run to delete or replace a file. This is a test-only seam inside a subshell and does not touch the scripts.

**3. chmod in the shim**
The plan says neither new case uses `chmod`. Case 15 in `create-or-reuse-release_test.sh` runs `chmod +x` on its `mktemp` shim to make it executable. Nothing is made unwritable with it, which is what the rule guards against.

Otherwise the plan ran as written.

## Observations

- In the caller harness (case 15) the unmodified script already exited non-zero, because the unwritten fitted file then failed `_cor_build_payload` with `--body-file not found`. The red there is the missing named `cannot write` error and the failed assertion on it, not the exit code. The release run was therefore failing by accident downstream, and now fails at the right place with the right message.
- `shellcheck` is not installed in this container, so `shellcheck --severity=warning` was not run. CI pre-commit is authoritative.

## Known Stubs

None.

## Threat Flags

None. T-59-12 (unchecked write under suppressed errexit) and T-59-13 (run reports success without a body) are mitigated by the planted nonexistent-directory cases above.

## Self-Check: PASSED

- Files modified exist: `scripts/release-body-fit.sh`, `scripts/finalize-release-body.sh`, and the three `tests/scripts/*_test.sh` harnesses.
- Commits found in `git log`: e56cb36, b05458b.
- Final run: finalize-release-body 134/134, release-body-fit 88/88, create-or-reuse-release 51/51, `make test-shell-guards` exit 0.
