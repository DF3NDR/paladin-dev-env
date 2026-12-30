# Phase 70: deferred items

Found during execution, outside the scope of the plan that found them. Nothing here is fixed.

## From plan 70-02

- **A failing `rustc` still passes the toolchain check.** `check_rust_version`
  (`src/application/cli/commands/setup_check.rs`) reads only `rustc --version` stdout and never the
  exit status, so a `rustc` that starts and exits 1 shows `✓ Rust Toolchain ()` and does not change
  the exit code. Reproduced on 2026-12-24 with a stand-in `rustc` script on `PATH`.
  `docs/src/appendix/cli-setup-check.md` states this behaviour, so a fix must update the page.
- **The header box is two characters wider than its title row.** `OutputFormatter::header`
  (`src/application/cli/formatters/output.rs`) draws a border of `title.len() + 4` around a row of
  `title.len() + 2`. It shows in the pinned `setup-check` snapshots and in the page's output sample,
  so a fix must refresh both.

## From plan 70-04

- **The crate map's facade table omits real features.** `docs/src/api-reference/crate-map.md` says it lists every
  Cargo feature flag, but its `paladin-ai` table has no row for `llm-kimi`, `llm-qwen`, `llm-zai`, `llm-grok`,
  `llm-ollama`, `llm-gemini`, `llm-openai-compatible`, `local-embeddings`, `redis-cache`, `redis-cadence`, `otel` or
  `dev-ui`. The new class 10 only reports a row naming a feature that does not exist, not a missing row.
- **The architecture crate map is also incomplete.** `docs/src/architecture/crate-map.md` lists `sqlite` and `mysql`
  as the `paladin-storage` flags and a subset of the facade flags.

## From plan 70-05

Found while reading the ignored tests. The plan forbids changing a test, so the testing guide states each as
it is.

- **Four CLI "Docker services" tests always panic.** `service_available`
  (`tests/integration/cli_real_services_test.rs:16`) parses `localhost:<port>` as a `SocketAddr`, which fails
  for a host name. `test_redis_service_reachable`, `test_setup_check_redis_connection`,
  `test_all_services_health_check` and `test_service_unavailable_detection` fail whatever is running
  (run on 2026-12-24). Their ignore message also names `make services-up`, while their default ports are those
  of `docker/docker-compose.test.yml`.
- **`JsonHerald` leaves `final_output` out of a Battalion result.** `battalion_result_to_json`
  (`crates/paladin-herald/src/json_herald.rs`) serialises no final output, so
  `test_herald_pipeline_with_consolidated_types` fails. Whether that is a formatter bug or a stale assertion
  was not decided.
- **Ten ignored Herald tests pass today** (`tests/unit/herald_consolidation_test.rs`, one of them only with
  `--features cli`). Their "Will pass after ..." messages are out of date and they could be un-ignored.
- **The six invalid-key tests pass with no network.** In `setup_check.rs` and `onboarding.rs` they assert only
  `is_err()`, which a transport error also satisfies.
- **The CI step "Run Redis integration tests" selects no test.** `ci.yml`, job `integration-tests`, runs
  `cargo test redis_queue_integration_tests --release -- --ignored`, and
  `tests/integration/redis_queue_integration_test.rs` has no `#[ignore]` attribute. Read from the sources; the
  step was not run.
- **Not verified:** `tests/integration/anthropic_provider_test.rs` names `claude-3-5-sonnet-20241022` and
  `claude-3-haiku-20240307`. `provider_probe.rs` records that a retired claude-3 id was answered 404, so
  these tests may fail against the live API even with a key.

## From plan 70-06

Found while renaming the documented commands. All were invalid before the rename; the file and line list is in
`70-06-SUMMARY.md`.

- **`battalion run` has no `-i`, and `--type` is required.** The example configs, the `battalion new` template
  comments (`src/application/cli/templates/battalion_template.rs`) and `examples/README.md` show `-i "<text>"`. The
  command asks for its input at a prompt.
- **`muster` prints a follow-up command without `--type`** (`src/application/cli/commands/muster.rs:132`), so the
  printed line is rejected.
- **Campaign and Chain of Command do not run from the CLI** (`battalion run` returns "not yet implemented"), while
  the example configs and `cli-usage.md` show running them.
- **`maneuver execute` does not exist**, but the `maneuver` help line says `(visualize, validate, execute)`
  (`src/bin/paladin-cli.rs`) and `commands/maneuver.rs:18` shows it.
- **`sentinel.md` describes `agent run <name> --image ... --task ...`.** `agent run` takes `--config`, `--input` and
  `--document`; there is no `--image` or `--task`.
- **`examples/cli_configs/paladin_with_rag.yaml` does not load**: `agent run -c` reports
  ``missing field `system_prompt` ``. Its `--interactive` line (97) names no existing flag.
