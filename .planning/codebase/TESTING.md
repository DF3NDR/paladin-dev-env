---
last_mapped_commit: 948302af0fbc6667cfa49b163086db621044cfaa
---
# Testing Patterns

**Analysis Date:** 2026-12-26
**Corrected:** 2026-12-27, plan 70-14; 2026-12-30, plan 70-18

## Test Framework

**Runner:**
- Standard `cargo test` (libtest) across the workspace (`members = [".", "crates/*"]` in `Cargo.toml`), edition 2024
- `#[tokio::test]` for async tests; `#[tokio::test(start_paused = true)]` where time must be virtual
- One custom harness: the `evals` target (`tests/evals.rs`, `harness = false`), driven by `paladin-eval` on `libtest-mimic`
- Toolchain pinned in `rust-toolchain.toml` (channel 1.97.1); MSRV 1.94

**Assertion and verification libraries:**
- `assert!`, `assert_eq!`, `matches!`
- `insta` 1.34 for snapshots (`tests/cli/`, `crates/paladin-eval/tests/assertion_snapshots.rs`)
- `proptest` 1.4 for property tests (`crates/paladin-memory/src/services/rag_retrieval_service.rs`)

**Run Commands:**
```bash
make test                      # cargo test --workspace --lib --bins
make test-doc                  # cargo test --workspace --doc
make test-integration          # scripts/run_integration_tests.sh -m local
make test-all                  # test + test-doc + test-integration
make test-integration-docker   # Docker stack, plus Ollama and Postgres suites
make test-integration-redis    # -t redis; passes --ignored, so the queue tests are not selected
make test-integration-minio    # object-store (RustFS) category only
make test-cli                  # cargo test -p paladin-ai --features cli --test cli
make test-shell-guards         # regression tests of the guard scripts
make test-battalion            # one crate; also test-core, test-ports, test-llm, ...
make test-llm-examples         # unit tests inside the live_vendor_smoke example
make check-consumer-surface    # cargo test --test consumer_surface_muster
make coverage                  # gated coverage measurement (services required)
cargo test --test evals <filter>
```

`make test-llm-examples` is not wired into CI; run it when editing that harness.

## Test File Organization

**Location:**
- Unit tests sit in the source file under `#[cfg(test)] mod tests`, or in a sibling `tests.rs` module (`src/application/services/run/schedule/tests.rs`)
- Cross-crate tests of the facade live in `tests/`
- Crate-level integration tests live in `crates/<crate>/tests/`
- Guard-script tests live in `tests/scripts/`

**Naming:**
- Files: `*_test.rs` or `*_tests.rs`; root-level contract and guard tests are named for what they protect (`tests/queue_port_contract.rs`, `tests/legacy_removal_guard.rs`)
- Functions: a sentence describing the behaviour (`a_429_returns_unchanged_with_no_wait_and_one_inner_call`) or `test_<behaviour>`

**Structure:**
```text
tests/
├── lib.rs            # auto-discovered `lib` target: mounts helpers, integration, unit
├── unit/             # `unit` target; `mod.rs` lists the modules
├── integration/      # `mod.rs` lists modules (feature-gated where needed)
├── functional/       # mounted by tests/functional.rs
├── repository/       # mounted by tests/repository.rs
├── cli/              # `cli` target (required-features = ["cli"]), snapshots/
├── helpers/          # shared mocks and fixtures
├── fixtures/         # test data
├── scripts/          # shell tests for scripts/
└── *.rs              # one test target each
crates/<crate>/tests/ # golden files, fixtures, contract tests
evals/                # *.eval.yaml scenarios run by tests/evals.rs
```

**`[[test]]` targets:** declared in `Cargo.toml`. A target with `required-features` is silently skipped by a plain `cargo test` when those features are off, unless named with `--test`.

| Target | Required features |
|--------|-------------------|
| `cli` | `cli` |
| `openai_embedding_integration` | `openai-embeddings` |
| `qdrant_sanctum_integration`, `rag_integration` | `qdrant` |
| `vision_integration` | `vision`, `llm-openai`, `llm-anthropic` |
| `ollama_docker` | `integration-tests`, `llm-ollama` |
| `e2e_platform_api`, `v0_9_config_boot` | `web-server` |
| `consumer_surface_muster` | `llm-anthropic`, `llm-deepseek` |
| `provider_swap_matrix` | `llm-all` |

Other declared targets include `unit`, `evals`, `cli_isolation`, `war_engine_tracer`, the `e2e_*` scenarios, stress tests (`parley_resume_stress`, `aegis_retry_stress`) and fault injection (`waypoint_retention_fault_injection`). `crates/paladin-llm/Cargo.toml` declares `local_embedding_deps` and `local_embedding_real`, both behind `local-embeddings`.

