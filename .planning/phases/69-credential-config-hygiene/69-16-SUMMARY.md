---
phase: 69-credential-config-hygiene
plan: 16
subsystem: ci-gates
tags: [env-mutation, worker-secrets, check-gates, ci, allowlist, hygiene]

requires:
  - phase: 69-credential-config-hygiene
    provides: "69-02 check-env-mutation.sh and its harness; 69-12 and 69-14 conversions and their allowlist candidates; 69-15 check-worker-secrets.sh"
provides:
  - "scripts/check-env-mutation.allowlist: two reasoned entries (tests/lib.rs RUST_BACKTRACE, tests/cli/mod.rs NO_COLOR); the real tree reports STATUS: OK"
  - "tests/scripts/check-env-mutation_test.sh: real-tree STATUS: OK assertion after the fixture cases, before the cksum check (35 assertions)"
  - "Makefile targets check-env-mutation and check-worker-secrets, both prerequisites of check-gates"
  - "CI steps 'Check tests do not mutate the process environment (HYG-07)' and 'Check worker pods mount no admin API keys (HYG-04)' beside the GATE-08 first-log-line step"
affects: [69-17 (api-surface baseline refresh, CHANGELOG, requirement ticking)]

tech-stack:
  added: []
  patterns:
    - "Gate wiring last: Makefile target with a ## description plus a named CI step, because CI never calls make check-gates"

key-files:
  created: []
  modified:
    - scripts/check-env-mutation.allowlist
    - tests/scripts/check-env-mutation_test.sh
    - Makefile
    - .github/workflows/ci.yml

key-decisions:
  - "Allowlist entries are keyed on the variable name (RUST_BACKTRACE, NO_COLOR) and path, so a second mutation in either file still fails the gate"
  - "#[serial] cleanup on tests that write no environment was not done: no speculative removal (optional per the orchestrator)"

requirements-completed: []  # HYG-07 and HYG-04 contribution recorded below; plan 69-17 (phase gate) ticks every HYG requirement

duration: n/a
completed: 2026-12-16
status: complete
---

# Phase 69 Plan 16: Env-mutation and worker-secrets gates wired into check-gates and CI Summary

**The real tree reports zero process-env mutations outside a two-entry reasoned allowlist, and both Phase 69 gates (HYG-07 env-mutation, HYG-04 worker-secrets) now run in `make check-gates` and as named CI steps, so either can fail a pull request.**

## Accomplishments

- Task 1 (tracer, commit d2b32679): populated the allowlist, added the real-tree assertion to the harness, added `check-env-mutation` to the Makefile and `check-gates`, added the CI step.
- Task 2 (commit ccea486a): added `check-worker-secrets` to the Makefile and `check-gates`, and the CI step.
- Tracer gate pre-approved by user (2026-12-16, phase 69); its verify (`check-env-mutation.sh`, the harness, `make check-gates`) was re-run and passed before continuing.

## Real-tree gate output

Before the allowlist (HEAD fa43e2f3):

```
STATUS: FAIL
FAIL: ENV_MUTATION: tests/lib.rs:95: process environment mutated outside scripts/check-env-mutation.allowlist
FAIL: ENV_MUTATION: tests/cli/mod.rs:52: process environment mutated outside scripts/check-env-mutation.allowlist
FAIL: 2 process-env mutation(s) in 2 file(s); 0 stale and 0 bad allowlist line(s); 0 probe target(s) missing
```

After:

```
STATUS: OK
OK: 844 file(s) scanned, 0 process-env mutation(s) (allowlisted: 2)
```

No other mutation was found, so none was converted or stopped on.

## Final allowlist entries

| Path | Snippet | Reason |
|------|---------|--------|
| tests/lib.rs | RUST_BACKTRACE | std's panic hook reads RUST_BACKTRACE straight from the process environment, so no injected lookup can reach it (69-12); written once in the test bootstrap under a Once with a constant value |
| tests/cli/mod.rs | NO_COLOR | OutputFormatter (src/application/cli/formatters/output.rs) and TableFormatter (table.rs) read NO_COLOR straight from the process, and deleting the write fails error_output_test::test_emoji_fallback (69-14); written once in ensure_no_color under a Once with a constant value |

## Gates proven red on a planted defect

