---
status: testing
phase: 68-local-embeddings-pr-68
source: [68-VERIFICATION.md]
started: 2026-12-15T02:38:36Z
updated: 2026-12-15T02:38:36Z
---

## Current Test

number: 1
name: "EMBED-10: produce 68-HUMAN-EVIDENCE.md by following 68-HUMAN-RUNBOOK.md (eleven steps)"
expected: |
  A dated evidence file with the real-weights run output, host facts, outbound-connection check, telemetry strings, and the phase PR's Coverage Lines: figure against the 82 % floor. This run also settles the real-weights halves of EMBED-02 (offline embedding), EMBED-04 (Hugging Face URL form and five model-file pins) and EMBED-05 (real token counts, 512 window — FA-68-07-b/c).
awaiting: user response

## Tests

### 1. EMBED-10: produce 68-HUMAN-EVIDENCE.md by following 68-HUMAN-RUNBOOK.md (eleven steps)
expected: A dated evidence file with the real-weights run output, host facts, outbound-connection check, telemetry strings, and the phase PR's Coverage Lines: figure against the 82 % floor (also settles the real-weights halves of EMBED-02/04/05)
result: [pending]

### 2. Coverage figure for the phase PR
expected: CI 'Coverage' job Lines: at or above 82 %
result: [pending]

## Summary

total: 2
passed: 0
issues: 0
pending: 2
skipped: 0
blocked: 0

## Gaps
