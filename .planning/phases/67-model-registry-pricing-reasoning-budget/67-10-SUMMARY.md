---
phase: 67-model-registry-pricing-reasoning-budget
plan: 10
subsystem: facade-test-and-doc-sweep
tags: [model-registry, gpt-4o-mini, sweep, tests, rustdoc]

requires:
  - phase: 67
    provides: "plan 67-04 moved the shipped defaults to gpt-4o-mini"
provides:
  - "No retired `gpt-4` token in the 22 facade files (services, run engine, config, infrastructure)"
  - "Vision error hint and provider doc mapping in paladin_execution_service.rs name gpt-4o-mini"
affects: [67-17]

tech-stack:
  added: []
  patterns:
    - "Price-row keys, lookups and pinned config-path strings move together in a sweep"

key-files:
  created: []
  modified:
    - src/application/services/paladin/middleware/history.rs
    - src/application/services/paladin/middleware/summarization.rs
    - src/application/services/paladin/paladin_execution_service.rs
    - src/application/services/paladin/planning_service.rs
    - src/application/services/paladin/prompt_generation_service.rs
    - src/application/services/orchestration/processors/paladin_processor.rs
    - src/application/services/assistant/tests.rs
    - src/application/services/assistant/validator.rs
    - src/application/services/run/http_surface_tests.rs
    - src/application/services/run/schedule/tests.rs
    - src/application/services/run/stream_tests.rs
    - src/application/services/run/tracer_e2e.rs
    - src/application/services/run/worker.rs
    - src/application/services/run/worker_tests.rs
    - src/application/services/treasurer/derive.rs
    - src/config/agents.rs
    - src/config/treasurer.rs
    - src/core/mod.rs
    - src/infrastructure/security/audit.rs
    - src/infrastructure/telemetry/herald_sink.rs
    - src/infrastructure/web/agent_host.rs
    - src/infrastructure/web/facade_provisioner.rs

key-decisions:
  - "Real-model tokens became gpt-4o-mini (D-15); one test that needs a second distinct id uses gpt-5.4-mini"
  - "The functional gpt-4-turbo / gpt-3.5-turbo provider-prefix assertions in extract_provider_from_model's test stay (not retired-id examples; 67-17 allowlist)"

requirements-completed: []
requirements-contributed: [MODEL-01, MODEL-03]

duration: ~35min
completed: 2026-12-14
status: complete
---

# Phase 67 Plan 10: Facade services, run engine, config and infrastructure sweep Summary

**All 22 facade files no longer show or test with `gpt-4`; metering fixtures moved with their expectations and the facade lib suite is unchanged at 1612 tests, all passing.**

MODEL-01 and MODEL-03 are shared with other plans (sweeps 67-07..67-11, gate 67-17), so they are not ticked in REQUIREMENTS.md from this plan. This plan's contribution is the 22 facade files (MODEL-01) and the non-test `gpt-4o` mentions in `paladin_execution_service.rs` (vision error hint :1610, doc mapping :1742) plus the `planning_service.rs` and `prompt_generation_service.rs` module docs (MODEL-03 non-test part).

## Tasks and commits

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | Paladin execution path (6 files) | c89c532 |
| 2 | Run engine, assistant, Treasurer derivation (9 files) | 30e1b41 |
| 3 | Config, core, infrastructure (7 files); full lib suite | e942a6d |

The plan asked for one combined commit subject; each task has its own `test(67-10)` commit (atomic per-task commits were required).

Tracer gate auto-approved by user instruction.

## Test-count guard

`cargo test -p paladin-ai --features web-server --lib -- --list | grep -c ': test$'`

- Before Task 1: **1612**
- After Task 3: **1612**

No test was deleted or renamed.

## D-22 list (tests that need an unseeded/unpriced id on purpose)

None needed a new unseeded id in this plan. Existing unpriced ids (`tracer-unpriced-model`, `p38-engine-unpriced`, `some-other-model`) are untouched. The `gpt-4-turbo` and `gpt-3.5-turbo` strings left in `paladin_execution_service.rs:6308,6313` (vision provider-prefix test) and the `gpt-3.5-turbo` YAML parse fixture in `config/treasurer.rs:1367,1369` are outside the retired-id check and unchanged.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Pinned config-path strings contained the retired id**
- **Found during:** Task 3 (full lib run)
- **Issue:** Three tests assert the error text `treasurer.pricing.gpt-4.prompt`. The plan's boundary pattern excludes a trailing `.`, so the first sweep pass left it while the fixture row key moved to `gpt-4o-mini`; the tests failed (`validate_rejects_malformed_prices`, `build_agent_registry_rejects_invalid_treasurer_price`, `paladin_port_from_settings_rejects_invalid_treasurer_price`).
- **Fix:** Updated the pinned path to `treasurer.pricing.gpt-4o-mini.prompt` in `config/treasurer.rs`, `agent_host.rs`, `facade_provisioner.rs`, with the fixture key (reason: the path embeds the model key).
- **Commit:** e942a6d

**2. [Rule 1 - Test intent] Override test kept distinct**
- `agent_host.rs` `build_agent_with_llm_applies_definition_fields` overrides the base model (`gpt-4` -> `gpt-4o-mini`) with `gpt-4o`; a blanket replace would make the override a no-op. The override and its assertion use `gpt-5.4-mini`.
- **Commit:** e942a6d

No file outside the plan's `files_modified` was touched.

## Verification

- `cargo test -p paladin-ai --features web-server --lib services::paladin` : 340 passed
- `... --lib services::orchestration` : 97 passed
- `... --lib services::run` : 314 passed; `services::assistant` : 29 passed; `services::treasurer` : 100 passed
- `cargo test -p paladin-ai --features web-server --lib` : 1612 passed, 0 failed
- Doc tests (`--doc`, filters config::agents, config::treasurer, core, services::treasurer::derive, services::paladin): 82 passed, 2 ignored
- `rg -P 'gpt-4(?![A-Za-z0-9._-])'` over all three tasks' file sets: no matches; `gpt-4o(?!-mini)` over the Task 1 files: no matches
- `cargo clippy -p paladin-ai --features web-server --all-targets -- -D warnings`: clean
- `cargo fmt --all --check`: clean
- `make api-surface` not run: no public surface changed (tests, comments and doc examples only).

Unrun: the `vision` feature-gated tests (`extract_provider_from_model`, vision `PaladinData` models) were edited but not compiled, since `web-server` does not enable `vision`; the changes are string-literal only.

## Known Stubs

None.

## Threat Flags

None.

## Self-Check: PASSED

- FOUND commits c89c532, 30e1b41, e942a6d
