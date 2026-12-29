---
phase: 67-model-registry-pricing-reasoning-budget
plan: 04
subsystem: shipped-defaults
tags: [defaults, gpt-4o-mini, model-registry, config, k8s, doc-examples]

requires:
  - phase: 67
    provides: "gpt-4o-mini seeded in the model registry and price table"
provides:
  - "Every shipped default model id (Paladin entity, builder, services, doc-examples, deployable configs) names gpt-4o-mini"
  - "Garrison tokenizer default documented as a tiktoken encoding selector (D-23)"
affects: [67-07, 67-08, 67-09, 67-10, 67-11, 67-16, 67-17]

tech-stack:
  added: []
  patterns:
    - "Defaults move first and alone so Wave 2 sweeps only touch self-contained test and rustdoc text"

key-files:
  created: []
  modified:
    - crates/paladin-core/src/platform/container/paladin.rs
    - crates/doc-examples/src/support.rs
    - crates/doc-examples/src/content.rs
    - crates/doc-examples/src/paladin_agents.rs
    - crates/paladin-content/src/services/content_llm_analysis_service.rs
    - crates/paladin-memory/src/services/memory_extraction_service.rs
    - crates/paladin-memory/src/config/garrison.rs
    - src/application/services/paladin/temperature_service.rs
    - src/application/services/paladin/paladin_builder.rs
    - src/application/services/paladin/paladin_execution_service.rs
    - src/application/services/run/schedule/tests.rs
    - src/infrastructure/web/run_api_wiring.rs
    - tests/unit/paladin_entity_test.rs
    - tests/unit/paladin_builder_test.rs
    - tests/integration/citadel_integration_test.rs
    - k8s/configmap.yaml
    - k8s/server/secret.yaml.example
    - config.test.yml
    - config.example.yml
    - tests/fixtures/config/config.example.full.yml

key-decisions:
  - "gpt-4o-mini is the single served default everywhere (D-15, D-16)"
  - "Garrison tokenizer stays gpt-4 (cl100k_base selector) so token counts do not move (D-23)"
  - "Pricing numbers in the example configs are unchanged and labelled illustrative (D-18)"

requirements-completed: []
requirements-contributed: [MODEL-01, MODEL-03]

duration: tracer + continuation
completed: 2026-12-13
status: complete
---

# Phase 67 Plan 04: Default every shipped model id to gpt-4o-mini Summary

**Every default model id Paladin ships (entity, builder, internal services, doc-examples, k8s and example configs) now names the served, priced `gpt-4o-mini`, with the Garrison tokenizer kept as a documented tiktoken selector.**

MODEL-01 and MODEL-03 are shared with later plans (sweeps 67-07..67-11, gate 67-17), so they are not ticked in REQUIREMENTS.md from this plan.

## Tasks and commits

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | Default Paladin names a served id; coupled tests agree | fcf8342 |
| 2 | Service defaults, `build_agent` doc-example, D-23 comment | ba68985 |
| 3 | Deployable configuration copies | 04a7bf6 |

Task 3 did not use the plan's single combined subject; each task has its own `fix(67-04)` commit (atomic per-task commits were required).

## Register items for plan 67-16 (MIGRATION 12.1 rows)

| File | Old id | New id |
|------|--------|--------|
| crates/paladin-core/src/platform/container/paladin.rs (`PaladinData::default()`) | gpt-4 | gpt-4o-mini |
| crates/doc-examples/src/support.rs:73 | gpt-4 | gpt-4o-mini |
| crates/paladin-memory/src/services/memory_extraction_service.rs:111 (`LlmRequest::new`) | gpt-4 | gpt-4o-mini |
| src/application/services/paladin/temperature_service.rs:142 (classifier model) | gpt-4 | gpt-4o-mini |
| crates/paladin-content/src/services/content_llm_analysis_service.rs:29 (analysis default) | gpt-3.5-turbo | gpt-4o-mini |
| crates/doc-examples/src/paladin_agents.rs:24 (`build_agent` anchor) | gpt-4o | gpt-4o-mini |
| k8s/configmap.yaml:14 (`paladin.default_model`) | gpt-4 | gpt-4o-mini |
| k8s/server/secret.yaml.example:89 (agent `model`) | gpt-4 | gpt-4o-mini |
| config.test.yml:19 (`default_model`) | gpt-4 | gpt-4o-mini |
| config.example.yml (commented `treasurer.pricing` key) | gpt-4 | gpt-4o-mini |
| tests/fixtures/config/config.example.full.yml:321 (`treasurer.pricing` key) | gpt-4 | gpt-4o-mini |

