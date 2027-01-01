# Testing Guide

Comprehensive testing guide for Paladin development with TDD practices, coverage requirements, and testing patterns.

## Quick Reference: Test Commands

```bash
# Unit tests (all workspace crates)
cargo test --workspace --lib

# All tests (unit + integration)
make test-all

# Integration tests with Docker services (Redis, RustFS, MySQL)
make test-integration-docker

# Doc tests only
cargo test --doc

# Specific integration test file
cargo test --test paladin_tests

# Run with feature flags
cargo test --features "integration-tests"
cargo test --features "live-api-tests"   # requires real API keys
```

## Table of Contents

- [Quick Reference: Test Commands](#quick-reference-test-commands)
- [Testing Philosophy](#testing-philosophy)
- [Test Organization](#test-organization)
- [Unit Testing](#unit-testing)
- [Integration Testing](#integration-testing)
- [Functional Testing](#functional-testing)
- [Ignored tests](#ignored-tests)
- [Test Coverage](#test-coverage)
- [Mocking and Fixtures](#mocking-and-fixtures)
- [CI Integration](#ci-integration)
- [Testing Best Practices](#testing-best-practices)
- [Next Steps](#next-steps)

## Testing Philosophy

Paladin follows **Test-Driven Development (TDD)** with the Red-Green-Refactor cycle:

```
┌─────────────┐
│  1. RED     │  Write failing test first
│  ✗ Failing  │
└─────────────┘
       │
       ▼
┌─────────────┐
│  2. GREEN   │  Write minimal code to pass
│  ✓ Passing  │
└─────────────┘
       │
       ▼
┌─────────────┐
│ 3. REFACTOR │  Improve while keeping tests green
│  ✓ Passing  │
└─────────────┘
```

### Coverage Requirements

There is a single binding coverage floor, recorded in ADR-0006 (`.planning/decisions/0006-coverage-gate.md`):
**82% workspace line coverage**, gated by `cargo llvm-cov --fail-under-lines` in CI's `coverage`
job and mirrored locally by `make coverage`. There is no separate unit-test target and no separate
integration-test target — see [Test Coverage](#test-coverage) below for the full procedure,
scope, and threshold policy. Public APIs still require doc tests (100%), which coverage
tooling counts separately from the line-coverage gate.

## Test Organization

### Directory Structure

```
.
├── config.test.yml            # Test configuration file (repository root, sibling of tests/)
└── tests/
    ├── lib.rs                 # Test harness entry point
    ├── functional.rs          # functional/ module declarations
    ├── repository.rs          # repository/ module declarations
    ├── evals.rs
    ├── agent_orchestrator_bridge.rs
    ├── cli_isolation_test.rs
    ├── content_agent_bridge.rs
    ├── content_ingestion_pipeline.rs
    ├── event_trigger_pipeline.rs
    ├── mcp_test_server.py
    ├── paladin_server_smoke.rs
    ├── queue_port_contract.rs
    ├── web_server_e2e.rs
    ├── unit/                  # Unit tests
    │   ├── mod.rs
    │   ├── arsenal/
    │   ├── battalion/
    │   ├── llm/
    │   ├── paladin_builder_test.rs
    │   ├── paladin_entity_test.rs
    │   ├── scheduler_tests.rs
    │   └── ...                # 22 more unit test files
    ├── integration/           # Integration tests (some Docker-backed, serial-friendly)
    │   ├── mod.rs
    │   ├── battalion/
    │   ├── openai_provider_test.rs
    │   ├── redis_queue_integration_test.rs
    │   ├── v0_9_config_boot_test.rs
    │   └── ...                # 56 more integration test files
    ├── functional/            # End-to-end functional tests
    │   ├── content_fetching_pipeline_test.rs
    │   ├── content_lifecycle_test.rs
    │   ├── content_llm_analysis_pipeline_test.rs
    │   └── paladin_tool_invocation_test.rs
    ├── helpers/                # Shared test doubles and fixtures
    │   ├── mod.rs
    │   ├── e2e_fixtures.rs
    │   ├── mock_arsenal_adapter.rs
    │   ├── mock_llm_adapter.rs
    │   └── mock_paladin_port.rs
    ├── fixtures/               # Test data and fixtures
    │   ├── README.md
    │   ├── config/
    │   ├── sample_article.txt
    │   ├── sample_chart.png
    │   └── sample_diagram.jpg
    ├── cli/                    # CLI-level test binaries and snapshots
    ├── repository/             # Repository adapter tests
    └── scripts/                # CI helper script tests
```

### Test Module Naming

```rust,ignore
// Unit tests inline with code
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_paladin_builder_validation() {
        // Test implementation
    }
}

// Integration tests in tests/ directory
// tests/integration/redis_queue_integration_test.rs
#[tokio::test]
async fn test_redis_queue_operations() {
    // Test implementation
}
```

## Unit Testing

### Basic Unit Test Pattern

```rust,ignore
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_paladin_builder_creates_valid_paladin() {
        // Arrange
        let llm_port = Arc::new(MockLlmPort::new());
        let builder = PaladinBuilder::new(llm_port);

        // Act
        let result = builder
            .name("test-paladin")
            .system_prompt("You are a helpful assistant")
            .build();

        // Assert
        assert!(result.is_ok());
        let paladin = result.unwrap();
        assert_eq!(paladin.name(), "test-paladin");
    }

    #[test]
    fn test_paladin_builder_validates_empty_prompt() {
        // Arrange
        let llm_port = Arc::new(MockLlmPort::new());
        let builder = PaladinBuilder::new(llm_port);

        // Act
        let result = builder
            .name("test-paladin")
            .system_prompt("")  // Invalid: empty prompt
            .build();

        // Assert
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            PaladinError::ConfigurationError(_)
        ));
    }
}
```

### Testing Async Code

```rust,ignore
#[cfg(test)]
mod tests {
    use super::*;
    use tokio;

    #[tokio::test]
    async fn test_paladin_execution() {
        // Arrange
        let mock_llm = Arc::new(MockLlmPort::with_response("Test response"));
        let paladin = create_test_paladin(mock_llm);

        // Act
        let result = paladin.execute("Test input").await;

        // Assert
        assert!(result.is_ok());
        let response = result.unwrap();
        assert_eq!(response.content, "Test response");
    }
}
```

### Property-Based Testing

```rust,ignore
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_garrison_always_respects_max_entries(
        entries in prop::collection::vec(any::<String>(), 0..1000)
    ) {
        let max_entries = 100;
        let garrison = InMemoryGarrison::new(max_entries);
        let session_id = Uuid::new_v4();

        // Add all entries
        for entry in entries {
            let _ = garrison.add_entry(session_id, entry);
        }

        // Verify max entries constraint
        let stored = garrison.get_entries(session_id, None).unwrap();
        prop_assert!(stored.len() <= max_entries);
    }
}
```

## Integration Testing

### Redis Integration Test

```rust,ignore
// tests/integration/redis_queue_integration_test.rs

use paladin::infrastructure::adapters::queue::RedisQueueAdapter;
use testcontainers::{clients, images};

#[tokio::test]
#[serial]  // Run serially to avoid port conflicts
async fn test_redis_queue_enqueue_dequeue() {
    // Arrange: Start Redis container
    let docker = clients::Cli::default();
    let redis = docker.run(images::redis::Redis::default());
    let port = redis.get_host_port_ipv4(6379);

    let adapter = RedisQueueAdapter::new(&format!("redis://localhost:{}", port))
        .await
        .unwrap();

    // Act: Enqueue task
    let task = Task::new("test-task", serde_json::json!({"input": "test"}));
    adapter.enqueue(task.clone()).await.unwrap();

    // Assert: Dequeue task
    let dequeued = adapter.dequeue().await.unwrap();
    assert!(dequeued.is_some());
    assert_eq!(dequeued.unwrap().id, task.id);
}
```

### Object store (RustFS) integration test

The file storage contract suite runs the S3-compatible adapter against RustFS. In local
mode it starts the pinned image with `testcontainers`, then polls the readiness endpoint
(RustFS logs to files, so a stdout wait never fires):

```rust,ignore
// tests/integration/file_storage_integration_tests.rs

use paladin::infrastructure::adapters::file_storage::minio::{MinioAdapter, MinioConfig};
use testcontainers::{GenericImage, ImageExt, core::IntoContainerPort, runners::AsyncRunner};

#[tokio::test]
#[ignore]
async fn test_object_store_upload_download() -> Result<(), Box<dyn std::error::Error>> {
    // Arrange: start the pinned RustFS image with throwaway credentials
    let container = GenericImage::new("rustfs/rustfs", "1.0.0")
        .with_exposed_port(9000.tcp())
        .with_env_var("RUSTFS_ACCESS_KEY", "testuser")
        .with_env_var("RUSTFS_SECRET_KEY", "testpass123")
        .with_env_var("RUSTFS_CONSOLE_ENABLE", "false")
        .start()
        .await?;
    let port = container.get_host_port_ipv4(9000).await?;
    let endpoint = format!("localhost:{port}");

    // Poll `http://<endpoint>/health/ready` until it answers 2xx (60 s deadline)
    wait_until_ready(&format!("http://{endpoint}/health/ready"), Duration::from_secs(60)).await?;

    // The adapter creates the bucket itself on construction (path-style)
    let adapter = MinioAdapter::new(
        MinioConfig {
            endpoint,
            access_key: "testuser".to_string(),
            secret_key: "testpass123".to_string(),
            bucket: "test-bucket".to_string(),
            region: Some("us-east-1".to_string()),
            secure: false,
            path_style: true,
            connection_timeout: Duration::from_secs(10),
            request_timeout: Duration::from_secs(60),
            max_retries: 3,
            max_idle_conns: 10,
        },
        None,
    )
    .await?;

    // Act: upload, then download
    let path = PathBuf::from("test/hello.txt");
    adapter.upload_file(&path, b"Test content", None).await?;

    // Assert
    assert_eq!(adapter.download_file(&path, None).await?, b"Test content");
    Ok(())
}
```

### LLM Provider Mock Test

```rust,ignore
// tests/integration/llm_provider_test.rs

use wiremock::{MockServer, Mock, ResponseTemplate};
use wiremock::matchers::{method, path};

#[tokio::test]
async fn test_openai_adapter_with_mock_server() {
    // Arrange: Start mock server
    let mock_server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            serde_json::json!({
                "choices": [{
                    "message": {
                        "role": "assistant",
                        "content": "Mock response"
                    }
                }],
                "usage": {
                    "total_tokens": 10
                }
            })
        ))
        .mount(&mock_server)
        .await;

    // Act: Create adapter with mock URL
    let adapter = OpenAIAdapter::new(
        "test-key",
        &mock_server.uri(),
    );

    let messages = vec![Message::user("Test")];
    let response = adapter.generate(&messages, &LlmConfig::default()).await.unwrap();

    // Assert
    assert_eq!(response.content, "Mock response");
}
```

## Functional Testing

### End-to-End Content Lifecycle

```rust,ignore
// tests/functional/content_lifecycle_test.rs

#[tokio::test]
async fn test_complete_content_processing_flow() {
    // Arrange: Set up full application stack
    let config = ApplicationSettings::test_config();
    let app = Application::build(&config).await.unwrap();

    // Act: Submit content for processing
    let content = ContentItem::new("Test article", "https://example.com");
    let result = app.ingest_content(content).await.unwrap();

    // Assert: Verify content processed through all stages
    assert_eq!(result.status, ContentStatus::Completed);

    // Verify analysis results exist
    let analysis = app.get_analysis(result.id).await.unwrap();
    assert!(analysis.is_some());

    // Verify stored in database
    let stored = app.get_content(result.id).await.unwrap();
    assert!(stored.is_some());
}
```

### Battalion Execution Flow

```rust,ignore
// tests/integration/battalion/formation_integration_test.rs

#[tokio::test]
async fn test_formation_sequential_execution() {
    // Arrange
    let llm_port = Arc::new(MockLlmPort::sequential_responses(vec![
        "Response 1",
        "Response 2",
        "Response 3",
    ]));

    let paladin1 = create_test_paladin(llm_port.clone(), "paladin-1");
    let paladin2 = create_test_paladin(llm_port.clone(), "paladin-2");
    let paladin3 = create_test_paladin(llm_port.clone(), "paladin-3");

    let formation = Formation::new(vec![paladin1, paladin2, paladin3]);

    // Act
    let result = formation.execute("Initial input").await.unwrap();

    // Assert
    assert_eq!(result.steps.len(), 3);
    assert_eq!(result.steps[0].output, "Response 1");
    assert_eq!(result.steps[1].output, "Response 2");
    assert_eq!(result.steps[2].output, "Response 3");
}
```

## Ignored tests

A test marked `#[ignore]` is skipped by a plain `cargo test`, so a green run says nothing about it.
CI opts in to one group only: the file storage suite, which the `integration-tests`,
`docker-integration` and `e2e-tests` jobs of `ci.yml` run with `--ignored`. No CI job runs any other
test listed here. This section lists every such test under `crates/`, `src/` and `tests/`, what it
needs and the command that runs it. Every command takes `--list` after the `--` to print the test
names without running them.

`./scripts/check-ignore-inventory.sh` fails when these tables and the sources differ. When you add
an ignored test it prints the row to paste: put it in the matching group and fill in **Needs** from
what the test body does, not from its ignore message. When you remove a test or its attribute,
delete the row. Rows are read only between the two inventory markers in this page's source. One
ignored test has no row: the `integration_test!` macro in `tests/integration/mod.rs` generates
`#[ignore]` tests, but nothing invokes it today. An invocation would need a row for the name it
passes.

<!-- BEGIN IGNORE INVENTORY -->

### Provider API keys

These call real provider APIs: they need network access and they spend money. A test whose key is
missing fails unless its row says it returns early. Filter by module or test name to run one
provider. The `llm_live_api_tests` and `openai_content_analysis` tests also read a `.env` file.

```bash
cargo test --test lib --features "integration-tests live-api-tests cli" -- --ignored \
    integration::anthropic_provider_test integration::cli_real_providers_test \
    integration::deepseek_provider_test integration::llm_live_api_tests \
    integration::openai_content_analysis integration::openai_provider_test

cargo test --features content-processing --test content_ingestion_pipeline -- --ignored
```

| File | Test | Needs |
|------|------|-------|
| `tests/content_ingestion_pipeline.rs` | `live_http_fetch_and_real_llm_enrichment` | `OPENAI_API_KEY` and network access to `example.com`; returns early and passes without the key |
| `tests/integration/anthropic_provider_test.rs` | `test_anthropic_simple_completion` | `ANTHROPIC_API_KEY` |
| `tests/integration/anthropic_provider_test.rs` | `test_anthropic_long_context` | `ANTHROPIC_API_KEY` |
| `tests/integration/anthropic_provider_test.rs` | `test_anthropic_reasoning_quality` | `ANTHROPIC_API_KEY` |
| `tests/integration/anthropic_provider_test.rs` | `test_anthropic_token_usage` | `ANTHROPIC_API_KEY` |
| `tests/integration/anthropic_provider_test.rs` | `test_anthropic_with_system_message` | `ANTHROPIC_API_KEY` |
| `tests/integration/anthropic_provider_test.rs` | `test_anthropic_model_variants` | `ANTHROPIC_API_KEY` |
| `tests/integration/cli_real_providers_test.rs` | `test_openai_provider_connection` | `OPENAI_API_KEY` |
| `tests/integration/cli_real_providers_test.rs` | `test_openai_agent_config_end_to_end` | `OPENAI_API_KEY` |
| `tests/integration/cli_real_providers_test.rs` | `test_anthropic_provider_connection` | `ANTHROPIC_API_KEY` |
| `tests/integration/cli_real_providers_test.rs` | `test_deepseek_provider_connection` | `DEEPSEEK_API_KEY` |
| `tests/integration/cli_real_providers_test.rs` | `test_openai_streaming_response` | `OPENAI_API_KEY` |
| `tests/integration/deepseek_provider_test.rs` | `test_deepseek_simple_completion` | `DEEPSEEK_API_KEY` |
| `tests/integration/deepseek_provider_test.rs` | `test_deepseek_reasoning_task` | `DEEPSEEK_API_KEY` |
| `tests/integration/deepseek_provider_test.rs` | `test_deepseek_token_usage` | `DEEPSEEK_API_KEY` |
| `tests/integration/deepseek_provider_test.rs` | `test_deepseek_with_temperature` | `DEEPSEEK_API_KEY` |
| `tests/integration/deepseek_provider_test.rs` | `test_deepseek_cost_efficiency` | `DEEPSEEK_API_KEY` |
| `tests/integration/llm_live_api_tests.rs` | `test_openai_basic_completion` | `OPENAI_API_KEY` |
| `tests/integration/llm_live_api_tests.rs` | `test_openai_streaming_completion` | `OPENAI_API_KEY` |
| `tests/integration/llm_live_api_tests.rs` | `test_openai_error_handling` | `OPENAI_API_KEY` |
| `tests/integration/llm_live_api_tests.rs` | `test_openai_capabilities` | `OPENAI_API_KEY` set to any non-empty value; sends no request |
| `tests/integration/llm_live_api_tests.rs` | `test_deepseek_basic_completion` | `DEEPSEEK_API_KEY` |
| `tests/integration/llm_live_api_tests.rs` | `test_deepseek_streaming_completion` | `DEEPSEEK_API_KEY` |
| `tests/integration/llm_live_api_tests.rs` | `test_deepseek_error_handling` | `DEEPSEEK_API_KEY` |
| `tests/integration/llm_live_api_tests.rs` | `test_deepseek_capabilities` | `DEEPSEEK_API_KEY` set to any non-empty value; sends no request |
| `tests/integration/llm_live_api_tests.rs` | `test_anthropic_basic_completion` | `ANTHROPIC_API_KEY` |
| `tests/integration/llm_live_api_tests.rs` | `test_anthropic_streaming_completion` | `ANTHROPIC_API_KEY` |
| `tests/integration/llm_live_api_tests.rs` | `test_anthropic_error_handling` | `ANTHROPIC_API_KEY` |
| `tests/integration/llm_live_api_tests.rs` | `test_anthropic_capabilities` | `ANTHROPIC_API_KEY` set to any non-empty value; sends no request |
| `tests/integration/openai_content_analysis_integration_test.rs` | `test_openai_integration` | `OPENAI_LLM_API_KEY` and `OPENAI_API_KEY`; returns early and passes without the first |
| `tests/integration/openai_content_analysis_integration_test.rs` | `test_openai_models` | `OPENAI_LLM_API_KEY` and `OPENAI_API_KEY`; returns early and passes without the first |
| `tests/integration/openai_provider_test.rs` | `test_openai_simple_completion` | `OPENAI_API_KEY` |
| `tests/integration/openai_provider_test.rs` | `test_openai_function_calling` | `OPENAI_API_KEY` |
| `tests/integration/openai_provider_test.rs` | `test_openai_token_usage` | `OPENAI_API_KEY` |
| `tests/integration/openai_provider_test.rs` | `test_openai_model_validation` | `OPENAI_API_KEY` |
| `tests/integration/openai_provider_test.rs` | `test_openai_with_system_message` | `OPENAI_API_KEY` |

### Docker services (Redis, RustFS)

The test compose file publishes Redis on `localhost:6380` and RustFS on `localhost:9010`, the ports
these tests default to. `make services-up` starts the development stack on other ports. Without
those two services the file storage suite starts its own RustFS container through `testcontainers`,
which needs only a Docker daemon.

Four of the CLI tests fail whatever is running: their helper `service_available` parses
`localhost:<port>` as a socket address, which panics. Of the other two, one needs only RustFS and
one needs nothing.

```bash
docker compose -f docker/docker-compose.test.yml up -d redis-test rustfs-test

cargo test --test lib --features "cli s3-storage" -- --ignored \
    integration::cli_real_services_test integration::file_storage_integration_tests
```

| File | Test | Needs |
|------|------|-------|
| `tests/integration/cli_real_services_test.rs` | `test_redis_service_reachable` | no setup makes it pass: `service_available` panics |
| `tests/integration/cli_real_services_test.rs` | `test_setup_check_redis_connection` | no setup makes it pass: `service_available` panics |
| `tests/integration/cli_real_services_test.rs` | `test_setup_check_minio_connection` | RustFS on `localhost:9010` (`MINIO_ENDPOINT` overrides) |
| `tests/integration/cli_real_services_test.rs` | `test_all_services_health_check` | no setup makes it pass: `service_available` panics |
| `tests/integration/cli_real_services_test.rs` | `test_connection_error_on_wrong_port` | nothing: expects the connection to port 59999 to fail |
| `tests/integration/cli_real_services_test.rs` | `test_service_unavailable_detection` | no setup makes it pass: `service_available` panics |
| `tests/integration/file_storage_integration_tests.rs` | `test_file_storage_health_check` | a Docker daemon, or RustFS on `localhost:9010` and Redis on `localhost:6380` |
| `tests/integration/file_storage_integration_tests.rs` | `test_file_upload_download_lifecycle` | a Docker daemon, or RustFS on `localhost:9010` and Redis on `localhost:6380` |
| `tests/integration/file_storage_integration_tests.rs` | `test_file_operations_full_cycle` | a Docker daemon, or RustFS on `localhost:9010` and Redis on `localhost:6380` |
| `tests/integration/file_storage_integration_tests.rs` | `test_batch_operations` | a Docker daemon, or RustFS on `localhost:9010` and Redis on `localhost:6380` |
| `tests/integration/file_storage_integration_tests.rs` | `test_presigned_urls` | a Docker daemon, or RustFS on `localhost:9010` and Redis on `localhost:6380` |
| `tests/integration/file_storage_integration_tests.rs` | `test_multipart_upload_lifecycle` | a Docker daemon, or RustFS on `localhost:9010` and Redis on `localhost:6380` |
| `tests/integration/file_storage_integration_tests.rs` | `test_multipart_abort_leaves_no_object` | a Docker daemon, or RustFS on `localhost:9010` and Redis on `localhost:6380` |
| `tests/integration/file_storage_integration_tests.rs` | `test_etag_is_an_opaque_stable_token` | a Docker daemon, or RustFS on `localhost:9010` and Redis on `localhost:6380` |
| `tests/integration/file_storage_integration_tests.rs` | `test_list_files_honours_limit_and_drops_no_keys` | a Docker daemon, or RustFS on `localhost:9010` and Redis on `localhost:6380` |
| `tests/integration/file_storage_integration_tests.rs` | `test_storage_statistics` | a Docker daemon, or RustFS on `localhost:9010` and Redis on `localhost:6380` |
| `tests/integration/file_storage_integration_tests.rs` | `test_error_handling` | a Docker daemon, or RustFS on `localhost:9010` and Redis on `localhost:6380` |
| `tests/integration/file_storage_integration_tests.rs` | `test_end_to_end_security_audit_workflow` | a Docker daemon, or RustFS on `localhost:9010` and Redis on `localhost:6380` |

### Qdrant

Each test creates its own collection on a running Qdrant, reached over gRPC.

```bash
docker compose -f docker/docker-compose.yml --profile test up -d qdrant

cargo test --features qdrant --test qdrant_sanctum_integration -- --ignored
```

| File | Test | Needs |
|------|------|-------|
| `tests/integration/qdrant_sanctum_tests.rs` | `test_qdrant_connection` | Qdrant on `localhost:6334` |
| `tests/integration/qdrant_sanctum_tests.rs` | `test_store_and_retrieve` | Qdrant on `localhost:6334` |
| `tests/integration/qdrant_sanctum_tests.rs` | `test_store_batch` | Qdrant on `localhost:6334` |
| `tests/integration/qdrant_sanctum_tests.rs` | `test_semantic_search` | Qdrant on `localhost:6334` |
| `tests/integration/qdrant_sanctum_tests.rs` | `test_search_with_top_k` | Qdrant on `localhost:6334` |
| `tests/integration/qdrant_sanctum_tests.rs` | `test_search_with_min_score` | Qdrant on `localhost:6334` |
| `tests/integration/qdrant_sanctum_tests.rs` | `test_search_with_paladin_filter` | Qdrant on `localhost:6334` |
| `tests/integration/qdrant_sanctum_tests.rs` | `test_search_with_memory_type_filter` | Qdrant on `localhost:6334` |
| `tests/integration/qdrant_sanctum_tests.rs` | `test_search_with_importance_filter` | Qdrant on `localhost:6334` |
| `tests/integration/qdrant_sanctum_tests.rs` | `test_delete` | Qdrant on `localhost:6334` |
| `tests/integration/qdrant_sanctum_tests.rs` | `test_update` | Qdrant on `localhost:6334` |
| `tests/integration/qdrant_sanctum_tests.rs` | `test_count_with_filter` | Qdrant on `localhost:6334` |
| `tests/integration/qdrant_sanctum_tests.rs` | `test_large_batch_performance` | Qdrant on `localhost:6334` |
| `tests/integration/qdrant_sanctum_tests.rs` | `test_collection_auto_creation` | Qdrant on `localhost:6334` |
| `tests/integration/qdrant_sanctum_tests.rs` | `test_dimension_mismatch` | Qdrant on `localhost:6334` |

### MySQL

No compose file in the repository starts MySQL; provide a server yourself. The connection string,
including the password, is in the test source.

```bash
cargo test --features storage-mysql --test repository -- --ignored
```

| File | Test | Needs |
|------|------|-------|
| `tests/repository/mysql_content_repository_test.rs` | `test_full_repository_operations` | MySQL on `localhost:3306` with database `test_db` and user `test_user`; prints a skip message and passes without it |

### Live MCP server

The endpoint and its authentication scheme are assumptions recorded in the test file's module
documentation; confirm them before you run it.

```bash
ETHERSCAN_API_KEY=<your-key> cargo test --test lib -- --ignored mcp_streamable_http_live
```

| File | Test | Needs |
|------|------|-------|
| `tests/integration/mcp_streamable_http_live_test.rs` | `mcp_streamable_http_live` | `ETHERSCAN_API_KEY` and network access to `mcp.etherscan.io` |

### Local model weights and ONNX Runtime

These load the offline embedder from the pinned `bge-small-en-v1.5` files and the pinned ONNX Runtime
library on your disk. The adapter refuses to start unless `ORT_DISABLE_TELEMETRY=1` is set.

```bash
ORT_DISABLE_TELEMETRY=1 \
PALADIN_LOCAL_EMBEDDER_DIR=/path/to/model-dir \
PALADIN_LOCAL_ORT_PATH=/path/to/libonnxruntime.so.1.31.0 \
    cargo test -p paladin-llm --features local-embeddings --test local_embedding_real -- --ignored
```

| File | Test | Needs |
|------|------|-------|
| `crates/paladin-llm/tests/local_embedding_real.rs` | `real_vectors_are_384_unit_and_stable` | model files, ONNX Runtime and the three variables above |
| `crates/paladin-llm/tests/local_embedding_real.rs` | `related_text_outranks_unrelated` | model files, ONNX Runtime and the three variables above |
| `crates/paladin-llm/tests/local_embedding_real.rs` | `holds_the_runtime_for_150_seconds` | model files, ONNX Runtime and the three variables above; sleeps for 150 seconds |
| `crates/paladin-llm/tests/local_embedding_real.rs` | `token_count_and_truncation_on_real_weights` | model files, ONNX Runtime and the three variables above |
| `crates/paladin-llm/tests/local_embedding_real.rs` | `dump_vectors_for_reference_comparison` | model files, ONNX Runtime and the three variables above; add `--nocapture` to see the vectors |

### Network only

Each sends a made-up key to a provider and expects a failure, so no real key is needed. A transport
error satisfies the same assertion: without network access they pass without having tested anything.

```bash
cargo test --features cli --lib -- --ignored
```

| File | Test | Needs |
|------|------|-------|
| `src/application/cli/commands/onboarding.rs` | `test_validate_openai_key_invalid` | network access to `api.openai.com` |
| `src/application/cli/commands/onboarding.rs` | `test_validate_anthropic_key_invalid` | network access to `api.anthropic.com` |
| `src/application/cli/commands/onboarding.rs` | `test_validate_deepseek_key_invalid` | network access to `api.deepseek.com` |
| `src/application/cli/commands/setup_check.rs` | `test_validate_openai_key_invalid` | network access to `api.openai.com` |
| `src/application/cli/commands/setup_check.rs` | `test_validate_anthropic_key_invalid` | network access to `api.anthropic.com` |
| `src/application/cli/commands/setup_check.rs` | `test_validate_deepseek_key_invalid` | network access to `api.deepseek.com` |

### Multi-thread scheduler runtime

These construct the real `tokio-cron-scheduler` engine, which hangs on a single-threaded runtime.
Each test builds its own multi-thread runtime, so there is nothing to set up.

```bash
cargo test -p paladin-storage --features scheduler --lib -- --ignored
```

| File | Test | Needs |
|------|------|-------|
| `crates/paladin-storage/src/scheduler.rs` | `schedule_job_with_valid_cron_returns_job_id_and_scheduled_registration` | nothing external |
| `crates/paladin-storage/src/scheduler.rs` | `schedule_job_with_five_field_cron_is_rejected_before_the_engine` | nothing external |
| `crates/paladin-storage/src/scheduler.rs` | `get_job_status_for_unknown_id_returns_job_not_found` | nothing external |
| `crates/paladin-storage/src/scheduler.rs` | `list_jobs_returns_one_entry_per_job_ordered_by_label` | nothing external |
| `crates/paladin-storage/src/scheduler.rs` | `cancel_job_removes_registration_and_a_subsequent_lookup_is_not_found` | nothing external |
| `crates/paladin-storage/src/scheduler.rs` | `cancel_job_for_unknown_id_returns_job_not_found` | nothing external |
| `crates/paladin-storage/src/scheduler.rs` | `record_job_run_success_and_failure_are_reflected_through_get_job_status` | nothing external |
| `crates/paladin-storage/src/scheduler.rs` | `is_running_is_false_before_start_and_true_after` | nothing external |
| `crates/paladin-storage/src/scheduler.rs` | `two_schedule_calls_for_the_same_label_produce_distinct_job_ids` | nothing external |

### Fixture generators

These write the committed sqlx 0.8.6 database fixtures; they are not checks. Without
`PALADIN_WRITE_SQLX_086_FIXTURES=1` each prints a skip message and passes. With it, each refuses to
write unless `Cargo.lock` still locks sqlx 0.8.6 and the fixture file is absent. The workspace has
moved to a later sqlx, so on the current tree they cannot write anything.

```bash
cargo test -p paladin-memory --features sqlite --test sqlx_08_upgrade -- --ignored

cargo test -p paladin-storage --features sqlite --test sqlx_08_upgrade -- --ignored
```

| File | Test | Needs |
|------|------|-------|
| `crates/paladin-memory/tests/sqlx_08_upgrade.rs` | `generate_sqlx_086_fixture` | to write: `PALADIN_WRITE_SQLX_086_FIXTURES=1`, sqlx 0.8.6 locked and no existing fixture |
| `crates/paladin-storage/tests/sqlx_08_upgrade.rs` | `generate_sqlx_086_migrator_fixture` | to write: `PALADIN_WRITE_SQLX_086_FIXTURES=1`, sqlx 0.8.6 locked and no existing fixture |
| `crates/paladin-storage/tests/sqlx_08_upgrade.rs` | `generate_sqlx_086_inline_ddl_fixture` | to write: `PALADIN_WRITE_SQLX_086_FIXTURES=1`, sqlx 0.8.6 locked and no existing fixture |

### Placeholders written ahead of the work

These were written before the Herald types were consolidated and still carry "Will pass after ..."
ignore messages. Most of that work has since landed. With the command below ten pass and one fails.
No service, key or network is involved.

```bash
cargo test --features cli --test unit -- --ignored herald_consolidation_test
```

| File | Test | Needs |
|------|------|-------|
| `tests/unit/herald_consolidation_test.rs` | `test_stream_chunk_has_all_required_fields` | nothing: passes today, despite "Will pass after StreamChunk is fully defined" |
| `tests/unit/herald_consolidation_test.rs` | `test_stream_chunk_serialization_round_trip` | nothing: passes today, despite "Will pass after StreamChunk serialization is implemented" |
| `tests/unit/herald_consolidation_test.rs` | `test_stream_chunk_builder_pattern` | nothing: passes today, despite "Will pass after StreamChunkBuilder is implemented" |
| `tests/unit/herald_consolidation_test.rs` | `test_execution_metadata_has_all_telemetry_fields` | nothing: passes today, despite "Will pass after ExecutionMetadata is fully defined" |
| `tests/unit/herald_consolidation_test.rs` | `test_execution_metadata_calculate_duration` | nothing: passes today, despite "Will pass after calculate_duration method is implemented" |
| `tests/unit/herald_consolidation_test.rs` | `test_execution_metadata_serialization_round_trip` | nothing: passes today, despite "Will pass after ExecutionMetadata serialization is implemented" |
| `tests/unit/herald_consolidation_test.rs` | `test_execution_metadata_builder_pattern` | nothing: passes today, despite "Will pass after ExecutionMetadataBuilder is implemented" |
| `tests/unit/herald_consolidation_test.rs` | `test_herald_registry_default_has_json_formatter` | nothing: passes today, despite "Will pass after auto-registration is implemented" |
| `tests/unit/herald_consolidation_test.rs` | `test_herald_registry_default_has_markdown_formatter` | nothing: passes today, despite "Will pass after auto-registration is implemented" |
| `tests/unit/herald_consolidation_test.rs` | `test_herald_registry_default_has_table_formatter` | the `cli` feature, which registers the table formatter; fails without it |
| `tests/unit/herald_consolidation_test.rs` | `test_herald_pipeline_with_consolidated_types` | no setup makes it pass, despite "Will pass after all Herald consolidation is complete": the JSON formatter leaves a Battalion's final output out |

<!-- END IGNORE INVENTORY -->

## Test Coverage

This section is the single documented procedure for reproducing the coverage number CI's
`coverage` job reports. Follow it top to bottom; every command here is the same command CI runs,
not an approximation of it.

### Prerequisites

Coverage uses [`cargo-llvm-cov`](https://github.com/taiki-e/cargo-llvm-cov), the LLVM
source-based instrumentation tool and the tool of record per
ADR-0006 (`.planning/decisions/0006-coverage-gate.md`). Install it:

```bash
# Required: the LLVM tools component cargo-llvm-cov instruments with.
# Without it, `cargo llvm-cov` fails immediately with a missing-component error —
# it cannot instrument the build at all.
rustup component add llvm-tools-preview

# Install cargo-llvm-cov itself, pinned to the version CI uses
cargo install cargo-llvm-cov --version 0.8.7 --locked

# Faster alternative to `cargo install`: cargo binstall downloads a prebuilt
# binary instead of compiling from source.
cargo binstall cargo-llvm-cov --version 0.8.7
```

The `--version 0.8.7` pin is the version CI installs (`tool: cargo-llvm-cov@0.8.7` in the
`coverage` job of `.github/workflows/ci.yml`). An unpinned install takes the newest release, and a
newer tool can move the figure by a fraction of a percent with no code change, which would read as
a disagreement with CI that is really tool drift. When the CI pin moves, move it here too. Confirm
what you have with `cargo llvm-cov --version`.

**Inside the project devcontainer**, run that check first. The image installs the
`llvm-tools-preview` component but may not carry `cargo-llvm-cov` itself, and a copy installed by
hand under `/usr/local/cargo/bin` does not survive a container rebuild (only
`/usr/local/cargo/registry` is a persisted volume). If it answers
`error: no such command: llvm-cov`, run the pinned install above.

The gated measurement runs against `--features integration-tests`, which needs live Redis and
RustFS. **Start them first.** On a bare host that means the test stack, the `redis-test` and
`rustfs-test` services of `docker/docker-compose.test.yml` (step 1 below).

**Inside the project devcontainer there is no Docker socket, so `make services-up` cannot run
there, and it does not need to.** The devcontainer's compose file already starts Redis and RustFS
as sibling services on `paladin-dev-network`, reachable as `redis:6379` and `rustfs:9000`, and
`scripts/coverage.sh` probes exactly those names before it falls back to `localhost`. Skip step 1
below and go straight to `make coverage`. To check the siblings are up first,
`getent hosts redis rustfs` should print two addresses and `redis-cli -h redis ping` should answer
`PONG`.

### Local generation

Two-step sequence — measuring does not implicitly start services (a Make dependency that spins up
containers as a side effect of reading a number would be surprising):

```bash
# 1. Bare host only: start the test Redis and RustFS (once per session)
docker compose -f docker/docker-compose.test.yml up -d redis-test rustfs-test

# 2. Measure coverage — LCOV report plus the fail-under-lines threshold check
make coverage

# 3. Optional: browsable HTML report at target/coverage
make coverage-html
```

**`make services-up` does not serve here.** It starts the development stack: Redis on port 6379 with a
password, and RustFS on port 9000. `scripts/coverage.sh` probes `redis:6379` or `localhost:6380`, and
`rustfs:9000` or `localhost:9010`, so on a bare host it finds neither and stops with `Redis unreachable`.
The test stack publishes 6380 and 9010 with the credentials CI uses. If the development stack is also
running, Compose warns about orphan containers, because both files share a project name; leave them.
When you are done, stop the test stack with
`docker compose -f docker/docker-compose.test.yml down`.

The latest bare-host walk on record was made on 2026-12-31, on a Linux host, at commit `24730593`,
with `cargo-llvm-cov` 0.8.7 and the test stack up. The plain `make coverage` did **not** complete
there: it stopped at two SQLite tests, as an earlier walk on 2026-12-26 had done.
`TMPDIR=/dev/shm make coverage` completed and measured 93.47% line coverage
(`Lines: 188590/201775`). That figure was not compared with CI's. See
[Troubleshooting](#troubleshooting) for the cause.

`make coverage` and the CI `coverage` job both delegate to `scripts/coverage.sh` — that script,
not this page, not `make coverage`'s recipe body, and not the CI job's inline YAML, is the single
source of truth for the invocation. Reading it is the ground truth:

```bash
# excerpt: scripts/coverage.sh
exec cargo llvm-cov --workspace --features integration-tests,llm-all \
    --lcov --output-path lcov.info --fail-under-lines "$FLOOR" -- --test-threads=1
```

`$FLOOR` defaults to `82`. The feature list is `integration-tests,llm-all`, not
`integration-tests` alone: the workspace's default feature set (`llm-openai`, `llm-anthropic`,
`llm-deepseek`) builds only three of the nine shipped LLM provider adapters, so a measurement
without the aggregate `llm-all` feature silently excludes the other six adapters' lines from both
the numerator and the denominator — see the full job table on
[CI/CD Guide](../deployment/cicd.md) for where this invocation runs in CI.

If `make coverage` stops with `Redis unreachable` or `object store (RustFS) unreachable`, nothing
answered at an address the script probes. On a bare host, run step 1; in the devcontainer, check that
the sibling services are up. The script fails loudly with that pointer rather than starting containers
for you.

### The scope, and why it is that scope

The command above measures `--workspace --features integration-tests,llm-all`, deliberately
**not** `--all-features`. `qdrant` requires a live Qdrant service and the vision/embedding suites
require real provider API keys — under `--all-features` that code would enter the denominator
with nothing in CI able to exercise it, depressing the number for no signal. `llm-all` is the
narrower aggregate that brings in every LLM provider adapter without pulling in `qdrant` or
vision/embedding.

The three `[[bin]]` targets (`paladin`, `paladin-cli`, `paladin-server`) are feature-gated behind
`cli` and `web-server` respectively. `paladin` and `paladin-cli` sit outside the denominator by
construction under this feature set, matching `.codecov.yml`'s `src/bin/**` ignore entry (a
reporting-only exclusion for Codecov, not what the CI gate itself measures).

`#[ignore]`-gated tests are **outside both the numerator and the denominator** — the measurement
does not pass `--include-ignored`, which is `cargo test`'s default behavior, per ADR-0006's Phase
15 amendment.

The offline local embedder is outside the gated measurement too, by construction and by an explicit
tripwire (Phase 68, D-09). `local-embeddings` is not in `integration-tests,llm-all`, so
`crates/paladin-llm/src/local/` is neither compiled nor instrumented by the gate. Its hermetic unit
tests (a fake backend and fixture files) still run in the all-features CI legs, but they are not
counted in the gated figure. The five real-weights tests in
`crates/paladin-llm/tests/local_embedding_real.rs` are `#[ignore]` and need the pinned model weights
and the pinned ONNX Runtime library (see [Ignored tests](#ignored-tests)), so a person runs them and
records the run (EMBED-10); they sit outside both numerator and denominator. The exclusion is deliberately not written as
`#[coverage(off)]`, because that attribute is unstable and fails with `error[E0658]` on stable
rustc. Instead the exclusion is the feature list plus a tripwire in CI's `Coverage summary` step,
which fails the job if any `SF:` record in `lcov.info` names `paladin-llm/src/local/`. The 82% floor
is unchanged, and the figure for the phase is read from its pull request's `Coverage` job (the
`Lines:` line), not assumed.

### The threshold policy

**The floor: 82%**, from ADR-0006 (`.planning/decisions/0006-coverage-gate.md`)'s Phase
15 amendment. This is the single binding number — there is no separate unit-test target and no
separate integration-test target.

The derivation rule: the measured percentage is **truncated toward zero** to a whole percent —
explicitly neither round-half-up nor round-half-even — and the comparison is **at-or-above**. A
run measuring exactly 82% passes; a run measuring 81.99% fails. Because the floor is the measured
figure truncated downward at the time it was set, the gate cannot be red on the run that sets it.

The floor only moves up. ADR-0006's ratchet clause raises it at a qualifying milestone close — by
amending the ADR in place with the new figure, command, and date — and it never falls.

### Reading the output

`make coverage` prints the test results and writes the LCOV report to `lcov.info`; **it does not
print a coverage percentage** (`--lcov --output-path` writes a file and prints nothing, which is why
CI computes its own figure in a separate summary step). To read the line figure from your run, sum
the `LF:` (lines found) and `LH:` (lines hit) records of `lcov.info`, the same summation CI runs.

The script deletes any earlier `lcov.info` before it starts, and git ignores the file, so it exists only
if your last run wrote one. If it is missing, the run failed before it had a figure. A run that misses the
floor still writes it.

```bash
python3 - <<'PY'
lf = lh = 0
for line in open("lcov.info"):
    if   line.startswith("LF:"): lf += int(line[3:])
    elif line.startswith("LH:"): lh += int(line[3:])
print(f"Lines: {lh}/{lf} = {100*lh/lf:.2f}%  (truncated: {int(100*lh/lf)})")
PY
```

Compare the `truncated` value with the `Lines:` line of the `coverage-summary` artifact of the CI
run on the same commit, truncated the same way. They should be the same whole percent.

`make coverage-html` (the same `integration-tests,llm-all` scope as the gate, with the same services
running) writes a browsable report to `target/coverage/html/index.html`. The report
breaks down by region, function, and line:

- **Region** — sub-expression-level coverage (e.g., both branches of an `if`).
- **Function** — whether a function was called at all.
- **Line** — whether a source line executed.

**Only the line figure is what the gate compares.** `--fail-under-lines` reads the line-coverage
percentage exclusively; region and function percentages are informational context, not gated.

### Codecov behaviour

Codecov posts a PR comment with a diff view, and both are **informational** — `.codecov.yml` sets
the `project` and `patch` status blocks to `informational: true`, so no Codecov status gates a
merge. The only coverage threshold is `cargo llvm-cov --fail-under-lines` inside the `coverage` job —
the same flag `make coverage` runs.

The upload itself is a different matter: it must succeed. The last step of the `coverage` job,
`Upload coverage to Codecov`, authenticates with the `CODECOV_TOKEN` repository secret and sets
`fail_ci_if_error: true`, so a rejected or failed upload turns the required `Coverage` job red. It
sends `lcov.info` and nothing else (`disable_search: true`, `plugins: noop`).

- **Upload failure or floor failure?** Read the name of the first red step. `Measure coverage` is a
  test or floor failure; `Upload coverage to Codecov` on its own is an upload failure. The upload
  step also runs after a floor failure, because that run wrote its report. It is skipped when the run
  wrote no report (a compile error, a failing test, an unreachable service) or was cancelled, and
  Codecov then gets nothing for that run.
- **Codecov outage** — re-run the `Coverage` job. Until it succeeds the required check stays red and
  the pull request cannot merge.
- **Rejected token** — re-running does not help. A repository admin replaces the `CODECOV_TOKEN`
  Actions repository secret with the repository upload token from codecov.io.
- **Fork pull requests** receive no repository secrets and skip the step; the 82% floor alone holds
  them. A Dependabot-triggered run skips it for the same reason.

### Troubleshooting

**`error: llvm-tools-preview component not found`** — `rustup component add llvm-tools-preview`
was skipped or targeted the wrong toolchain. Re-run it against the active toolchain
(`rustup show`).

**Local figure lower than CI's** — check the services. `--features integration-tests` exercises Redis-
and RustFS-backed code paths, so keep both up for the whole run: on a bare host,
`docker compose -f docker/docker-compose.test.yml up -d redis-test rustfs-test`, then re-run
`make coverage`.

**`Permission denied` creating `target/llvm-cov-target`** — your user cannot write to `target/`. Check
its owner with `ls -ld target` and give your user ownership of the directory.

**`database is locked` in `sqlite_writer_contract`** — seen in the two WAL writer tests on a bare host.
The cause there was slow disk commits: the tests wait at most 5 seconds for the write lock, and one
synchronous write on that disk took about 13 ms (walk of 2026-12-31, commit `24730593`). On disk the two
tests failed in every run; with `TMPDIR=/dev/shm`, which puts their databases on memory-backed storage,
they passed in every run. On Linux, run `TMPDIR=/dev/shm make coverage`. Every temporary file of the build
and the tests then goes to `/dev/shm`; the walk had 32 GB free there, and how much a run needs was not
measured. A change to the test (SQLite `synchronous` set to normal in its pool) is decided and not yet made.
Run the file alone with
`cargo test -p paladin-storage --features sqlite --test sqlite_writer_contract -- --test-threads=1`.
The "to rerun" line cargo prints omits `--features sqlite` and runs no test.

**Low patch coverage on a PR, overall coverage unaffected** — Codecov's patch view (informational
only) can flag newly added lines with no covering test even when the workspace-wide `--fail-under-lines`
gate still passes. Add a test for the flagged lines; it is not a CI failure, but it is a real gap.

**`Coverage` is red at `Upload coverage to Codecov`** — the upload was rejected or Codecov was
unreachable. This **is a build failure**, although the `--fail-under-lines` floor may have passed.
Re-run the job for an outage; replace the `CODECOV_TOKEN` secret if the step log says the token was
rejected or missing. A step shown as **skipped** is expected on a fork or Dependabot run, and after a
run that wrote no report (see [Codecov behaviour](#codecov-behaviour)).

## Mocking and Fixtures

### Mock LLM Port

```rust,ignore
// tests/lib.rs

pub struct MockLlmPort {
    responses: Vec<String>,
    call_count: Arc<Mutex<usize>>,
}

impl MockLlmPort {
    pub fn new() -> Self {
        Self {
            responses: vec!["Mock response".into()],
            call_count: Arc::new(Mutex::new(0)),
        }
    }

    pub fn with_response(response: impl Into<String>) -> Self {
        Self {
            responses: vec![response.into()],
            call_count: Arc::new(Mutex::new(0)),
        }
    }

    pub fn sequential_responses(responses: Vec<impl Into<String>>) -> Self {
        Self {
            responses: responses.into_iter().map(Into::into).collect(),
            call_count: Arc::new(Mutex::new(0)),
        }
    }

    pub fn call_count(&self) -> usize {
        *self.call_count.lock().unwrap()
    }
}

#[async_trait]
impl LlmPort for MockLlmPort {
    async fn generate(
        &self,
        _messages: &[Message],
        _config: &LlmConfig,
    ) -> Result<LlmResponse, PaladinError> {
        let mut count = self.call_count.lock().unwrap();
        let index = *count % self.responses.len();
        *count += 1;

        Ok(LlmResponse {
            content: self.responses[index].clone(),
            model: "mock".into(),
            usage: Usage::default(),
            tool_calls: vec![],
            reasoning: None,
        })
    }

    async fn generate_stream(
        &self,
        _messages: &[Message],
        _config: &LlmConfig,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<LlmChunk>>>>, PaladinError> {
        unimplemented!("Stream not implemented in mock")
    }

    fn validate_model(&self, _model: &str) -> Result<(), PaladinError> {
        Ok(())
    }
}
```

### Test Fixtures

```rust,ignore
// tests/lib.rs

pub fn create_test_paladin(llm_port: Arc<dyn LlmPort>, name: &str) -> Paladin {
    PaladinBuilder::new(llm_port)
        .name(name)
        .system_prompt("Test system prompt")
        .model("test-model")
        .temperature(0.7)
        .max_loops(3)
        .build()
        .unwrap()
}

pub fn test_config() -> ApplicationSettings {
    ApplicationSettings {
        llm: LlmConfig {
            provider: "mock".into(),
            ..Default::default()
        },
        garrison: GarrisonConfig {
            r#type: "in_memory".into(),
            ..Default::default()
        },
        ..Default::default()
    }
}
```

## CI Integration

### GitHub Actions Workflows

There is no dedicated tests-only workflow file — an earlier version of this page invented one,
alongside a deprecated third-party toolchain-install action the real CI does not use and a
coverage step with no floor enforcement. Testing runs across several jobs inside the real
workflows under
`.github/workflows/`: `lint`, `test`, `examples`, `crate-isolation`, `integration-tests`,
`docker-integration`, `cli-tests`, `bench-check` and `coverage` in `ci.yml`, plus the dedicated
`codeql.yml` Rust SAST scan (advisory only — it does not gate a merge). The full job-by-job table,
with each job's required-or-advisory status taken from the branch-protection ruleset, lives on the
[CI/CD Guide](../deployment/cicd.md) — this page does not duplicate it.

The one piece of that pipeline worth repeating here, because it is what this page's own
[Test Coverage](#test-coverage) section walks through, is the exact `coverage` job step:

```yaml
# excerpt: .github/workflows/ci.yml — job: coverage
      - name: Measure coverage
        env:
          USE_EXTERNAL_TEST_SERVICES: "true"
          TEST_REDIS_HOST: localhost
          TEST_REDIS_PORT: 6380
          TEST_MINIO_ENDPOINT: localhost:9010
          TEST_MINIO_ACCESS_KEY: testuser
          TEST_MINIO_SECRET_KEY: testpass123
        run: bash scripts/coverage.sh
```

### Pre-commit Hooks

```bash
# .git/hooks/pre-commit
#!/bin/bash

echo "Running tests..."
cargo test --quiet || exit 1

echo "Checking formatting..."
cargo fmt --check || exit 1

echo "Running clippy..."
cargo clippy -- -D warnings || exit 1

echo "All checks passed!"
```

## Testing Best Practices

### Do's ✅

- Write tests first (TDD)
- Use descriptive test names
- Test one thing per test
- Use arrange-act-assert pattern
- Mock external dependencies
- Test error cases
- Use property-based testing for algorithms
- Maintain high coverage

### Don'ts ❌

- Don't test implementation details
- Don't ignore failing tests
- Don't skip integration tests
- Don't hardcode test data
- Don't make tests dependent on order
- Don't test framework code
- Don't ignore performance tests

## Next Steps

- **[Adapter Development](contributing-providers.md)** - Create custom adapters
- **[Contributing Guide](development-setup.md)** - Contribution workflow
- **[CI/CD](../deployment/cicd.md)** - Continuous integration setup