- env-mutation: planted an untracked `tests/zz_planted_env.rs` calling `std::env::set_var` on an inert label; `make check-env-mutation` printed `FAIL: ENV_MUTATION: tests/zz_planted_env.rs:2` and exited non-zero. Removed. Also planted a stale allowlist line (`tests/lib.rs|NO_SUCH_VAR|reason`): `FAIL: STALE_ALLOW` at that line. Reverted.
- worker-secrets: changed the config volume `secretName` in `k8s/server/worker-deployment.yaml` from `paladin-worker-secrets` to `paladin-server-secrets`; `make check-worker-secrets` printed `FAIL: WORKER_REFS_SERVER_SECRET ... volumes[0].secret.secretName` and exited non-zero. Restored with `git checkout` of that one file.

## Verification run

| Command | Result |
|---------|--------|
| `./scripts/check-env-mutation.sh` | STATUS: OK, exit 0 |
| `bash tests/scripts/check-env-mutation_test.sh` | OK, 35 of 35 assertions |
| `make check-worker-secrets` | STATUS: OK, 2 manifests, 0 findings |
| `make check-gates` | exit 0 (run after each task) |
| `make test-shell-guards` | exit 0, 88 assertions in the last harness (run after committing; see deviation) |
| `make check-workflow-triggers` | pass, 7 workflow files |
| `make check-workflow-suppressions` | pass, 181 run steps, no suppression |
| `python3 -c yaml.safe_load(ci.yml)` | parses |
| `grep -cE '^check-gates:.*check-env-mutation' Makefile` / `...check-worker-secrets` | 1 / 1 |
| `grep -c` of each script name in ci.yml | 1 / 1 |
| `grep -rnE 'fn apply_env_overrides\(&mut self\)' src/ \| grep -v env_utils.rs \| wc -l` | 0 |

The CI workflow itself was NOT executed (CI cannot be run from this environment); the new steps are checked only by the workflow guards and a YAML parse. The steps call the same scripts the Makefile targets call, which ran green here. `make api-surface` was not run and is not part of `check-gates`; 69-17 owns the baseline refresh.

## Test-count table (no test removed to reach zero)

