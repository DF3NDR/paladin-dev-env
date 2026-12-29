---
created: 2026-12-24T19:40:00Z
title: "Retry-header handling departs from OpenAI's guide: precedence, x-should-retry, reset fallback"
area: llm-cadence
severity: minor
files:
  - crates/paladin-llm/src/rate_limit_headers.rs
  - crates/paladin-ports/src/output/rate_limit_hints.rs
owner: unassigned
dispositioned_by: phase 70 plan 70-03 (D-24)
---

## Problem

OpenAI's rate-limits guide, fetched 2026-12-24 for DOCS-15, gives retry advice that Paladin does not
follow:

1. The guide prefers `retry-after-ms` over `Retry-After`. `hints_from_headers` reads `Retry-After` first
   and uses `retry-after-ms` only when `Retry-After` is absent or unusable.
2. The guide says to stop on `x-should-retry: false`, even when the response includes a delay. Nothing in
   the workspace reads that header.
3. The guide says not to schedule a retry from `x-ratelimit-reset-*`. With no explicit delay,
   `RateLimitHints::effective_retry_after` returns a reset value: the largest reset of an exhausted
   dimension, or the smallest reset when no dimension reports a remaining count.

Phase 70 documented the differences and changed no behaviour (D-24). The third one was deliberate when
Cadence was built (Phase 43): the reset value is tagged `RetryDelaySource::ResetHeader` so the decorator
can bound it.

## Evidence

- Quotations, URL and fetch time: `.planning/phases/70-ci-evidence-documentation-currency/70-CI-EVIDENCE.md`,
  section "OpenAI 429 response headers (DOCS-15)".
- `crates/paladin-llm/src/rate_limit_headers.rs:505-512` — the order of the two explicit headers.
- `crates/paladin-ports/src/output/rate_limit_hints.rs:248-269` — the reset fallback.
- Tests that pin today's order: `retry_after_ms_is_read_when_retry_after_is_absent_and_tagged_retry_after_ms`
  (asserts `Retry-After` wins when both are usable) in `rate_limit_headers.rs`, and
  `hints_explicit_retry_after_wins_over_resets` in `rate_limit_hints.rs`.

## What to do

Decide per point whether Paladin follows the guide. A change to the precedence in `hints_from_headers`
is not OpenAI-only: the two explicit headers are read before the family match, so it changes the delay
Cadence acts on for every adapter that calls the function (OpenAI, the OpenAI-compatible engine,
DeepSeek, Gemini and Anthropic). Honouring `x-should-retry: false` needs a way to carry "do not retry" on
`RateLimitHints` and for the retry and Cadence layers to act on it.

While there: the guide's table also lists `x-ratelimit-{limit,remaining,reset}-project-tokens`, which the
parser does not read.
