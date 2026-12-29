---
phase: 66-openai-responses-wire
plan: 22
subsystem: llm-vision
tags: [vision, post-send-failure, semver, owner-decision, d-23, wr-06, resp-05, resp-07, gap-closure]
status: complete

requires:
  - phase: 66-openai-responses-wire
    provides: "plan 66-03 (LlmError::PostSendFailure), plan 66-20 (cut-in-flight reader on execute_with_vision), plan 66-21"
provides:
  - "VisionError::PostSendFailure(String): the typed do-not-re-send signal on the VisionPort surface"
  - "execute_with_vision maps it to PaladinError::LlmFailure with Transience::Permanent"
  - "VisionError is #[non_exhaustive]; the break is registered (lint allows, allowlist, MIGRATION 12.2, CHANGELOGs)"
affects: [phase 66 re-verification (WR-06 closure), downstream matches on VisionError]

key-files:
  created: []
  modified:
    - crates/paladin-core/src/platform/container/vision.rs
    - crates/paladin-core/Cargo.toml
    - crates/paladin-core/CHANGELOG.md
    - crates/paladin-llm/src/openai/vision.rs
    - crates/paladin-llm/CHANGELOG.md
    - crates/paladin-ports/src/output/vision_port.rs
    - src/application/services/paladin/paladin_execution_service.rs
    - .cargo/semver-checks-allowlist.toml
    - MIGRATION.md
    - CHANGELOG.md

key-decisions:
  - "D-23 (owner, 2026-12-12): variant-non-exhaustive — VisionError::PostSendFailure(String) plus #[non_exhaustive] on VisionError; implements D-23 as locked, no amendment"

requirements-completed: []

completed: 2026-12-12
---

# Phase 66 Plan 22: Vision surface keeps the do-not-re-send signal Summary

**A possibly-billed vision call on the Responses wire now reaches `VisionPort` callers as the typed `VisionError::PostSendFailure` and `execute_with_vision` turns it into a `Permanent` `PaladinError::LlmFailure`, so no retry layer can re-send it; `VisionError` is `#[non_exhaustive]` and the break is registered.**

## Owner decision (Task 2), recorded before Task 3 changed any file

- **Option chosen:** `variant-non-exhaustive`
- **Date:** 2026-12-12
- **Owner's reply, verbatim:** `variant-non-exhaustive`
- **Meaning:** implements locked decision D-23 as written (no amendment). `VisionError` gains `PostSendFailure(String)` and is marked `#[non_exhaustive]`, so later variants are additive (PaladinError X-10.2 precedent).
- **Context (not part of the quote):** before choosing, the owner noted that no one uses vision today (the only downstream build, the Web3 Security Paladin, uses no image analysis) and asked for a recommendation; the orchestrator recommended this option because the break costs nothing downstream now. This record was committed in 5a5051b, before the Task 3 commit.

## Before and after mapping

| Step | Before (Task 1, 22a5342) | After (Task 3, 47fd5c3) |
|---|---|---|
| `analyze_image` on `gpt-5.5-pro` vs a 503 `/responses` mock, `max_retries: 3` | exactly one request; `VisionError::ProviderError` ("was not re-sent" text) | exactly one request; `VisionError::PostSendFailure` (same text) |
| `execute_with_vision` | catch-all arm: `PaladinError::ExecutionError`, `Transience::Unknown` | `PaladinError::LlmFailure { transience: Permanent, status: None, provider: Some("openai"), message }`, `Transience::Permanent` |
| 429 / refused connection | `RateLimitExceeded` / `NetworkError` | unchanged (pinned by a new test) |

## Accomplishments

- Task 1 (tracer, 22a5342): pinned today's mapping with `a_responses_vision_post_send_failure_maps_to_one_request` and `no_resend_tests::vision::execute_with_vision_maps_a_vision_post_send_failure`.
- Task 2 (decision): owner chose `variant-non-exhaustive`; recorded first (5a5051b).
- Task 3 (47fd5c3, TDD: the two Task 1 tests were flipped first and failed to compile, then went green):
  - `VisionError::PostSendFailure(String)` with rustdoc and a doc test; `#[non_exhaustive]` on `VisionError`. No in-tree match needed a new wildcard arm: every existing match (`paladin-llm` Anthropic vision, `paladin-ai` `execute_with_vision`, `examples/vision_analysis.rs`) already had one.
  - `OpenAIAdapter::vision_error_from` maps `LlmError::PostSendFailure { .. }` to it, keeping the bill suffix.
  - `execute_with_vision` maps it to `PaladinError::LlmFailure` / `Permanent`, provider taken from the registered adapter's provider name.
  - New tests `a_billed_post_send_failure_keeps_its_bill_in_the_typed_vision_error` and `rate_limit_and_network_errors_keep_their_vision_classes`.
  - `VisionPort::analyze_image` rustdoc lists `VisionError::PostSendFailure` under Errors.
  - Registers: `enum_variant_added` and `enum_marked_non_exhaustive` allowed in `crates/paladin-core/Cargo.toml` and mirrored by two `paladin-ai-core | VisionError` entries in `.cargo/semver-checks-allowlist.toml` (`RESP-05`); one MIGRATION 12.2 row (`Y`, `RESP-05, RESP-07`); `[Unreleased]` entries in `CHANGELOG.md`, `crates/paladin-core/CHANGELOG.md`, `crates/paladin-llm/CHANGELOG.md`.

## Verification results

- `cargo test -p paladin-llm --all-features --lib openai::vision`: 21 passed.
- `cargo test -p paladin-ai --lib --features vision execute_with_vision`: 3 passed.
- `cargo test -p paladin-ai-core --lib vision`: 12 passed; the `VisionError::PostSendFailure` doc test passes.
- `make api-surface`: "API surface unchanged" (4331 items). The facade snapshot lists `VisionError` as one re-export line, so `.project/current-exports.txt` needed no refresh (same outcome as 66-03 for `LlmError`).
- `./scripts/check-semver.sh --package paladin-ai-core`: 213 checks, 213 pass, 41 skip, 0 failures.
- `./scripts/check-migration-allowlist.sh`: allowlist set-equal to the 12.2 register; every crate-wide allow mirrored.
- `make check-changelogs`: 11 crates, all with a CHANGELOG.md.
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`: clean. `cargo fmt --all --check`: clean.
- Acceptance greps: `grep -c PostSendFailure crates/paladin-core/src/platform/container/vision.rs` is 3; the MIGRATION and allowlist counts rose (one `VisionError` row; two new allowlist entries, one of them `enum_variant_added`).

## Deviations from Plan

None - plan executed as written. The plan's own note that `.project/current-exports.txt` is refreshed only if `make api-surface` reports a change applied: it did not, so that file is untouched.

## Known Stubs

None.

## Threat Flags

None. T-66-78 (denial of wallet) is mitigated by the typed variant and `Permanent` mapping; T-66-79 by the owner checkpoint and the registered break; T-66-80: the text carries only token counts and the model id already in the source error.

## Self-Check: PASSED

- Commits 22a5342, 5a5051b, 47fd5c3 are in `git log`.
- All ten Task 3 files are modified in 47fd5c3; no file deleted.
