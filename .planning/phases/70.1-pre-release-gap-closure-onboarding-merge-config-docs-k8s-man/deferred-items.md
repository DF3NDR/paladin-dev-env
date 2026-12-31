# Phase 70.1 deferred items

Out-of-scope discoveries made while executing a plan. None was changed.

| Found in | Item | Detail |
|----------|------|--------|
| 70.1-01 | `test_generate_sample_configs` changes the process working directory | `src/application/cli/commands/onboarding.rs`. Since 70.1-01 it runs in CI beside the other CLI unit tests. No other test under `application::cli` was found to read a relative path, and 30 local runs of the suite showed no failure. A future test that reads a relative path could become flaky. |
| 70.1-01 | The `Run CLI snapshot tests` guard cannot print its message when the log holds no `passed` figure | `.github/workflows/ci.yml`, job `cli-tests`. With `-eo pipefail` the failing `grep` ends the step first. The job still fails; only the explanation is missing. The two steps added by 70.1-01 use `\|\| true`. |
| 70.1-02 | `CONCERNS.md` still names the boot todo under `pending/` | `.planning/codebase/CONCERNS.md`, about line 103. The todo moved to `.planning/todos/completed/` and the workaround it describes is now the shipped behaviour. Outside this plan's files. |
| 70.1-02 | `k8s/configmap.yaml` has `redis:` and `minio:` sections that `Settings` does not read | The fields are `queue` and `file_storage` (70-REVIEW WR-05). `k8s/deployment.yaml` now passes both addresses as `APP_*` variables, so they reach the application; the ConfigMap sections stay inert. |
| 70.1-02 | Troubleshooting names a Redis StatefulSet and Secret that do not ship | `docs/src/operations/troubleshooting.md`, the Redis block above the object-store section: `statefulset redis` and `secret redis-auth`, with no `-n paladin`. `k8s/redis.yaml` is a Deployment named `paladin-redis` with no auth Secret. |
| 70.1-02 | `kubectl rollout restart deployment/paladin-rustfs` discards stored objects | `k8s/rustfs.yaml` uses an `emptyDir` for `/data`. The troubleshooting block says so; a persistent volume is not part of the reference manifest. |
| 70.1-03 | A `.env` value with a NUL byte makes `paladin` and `paladin-server` debug builds panic and print the value | Both load through `dotenv::dotenv()`, which sets variables with `std::env::set_var`; its panic message holds the value. `paladin-cli` refuses such a file since 70.1-03 (`env_file::load`). Plan 70.1-11 moves these two to `dotenvy`, which has the same behaviour. |