Also changed in Task 1 (builder rustdoc and code defaults in `paladin_builder.rs`, gpt-4 and gpt-3.5-turbo to gpt-4o-mini); the builder inherits the entity default, so the same MIGRATION row covers it.

## Left unchanged, with reasons

- `crates/paladin-memory/src/config/garrison.rs` `tokenizer: "gpt-4"` (two defaults) and `config.test.yml` tokenizer line: tiktoken encoding selector (`cl100k_base`), kept so Garrison token budgets do not move (D-23). Comments added at garrison.rs and config.test.yml. The field doc at garrison.rs:20 is left as is.
- `scripts/sdk-smoke/mock-llm.py` and `smoke-config.yml`: a stand-in name for a local mock server.
- `tests/fixtures/config/v0.9.0-config.test.yml`, `v0.9.0-config.example.yml`, `crates/paladin-web/tests/fixtures/openapi-v0.9.0.json`: frozen historical fixtures (byte-identical copies of the v0.9.0 tag).

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Tests coupled to the old default, found by the workspace run (Task 1)**
- `src/application/services/paladin/paladin_execution_service.rs:9020`: spend-by-model assertion now expects `gpt-4o-mini`.
- `src/application/services/run/schedule/tests.rs:909,936`: `treasurer.pricing` row and ledger settle model label now `gpt-4o-mini` (2 tests were refused as unpriced).
- `src/infrastructure/web/run_api_wiring.rs:1783,1786`: shared test price row now `gpt-4o-mini` (2 tests returned 422 `model_unpriced`).
- `tests/unit/paladin_builder_test.rs:50`: mock model list `["gpt-4","gpt-4-turbo"]` became `["gpt-4o-mini","gpt-4-turbo"]`.
- **Commit:** fcf8342. None of these files belongs to plans 67-01, 67-02 or 67-19.

**2. [Scope note] Workspace verify excluded benches (user decision)**
- The plan's `cargo test --workspace --all-targets ...` cannot exit 0 in this checkout: `benches/config_benchmarks.rs` calls `Settings::new()`, which needs the gitignored `config.yml`, absent here and unrelated to this phase.
- On the user's instruction the run used `--lib --bins --tests --examples` in place of `--all-targets` with the plan's feature set. No `config.yml` was created and the bench was not modified. **The `config_benchmarks` bench was not run.** Clippy with `--all-targets` (which only compiles benches) passed.

Otherwise the plan executed as written.

## Verification results

- `make check-doc-config`: 162 YAML blocks, 0 failed.
- `cargo test -p paladin-ai --test config_example_roundtrip`: 16 passed.
- Task 2 scoped tests (`paladin-memory`, `paladin-content`, `paladin-doc-examples`, `paladin-ai --lib temperature_service`): all passed.
- `cargo test --workspace --lib --bins --tests --examples --features paladin-ai/web-server,paladin-ai/cli,paladin-ai/content-processing,paladin-ai/llm-all,paladin-ai/vision`: exit 0, 125 suites, 9147 passed, 0 failed. Doctests are not part of `--all-targets` and were not run workspace-wide.
- `cargo clippy --workspace --all-targets` with the same features, `-D warnings`: clean.
- `cargo fmt --all --check`: clean.
- Acceptance greps: no retired id remains in the owned Task 2 and Task 3 files except the D-23 tokenizer lines; `ANCHOR: build_agent` count is 1.

## Known Stubs

None.

## Threat Flags

None. T-67-11 mitigated by the register above; T-67-13 mitigated by keeping the tokenizer default.

## Self-Check: PASSED

Commits fcf8342, ba68985 and 04a7bf6 are in `git log`; all listed files exist.
