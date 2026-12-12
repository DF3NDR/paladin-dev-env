---
phase: 66-openai-responses-wire
plan: 22
subsystem: llm-vision
tags: [vision, post-send-failure, semver, owner-decision, d-23, wr-06, gap-closure]
status: in-progress

key-decisions:
  - "D-23 (owner, 2026-12-12): variant-non-exhaustive — VisionError::PostSendFailure(String) plus #[non_exhaustive] on VisionError"
---

# Phase 66 Plan 22: Vision surface keeps the do-not-re-send signal Summary

## Owner decision (Task 2), recorded before Task 3 changes any file

- **Option chosen:** `variant-non-exhaustive`
- **Date:** 2026-12-12
- **Owner's reply, verbatim:** `variant-non-exhaustive`
- **Meaning:** implements locked decision D-23 as written (no amendment). `VisionError` gains `PostSendFailure(String)` and is marked `#[non_exhaustive]`, so later variants are additive (PaladinError X-10.2 precedent).
- **Context (not part of the quote):** before choosing, the owner noted that no one uses vision today (the only downstream build, the Web3 Security Paladin, uses no image analysis) and asked for a recommendation; the orchestrator recommended this option because the break costs nothing downstream now.

## Task 1 observation (today's mapping, commit 22a5342)

`analyze_image` on `gpt-5.5-pro` against a 503 `/responses` mock with `max_retries: 3` sends exactly one request and returns `VisionError::ProviderError(String)` whose text says the call "was not re-sent". `execute_with_vision` maps it through `_ => ExecutionError(e.to_string())` to `PaladinError::ExecutionError` with `Transience::Unknown` (WR-06). Tests: `a_responses_vision_post_send_failure_maps_to_one_request` and `no_resend_tests::vision::execute_with_vision_maps_a_vision_post_send_failure`.

<!-- gsd:write-continue -->
