---
phase: 65-z-ai-full-provider
plan: 02
subsystem: llm-finish-reasons
tags: [paladin-llm, z-ai, glm, finish-reason, compat-engine, content-filter]

requires:
  - phase: 65-z-ai-full-provider
    provides: "z.ai text adapter on the shared compat engine (plan 65-01 block and factory work)"
provides:
  - "Explicit finish-reason arms in `CompatEngine::map_finish_reason` for `sensitive`, `model_context_window_exceeded` and `network_error`"
  - "Scripted-body tests for each z.ai finish value on the buffered and stream paths"
  - "A `response_guards` pin that a named-error finish with empty text gives no `max_tokens` advice"
affects: [65-05, 65-08, MIGRATION 12.1 behavioural row]

tech-stack:
  added: []
  patterns:
    - "Vendor finish strings are mapped inside the engine, before `classify_completion`, as closed exact-match arms"
    - "A context-window failure is a named `Error` finish on an `Ok` response so partial text and billed usage still settle"

key-files:
  created: []
  modified:
    - crates/paladin-llm/src/compat/engine.rs
    - crates/paladin-llm/src/zai/adapter.rs
    - crates/paladin-llm/src/response_guards.rs

key-decisions:
  - "Option A, in the shared engine: no new `FinishReason` or `LlmError` variant and no new `CompatEngineConfig` field, so no second registered public-API break"
  - "`model_context_window_exceeded` is `FinishReason::Error(..)`, never `Length` (wrong max_tokens advice) and never `Err(TokenLimitExceeded)` (would drop billed usage)"
  - "Arms match exact, case-sensitive wire strings; every other spelling stays on the unknown-string arm"
  - "`tool_calls` stays on the unknown arm: the z.ai adapter reports no tool calling"

patterns-established:
  - "Characterisation pins for behaviour that already held (exact-match, billed empty completion) land with the arm tests so a later refactor cannot silently change them"

requirements-completed: [ZAI-03]

duration: 25min
completed: 2026-12-09
status: complete
---

# Phase 65 Plan 02: z.ai Finish Reasons Summary

**z.ai's documented `sensitive` finish is now an `Ok` content-filter result and `model_context_window_exceeded` / `network_error` are named `Error` finishes (never `Length`), through three explicit arms in the shared engine's finish-reason map, with no public-API change.**

## Performance

- **Duration:** about 25 min in this continuation (Task 1 ran in the prior executor session)
- **Completed:** 2026-12-09
- **Tasks:** 2 of 2 (Task 1 tracer approved at the human-verify gate; Task 2 TDD)
- **Files modified:** 3

## Accomplishments

- `Some("content_filter") | Some("sensitive") => ContentFilter`: a scripted z.ai `sensitive` body with empty `content` returns `Ok` (the `classify_completion` content-filter exemption), usage intact.
- `model_context_window_exceeded` and `network_error` map to `FinishReason::Error(<same text>)`. With partial text the call is `Ok` and the text and usage stay on the response; with empty text it is `Err(EmptyCompletion)` whose detail has no `max_tokens` advice and whose `billed_usage()` carries the body's usage.
- The stream path (terminal chunk) reads the same arms, including a `sensitive` finish with only empty deltas.
- `response_guards` pins that an empty named-error finish never advises a larger `max_tokens`. Test-only: no production code in that file changed.

## Task Commits

1. **Task 1 (tracer): `sensitive` is an Ok content-filter result** - `e6e4b10` (feat)
2. **Task 2: context-window and network finishes, stream path, exact-match rule, no-Length-advice pin** - `f21a06a` (feat)

## RED evidence

Task 1, before the arm existed, `zai::adapter::tests::zai_sensitive_finish_with_empty_text_is_an_ok_content_filter_result`:

```
a sensitive finish is an Ok content-filter result: EmptyCompletion { detail: "finish_reason=error with empty content (0 raw chars) — the model returned no text", billed: Some(BilledUsage { model: "glm-5.3", usage: TokenUsage { prompt_tokens: 5, completion_tokens: 0, total_tokens: 5, ... } }) }
```

(the `sensitive` string fell into the unknown-string arm, so empty text became `EmptyCompletion`).

Task 2, before the two new arms, `cargo test -p paladin-llm --features zai --lib -- zai::adapter compat::engine response_guards`: 166 passed, 4 failed. Each failure was the unknown-string arm text where the named text was expected:

