---
phase: 67-model-registry-pricing-reasoning-budget
plan: 17
subsystem: docs-gates
tags: [model-registry, doc-gate, shell, python, rust-lexer, allowlist, MODEL-01, MODEL-03]
status: complete

requires:
  - phase: 67
    provides: "check-doc-models.sh registry-membership rule and harness (67-03); the Wave 1-3 sweeps (67-04..67-11, 67-14)"
provides:
  - "scripts/check-doc-models.sh also scans non-test Rust of src/, crates/*/src/ and crates/doc-examples/ (strings and comments only), with the same retired-id and membership rules"
  - "A test-code cut rule: tests.rs, *_tests.rs, *_test.rs, tests/ dirs, #![cfg(test)] files, files declared by #[cfg(..test..)] mod x;, and the braces of #[cfg(..test..)] mod x { }"
  - "18 reasoned allowlist entries for the deliberate non-test sites"
  - "The final MODEL-01 exception report (below)"
affects: []

key-files:
  created:
    - tests/scripts/fixtures/check-doc-models/rust_nontest/
    - tests/scripts/fixtures/check-doc-models/rust_lexing/
    - tests/scripts/fixtures/check-doc-models/rust_test_code/
  modified:
    - scripts/check-doc-models.sh
    - scripts/check-doc-models.allowlist
    - tests/scripts/check-doc-models_test.sh
    - Makefile
    - src/application/cli/tests/command_tests.rs
    - crates/paladin-core/src/platform/container/battalion/conclave.rs
    - crates/paladin-web/src/agent_registry.rs

key-decisions:
  - "The scanner lexes Rust itself (strings incl. raw and byte strings, char literals vs lifetimes, nested block comments) and blanks everything that is not a string or comment, so identifiers such as o1 or gpt_4 are never read; the scope is walked by the script, not by rg or git ignore rules"
  - "The cut is made only at a test-guarded mod; a #[cfg(test)] on a fn or use leaves the real code after it scanned; #[cfg(not(test))] is not a test predicate"
  - "Allowlist substring is matched against the raw source line, not the blanked scan text"
  - "Test code is not gated on membership (prohibition kept): unseeded ids left in test modules are D-22-permitted and listed below, not allowlisted"

requirements-completed: []
requirements-contributed: [MODEL-03, MODEL-01]

metrics:
  tasks: 2
  completed: 2026-12-14
---

# Phase 67 Plan 17: Extend the model-id gate to non-test Rust Summary

The model-id gate now reads the strings and comments of non-test Rust, leaves test code free to name a bad id on purpose, and the real tree passes with 18 reasoned exceptions.

## Tasks

| Task | Name | Commit |
| ---- | ---- | ------ |
| 1 (tracer) | A retired id planted in non-test Rust turns the gate red; the same id in test code does not | 74d2717 |
| 2 | The real tree passes with reasoned exceptions; MODEL-01 end state shown | 4f81a97 |

Tracer gate auto-approved by user instruction. The tracer was committed on its own with the real-tree harness case red (the 24 real hits, before any allowlist entry), which is the red-before-green proof on the real tree.

## Before / after OK line

- Before (67-03): `OK: 184 file(s) scanned, 0 deprecated model literal(s) (allowlisted: 9); 22 seeded OpenAI id(s) ...`
- After: `OK: 807 file(s) scanned, 0 deprecated model literal(s) (allowlisted: 33); 22 seeded OpenAI id(s) read from .../crates/paladin-llm/src/registry/seeded.rs`
- Real tree before the allowlist entries: `FAIL: 7 deprecated model literal(s) in 8 file(s); 17 unseeded OpenAI id(s)`.

## New allowlist entries (18, all non-test Rust)

| File | Site | Reason |
| ---- | ---- | ------ |
| paladin_execution_service.rs | `model.starts_with("o1-")` | functional provider routing prefix in `extract_provider_from_model`, not a model id |
| paladin-llm/src/pricing.rs | rustdoc `gpt-5.5-pro-20260423`, `gpt-5.5-pro-2026-4-23` | malformed dated suffixes shown on purpose |
| openai/vision.rs (4) | `VISION_MODELS` rows `gpt-4o`, `gpt-4-vision-preview`, `gpt-4-turbo`, `gpt-4-turbo-2024-04-09` | functional vision allowlist |
| openai/wire.rs (2) | rustdoc line on the `gpt-5-pro` 404; `RESPONSES_ONLY_MODELS` array | deliberately unseeded `gpt-5-pro` (owner decision 2026-12-10); functional Responses routing |
| registry/seeded.rs (3) | three doc lines (`gpt-5-pro`, `gpt-6-luna ... gpt-5.6-*`) | the seeded table's own documentation of ids with no row |
| config/garrison.rs (2) | tokenizer doc line and `tokenizer: "gpt-4".to_string()` | tiktoken encoding name (D-23) |
| garrison/token_counter.rs (4) | doc list, `TiktokenCounter::new("gpt-4")`, `counter.count(.., "gpt-4")`, `model_name` doc | tiktoken encoding names (D-23) |
| paladin-ports allowance_admission_port.rs | `admit_for_models` doc test `["gpt-4o-mini", "gpt-3.5-turbo"]` | `gpt-3.5-turbo` is the chosen unpriced id (D-22); not in the plan's list, reported by the real-tree run, same class as the D-22 cases the brief names |

## MODEL-01 exception report

