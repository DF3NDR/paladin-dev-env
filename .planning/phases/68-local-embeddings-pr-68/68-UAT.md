---
status: testing
phase: 68-local-embeddings-pr-68
source: [68-VERIFICATION.md]
started: 2026-12-15T02:38:36Z
updated: 2026-12-15T16:34:59Z
---

## Current Test

number: 2
name: "Coverage figure for the phase PR"
expected: |
  CI 'Coverage' job Lines: at or above 82 %
awaiting: user response

## Tests

### 1. EMBED-10: produce 68-HUMAN-EVIDENCE.md by following 68-HUMAN-RUNBOOK.md (eleven steps)
expected: A dated evidence file with the real-weights run output, host facts, outbound-connection check, telemetry strings, and the phase PR's Coverage Lines: figure against the 82 % floor (also settles the real-weights halves of EMBED-02/04/05)
result: blocked
blocked_by: third-party
reason: "Runbook not run yet: needs a networked Linux x86_64 host with huggingface.co access; 68-HUMAN-EVIDENCE.md absent from the checkout and from every remote branch (checked 2026-12-15)"

### 2. Coverage figure for the phase PR
expected: CI 'Coverage' job Lines: at or above 82 %
result: [pending]

## Summary

total: 2
passed: 0
issues: 0
pending: 1
skipped: 0
blocked: 1

## Gaps
