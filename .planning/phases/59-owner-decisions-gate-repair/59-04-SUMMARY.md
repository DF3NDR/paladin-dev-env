---
phase: 59-owner-decisions-gate-repair
plan: 04
subsystem: testing
tags: [bash, python3, findings-log, gate, GATE-03]
requires: []
provides:
  - "check-findings-log.sh reports malformed `### DF-` headings as BAD_HEADING instead of dropping the entry"
  - "check-findings-log.sh rejects vacuous final dispositions: VACUOUS_OUT, VACUOUS_POINTER, DUPLICATE_CYCLE, DUPLICATE_CHAIN"
affects: [phase-59-verification, SHIP-10]
tech-stack:
  added: []
  patterns:
    - "Balanced-parenthesis reason scanner (scan_out_reason) in the embedded python block"
    - "Findings sorted by line before printing, so output is byte-identical across runs"
key-files:
  created: []
  modified:
    - scripts/check-findings-log.sh
    - tests/scripts/check-findings-log_test.sh
key-decisions:
  - "Strict heading form is `### DF-<n>` followed by ` — `, ` - ` or end of line; the real log uses the em-dash form throughout"
  - "Parentheses inside a backtick span do not count toward balance in an out reason"
  - "A cycle wins over a chain: members of a duplicate loop get DUPLICATE_CYCLE only"
  - "The in-milestone token `in v0.11.1` was left as is, and check-findings-log stays outside check-gates"
requirements-completed: [GATE-03]
status: complete
duration: 25min
completed: 2026-12-02
---

# Phase 59 Plan 04: Findings-log verifier silent-pass repair Summary

**`check-findings-log.sh` now names malformed `### DF-` headings and vacuous dispositions (empty out reason, stop-list pointer, duplicate cycle or chain) instead of passing them, and the real 36-entry log stays green.**

## Tasks

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | BAD_HEADING end to end | dae0fc9 |
| 2 | Reject vacuous dispositions | f5b45b4 |

### Task 1: BAD_HEADING (tracer)

- The heading regex is now `^### (DF-(\d+))(?: — | - |\s*$)`.
- A line that starts `### DF-` outside a fence but fails that form becomes a `BAD_HEADING` finding. `current` is reset, so its bullets are not credited to the entry above.
- The fence skip is unchanged, so the template line inside the fenced block is still ignored.
- Red first: against the unmodified script, `DF-02a`, `DF-7_x` and the no-bleed case exited 0 (3 of 48 assertions failed). Same-number `DUPLICATE_ID` adjacency already passed.
- Green after the fix: 48 of 48 assertions passed, and `make check-findings-log` exited 0.
- Tracer gate (auto mode): the `<verify>` was re-run end to end after the commit and passed, so expansion went ahead.

### Task 2: Vacuous dispositions

- `scan_out_reason` replaces the greedy `OUT_REASON_RE`. An empty reason is `VACUOUS_OUT`. Unbalanced parentheses or text after the closing one is `BAD_OUT`.
- A pointer that is only TBD, TODO, none, n/a, tbc or `-` is `VACUOUS_POINTER`. The comparison is case-insensitive and ignores a trailing `.`.
- Pass 4 follows `duplicate of` edges over last dispositions. A loop is `DUPLICATE_CYCLE`, and a target that is itself a duplicate or open is `DUPLICATE_CHAIN`.
- Findings were already sorted by line. The new cases confirm two runs on a vacuous-disposition log are byte-identical.
- Red first: 17 of 67 assertions failed against the Task 1 script, one for each new token case, as expected.
- Green after the fix: 67 of 67 passed, `make check-findings-log` exited 0 (36 entries), and `make test-shell-guards` passed all 85 assertions.

## Deviations from Plan

**1. [Rule 1 - Consistency] Existing BAD_OUT cases for empty reasons re-pointed**
- **Found during:** Task 2
- **Issue:** The harness asserted `BAD_OUT` for `out ()` and `out (  )`. The plan makes an empty reason `VACUOUS_OUT`.
- **Fix:** Moved those forms into a new `VACUOUS_OUT_FORMS` set and kept `out`, `out — no parens` and `out (unterminated` under `BAD_OUT`. Added `out (x) trailing` and an unbalanced form.
- **Commit:** f5b45b4

Otherwise the plan ran as written.

## Known Stubs

None.

## Threat Flags

None. Both threat-register items (T-59-10, T-59-11) are mitigated by planted cases.

## Self-Check: PASSED

- `scripts/check-findings-log.sh` and `tests/scripts/check-findings-log_test.sh` exist.
- Commits dae0fc9 and f5b45b4 exist on `claude/inspiring-rubin-pf3kvg`.