**Adding a test module:** register it in the matching `mod.rs` (`tests/unit/mod.rs`, `tests/integration/mod.rs`, `tests/cli/mod.rs`). An unlisted file is not compiled. `tests/cli/mod.rs` has `arsenal_config_test`, `environment_tests`, `garrison_config_test` and `integration_tests` commented out.

## Test Structure

**Suite organization** (from `tests/unit/paladin_builder_test.rs`):
```rust
#[tokio::test]
async fn test_paladin_builder_creates_valid_paladin() {
    let llm_port: Arc<dyn LlmPort> = Arc::new(MockLlmPort);

    let result = PaladinBuilder::new(llm_port)
        .system_prompt("You are a helpful assistant")
        .name("TestPaladin")
        .model("gpt-4o-mini")
        .build()
        .await;

    assert!(result.is_ok(), "Builder should create valid Paladin");
    let paladin = result.unwrap();
    assert_eq!(paladin.data.name, "TestPaladin");
    assert_eq!(paladin.data.status, PaladinStatus::Idle);
}
```

**Patterns:**
- Arrange mocks behind `Arc<dyn Port>`, act, then assert with a message that states the expected behaviour
- Teardown is by ownership: `tempfile::TempDir` and `Arc` drop at scope end
- Do not write the process environment in tests. Pass variables to a child process (`tests/cli/setup_check_test.rs`); `scripts/check-env-mutation.sh` rejects mutation outside `scripts/check-env-mutation.allowlist`
- Use `#[serial]` (`serial_test`) for tests that share process-global state (`src/infrastructure/telemetry/log_sink.rs`, `src/config/treasurer.rs`)
- In-source tests of `crates/paladin-battalion/src/commander.rs` carry no `#[ignore]` attribute and run with `cargo test -p paladin-battalion`

## Mocking

**Framework:** hand-written implementations of port traits; `mockito` 1.7.0 for HTTP. No mock-generation library. `wiremock` 0.6 is listed in the root `[dev-dependencies]` and no Rust source under `crates/`, `src/` or `tests/` imports it; use `mockito` for new HTTP tests.

**Shared doubles** in `tests/helpers/`, re-exported by `tests/helpers/mod.rs`:

| Double | File | Use |
|--------|------|-----|
| `MockLlmAdapter` | `tests/helpers/mock_llm_adapter.rs` | FIFO queued responses, invocation log |
| `MockArsenalPort` | `tests/helpers/mock_arsenal_adapter.rs` | registered tools, set results and errors |
| `MockPaladinPort`, `FaultyPaladinPort` | `tests/helpers/mock_paladin_port.rs` | delegation and failure injection |
| graph builders and nodes | `tests/helpers/e2e_fixtures.rs` | shared by E2E tests and `tests/evals.rs` |

**Queued-response mock** (from `tests/helpers/mock_llm_adapter.rs`):
```rust
    /// Add a success response to the queue
    pub fn add_success(&self, content: impl Into<String>) {
        self.add_response(MockResponse::Text(content.into()));
    }

    /// Add a failure response to the queue
    pub fn add_failure(&self, error: LlmError) {
        self.add_response(MockResponse::Error(error));
    }
```

Inspect calls with `call_count()`, `invocations()`, `last_prompt()` and `last_invocation()`. Factories: `create_mock_with_responses`, `create_mock_with_tool_calls`, `create_mock_with_mixed_responses`, `create_test_paladin_with_mock`. A test that needs only a fixed reply may define a local `MockLlmPort` (`tests/unit/paladin_builder_test.rs`).

**HTTP mocking** (from `crates/paladin-content/src/adapters/input/news_api_fetcher.rs`):
```rust
        let mut server = Server::new();

        // Mock the News API response
        let mock_response = create_mock_news_response();
        let _mock = server
            .mock("GET", mockito::Matcher::Any)
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(mock_response.to_string())
            .create();
```

**LLM adapters** share one conformance suite, `crates/paladin-llm/src/conformance.rs`, instantiated per adapter with `llm_conformance_suite!`. A new provider adapter implements `ConformanceFixture` and instantiates the suite.

**What to Mock:**
- LLM providers, HTTP endpoints, tool servers and other port implementations
- Time, with a paused tokio clock

**What NOT to Mock:**
- Domain entities and orchestration logic
- Storage contracts: run them against SQLite or a live server

## Fixtures and Factories

**Test Data:**
```rust
    fn create_mock_news_response() -> serde_json::Value {
        serde_json::json!({
            "status": "ok",
            "totalResults": 2,
            // ...
        })
    }
```

**Location:**
- `tests/fixtures/` (documented in `tests/fixtures/README.md`)
- `crates/<crate>/tests/fixtures/` and golden files in `crates/paladin-battalion/tests/golden/`, `crates/paladin-llm/tests/golden/`
- `evals/` for evaluation scenarios
- `config.test.yml` at the repository root

