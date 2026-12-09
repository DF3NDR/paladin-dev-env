# Phase 61 Correctness Evidence

Plan 61-08, FIXES-10 / FIXES-11 / FIXES-07 fault matrix / phase gate. One 4-CPU sandbox, raw output kept in the executor scratchpad (not in the repository).

- **FINAL_SHA:** `43c1fcf0b1187c391dfac33f29ad131e42b7f100` (the parent of the commit that adds this file). `git status --porcelain -- src crates tests` printed nothing before the build and the loops, and no source changed during them.
- **Plan-start SHA of plan 61-08:** `d7377654a062b07044b236eff13cb397e7b66110`.
- **Binary A (FIXES-10):** `target/debug/deps/paladin-6d60afe3c570d7ea` from `cargo test --offline -p paladin-ai --lib --features web-server --no-run`.
- **Binary B-literal (plan's command):** `target/debug/deps/paladin-c3930261b6291112` from `--no-default-features --features cli,llm-deepseek`.
- **Binary B (FIXES-11, the set the bar is claimed on):** `target/debug/deps/paladin-ff052c6bc2e0fd3b` from `--no-default-features --features cli,llm-openai,llm-anthropic,llm-deepseek`.

## Loop A: FIXES-10, 20 consecutive full-binary runs

Command, 20 times: `cargo test --offline -p paladin-ai --lib --features web-server -- --skip build_run_api_persists`. The skip is the one the v0.11.1 evidence used (it excludes `build_run_api_persists_*`; the binary reports `2 filtered out`). Every iteration exited 0.

- `test result: ok` lines: 20 of 20, no `FAILED`.
- `local_cancel_signals_token ... ok`: 20 of 20. `cross_instance_cancel_probe ... ok`: 20 of 20.

```
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 23.04s
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 22.79s
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 22.73s
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 22.90s
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 22.90s
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 22.13s
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 22.91s
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 22.83s
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 22.01s
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 22.54s
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 22.64s
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 22.13s
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 22.08s
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 21.69s
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 21.94s
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 22.02s
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 23.23s
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 22.15s
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 22.02s
test result: ok. 1571 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 22.63s
```

Named-test lines (40):

```
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
test application::services::run::cancel_tests::local_cancel_signals_token ... ok
test application::services::run::cancel_tests::cross_instance_cancel_probe ... ok
```

## Stress variant: cancel tests

8 background workers, each `taskset -c 0` (all pinned to one CPU), each running binary A directly 100 times with `--exact application::services::run::cancel_tests::local_cancel_signals_token application::services::run::cancel_tests::cross_instance_cancel_probe` (each invocation runs both tests).

| Worker | Invocations | Exit 0 |
|---|---|---|
| 1 | 100 | 100 |
| 2 | 100 | 100 |
| 3 | 100 | 100 |
| 4 | 100 | 100 |
| 5 | 100 | 100 |
| 6 | 100 | 100 |
| 7 | 100 | 100 |
| 8 | 100 | 100 |

- Total: **800 invocations (1,600 test executions), 800 `test result: ok. 2 passed; 0 failed` lines, 0 failed.** `local_cancel_signals_token ... ok`: 800; `cross_instance_cancel_probe ... ok`: 800.
- Before the fix this variant reproduced 1 failure in 96 runs (61-RESEARCH R6).

## Loop B: FIXES-11, 20 consecutive full-binary runs

Command, 20 times: `cargo test --offline -p paladin-ai --lib --no-default-features --features cli,llm-openai,llm-anthropic,llm-deepseek` (no `--skip`). Every iteration exited 0.

- `test result: ok` lines: 20 of 20, no `FAILED`; each reads `1678 passed; 0 failed; 6 ignored`.
- `treasury_spend_prints_one_row_per_currency ... ok`: 20 of 20. `treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok`: 20 of 20.

```
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 11.26s
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 11.31s
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 11.52s
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 11.08s
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 10.90s
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 11.59s
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 10.71s
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 11.02s
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 10.86s
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 11.42s
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 10.92s
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 10.83s
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 10.91s
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 10.80s
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 11.17s
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 11.06s
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 10.43s
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 10.70s
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 10.90s
test result: ok. 1678 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 10.55s
```

Named-test lines (40):

```
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
test application::cli::commands::treasury::tests::treasury_spend_prints_one_row_per_currency ... ok
test application::cli::commands::treasury::tests::treasury_spend_tracer_reads_settlements_from_sqlite_ledger ... ok
```

### Finding: the plan's literal Loop B feature set fails seven unrelated tests, deterministically

The plan's command used `--features cli,llm-deepseek`. I ran that exact command 20 times first (binary B-literal). Result: **20 of 20 runs ended `test result: FAILED. 1665 passed; 7 failed; 6 ignored`**, with the same seven failures every time, and both named treasury tests `... ok` in all 20 runs. The seven are in `config::agent_runtime::tests` (`build_chain_builds_a_steps_chain_paced_and_unpaced`, `build_chain_uses_the_documented_fixed_order`, `build_chain_with_model_fallback_builds_paced_and_unpaced`, `config_holds_no_credential`, `resolve_chain_builds_ports_in_configured_order`, `resolve_steps_builds_each_step_with_its_own_model_from_the_llm_blocks`, `resolve_steps_collects_every_failure_naming_provider_index_and_model`). Each panics with `provider 'openai' is not compiled into this build` or `provider 'anthropic' ... is not compiled into this build`: those tests need the `llm-openai` and `llm-anthropic` features, which the crate's `default` set carries (`default = ["llm-openai", "llm-anthropic", "llm-deepseek"]`) and `--no-default-features --features cli,llm-deepseek` drops. This is a property of the feature set the plan chose (added in 61-03 deviation 1 because `cli` alone does not compile), not a flake and not related to any phase 61 change; no phase 61 diff touches `src/config/agent_runtime.rs`.

Action taken: I switched Loop B to `cli` plus the three default provider features (the closest local approximation of the CI `Build & Test (cli)` job, which gets its providers through workspace feature unification). Before the counted 20 runs I executed that set twice as a probe (both green, 1678 passed); those two probe runs are not among the 20 counted. The 20 counted runs above are all green. The 20 failed literal runs are reported here, not hidden, and the plan's literal command remains a failing configuration on this tree. Its `cargo clippy --lib --profile test` form passes (below).

## FIXES-11 cause statement (D-19)

For `treasury_spend_prints_one_row_per_currency` the exposure was eliminated: plan 61-03 gave the test an explicit window after the last settlement, asserts every settlement reached `Settled`, and prints the table on failure. The cause of the original CI failure (F-58-03) was not established: the failing CI output was never reproduced locally and no mechanism was proven. 20 clean runs on one sandbox show the exposure is not observable here, nothing more.

## Fault matrix (FIXES-07)

`cargo test --offline -p paladin-ai --lib --features web-server -- fault_matrix` on FINAL_SHA:

```
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 1556 filtered out; finished in 0.61s
```

No route is pinned as a defect: plan 61-09 fixed the two defects plan 61-07's matrix found (a parked run and a completed run each recorded `failed` after one write fault). `.planning/WINDOWS.md` reads `open_count: 0`.

## Phase gate on FINAL_SHA

| Command | Exit | Result line |
|---|---|---|
| `cargo test --offline --workspace` | 0 | 63 `test result` lines, none FAILED; sums to 7973 passed, 0 failed (includes doc tests) |
| `cargo test --offline -p paladin-storage --features sqlite,postgres --lib` | 0 | test result: ok. 713 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out |
| `cargo test --offline -p paladin-eval` | 0 | all suites ok, 0 failed |
| `cargo fmt --all --check` | 0 | clean |
| `cargo clippy --offline --workspace --all-targets -- -D warnings` | 0 | no warnings |
| `cargo clippy --offline -p paladin-ai --all-targets --features web-server -- -D warnings` | 0 | no warnings |
| `cargo clippy --offline -p paladin-ai --lib --profile test --no-default-features --features cli,llm-openai,llm-anthropic,llm-deepseek -- -D warnings` | 0 | no warnings |
| `cargo clippy --offline -p paladin-ai --lib --profile test --no-default-features --features cli,llm-deepseek -- -D warnings` | 0 | no warnings (the plan's literal set, lint only) |
| `make api-surface` | 0 | API surface unchanged (4331 items) |
| `./scripts/check-migration-allowlist.sh` | 0 | allowlist set-equal to the 12.2 register |
| `make security` | 0 | advisories ok, bans ok, licenses ok, sources ok |

The paladin-storage Postgres lib tests are in the `--features sqlite,postgres` run above; whether they reached a live server in this run is not established by its output (a skipped Postgres wrapper prints nothing on pass). The live-server proof is 61-01-SUMMARY's recorded run (`test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 666 filtered out`, `grep -c 'SKIP: postgres-test'` printed 0), and the CI `Postgres Storage Contract Suites (live server)` job stays listed below.

`cargo doc` for `paladin-storage --features redis-cache` was run in Task 1 (exit 0, with one pre-existing `unresolved link to crate::redis::RedisQueueConfig` warning at `node_cache/redis.rs:94`, a doc comment this phase did not edit).

## Credential-handling review (security.instructions.md) over `git diff 033cb65 43c1fcf -- src crates tests`

Result: no finding.

- No new log line interpolates a key, secret or admission contents: the only new `log::` calls are in `submission.rs`'s `AdmissionSettlement` drop guard and carry the run id only; a test asserts the rendered message contains none of `Admission`, `notice`, `tenant`, `api_key`, `ApiKey`.
- Error text reaching a run row is unchanged in kind: the worker's outcome strings still come from the engine and port errors as before; this phase changes when they are written (atomically with the status), not what they contain. The new money-refusal error carries a fixed sentence and a fixed example, not the offending value or any key.
- No new HTTP client and no new `reqwest` use anywhere in the phase diff; no config type carrying a key gained a `Debug` or serialisation path.
- Reviewed by reading the diff and a grep over its added lines for logging macros, `Client::`, `reqwest`, `api_key`, `secret`, `token`; the `token` hits are the queue `LeaseToken` forwarding in test doubles. This is a manual review, not static taint analysis (there is none for first-party Rust, per security.instructions.md).

## Honesty notes

- One 4-CPU sandbox is not CI. 20 clean runs alone cannot rule out a rare flake (a 1% flake survives 20 runs 82% of the time); the stress variant is the discriminating check for the cancel tests, and CI remains the wider proof.
- The three sibling cancel tests plan 61-03 left unchanged (`cancel_and_capture_done`, `same_instance_cancel_streams_done_cancelled`, `cross_instance_cancel_streams_done_cancelled`) share the race class; they ran inside every Loop A run but were not stress-targeted.
- Loop B and the cli clippy gates ran with `cli` plus provider features, not the CI job's exact `cli` set, which does not compile under `-p paladin-ai` (61-03 deviation 1). The plan's literal `cli,llm-deepseek` set fails seven unrelated tests (finding above).
- Loop A skips `build_run_api_persists_*`, as the v0.11.1 evidence did.
- `cargo llvm-cov` was not run locally.

## CI-only items

None of these ran here and none is reported as passed:

1. **`Semver Checks` job**: confirms the two deliberate breaks (`RunRepositoryPort::transition_with_outcome` in `paladin-ports`, `RunStatusValue::Cancelled` in `paladin-eval`) are the only ones reported, and whether the facade `paladin-ai` is also flagged for the re-used trait (assumption A2). `cargo semver-checks` was not run locally.
2. **`Postgres Storage Contract Suites (live server)` job** (`ci.yml`): the live-server proof on the final tree. 61-01-SUMMARY records a live local run (47 passed, 0 failed, no SKIP) from plan 61-01's commit, not from FINAL_SHA.
3. **`coverage` job**: the 82% workspace line floor (ADR-0006).
4. **`feature-flags.yml` `Build & Test (cli)` job**: the exact `--no-default-features --features cli` build and test, the job where `treasury_spend_prints_one_row_per_currency` originally failed.

## Release-phase retirement

Two crate-wide semver lint allows exist only because the baseline is the published 0.11.1. Both are retired when the semver baseline re-pins to 0.12.0:

- `trait_method_added = "allow"` in `crates/paladin-ports/Cargo.toml`, mirrored by the `[[entry]]` for `paladin-ports` / `RunRepositoryPort` in `.cargo/semver-checks-allowlist.toml` (FIXES-07). It is crate-wide, so it also hides any other added trait method in `paladin-ports` until retired.
- `enum_variant_added = "allow"` in `crates/paladin-eval/Cargo.toml`, mirrored by the `[[entry]]` for `paladin-eval` / `RunStatusValue` (FIXES-04). It is crate-wide, so it also hides any other added enum variant in `paladin-eval` until retired.