- **`paladin-cli features` prints links to files that do not exist** (`docs/QUICKSTART.md`, `docs/CLI_USAGE.md` and
  others, `src/application/cli/commands/features.rs`).
- **`cli-onboarding.md` shows output `onboarding.rs` does not print** (model lists at line 102 and 118, a response
  time at 119, "Measures response time" at 130). Outside D-23.
  Settled by plan 70-18 (2026-12-30).


## Found during plan 70-07 (not fixed)

- **`cli-configuration.md`'s agent YAML examples do not match the agent schema.** They use `llm: {provider, model,
  temperature}`, `garrison.path`, `garrison.max_entries` and `scheduler:`; `PaladinYamlConfig` requires top-level
  `model` and `provider: {type}` and reads garrison settings under `garrison.config`. Plan 70-07 removed only the
  `${...}` values and the environment-variable claims.
  Settled by plan 70-15 (2026-12-30).
- **Paladin cannot authenticate to Qdrant.** `QdrantSanctumAdapter::new` builds the client with no API key and no
  configuration key or variable supplies one, so an authenticated cluster (Qdrant Cloud included) rejects it. Plan
  70-07 says so in `sanctum-deployment.md`; adding the key is a feature.

## From plan 70-09

Seen in the phase gate; no manifest, lockfile or exception file changed in this phase.

- **`cargo audit` reports `pin-project-lite` 0.2.17 as yanked** (an allowed warning, `make security` exits 0).
- **Six `deny.toml` ignore entries match nothing** (`advisory-not-detected`): `RUSTSEC-2024-0436`,
  `RUSTSEC-2024-0449`, `RUSTSEC-2025-0057`, `RUSTSEC-2025-0119`, `RUSTSEC-2025-0134` and `RUSTSEC-2026-0249`.
  Whether the crates are gone or only outside cargo-deny's feature graph was not checked.

## From plan 70-10

- **The `pre-commit` workflow is red on the phase branch.** `fix end of files` rewrites
  `.planning/todos/completed/2026-11-05-stale-codeql-dismissal-line-anchors.md`, which ends in one blank line
  too many (moved and extended by plan 70-01). Run 51990232032 on `189830c1` shows it, and every `pre-commit`
  run listed for the branch from `f9e4aff4` to `7882bcb4` also concluded `failure`; only the log of run
  51990232032 was read. Every other hook in that log passed.

## From plan 70-11

Seen while recording the bare-host walk. None is fixed.

- **No bare-host coverage run has completed.** Todo
  `2026-12-26-bare-host-coverage-run-has-never-completed.md`.
- **`lcov.info` is tracked in git.** Todo `2026-12-26-tracked-lcov-info-survives-a-failed-coverage-run.md`.
  Settled by plan 70-13 on 2026-12-27: the file is untracked, removed before each measurement and uploaded only
  when the run wrote it.
- **`make coverage-html` does not go through `scripts/coverage.sh`.** The target calls `cargo llvm-cov` itself,
  so it exports no `TEST_*` endpoint or credential. Read from the `Makefile`; whether the HTML run works on a
  bare host with the test stack was not walked.
- **`docs/src/deployment/docker.md` says `make services-up` starts Redis and RustFS only.** On the walk it also
  started `paladin-app`. `docs/src/getting-started/installation.md` and `docs/src/appendix/cli-testing.md` say it
  starts MySQL; `docker/docker-compose.yml` defines no MySQL service.

## From plan 70-15

Seen while correcting the agent-file examples. None is fixed: the first two need product code, which the
plan does not allow, and the third is outside its sections.

- **`paladin-cli agent run` does not use `images`, `documents` or `vision_enabled` from the agent file.**
  `load_paladin_config` checks that the listed files exist, but `src/application/cli/commands/agent.rs` sends
  only what `--image` and `--document` name. `docs/src/appendix/sentinel.md` now says so above its two agent
  files; the three `examples/cli_configs/vision_*.yaml` files and `document_processing.yaml`, which carry
  those keys, were not edited. Read from the code; no run with a provider was made.
- **The 4000-token limit of a CLI garrison never applies.** `instantiate_garrison` sets `max_tokens: 4000`,
  but the entries `agent run` stores are built with `GarrisonEntry::new`, which sets no token count, so their
  sum is zero. Only `max_entries` limits them. `examples/cli_configs/paladin_with_garrison.yaml` still says
  the limit "controls total token usage". Read from the code; not measured in a run.
- **`docs/src/appendix/sentinel.md` shows `agent run` forms the CLI rejects:** a positional agent name and
  `--task`, above "YAML Configuration". `agent run` takes `-c` and `-i`; both forms were run and clap refused
  them.

## From plan 70-16

Seen while closing the troubleshooting page's secret commands. Neither is fixed: the plan's gap covers the
page's commands against `k8s/deployment.yaml` and `k8s/rustfs.yaml` only. Both were read from the files; no
command was run on a cluster.

- **The troubleshooting page does not repair the `k8s/server/` deployments.** The worker's provider key is
  `openai-api-key` in `paladin-worker-secrets` (`k8s/server/worker-deployment.yaml`) and the server's is
  `openai-api-key` in `paladin-server-secrets` (`k8s/server/deployment.yaml`), so the page's `OPENAI_API_KEY`
  commands change neither. The page's note about other manifests speaks of other key names in the
  `secretKeyRef` entries, not of another secret name.
- **Two manifest sets use one secret name for different keys.** The worker also reads `paladin-secrets` in
  namespace `paladin`, with keys `run-db-url` and `redis-url`, and `k8s/README.md` (line 60) creates it with
  `kubectl create secret generic`. `k8s/secret.yaml.example` defines a secret of the same name and namespace
  with other keys. A cluster that runs both sets needs one secret holding both, and the README's `create`
  would be refused if the secret already existed. `tests/scripts/doc-secret-commands_test.sh` reads neither
  `k8s/server/` manifest and does not judge `k8s/README.md`.

## From plan 70-17

Seen while correcting the `config.yml` garrison sections. Neither is fixed: the plan corrects the sections
only and changes no product code. Both were read from the code; nothing was measured in a run.

- **The application loads the `garrison` section of `config.yml` but does not use it.** A search of `src` and
  `crates` finds no caller of `Settings::get_garrison_config` or `GarrisonSettings::validate` outside tests.
  The section must still be complete or loading fails. So the `APP_GARRISON_*` variables, the `validate`
  rules and the reduced limits under "Garrison Too Large" on the troubleshooting page and under "High Memory
  Usage" in `docs/src/deployment/docker.md` change nothing at run time.
- **The "GarrisonConfig" table of `docs/src/user-guides/garrison-memory.md` is wrong.** It gives the default
  `eviction_strategy` as `Oldest`, which is not a variant of `EvictionStrategy`, and the default `max_tokens`
  as none. `GarrisonConfig::default()` in `paladin-core` uses `ImportanceBased` and `Some(4000)`.

## From the gap closure plans 70-15 to 70-18

Seen and not fixed, beyond the items under 70-15, 70-16 and 70-17 above. Checked on 2026-12-30 by
reading the files unless the item says that it was run.

- **`kubernetes.md` and `production.md` use lower-case key names for `paladin-secrets`**
  (`openai-api-key`, `deepseek-api-key`, `anthropic-api-key`). `k8s/deployment.yaml` reads
  `OPENAI_API_KEY`, `DEEPSEEK_API_KEY` and `ANTHROPIC_API_KEY`, so a secret made from those pages does
  not fit the shipped manifest.
- **`troubleshooting.md` has `kubectl` commands without `-n paladin`**, and names a `redis` StatefulSet
  and a `redis-auth` secret that no file in `k8s/` defines.
- **`cli-configuration.md`, "Scheduler Configuration", gives a five-field cron expression and a channel
  size of 100.** `src/config/scheduler.rs` defaults to six fields (`0 0 * * * *`) and 200. The
  troubleshooting section of the same page names the five-field format.
- **The "complete" `config.yml` example leaves out required top-level settings.** "Complete Example" in
  `docs/src/getting-started/configuration.md` has no `llm_type`, `llm_url`, `llm_api_key`, `server`,
  `sources` or `max_file_size`, which `Settings` (`src/config/settings.rs`) declares without a default.
  Not loaded in a run.
- **`k8s/configmap.yaml` has a `garrison` section in the wrong shape** (`type`, `preserve_recent`,
  `sliding_window`). Todo `2026-12-30-k8s-deployment-passes-redis-password-paladin-does-not-read.md`
  (review finding WR-05) already covers that file's `redis` and `minio` sections.
- **The wizard goes on after `At least one provider must be selected.`** instead of asking again, and
  ends with `Configuration validation failed: No providers selected` (exit 2). Run.
- **The wizard's summary prints `Created/updated .env file` after Skip**, which writes nothing. Run.
- **`--quiet` and `--verbose` do not change the wizard's output** (`src/bin/paladin-cli.rs` binds them
  and does not pass them on).
- **A SQLite Garrison that passes `max_entries` or the token limit is cut far below the limit**:
  `apply_eviction` (`crates/paladin-memory/src/garrison/sqlite_garrison.rs`) keeps the
  `preserve_recent_count` most recent entries (10 by default, or `max_entries` if smaller), and under
  `ImportanceBased` the system messages too.
- **Two more ways Merge loses data** (non-UTF-8 file, `export` lines) are recorded in the todo
  `2026-12-27-onboarding-merge-drops-other-provider-keys.md`. Run.

