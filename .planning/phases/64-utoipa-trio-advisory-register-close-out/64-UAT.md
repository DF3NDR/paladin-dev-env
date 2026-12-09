---
status: complete
phase: 64-utoipa-trio-advisory-register-close-out
source: [64-VERIFICATION.md]
started: 2026-12-09T01:36:54Z
updated: 2026-12-09T17:33:43Z
---

## Current Test

[testing complete]

## Tests

### 1. OSV alerts 23-25 close on GitHub after merge
expected: Alerts 23, 24 and 25 closed (or dismissed as fixed citing 65d8252 / bae2cdb) after merge and a later OSV-Scanner CI run on main.
result: pass
note: "Owner confirmed on 2026-12-09 that code-scanning alerts 23, 24 and 25 all read closed, after PR #71 merged to main (merge commit d7b3bcb) and OSV-Scanner ran on it."

### 2. Owner acknowledges the SEC-16 fallback basis
expected: Owner accepts that chrono-tz is carried under the governed RUSTSEC-2026-0555 exception (D-11 fallback, review_date 2027-06-30) because the D-09 gate could not be measured (croner-rust tracker HTTP 403), rather than because a croner 5 + jiff spike failed to compile; the owner replied "proceed" at the 64-05 checkpoint on 2026-12-09.
result: pass

## Summary

total: 2
passed: 2
issues: 0
pending: 0
skipped: 0
blocked: 0

## Gaps

[none]
