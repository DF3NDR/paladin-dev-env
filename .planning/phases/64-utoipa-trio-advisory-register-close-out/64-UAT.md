---
status: testing
phase: 64-utoipa-trio-advisory-register-close-out
source: [64-VERIFICATION.md]
started: 2026-12-09T01:36:54Z
updated: 2026-12-09T01:36:54Z
---

## Current Test

number: 1
name: OSV alerts 23-25 close on GitHub after merge
expected: |
  After claude/inspiring-rubin-pf3kvg merges to main and a later OSV-Scanner CI run completes, code-scanning alerts
  23 (GHSA-7gcf-g7xr-8hxj, serde_with, fixed by 65d8252), 24 (RUSTSEC-2026-0205, scc, fixed by bae2cdb) and
  25 (RUSTSEC-2026-0221, event-listener, fixed by bae2cdb) read closed, or are dismissed as fixed citing those commits.
awaiting: user response

## Tests

### 1. OSV alerts 23-25 close on GitHub after merge
expected: Alerts 23, 24 and 25 closed (or dismissed as fixed citing 65d8252 / bae2cdb) after merge and a later OSV-Scanner CI run on main.
result: [pending]

### 2. Owner acknowledges the SEC-16 fallback basis
expected: Owner accepts that chrono-tz is carried under the governed RUSTSEC-2026-0555 exception (D-11 fallback, review_date 2027-06-30) because the D-09 gate could not be measured (croner-rust tracker HTTP 403), rather than because a croner 5 + jiff spike failed to compile; the owner replied "proceed" at the 64-05 checkpoint on 2026-12-09.
result: [pending]

## Summary

total: 2
passed: 0
issues: 0
pending: 2
skipped: 0
blocked: 0

## Gaps
