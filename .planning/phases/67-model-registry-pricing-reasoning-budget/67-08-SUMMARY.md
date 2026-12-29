---
phase: 67-model-registry-pricing-reasoning-budget
plan: 08
subsystem: model-id-sweep
tags: [rustdoc, doc-tests, gpt-4o-mini, paladin-core, paladin-ports, paladin-herald, paladin-eval]

requires:
  - phase: 67-04
    provides: "defaults moved to gpt-4o-mini"
provides:
  - "paladin-core, paladin-ports, paladin-herald and paladin-eval rustdoc examples and tests name only served OpenAI ids"
affects: [67-09, 67-10, 67-11, 67-17]

tech-stack:
  added: []
  patterns:
    - "A second distinct id in one snippet is gpt-5.4-mini; an unpriced id on purpose would be gpt-3.5-turbo (D-22)"

key-files:
  created: []
  modified:
    - crates/paladin-core/src/platform/container/allowance.rs
    - crates/paladin-core/src/platform/container/cost.rs
    - crates/paladin-core/src/platform/container/herald.rs
    - crates/paladin-core/src/platform/container/treasury_ledger.rs
    - crates/paladin-core/src/platform/container/citadel.rs
    - crates/paladin-core/src/platform/container/battalion/campaign.rs
    - crates/paladin-core/src/platform/container/battalion/chain_of_command.rs
    - crates/paladin-core/src/platform/container/battalion/formation.rs
    - crates/paladin-core/src/platform/container/battalion/grove.rs
    - crates/paladin-core/src/platform/container/battalion/phalanx.rs
    - crates/paladin-ports/src/output/llm_port.rs
    - crates/paladin-ports/src/output/cadence_port.rs
    - crates/paladin-ports/src/output/citadel_port.rs
    - crates/paladin-ports/src/output/paladin_port.rs
    - crates/paladin-ports/src/output/treasury_ledger_port.rs
    - crates/paladin-ports/src/output/vision_llm_port.rs
    - crates/paladin-ports/src/output/vision_port.rs
    - crates/paladin-herald/src/json_herald.rs
    - crates/paladin-herald/src/markdown_herald.rs
    - crates/paladin-eval/src/runner.rs

key-decisions:
  - "Real-model tokens became gpt-4o-mini (D-15); vision examples stay on gpt-4o-mini, which is in VISION_MODELS"
  - "CadenceKey doc test needed two distinct keys, so its inequality assertion uses gpt-5.4-mini"
  - "The model list example in llm_port.rs get_available_models doc is [gpt-4o-mini, gpt-5.4-mini]"

requirements-completed: []
requirements-contributed: [MODEL-01, MODEL-03]

duration: ~15 min
completed: 2026-12-14
status: complete
---

# Phase 67 Plan 08: Sweep retired model ids from core, ports, herald and eval Summary

**Rustdoc examples and test fixtures in four crates now name only served OpenAI ids (gpt-4o-mini, with gpt-5.4-mini as the second distinct id), with no test added, deleted or renamed.**

MODEL-01 and MODEL-03 are shared with other plans (67-07, 67-09..67-11, gate 67-17), so they are not ticked in REQUIREMENTS.md from this plan.

## Tasks and commits

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | Domain rustdoc and tests in paladin-core | c7f26bb |
| 2 | Ports, herald and eval crates | c9209e3 |

Tracer gate auto-approved by user instruction; the tracer slice was committed on its own and Task 2 continued straight on.

Each task has its own `test(67-08)` commit rather than the plan's single combined subject (atomic per-task commits were required).

## Test-count guard (`cargo test -p <crate> -- --list | grep -c ': test$'`)

| Crate | Before | After |
|-------|--------|-------|
| paladin-ai-core | 964 | 964 |
| paladin-ports | 648 | 648 |
| paladin-herald | 60 | 60 |
| paladin-eval | 77 | 77 |

## D-22 tests (deliberately unseeded or unpriced id)

None. No test in these four crates needed an unpriced id, so no `gpt-3.5-turbo` was introduced. Cost and ledger fixtures (`cost.rs` `with_row("gpt-4o-mini", ...)` and its lookups, `treasury_ledger.rs` model label and per-model map key) changed key and lookup together.

## Notes on specific edits

- `allowance.rs`: `HaltReason::ModelUnpriced { model: "gpt-4o-mini" }` in examples and tests, as the plan prescribes; the string is only a payload value in these examples, and the wire-JSON and herald-line assertions were updated with it.
- `cadence_port.rs`: doc example at line 81 asserted `key != CadenceKey::new("openai", "gpt-4o-mini")` against a `gpt-4o` key; with both on gpt-4o-mini the assert would fail, so the second key is `gpt-5.4-mini`.
- `llm_port.rs`: 31 lines swept; `gpt-4-vision` examples became `gpt-4o-mini`; the `get_available_models` example list became `["gpt-4o-mini", "gpt-5.4-mini"]` (previously `gpt-4` and `gpt-3.5-turbo`).
- `allowance_admission_port.rs` left alone (plan 67-02 owns it; it still names `gpt-3.5-turbo` deliberately).

## Left unchanged, for the orchestrator

- `crates/paladin-core/src/platform/container/battalion/conclave.rs:476` has a test fixture `model: "gpt-4o"` (unseeded id). It is not in this plan's `files_modified` and the plan's measured counts did not include it; it is a test fixture, not rustdoc. Flagging it for 67-17's gate or a sibling sweep to decide.

## Deviations from Plan

None - plan executed as written, apart from the per-task commit subjects noted above.

## Verification results

- `cargo test -p paladin-ai-core`: 756 + 15 unit/integration passed, 155 doc tests passed (38 ignored), 0 failed.
- `cargo test -p paladin-ports`: 315 unit passed; 239 doc tests passed (94 ignored), 0 failed. A first doc-test run failed on the `CadenceKey` example (see above) and passed after the fix.
- `cargo test -p paladin-herald`: 60 passed.
- `cargo test -p paladin-eval`: 58 + 12 + 1 + 4 passed (2 ignored), 0 failed.
- `rg -c -P 'gpt-4(?![A-Za-z0-9._-])'` over the four crates' `src`: no matches.
- `rg -c -P '"gpt-4o"|gpt-4-vision|gpt-3\.5-turbo'` over `cadence_port.rs`, `vision_llm_port.rs`, `vision_port.rs`: no matches.
- `cargo clippy -p paladin-ai-core -p paladin-ports -p paladin-herald -p paladin-eval --all-targets -- -D warnings`: clean.
- `cargo fmt --all --check`: clean.
- Not run: `make api-surface` (rustdoc and test text only; no public item changed).

## Known Stubs

None.

## Threat Flags

None. T-67-21 mitigated: expected values changed only together with their own fixtures, and test counts are unchanged.

## Self-Check: PASSED

Commits c7f26bb and c9209e3 are in `git log`; all listed files exist.
