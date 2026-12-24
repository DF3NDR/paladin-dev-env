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
