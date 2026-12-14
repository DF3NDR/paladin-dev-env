---
phase: 68-local-embeddings-pr-68
plan: 01
subsystem: ports
tags: [embedding, constructor, refactor, hexagonal]
status: complete

requires: []
provides:
  - "Embedding::new(vector, model, dimension) with token_count None"
  - "Embedding::with_token_count(u32) builder"
  - "All 24 in-tree Embedding struct literals converted to the constructor"
affects: [68-05, 68-06, 68-07]

tech-stack:
  added: []
  patterns:
    - "Public value types get a constructor before a field or #[non_exhaustive] lands, so no commit between is red"

key-files:
  created: []
  modified:
    - crates/paladin-ports/src/output/embedding_port.rs
    - tests/unit/embedding_port_tests.rs
    - crates/paladin-llm/src/openai/embedding.rs
    - crates/paladin-llm/src/local/embedding.rs
    - crates/paladin-memory/src/services/rag_retrieval_service.rs
    - crates/paladin-memory/src/services/memory_extraction_service.rs
    - crates/paladin-memory/src/vault/semantic.rs
    - crates/paladin-battalion/src/grove_service.rs
    - crates/doc-examples/src/sanctum_vector_memory.rs
    - src/application/services/paladin/paladin_builder.rs
    - src/application/services/paladin/paladin_execution_service.rs
    - examples/sanctum_rag_retrieval.rs
    - tests/integration/rag_integration_tests.rs
    - tests/integration/rag_commissary_test.rs

key-decisions:
  - "dimension stays an explicit constructor argument (never derived from vector.len()), because several mocks pin it independently"
  - "The struct's four fields are unchanged; plan 68-05 adds `truncated` and #[non_exhaustive]"

requirements-completed: [EMBED-05]

duration: n/a
completed: 2026-12-14
---

# Phase 68 Plan 01: Embedding constructor Summary

`Embedding::new` and `Embedding::with_token_count` now exist with compiled `# Examples`, and all 24 in-tree `Embedding` struct literals build through them, so plan 68-05 can add the `truncated` field and `#[non_exhaustive]` (D-05) without breaking any crate.

## Tasks and commits

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | Port consumer and both production embedders build through the constructor | fcd48e2 |
| 2 | Crate-level embedding mocks build through the constructor | 05fd2ea |
| 3 | Facade, example and integration-test embedders build through the constructor; no literal remains | 86528c4 |

## Converted files and literal counts (24 total)

| File | Literals |
|------|----------|
| crates/paladin-ports/src/output/embedding_port.rs | 4 (3 compiled doc tests, 1 in the one-line trait doc) |
| tests/unit/embedding_port_tests.rs | 4 |
| crates/paladin-llm/src/openai/embedding.rs | 2 |
| crates/paladin-llm/src/local/embedding.rs | 1 |
| crates/paladin-memory/src/services/rag_retrieval_service.rs | 2 |
| crates/paladin-memory/src/services/memory_extraction_service.rs | 2 |
| crates/paladin-memory/src/vault/semantic.rs | 1 |
| crates/paladin-battalion/src/grove_service.rs | 1 |
| crates/doc-examples/src/sanctum_vector_memory.rs | 1 |
| src/application/services/paladin/paladin_builder.rs | 2 |
| src/application/services/paladin/paladin_execution_service.rs | 1 |
| examples/sanctum_rag_retrieval.rs | 1 |
| tests/integration/rag_integration_tests.rs | 1 |
| tests/integration/rag_commissary_test.rs | 1 |

New tests: `test_embedding_new_sets_fields_and_no_token_count`, `test_embedding_with_token_count` (tests/unit/embedding_port_tests.rs).

## Deviations from Plan

### Acceptance-grep wording (not a code deviation)

**1. [Rule 3 - Blocking] Two literal acceptance greps cannot hold as written**
- **Issue:** The required `impl Embedding {` block also matches `Embedding {`. `grep -c 'Embedding {' embedding_port.rs` prints 2 (not 1), and the Task 3 workspace scan lists `pub struct Embedding {`, `impl Embedding {` and the unrelated `ml_port.rs` enum variant `Embedding { vector: Vec<f64> }`.
- **Resolution:** The intent (zero struct literals) holds. `impl Embedding {` was treated as an allowed hit. Final scan of `*.rs` outside `target/` and `.planning/` lists exactly: `crates/paladin-ports/src/input/ml_port.rs:57` (enum variant), `crates/paladin-ports/src/output/embedding_port.rs:344` (struct definition) and `:358` (impl block).
- **Commits:** fcd48e2 (Task 1), 86528c4 (Task 3).

Otherwise the plan executed as written. Expressions were carried over verbatim; string-literal models dropped `.to_string()` as the plan prescribes.

## Verification

- Task 1: `cargo fmt --check`; `cargo test -p paladin-ports --locked` (315 lib + 241 doc); `cargo test --test unit embedding_port_tests --locked` (12); `cargo test -p paladin-llm --features local-embeddings,openai-embeddings --lib --locked` (837).
- Task 2: `cargo test -p paladin-memory --lib --locked` (123 passed); `cargo test -p paladin-battalion --lib grove_service --locked` (23 passed); `cargo build -p paladin-doc-examples`; `cargo check` of the three crates with `--all-targets --all-features`. The doc-example file has the `rag_retrieve`/`rag_format` anchored regions included by `docs/src/user-guides/sanctum-vector-memory.md`; the anchors were not touched.
- Task 3: `cargo check --workspace --all-targets --all-features --locked` exit 0; `cargo test --test rag_commissary --locked` (3 passed); `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` exit 0; `cargo fmt --all --check` clean.

Not run: `cargo doc -D warnings` (pre-existing defect in paladin-llm sampling.rs, fixed by plan 68-03) and `make api-surface` (public surface gains two methods; the surface refresh and CHANGELOG entry belong with the 68-05 break, flagged for the orchestrator).

## Known Stubs

None.

## Threat Flags

None. No new network, auth or file surface; T-68-01 mitigated (expressions byte-for-byte, existing test counts unchanged).

## Issues Encountered

None.

## Self-Check: PASSED

Commits fcd48e2, 05fd2ea, 86528c4 present on HEAD; all 14 files in `files_modified` changed; workspace scan clean.
