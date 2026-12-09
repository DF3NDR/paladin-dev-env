---
status: partial
phase: 64-utoipa-trio-advisory-register-close-out
source: [64-VERIFICATION.md]
started: 2026-12-09T01:36:54Z
updated: 2026-12-09T02:06:31Z
---

## Current Test

[testing paused — 1 items outstanding]

## Tests

### 1. OSV alerts 23-25 close on GitHub after merge
expected: Alerts 23, 24 and 25 closed (or dismissed as fixed citing 65d8252 / bae2cdb) after merge and a later OSV-Scanner CI run on main.
result: blocked
blocked_by: prior-phase
reason: "Fix commits 65d8252 and bae2cdb are not on main yet (last merge was PR #70 on 2026-12-03, which predates them; no open PR for the branch). Alerts cannot close until the branch is merged and OSV-Scanner runs on main. Code-scanning API also returned HTTP 403 to this session, so alert state could not be read directly."

### 2. Owner acknowledges the SEC-16 fallback basis
expected: Owner accepts that chrono-tz is carried under the governed RUSTSEC-2026-0555 exception (D-11 fallback, review_date 2027-06-30) because the D-09 gate could not be measured (croner-rust tracker HTTP 403), rather than because a croner 5 + jiff spike failed to compile; the owner replied "proceed" at the 64-05 checkpoint on 2026-12-09.
result: pass

## Summary

total: 2
passed: 1
issues: 0
pending: 0
skipped: 0
blocked: 1

## Gaps

[none]