Rust (`git ls-files '*.rs'` limited to `src/`, `tests/`, `crates/*/src/`, `crates/doc-examples/`, retired id `gpt-4`): only
- `tests/unit/settings_config_test.rs:108` (tokenizer name, D-23)
- `crates/paladin-memory/src/config/garrison.rs` lines 20, 37, 108 and `crates/paladin-memory/src/garrison/token_counter.rs` (tiktoken names, D-23; docs plus unit tests)
- `tests/scripts/fixtures/check-doc-models/` (the gate's own fixtures)

Non-Rust under `tests/`: only the two frozen blobs `tests/fixtures/config/v0.9.0-config.{test,example}.yml` (byte-identical to the v0.9.0 tag), the harness `tests/scripts/check-doc-models_test.sh`, and `tests/scripts/fixtures/check-doc-models/` files.

Outside the plan's scan scope but carrying `gpt-4`: `crates/paladin-web/tests/openapi_golden_v0_9.rs:1` (golden file for the frozen v0.9 OpenAPI document; left alone).

Unseeded (non-`gpt-4`) OpenAI-shaped ids remaining in test code, which the gate deliberately does not read (prohibition, D-17, D-22): about 270 lines in 42 files. By id: `gpt-4o` 74 (`openai/adapter.rs` 27, `infrastructure/cadence.rs` 10, `responses/mod.rs` 8, `paladin-storage/cadence/redis.rs` 6, and a few others: wire-format and cadence-key tests that need a stable non-seeded id), `gpt-3.5-turbo` 70 (D-22 unpriced id: `window.rs` 16, integration tests under `tests/integration/` 22, `submission.rs`, `assistant/tests.rs`, `treasurer`, `vision.rs`, `pricing.rs`), `gpt-4-turbo` 9 and `gpt-4-32k` 3 (prefix and unpriced-id tests, `paladin_builder_test.rs`, `herald_consolidation_test.rs`, `pricing.rs`), `gpt-5-pro` 11 (deliberately unseeded, owner decision), pricing.rs dated-suffix probes (about 20), `gpt-9`/`gpt-99`/`gpt-5.5.1` (invented ids for negative tests), `o1`/`o1-preview`/`o3-pro`, `gpt-4.1-2025-04-14` (dated-snapshot test). Three pure fixtures were swept in this plan (below); the rest assert behaviour tied to the id (cadence keys, wire bodies, prefix routing, unpriced refusal) and were left.

## Deviations from Plan

**1. [Rule 3 - Blocking] Three leftover test fixtures swept.** `src/application/cli/tests/command_tests.rs:48` carried `model: "gpt-4"` in an inline YAML sample, missed by every sweep, and the plan's own verify (no file outside the four documented locations) would have failed on it. Changed to `gpt-4o-mini` (commit 4f81a97). Same commit, from the brief's leftover list: `conclave.rs:476` and `agent_registry.rs:351,357` (`gpt-4o` fixtures, now `gpt-4o-mini`). `cargo test -p paladin-ai-core --lib conclave` (15), `cargo test -p paladin-web --lib agent_registry` (7) and `cargo test -p paladin-ai --lib --features cli test_sample_config_structure` (1) pass.

**2. [Process] Two commits, not one.** The plan prescribed one combined commit; the tracer gate requires the tracer committed alone, so Task 1 is 74d2717 and Task 2 is 4f81a97.

**3. [Added case] A third fixture `rust_lexing`** (raw string, nested block comment, `#[cfg(not(test))]` module, char literal `'"'`, lifetime, identifier) was added beyond the two the plan named, to pin the lexer; it is a harness case.

The plan's `allowance_admission_port.rs` site was not in its list of deliberate sites; it is a D-22 doc test written by 67-02, so it was allowlisted with that reason rather than treated as a checkpoint.

## Verification (real results)

- `bash tests/scripts/check-doc-models_test.sh`: 16 assertions passed (`PASS (fire)` for `rust_nontest` twice and `rust_lexing`, `PASS (silent)` for `rust_test_code`)
- `make check-doc-models`: OK line above
- `make check-gates`: exit 0
- `make test-shell-guards`: exit 0 (88 assertions in the last harness)
- `shellcheck scripts/check-doc-models.sh tests/scripts/check-doc-models_test.sh`: clean
- Mutation checks (scratch copies of `rust_test_code`): removing the `#[cfg(test)]` on `mod helpers;`, narrowing the `cfg(all(test, ..))`, renaming `foo_tests.rs` and `tests/` each turned the gate red, so every skip is exercised.
- MODEL-01 scans from the plan's verify: Rust scan outside the four locations lists 0 files; non-Rust `tests/` scan lists only the two frozen blobs, the harness and the gate fixtures.
- `cargo fmt --check` clean. Not run: whole-workspace `cargo test`/`clippy` (only three fixture string edits in Rust; scoped tests above).

## Requirements

MODEL-03 and MODEL-01 are shared with other plans; contribution recorded here, not ticked (MODEL-01 was already ticked in REQUIREMENTS.md before this plan).

## Known Stubs

None.

## Threat Flags

None. T-67-36 mitigated: the cut is made only at a test-guarded `mod`, with the `rust_nontest` fixture holding a non-module `#[cfg(test)]` fn before real code. T-67-37 mitigated: entries are line-substring with reasons, stale entries fail.

## Self-Check: PASSED

Commits 74d2717 and 4f81a97 exist; fixtures, scripts and allowlist exist; the verification commands above were run.