Test credentials are obvious placeholders, never key-shaped literals; `scripts/check-key-shapes.sh` scans the tracked tree.

## Coverage

**Requirements:** one floor, **82% workspace line coverage** (`.planning/decisions/0006-coverage-gate.md`), measured with `cargo-llvm-cov` in the CI `coverage` job of `.github/workflows/ci.yml`. All public APIs need doc tests.

**View Coverage:**
```bash
make coverage
make coverage-html
```

`scripts/coverage.sh` is the single source of the measurement command, shared by `make coverage` and CI. The reproduction procedure, scope and output reading are in `docs/src/contributing/testing-guide.md`; follow it there.

The script deletes an earlier `lcov.info` before anything else, so the file exists afterwards only if that run wrote it; `tests/scripts/coverage_test.sh` pins this.

The CI job also computes a summary from `lcov.info`, fails if the local-embedder sources enter the gated scope, uploads the report as an artifact, and has a Codecov upload step (see `.github/workflows/ci.yml` and the testing guide).

## Test Types

**Unit Tests:**
- In-source modules plus `tests/unit/`; no external services
- Run `make test`, or `cargo test --test unit`

**Integration Tests:**
- `tests/integration/`, using in-process adapters, `mockito`, or live services
- Live services come from `docker/docker-compose.test.yml` (Redis on host port 6380, RustFS on 9010). `TestEnvironment` in `tests/integration/mod.rs` uses them when `USE_EXTERNAL_TEST_SERVICES=true` or it detects them, and `testcontainers` 0.24.0 otherwise
- The `live-api-tests` feature compiles the real-provider suite, which is also `#[ignore]` (`.planning/decisions/0012-live-api-test-key-behaviour.md`)

**Contract Tests:**
- One behaviour suite run against several backends: `tests/queue_port_contract.rs`, `crates/paladin-storage/tests/sqlite_writer_contract.rs`, and the `postgres` / Redis suites inside `paladin-storage`
- Server-backed suites print a skip message without a server; CI fails the job if the skip path was taken

**CLI Tests:**
- `tests/cli/`, snapshot-based; always pass `--features cli`
- `tests/cli/setup_check_test.rs` runs the real binary and also asserts that `docs/src/appendix/cli-setup-check.md` contains the current output
- `tests/cli/doc_garrison_yaml_test.rs` loads the documented and example agent YAML with the agent loader, and the documented `config.yml` `garrison` sections with `Settings`, and compares each written key with what was loaded
- `tests/cli/onboarding_page_test.rs` compares `docs/src/appendix/cli-onboarding.md` with the prompt, option and "Next Steps" texts of `onboarding.rs`, with what `EnvTemplate::generate` loses in a merge, and with the files the page tells the reader to copy

**E2E and Eval Tests:**
- `tests/integration/e2e_*_test.rs`, `tests/web_server_e2e.rs`, `tests/paladin_server_smoke.rs`
- `tests/evals.rs` runs `evals/**/*.eval.yaml`

**Ignored Tests:**
- A plain `cargo test` skips `#[ignore]` tests. The inventory, what each needs and how to run it are in `docs/src/contributing/testing-guide.md`
- Adding or removing an ignored test requires updating that page; `make check-ignore-inventory` enforces it

**Benchmarks:**
- `criterion` 0.5 in `benches/` and in crate bench targets; CI compiles them with `cargo bench --workspace --no-run`

## Common Patterns

**Async Testing with virtual time** (from `crates/paladin-llm/src/cadence.rs`):
```rust
    #[tokio::test(start_paused = true)]
    async fn the_next_call_waits_out_the_gate_then_succeeds() {
        let inner = rate_limited_then_ok();
        let paced = with_cadence(inner.clone(), Some(&wiring()));

        let _ = paced.generate(request("gpt-x")).await;
        let second_start = tokio::time::Instant::now();
        let response = paced.generate(request("gpt-x")).await.expect("second call");

        assert_eq!(response.content, "ok");
        assert!(
            second_start.elapsed() >= BASE,
            "second call waited only {:?}",
            second_start.elapsed()
        );
        assert_eq!(inner.call_count(), 2);
    }
```

**Error Testing** (from `tests/unit/paladin_builder_test.rs`):
```rust
    assert!(result.is_err(), "Builder should reject empty system_prompt");
    match result.unwrap_err() {
        PaladinError::ConfigurationError(msg) => {
            assert!(
                msg.contains("system prompt"),
                // ...
```

**Property Testing** (from `crates/paladin-memory/src/services/rag_retrieval_service.rs`):
```rust
    proptest! {
        #[test]
        fn ration_respects_budget_and_rank_order(
            items in prop::collection::vec((".{1,600}", 0.0f32..=1.0f32), 0..=20),
            budget in 1u32..=2_000u32,
        ) {
            // ...
```

