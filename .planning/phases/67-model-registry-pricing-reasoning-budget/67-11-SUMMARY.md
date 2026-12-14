---
phase: 67-model-registry-pricing-reasoning-budget
plan: 11
subsystem: facade-test-sweep
tags: [tests, gpt-4o-mini, model-registry, sweep]

requires:
  - phase: 67
    provides: "gpt-4o-mini seeded in the model registry; plan 67-04 default swap"
provides:
  - "Facade integration and unit test trees (outside CLI tests and 67-04 files) name gpt-4o-mini instead of the retired gpt-4 id"
affects: [67-17]

tech-stack:
  added: []
  patterns:
    - "Blanket quoted-literal replace verified file by file for id collisions before applying"

key-files:
  created: []
  modified:
    - tests/helpers/mock_llm_adapter.rs
    - tests/unit/battalion/campaign_service_tests.rs
    - tests/unit/battalion/campaign_tests.rs
    - tests/unit/battalion/chain_of_command_tests.rs
    - tests/unit/battalion/formation_tests.rs
    - tests/unit/battalion/phalanx_tests.rs
    - tests/unit/handoff_service_test.rs
    - tests/unit/herald_consolidation_test.rs
    - tests/unit/maneuver_domain_tests.rs
    - tests/unit/mock_llm_adapter_test.rs
    - tests/unit/paladin_builder_arsenal_test.rs
    - tests/integration/battalion/ (campaign, council, formation, grove, load, phalanx)
    - tests/integration/battalion_campaign_integration_test.rs
    - tests/integration/battalion_chain_of_command_herald_test.rs
    - tests/integration/battalion_chain_of_command_integration_test.rs
    - tests/content_agent_bridge.rs
    - tests/content_ingestion_pipeline.rs
    - tests/web_server_e2e.rs
    - tests/integration/autonomous_planning_test.rs
    - tests/integration/e2e_platform_api_test.rs
    - tests/integration/paladin_garrison_integration_test.rs

key-decisions:
  - "Every swept token stood for a real model, so all became gpt-4o-mini (D-15); no test needed an unseeded id"

requirements-completed: []
requirements-contributed: [MODEL-01]

duration: short
completed: 2026-12-14
status: complete
---

# Phase 67 Plan 11: Facade test-tree sweep Summary

**45 retired-id literals across 26 facade test files now name the served `gpt-4o-mini`, with all facade test targets green under `web-server,cli,content-processing`.**

MODEL-01 is shared across plans (67-04, 67-07..67-11, gate 67-17), so it is not ticked here.

## Tasks and commits

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | Shared mock and unit test tree | 4d90724 |
| 2 | Battalion integration tests (9 files) | 5c8a1cf |
| 3 | Remaining integration and e2e files (6 files) | b8dc254 |

Tracer gate auto-approved by user instruction. The plan asked for one combined commit subject; per-task commits were used (atomic per-task commits required).

## D-22 list (tests needing an unseeded id)

None. Every swept token was a real-model stand-in; no test relies on an unpriced id. The two existing
`gpt-3.5-turbo` uses in `mock_llm_adapter.rs` and `mock_llm_adapter_test.rs` were already the second,
distinct model and stay as they were.

## Collision checks

No file used `gpt-4o-mini` as a second model next to the retired id (only `content_ingestion_pipeline.rs:184`, in a separate `llm-openai`-gated live test far from the swept `:73`, and none of the others), so the blanket replace merged no distinct ids and no two-step move was needed. `gpt-4-turbo` in `herald_consolidation_test.rs:284` is outside the plan's token scope and unchanged.

## Test counts (no tests added, deleted or renamed)

| Target | Before | After |
|--------|--------|-------|
| `unit` | 447 listed | 436 passed + 11 ignored = 447 (455 + 11 under the feature set, includes feature-gated tests) |
| `lib` | 756 listed | 742 passed + 14 ignored = 756 (795 + 20 under the feature set) |
| `lib` filter `battalion` | n/a | 177 passed |

## Verification run

- `cargo test -p paladin-ai --test unit`: pass (436 passed, 11 ignored)
- `cargo test -p paladin-ai --test lib battalion`: pass (177 passed)
- `cargo test -p paladin-ai --features web-server,cli,content-processing --tests`: pass, exit 0, 41 test result lines all `ok`, 0 failed (includes `web_server_e2e` 3 tests, `e2e_platform_api` 1, `content_ingestion_pipeline` 1 passed + 1 ignored, `content_agent_bridge` 3, `paladin_garrison_integration` 12). Used `--tests` per plan (not `--all-targets`), so `benches/config_benchmarks.rs` was not built.
- `cargo clippy -p paladin-ai --features web-server,cli,content-processing --all-targets -- -D warnings`: pass
- `cargo fmt --all --check`: pass after one `cargo fmt --all` reflow of a now-longer line in `tests/integration/autonomous_planning_test.rs` (folded into the Task 3 commit)
- `rg -P 'gpt-4(?![A-Za-z0-9._-])' tests` minus the documented exceptions and the three CLI locations: 0 lines

## Exceptions as found under `tests/`

- `tests/unit/settings_config_test.rs`: 1 line (Garrison tokenizer default, D-23)
- `tests/fixtures/config/v0.9.0-config.example.yml`: 3 lines (frozen v0.9.0 blob)
- `tests/fixtures/config/v0.9.0-config.test.yml`: 2 lines (frozen v0.9.0 blob, R-79)
- `tests/scripts/check-doc-models_test.sh` and `tests/scripts/fixtures/check-doc-models/`: present (gate harness and fixtures, D-19); `rg` skips them via `.ignore`, a plain `grep -r` shows them
- CLI locations (`tests/cli/`, `tests/cli_isolation_test.rs`, `tests/integration/cli_integration_test.rs`): already clean (67-07 landed first)

## Deviations from Plan

None - plan executed as written, apart from per-task commits instead of one combined subject (noted above). No Rule 1-3 fixes outside the plan's files were needed.

## Known Stubs

None.

## Self-Check: PASSED

Commits 4d90724, 5c8a1cf and b8dc254 exist; the 26 files are committed and the tree is clean.