```
compat::engine::tests::map_finish_reason_maps_context_window_exhaustion_to_a_named_error_not_length
  left: "Unknown finish reason: model_context_window_exceeded"  right: "model_context_window_exceeded"
compat::engine::tests::map_finish_reason_maps_network_error_to_a_named_error
  left: "Unknown finish reason: network_error"  right: "network_error"
zai::adapter::tests::generate_stream_maps_a_terminal_context_window_finish_to_a_named_error
  left: "Unknown finish reason: model_context_window_exceeded"  right: "model_context_window_exceeded"
zai::adapter::tests::zai_context_window_exceeded_with_text_keeps_the_text_and_a_named_error_finish
  left: "Unknown finish reason: model_context_window_exceeded"  right: "model_context_window_exceeded"
```

The other four Task 2 tests (exact-match spellings, empty-text billed `EmptyCompletion` without `max_tokens`, the `response_guards` pin, and the stream `sensitive` finish) passed at RED. They are characterisation pins: the unknown-string arm and the existing `classify_completion` already behaved correctly for them, and the `sensitive` stream case rides on Task 1's arm. They are kept so the behaviour cannot regress silently. After the arms: 170 passed, 0 failed.

## Shared-arm blast radius

The arms live in the shared `CompatEngine`, so the five other compat presets (Kimi, Qwen, Grok, Ollama, openai-compatible) share them. A preset that never emits these strings is unaffected; an `openai-compatible` gateway fronting GLM benefits.

`cargo test -p paladin-llm --all-features --lib -- compat:: kimi:: qwen:: grok:: ollama:: openai_compatible::`

```
test result: ok. 449 passed; 0 failed; 0 ignored; 0 measured; 1175 filtered out; finished in 32.00s
```

## Verification

- `cargo test -p paladin-llm --features zai --lib -- zai::adapter compat::engine response_guards`: 170 passed, 0 failed.
- `cargo clippy -p paladin-llm --all-features --all-targets -- -D warnings`: clean. `cargo fmt --all --check`: clean.
- `git diff aa8e21c HEAD -- crates/paladin-ports/`: empty (no public type touched). New `pub` lines added to `compat/engine.rs` since `aa8e21c`: 0.
- `git diff -U0 e6e4b10 -- crates/paladin-llm/src/response_guards.rs`: one hunk at line 250, after `mod tests` (line 183). Test-only.
- No `unwrap`/`expect` added to library code; the new `expect`/`unwrap_or_else` calls are in test modules only.
- Scripted bodies are shapes from docs.z.ai (accessed 2026-12-09), not captured evidence; their message strings are illustrative.

## Deviations from Plan

### Auto-fixed Issues

None for Rules 1-3.

### Acceptance-criterion wording

**1. Single-line grep for the `model_context_window_exceeded` arm**
- **Found during:** Task 2 verification
- **Issue:** the criterion greps for `Some("model_context_window_exceeded") => FinishReason::Error("model_context_window_exceeded".to_string())` on one line. At the arm's indentation that line exceeds rustfmt's width, so `cargo fmt` (a required gate) wraps the arm onto three lines and the literal one-line grep prints 0.
- **Resolution:** kept the rustfmt form, whose content is identical (`Some("model_context_window_exceeded") => {` then `FinishReason::Error("model_context_window_exceeded".to_string())` then `}`). Verified with a multi-line view of `engine.rs` lines 1082-1084. The `network_error` arm fits on one line and its grep prints 1. The no-`Length` grep prints 0.
- **Files modified:** none beyond the plan's
- **Commit:** f21a06a

## Authentication Gates

None.

## Known Stubs

None.

## Threat Flags

None. No new endpoint, auth path, file access or trust-boundary schema change; threats T-65-06 (billed usage kept on `EmptyCompletion`), T-65-07 (closed exact-match arms) are mitigated and tested as planned; T-65-08 is accepted as planned.

## Credential review

No key-handling code touched; the diff is a finish-string map plus tests. No log line added. Redirect policy and redaction paths are unchanged.

## Next Phase Readiness

- Plan 65-05 edits `zai/adapter.rs` after this plan (wave 2); this plan stayed inside its `mod tests` block.
- Plan 65-08 owns the MIGRATION 12.1 behavioural row and the CHANGELOG `### Changed` entry for the `sensitive` / context-window mapping.

## Self-Check: PASSED

- FOUND: crates/paladin-llm/src/compat/engine.rs, crates/paladin-llm/src/zai/adapter.rs, crates/paladin-llm/src/response_guards.rs
- FOUND commits: e6e4b10, f21a06a
