# Phase 68: Local Embeddings (PR #68) - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-14
**Phase:** 68-local-embeddings-pr-68
**Areas discussed:** Typed setup errors, Telemetry guard, Truncation + token_count, Sanctum claim + platform scope

---

## Typed setup errors

| Option | Description | Selected |
|--------|-------------|----------|
| Constructor-typed | try_new returns LocalEmbeddingError; port unchanged | ✓ |
| New EmbeddingError variants | Breaking change to paladin-ports | |
| Keep ProviderError flatten | Distinct only in message text | |

**User's choice:** Constructor-typed. Permanence via an `is_permanent()` method (over relying on ProviderError docs, or leaving it to the planner).

## Telemetry guard

| Option | Description | Selected |
|--------|-------------|----------|
| Platform-conditional | Refuse where documented (Windows), skip on Linux | ✓ |
| Keep as is, cite source | Always require the env var | |
| Remove the env guard | Rely on with_telemetry(false) | |

**User's choice:** Platform-conditional. Researcher verifies the ORT source (over deciding now on the roadmap claim).

## Truncation + token_count

| Option | Description | Selected |
|--------|-------------|----------|
| Add truncated field (breaking) | Typed field on Embedding | ✓ |
| Inherent method on adapter | Port untouched (recommended by Claude) | |
| Log warning only | No typed signal | |

**User's choice:** Add the `truncated` field despite the break (chose over Claude's recommendation). Shape: `bool` + `#[non_exhaustive]`. `token_count` is the real uncapped count.

## Sanctum claim

**User's choice:** Correct the docs if the claim is unbacked; no enforcement code.

## Platform scope

**User's choice:** Docs plus a typed runtime error naming the Linux scope; no cfg-gate.

## Evidence

**User's choice:** Exclude the real-ONNX path from the coverage denominator, record `68-HUMAN-EVIDENCE.md`, close `human_needed`.

## Claude's Discretion

Constructor and classifier naming; setup recipe and pin-comment wording.

## Deferred Ideas

EMBED-11, EMBED-12, EMBED-13; Sanctum snapshot enforcement.