**CLI process testing** (from `tests/cli/setup_check_test.rs`): run `env!("CARGO_BIN_EXE_paladin-cli")` in a temporary directory with `env_clear()`, normalise machine-specific text, then `insta::assert_snapshot!`.

## Gates and Guards

**Documentation guards** (offline, no build):

| Make target | Script | Fails when |
|-------------|--------|------------|
| `check-ignore-inventory` | `scripts/check-ignore-inventory.sh` | the testing guide's ignored-test tables differ from the sources |
| `check-cli-name` | `scripts/check-cli-name.sh` | docs, examples or the CLI name the command `paladin` instead of `paladin-cli` |
| `check-doc-env` | `scripts/check-doc-env.sh` (exemptions in `scripts/check-doc-env.allowlist`) | `README.md` or `docs/src` names an environment variable that no product, script or example code reads; a name only a test reads is accepted in the testing guide |
| `check-version-strings` | `scripts/check-version-strings.sh` | a copyable version or MSRV string is wrong, or a named Cargo feature does not exist |
| `check-codeql-dismissals` | `scripts/check-codeql-dismissals.sh` | the dismissal register is incomplete, stale, inconsistent, or a line anchor no longer matches |

- `make check-gates` runs all the offline gate scripts listed on that target in `Makefile`. It excludes release-tag, findings-log, consumer-surface and semver checks
- `.github/workflows/ci.yml` does not call `make check-gates`; it runs each gate script as its own step in the `License & Dependency Policy` job. A new gate needs both the Makefile entry and a CI step
- Each guard in the table above has a test in `tests/scripts/` (`check-changelogs` and `check-crate-names`, also run by `make check-gates`, have none); `make test-shell-guards` runs every file there ending in `_test.sh` and fails if none is found. CI runs it
- `tests/scripts/doc-secret-commands_test.sh`, run by `make test-shell-guards`, has no script of its own: it checks that the commands on `docs/src/operations/troubleshooting.md` that write `paladin-secrets` are merge patches naming keys that `k8s/deployment.yaml` and `k8s/rustfs.yaml` read, each followed by the restarts. It talks to no cluster

**API and documentation gates:**
- `make doc-check`: default-feature `cargo doc` with zero warnings, all-features `cargo doc` with `-D warnings`, then workspace doctests
- `make api-surface`: compares the public API with `.project/current-exports.txt` using the pinned `PUBLIC_API_TOOLCHAIN`; refresh with `make api-surface-update` plus a CHANGELOG entry
- `make check-api-examples`: every public `*Builder`, `*Port` and `*Service` has an `# Examples` section
- `make clean-code`: fmt, clippy, shellcheck, check, `doc-check`, `check-api-examples`

**Before committing a parent task:** `cargo test`, `cargo fmt --check`, `cargo clippy`, `make api-surface`.

**Hooks** (`.pre-commit-config.yaml`): fmt, clippy, shellcheck and secret scanning at commit; build, `cargo test --workspace --lib`, doc checks and API surface at push.

## CI Test Configuration

Jobs in `.github/workflows/ci.yml`; CI runs on a push to any branch.

| Job | What it tests |
|-----|---------------|
| `lint` | fmt, clippy (all targets, all features), rustdoc, API examples |
| `test` | `--lib --bins` and `--doc` on stable and beta |
| `cargo-deny` | gate scripts, `make test-shell-guards`, `cargo deny check` |
| `api-surface` | public API baseline and deprecations |
| `msrv`, `semver-checks` | Rust 1.94 check; semver against the published baseline |
| `examples`, `crate-isolation`, `bench-check` | examples, per-crate build and test, bench compile |
| `integration-tests` | Redis and RustFS; file storage contract suite run with `--ignored` and a minimum pass count; then `--workspace --features integration-tests` single-threaded. Its Redis filter step selects no test (`.planning/codebase/CONCERNS.md`) |
| `docker-integration`, `e2e-tests` | Compose test stack |
| `ollama-integration`, `postgres-integration`, `redis-cache-integration`, `redis-queue`, `redis-cadence-integration` | live-server suites |
| `cli-tests` | `cli` target; fails on zero executed tests |
| `consumer-surface` | `make check-consumer-surface` |
| `e2e-platform-api` | `e2e_platform_api` and `v0_9_config_boot` |
| `coverage` | the line-coverage floor |

`.github/workflows/feature-flags.yml` covers the feature matrix, CLI isolation, the `unit` target under `llm-all`, and the `otel` feature. `.github/workflows/codeql.yml` is advisory and gates nothing.

**Guarding against vacuous passes:** when a CI step selects tests by filter or feature, assert the executed count (as the `cli-tests` and file storage steps do). A filter that matches nothing exits successfully.

---

*Testing analysis: 2026-12-26*
