# Phase 70.1 deferred items

Out-of-scope discoveries made while executing a plan. None was changed.

| Found in | Item | Detail |
|----------|------|--------|
| 70.1-01 | `test_generate_sample_configs` changes the process working directory | `src/application/cli/commands/onboarding.rs`. Since 70.1-01 it runs in CI beside the other CLI unit tests. No other test under `application::cli` was found to read a relative path, and 30 local runs of the suite showed no failure. A future test that reads a relative path could become flaky. |
| 70.1-01 | The `Run CLI snapshot tests` guard cannot print its message when the log holds no `passed` figure | `.github/workflows/ci.yml`, job `cli-tests`. With `-eo pipefail` the failing `grep` ends the step first. The job still fails; only the explanation is missing. The two steps added by 70.1-01 use `\|\| true`. |
