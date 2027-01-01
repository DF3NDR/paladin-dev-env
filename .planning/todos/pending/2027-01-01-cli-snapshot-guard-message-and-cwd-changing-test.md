---
created: 2027-01-01T00:00:00Z
title: "CI snapshot guard cannot print its message; a CLI unit test changes the process working directory"
area: ci
severity: minor
owner: repo maintainer
dispositioned_by: owner, 2027-01-01, "Approve grouping" (phase 70.1 open-defect triage, group B, deferred to Phase 71)
---

## Problem

Logged during phase 70.1 and not changed there. Text as recorded in the phase's `deferred-items.md`:

- **The `Run CLI snapshot tests` guard cannot print its message when the log holds no `passed` figure** (found in 70.1-01). `.github/workflows/ci.yml`, job `cli-tests`. With `-eo pipefail` the failing `grep` ends the step first. The job still fails; only the explanation is missing. The two steps added by 70.1-01 use `\|\| true`.
- **`test_generate_sample_configs` changes the process working directory** (found in 70.1-01). `src/application/cli/commands/onboarding.rs`. Since 70.1-01 it runs in CI beside the other CLI unit tests. No other test under `application::cli` was found to read a relative path, and 30 local runs of the suite showed no failure. A future test that reads a relative path could become flaky.

## Not decided

How each is to be fixed. The owner deferred these to Phase 71; no design was chosen.
