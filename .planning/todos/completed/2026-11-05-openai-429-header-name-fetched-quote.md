---
completed: 2026-12-24
created: 2026-11-05T00:00:00Z
title: "OpenAI 429 header-name evidence rests on operator attestation (2026-10-09), not a fetched quote"
area: llm-cadence
severity: minor
files:
  - crates/paladin-llm/src/cadence.rs
owner: repo maintainer
recheck_by: 2026-11-09
dispositioned_by: Phase 58 plan 58-06 (R-88)
resolves_phase: 70
---

## Problem

OpenAI 429 header-name evidence rests on operator attestation (2026-10-09), not a fetched quote.

Carried into the v0.11.1 pre-tag audit register as R-88; it is not fixed in v0.11.1 (the milestone is a no-new-features patch).

## What is already true

Re-proof recorded by plan 58-05 on head 9eba21d9b: read the v0.11.0 audit on 9eba21d9b: still an attestation; no v0.11.1 requirement fetches the header quote

## What to do

fetch the quote against the live API once and record it in the Cadence evidence.

Re-check by 2026-11-09 (the maintainer's `DATE`, plan 58-05, `58-CI-EVIDENCE.md` `## Maintainer decisions (58-05)`); owner repo maintainer.

## Source

- Finding: v0.11.0 audit tech_debt Phase 43
- Register row: R-88 in `.planning/phases/58-crate-release/58-AUDIT-DISPOSITIONS.md`
- Also register row V-13 (same item)

## Resolution

Resolved by Phase 70 plan 70-03 (DOCS-15, D-16) on 2026-12-24. The owner chose a quote from OpenAI's
documentation over a call to the live API: the rate-limits guide was fetched (HTTP 200) and its header
rows and retry sentences are recorded verbatim, with URL and fetch time, in
`.planning/phases/70-ci-evidence-documentation-currency/70-CI-EVIDENCE.md`. The rustdoc in
`crates/paladin-llm/src/rate_limit_headers.rs` (the header module; `cadence.rs` named above carries no
OpenAI attestation) now cites it in place of the 2026-10-09 operator attestation. Where the parser departs
from the guide is filed as `2026-12-24-openai-retry-header-precedence-and-should-retry.md` (D-24).
