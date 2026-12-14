---
phase: 67-model-registry-pricing-reasoning-budget
plan: 09
subsystem: model-id-sweep
tags: [tests, rustdoc, openapi, gpt-4o-mini, paladin-battalion, paladin-storage, paladin-web, paladin-memory, paladin-llm]

requires:
  - phase: 67-04
    provides: "defaults moved to gpt-4o-mini"
provides:
  - "Battalion, storage, memory, web and two paladin-llm files no longer name the retired id; tests that need an unpriced id say gpt-3.5-turbo"
  - "Regenerated crates/paladin-web/openapi.json (one description line)"
affects: [67-10, 67-11, 67-17]

tech-stack:
  added: []
  patterns:
    - "Where a test already used gpt-4o-mini as its second distinct id, that second id became gpt-5.4-mini and the retired id became gpt-4o-mini"
    - "A frozen-baseline golden gets a narrow, documented, test-guarded exception rather than an edit to the frozen fixture"

key-files:
  created: []
  modified:
    - crates/paladin-battalion/src/commander.rs
    - crates/paladin-battalion/src/council_service.rs
    - crates/paladin-battalion/src/engine/cache_key.rs
    - crates/paladin-battalion/src/engine/export/shape.rs
    - crates/paladin-battalion/src/engine/mod.rs
    - crates/paladin-battalion/src/engine/settlement.rs
    - crates/paladin-battalion/src/formation_service.rs
    - crates/paladin-battalion/src/grove_service.rs
    - crates/paladin-battalion/src/llm_decision.rs
    - crates/paladin-battalion/src/maneuver/service.rs
    - crates/paladin-battalion/src/phalanx_service.rs
    - crates/paladin-storage/src/cadence/contract_tests.rs
    - crates/paladin-storage/src/cadence/in_memory.rs
    - crates/paladin-storage/src/cadence/resilient.rs
    - crates/paladin-storage/src/treasury/contract_tests.rs
    - crates/paladin-storage/src/treasury/mod.rs
    - crates/paladin-storage/src/treasury/sqlite.rs
    - crates/paladin-llm/src/window.rs
    - crates/paladin-llm/src/openai/vision.rs
    - crates/paladin-memory/src/citadel/file_citadel.rs
    - crates/paladin-memory/src/token_counter/heuristic.rs
    - crates/paladin-web/src/agent_controller.rs
    - crates/paladin-web/src/agent_registry.rs
    - crates/paladin-web/openapi.json
    - crates/paladin-web/tests/openapi_golden_v0_9.rs

key-decisions:
  - "Retired id became gpt-4o-mini (D-15); in settlement.rs, engine/mod.rs, treasury contract_tests.rs and treasury sqlite.rs, which already used gpt-4o-mini as a second distinct id, that second id became gpt-5.4-mini"
  - "The cache_key pinned literal was re-pinned for the new fixture model (the model is a hashed input)"
  - "The frozen v0.9 OpenAPI golden gets a Phase 67 exception limited to AgentSpec.properties.model.description"

requirements-completed: []
requirements-contributed: [MODEL-01, MODEL-03]

duration: ~35 min
completed: 2026-12-14
status: complete
---

# Phase 67 Plan 09: Sweep retired model ids from battalion, storage, memory, web and llm Summary

**Battalion, storage, memory, web and two paladin-llm files now name only served ids (gpt-4o-mini, with gpt-5.4-mini as the second distinct id and gpt-3.5-turbo where a test needs an unpriced id), and the OpenAPI baseline is regenerated.**

MODEL-01 and MODEL-03 are shared with other plans (67-07, 67-08, 67-10, 67-11, gate 67-17), so they are not ticked in REQUIREMENTS.md from this plan.

## Tasks and commits

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | Battalion orchestration and settlement tests | b5a50d3 |
| 2 | Storage cadence and treasury ledger tests | 71a2b0d |
| 3 | paladin-llm, memory, web and OpenAPI baseline | cee9389 |

Tracer gate auto-approved by user instruction; the tracer slice was committed on its own and Task 2 continued straight on. Each task has its own `test(67-09)` commit rather than the plan's single combined subject (atomic per-task commits were required).

## Test-count guard (`cargo test -p <crate> -- --list | grep -c ': test$'`)

| Crate | Before | After |
|-------|--------|-------|
| paladin-battalion | 1038 | 1038 |
| paladin-storage | 322 | 322 |
| paladin-llm (`--all-features`) | 1937 | 1937 |
| paladin-memory | 123 | 123 |
| paladin-web | 351 | 352 |

The one added test is `phase_67_exception_is_narrowly_scoped` in `crates/paladin-web/tests/openapi_golden_v0_9.rs` (see Deviation 2). No test was deleted or renamed.

## D-22 test list (`window.rs`, now keyed on the unprofiled `gpt-3.5-turbo`)

All in `crates/paladin-llm/src/window.rs`:
- `precedence_config_table_beats_a_present_capability`
- `equal_values_still_report_the_config_table_source`
- `precedence_provider_capability_beats_the_caller_fallback`
- `precedence_lenient_policy_resolves_to_the_framework_default`
- `strict_policy_resolves_to_the_callers_fallback_when_present`
- `precedence_strict_policy_with_no_fallback_returns_the_error`
- `absent_and_empty_config_table_behave_identically`
- `resolution_is_pure_across_repeated_and_interleaved_calls`