The files holding `set_var` or `remove_var` at `d224a6c5` (45 files by `git grep` over src, tests and crates; the plan's 37 was the RESEARCH inventory, so this is the larger set). Counts are lines that are a `#[test]`, `#[tokio::test]`, `#[test_case]` or `#[rstest]` attribute (comment mentions excluded), and `#[ignore` attributes. Total tests 900 at phase start, 973 at HEAD; `#[ignore]` 3 and 3. No file has fewer tests or more ignores.

| File | tests @d224a6c5 | tests @HEAD | ignore @d224a6c5 | ignore @HEAD |
|---|---|---|---|---|
| crates/paladin-eval/src/runner.rs | 10 | 11 | 0 | 0 |
| crates/paladin-llm/src/gemini/adapter.rs | 135 | 135 | 0 | 0 |
| crates/paladin-llm/src/grok/adapter.rs | 39 | 39 | 0 | 0 |
| crates/paladin-llm/src/kimi/adapter.rs | 66 | 66 | 0 | 0 |
| crates/paladin-llm/src/ollama/adapter.rs | 26 | 26 | 0 | 0 |
| crates/paladin-llm/src/openai_compatible/adapter.rs | 48 | 48 | 0 | 0 |
| crates/paladin-llm/src/provider_factory.rs | 59 | 59 | 0 | 0 |
| crates/paladin-llm/src/qwen/adapter.rs | 38 | 38 | 0 | 0 |
| crates/paladin-llm/src/zai/adapter.rs | 54 | 54 | 0 | 0 |
| src/application/cli/commands/setup_check.rs | 11 | 13 | 3 | 3 |
| src/bin/paladin-server.rs | 32 | 39 | 0 | 0 |
| src/config/agent_runtime.rs | 36 | 40 | 0 | 0 |
| src/config/assistants.rs | 3 | 4 | 0 | 0 |
| src/config/citadel.rs | 7 | 9 | 0 | 0 |
| src/config/engine.rs | 12 | 13 | 0 | 0 |
| src/config/env_utils.rs | 12 | 18 | 0 | 0 |
| src/config/file_storage.rs | 4 | 7 | 0 | 0 |
| src/config/herald.rs | 9 | 12 | 0 | 0 |
| src/config/node_cache.rs | 7 | 9 | 0 | 0 |
| src/config/run_queue.rs | 6 | 7 | 0 | 0 |
| src/config/run_store.rs | 5 | 7 | 0 | 0 |
| src/config/run_stream.rs | 4 | 5 | 0 | 0 |
| src/config/run_worker.rs | 5 | 6 | 0 | 0 |
| src/config/schedules.rs | 4 | 5 | 0 | 0 |
| src/config/settings.rs | 5 | 11 | 0 | 0 |
| src/config/trace.rs | 7 | 10 | 0 | 0 |
| src/config/treasurer.rs | 55 | 59 | 0 | 0 |
| src/config/waypoint_retention.rs | 7 | 8 | 0 | 0 |
| src/config/waypoint_store.rs | 4 | 5 | 0 | 0 |
| src/config/webhooks.rs | 4 | 5 | 0 | 0 |
| src/infrastructure/adapters/logs/system_log_adapter.rs | 5 | 5 | 0 | 0 |
| src/infrastructure/cadence.rs | 12 | 13 | 0 | 0 |
| src/infrastructure/web/facade_provisioner.rs | 17 | 18 | 0 | 0 |
| src/infrastructure/web/run_api_wiring.rs | 58 | 70 | 0 | 0 |
| tests/cli/graph_export_test.rs | 6 | 7 | 0 | 0 |
| tests/cli/integration_tests.rs | 3 | 3 | 0 | 0 |
| tests/cli/mod.rs | 0 | 0 | 0 | 0 |
| tests/cli/run_export_test.rs | 7 | 8 | 0 | 0 |
| tests/integration/cli_integration_test.rs | 26 | 26 | 0 | 0 |
| tests/integration/e2e_platform_api_test.rs | 1 | 1 | 0 | 0 |
| tests/integration/system_log_integration_test.rs | 8 | 11 | 0 | 0 |
| tests/integration/v0_9_config_boot_test.rs | 9 | 9 | 0 | 0 |
| tests/lib.rs | 0 | 0 | 0 | 0 |
| tests/unit/llm/provider_factory_test.rs | 17 | 17 | 0 | 0 |
| tests/unit/settings_config_test.rs | 17 | 17 | 0 | 0 |
| TOTAL (45 files) | 900 | 973 | 3 | 3 |

## The "every `EnvOverridable` impl overrides `apply_env_overrides_from`" truth

`grep -rnE 'fn apply_env_overrides\(&mut self\)' src/ | grep -v src/config/env_utils.rs | wc -l` prints 0, so no impl outside the provided delegate overrides `apply_env_overrides`.

## Deviations from Plan

**1. [Process] check-workflow-suppressions harness fails while ci.yml is uncommitted.** `make test-shell-guards` includes a harness asserting `git status --porcelain -- .github/workflows/` is empty, so it failed (1 of 21) with Task 2's ci.yml edit uncommitted. It is not a defect in the change: after committing Task 2 the whole target exits 0. Task 1's `<verify>` did not include test-shell-guards and Task 2's was run after the commit.

**2. [Self-inflicted, recovered] A `git checkout` while proving the allowlist stale-entry case reverted my uncommitted allowlist edit.** I restored it from a copy taken before the plant and re-ran the gate (STATUS: OK) before committing; the committed content is the verified one.

Otherwise the plan executed as written. The optional `#[serial]` cleanup (treasurer tests and others) was not done, since I did not show each test writes no process-global state.

## Contribution to requirements (not ticked; 69-17 ticks)

- HYG-07: the gate is red on any new process-env mutation in src, tests or crates outside the two reasoned entries, in `make check-gates`, the harness and CI.
- HYG-04: the worker-secrets gate now fails a pull request that reconnects workers to `paladin-server-secrets`.

## Known Stubs

None.

## Follow-ups for 69-17

- Refresh the api-surface baseline (`make api-surface-update`) and add the CHANGELOG entry; `make api-surface` was not run here.
- Tick HYG-04 and HYG-07 (and the other HYG requirements) at the phase gate.
- Optional: drop `#[serial]` from tests that write no environment (the two treasurer tests named by the orchestrator) once shown safe.

## Self-Check: PASSED

- scripts/check-env-mutation.allowlist, tests/scripts/check-env-mutation_test.sh, Makefile, .github/workflows/ci.yml exist and are committed.
- Commits d2b32679 and ccea486a exist.