## Deleted `vision.rs` assertion

`crates/paladin-llm/src/openai/vision.rs`, in `test_is_vision_model`: `assert!(!OpenAIAdapter::is_vision_model("gpt-4"));` was deleted. The `gpt-3.5-turbo` negative assertion on the line above stays as the single non-vision case (`grep -c 'is_vision_model("gpt-3.5-turbo")'` prints 1). `VISION_MODELS` is unchanged.

## Export goldens

`crates/paladin-battalion/tests/golden/export/` did not change: the shape tests still passed after the id change and no `make bless-golden` was needed.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Pinned cache-key literal moved with its fixture model**
- **Found during:** Task 1
- **Issue:** `engine::cache_key::tests::unset_effort_key_is_the_pinned_literal` hashes the fixture model id, so changing `pinned_paladin_data()` from the retired id to `gpt-4o-mini` changed the committed digest.
- **Fix:** Re-pinned the digest to the value the current code produces for the new fixture (`62e68d4d...c62f`) and added a doc paragraph recording why. The key construction itself is unchanged and the old literal held for the old id at HEAD, so the "unset effort appends nothing" invariant is intact.
- **Files modified:** `crates/paladin-battalion/src/engine/cache_key.rs`
- **Commit:** b5a50d3

**2. [Rule 1 - Bug] Frozen v0.9 OpenAPI golden failed on the regenerated example text**
- **Found during:** Task 3
- **Issue:** The planned `agent_registry.rs` field-doc change regenerates `AgentSpec.properties.model.description`; `tests/openapi_golden_v0_9.rs::ref_closure_schemas_match_the_frozen_baseline` compares it against the frozen `openapi-v0.9.0.json` (which must stay) and failed. That file is outside this plan's `files_modified`.
- **Fix:** Added a fifth narrowly-scoped, documented exception following the file's existing pattern: `strip_known_v0_67_model_example` removes exactly that one `description` from both closures, plus `phase_67_exception_is_narrowly_scoped` which fails if the exception widens. The frozen fixture is untouched.
- **Files modified:** `crates/paladin-web/tests/openapi_golden_v0_9.rs`
- **Commit:** cee9389

**3. [Distinct-id handling] Second distinct id in four files**
`settlement.rs`, `engine/mod.rs`, `treasury/contract_tests.rs` and `treasury/sqlite.rs` already used `gpt-4o-mini` as a second model next to the retired id. A blanket replace would have merged the two ids, so the existing `gpt-4o-mini` became `gpt-5.4-mini` first and the retired id became `gpt-4o-mini`. Local variables `gpt4`/`gpt4_row` were renamed `primary`/`primary_row`. Cadence key-equality fixtures in `cadence/contract_tests.rs` were rewritten to the equivalent `GPT-4O-MINI`, `gpt-4o-mini `, `contract-keys:gpt-4o` + `-mini` and `keys:gpt-4o-mini` variants so each stays a distinct key.

## Scope notes

- Left as-is on purpose (not in this plan's files or owned elsewhere): `gpt-4`/`gpt-4o` in `crates/paladin-battalion/tests/fixtures/graph_docs/*.json`, `conclave_execution_service.rs:608` and `engine/no_resend_tests.rs` (`gpt-4o` chat-wire control), `crates/paladin-storage/src/cadence/redis.rs` (Redis-gated, D-17), `crates/paladin-web/src/agent_registry.rs:351,357` (`gpt-4o` fixture, unseeded but test-only and outside the retired-id token), and `engine/graph.rs`/`graph_doc.rs` (plans 67-02 and 67-06). `garrison/token_counter.rs` is untouched (D-23).
- `--all-targets` was kept for `cargo clippy` (no benches in the five crates touched); no `config.yml` was needed.

## Verification

- `cargo test -p paladin-battalion`: pass (914 lib, doc tests pass)
- `cargo test -p paladin-storage`: pass (322)
- `cargo test -p paladin-llm --all-features --lib window::` (12) and `--lib openai::vision` (21): pass; `--doc`: 43 pass
- `cargo test -p paladin-memory`: pass (123; doc tests 10)
- `cargo test -p paladin-web`: pass (334 lib, 10 in `openapi_golden_v0_9`, `openapi_matches_committed_baseline` pass, doc tests pass)
- `cargo clippy -p paladin-llm -p paladin-memory -p paladin-web -p paladin-battalion -p paladin-storage --all-features --all-targets -- -D warnings`: pass
- `cargo fmt --all --check`: pass
- Retired-id greps: battalion src (excluding `graph.rs`/`graph_doc.rs`), storage src and the Task 3 files all print nothing; `git diff HEAD -- crates/paladin-memory/src/garrison/token_counter.rs` empty
- The `openapi.json` diff is the single description line (`gpt-4` to `gpt-4o-mini`)

## Known Stubs

None.

## Threat Flags

None.

## Self-Check: PASSED

Commits b5a50d3, 71a2b0d and cee9389 exist; every file in `key-files.modified` was changed by those commits (the golden export directory needed no change).
