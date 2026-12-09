---
phase: 64-utoipa-trio-advisory-register-close-out
plan: 01
subsystem: testing
tags: [croner, chrono-tz, cron, dst, adr-0065, rustsec-2026-0555]

requires:
  - phase: 59-security-register-governance
    provides: ADR-0065 (chrono and chrono-tz disposition) whose decision 4 this plan amends
provides:
  - 12 characterisation tests in cron::tests (9 dst_pin_*, 3 pin_*) plus 2 test helpers, pinned on croner 2.2.0 + chrono-tz 0.10.4
  - ADR-0065 "Phase 64 amendment (2026-12-08)" recording the D-08 owner checkpoint for DST-pin differences
affects: [64-05 croner 5 + jiff spike, 64-06 MIGRATION.md 12.1]

tech-stack:
  added: []
  patterns:
    - "Pin tests are named by the rule that governs a later difference: dst_pin_* goes to the owner (D-08), pin_* falls back without asking (ADR-0065 decision 4)"
    - "Measure first, then pin: every pinned instant is what this tree produced, not the research prediction"

key-files:
  created: []
  modified:
    - crates/paladin-storage/src/cron.rs
    - .planning/decisions/0065-chrono-chrono-tz-disposition.md

key-decisions:
  - "Pins record today's quirks as they are (Berlin hourly overlap skips 01:00Z; Apia skipped day is CronParseError::Invalid) so the spike sees any difference"
  - "ADR-0065 decision 4 is amended in place for DST-pin differences only; decision 3 timebox and all other decision 4 clauses unchanged"

patterns-established:
  - "dst_pin_ / pin_ test-name prefixes encode which governance rule applies to a later difference"

requirements-completed: [SEC-16]

duration: 20min
completed: 2026-12-08
status: complete
---

# Phase 64 Plan 01: DST pin tests and ADR-0065 D-08 amendment Summary

**Twelve croner 2.2 + chrono-tz 0.10.4 characterisation tests (DST gap and overlap in four zones, plus typed-error and zone-name pins) and the dated owner amendment to ADR-0065 decision 4, all landed before any cron dependency moves.**

## Performance

- **Tasks:** 3 of 3
- **Files modified:** 2 (`crates/paladin-storage/src/cron.rs`, `.planning/decisions/0065-chrono-chrono-tz-disposition.md`)
- No `Cargo.toml` or `Cargo.lock` edit; `croner = "2.2"` and `chrono-tz` 0.10.4 are still what is locked.

## Accomplishments

- Added `utc` and `next_instants` test helpers and 12 pins to `cron::tests`. `cargo test -p paladin-storage --lib cron::` passes 23 tests (11 existing + 12 new).
- The library code above `#[cfg(test)]` and the 11 original tests are untouched: `git diff --numstat a98a27e^ HEAD -- crates/paladin-storage/src/cron.rs` shows 184 added, 0 deleted.
- ADR-0065 now carries `## Phase 64 amendment (2026-12-08)`, the Status line `Accepted (amended 2026-12-08)`, a pointer line at the end of decision 4, and a Consequences bullet. Original decision text is intact (numstat 25 added, 1 deleted: the Status line).

## Commits

| Task | Name | Commit |
|------|------|--------|
| 1 | Tracer: Berlin spring-forward gap pin + helpers | `a98a27e` |
| 2 | Remaining DST, gap and timezone-name pins | `cd82a85` |
| 3 | ADR-0065 D-08 amendment | `759f218` |

## Predicted vs measured pin table (T-64-01)

Every pin was run on croner 2.2.0 + chrono-tz 0.10.4. All 12 measured values equal the 64-RESEARCH.md predictions; no case differs. The tests passed on first run, so no value was changed.

| # | Test | Expression / zone | Pinned (measured, UTC) | Predicted | Differs |
|---|------|-------------------|------------------------|-----------|---------|
| 1 | `dst_pin_berlin_spring_gap_daily_0230` | `30 2 * * *` Europe/Berlin | 03-28T01:30, 03-29T01:00 (gap, fires 03:00 CEST), 03-30T00:30 | same | no |
| 2 | `dst_pin_berlin_fall_overlap_daily_0230` | `30 2 * * *` Europe/Berlin | 10-24T00:30, 10-25T00:30 (once), 10-26T01:30 | same | no |
| 3 | `dst_pin_berlin_fall_overlap_hourly_skips_repeated_hour` | `0 * * * *` Europe/Berlin | 10-25T00:00, 10-25T02:00, 10-25T03:00 (no 01:00Z) | same | no |
| 4 | `dst_pin_berlin_fall_overlap_every_15_minutes` | `*/15 * * * *` Europe/Berlin | 10-25 00:15, 00:30, 00:45, 02:00, 02:15 | same | no |
| 5 | `dst_pin_berlin_fall_overlap_hour_list_fires_once` | `0 1,2 * * *` Europe/Berlin | 10-24T23:00, 10-25T00:00, 10-26T00:00 | same | no |
| 6 | `dst_pin_new_york_spring_gap_daily_0230` | `30 2 * * *` America/New_York | 03-08T07:00, 03-09T06:30 | same | no |
| 7 | `dst_pin_new_york_fall_overlap_daily_0130` | `30 1 * * *` America/New_York | 10-31T05:30, 11-01T05:30 (once), 11-02T06:30 | same | no |
| 8 | `dst_pin_lord_howe_half_hour_gap_daily_0215` | `15 2 * * *` Australia/Lord_Howe | 10-02T15:45, 10-03T15:30, 10-04T15:15 | same | no |
| 9 | `dst_pin_apia_skipped_day_is_invalid` | `0 12 * * *` Pacific/Apia | 2011-12-28T22:00, 2011-12-29T22:00, then `Err(Invalid)` | same | no |
| 10 | `pin_unsatisfiable_date_is_no_next_occurrence` | `0 0 31 2 *` UTC | `Err(NoNextOccurrence)` | same | no |
| 11 | `pin_lowercase_zone_names_are_unknown_timezone` | `utc`, `europe/berlin` | `UnknownTimezone` carrying the same name | same | no |
| 12 | `pin_factory_zone_is_unknown_timezone` | `Factory` | `UnknownTimezone` | same | no |

Quirks pinned as they are, for the spike (64-05): pin 3 and pin 4 skip the repeated local hour on the Berlin overlap (croner 5.0.1 + jiff fires 01:00Z, per the research probe); pin 5 fires once per list hour; pin 9 returns `Invalid` across the skipped day (the probe shows croner 5 + jiff continuing to 2011-12-30T10:00Z). Pins 3, 4, 5 and 9 are the ones the research probe already shows differing, so expect the D-08 owner checkpoint in 64-05.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] rustfmt layout of one assertion**
- **Found during:** Task 2 verify (`cargo fmt --check`)
- **Issue:** the `got` assertion in `dst_pin_apia_skipped_day_is_invalid` exceeded rustfmt's width and `cargo fmt --check` failed.
- **Fix:** ran `cargo fmt -p paladin-storage`; it only reflowed that one assertion in the new test (git status showed only `cron.rs` modified).
- **Files modified:** `crates/paladin-storage/src/cron.rs`
- **Commit:** `cd82a85`

Otherwise none; the plan was executed as written. Tracer gate: Task 1's `<verify>` passed and was re-run as part of Task 2's full `cron::` run (23 passed), so the autonomous gate held before expansion.

## Verification

- `cargo test -p paladin-storage --lib cron::`: 23 passed, 0 failed.
- `cargo clippy -p paladin-storage --all-targets -- -D warnings`: exit 0.
- `cargo fmt --check`: exit 0.
- `grep -c 'fn dst_pin_'` returns 9; `fn pin_(unsatisfiable|lowercase|factory)` returns 3; the 11 original test names are all present.
- `git diff a98a27e^ HEAD -- Cargo.toml Cargo.lock` is empty; added `#[allow` lines: 0.
- ADR checks: section heading count 1, `Accepted (amended 2026-12-08)` count 1, amendment section keyword count 4.

## Issues Encountered

None. No disk-space problem occurred, so `target/debug/incremental` was not deleted.

## Known Stubs

None.

## Threat Flags

None. This plan only adds tests and an ADR amendment; no new network, auth, file or schema surface.

## Next Phase Readiness

Plan 64-05 (the `croner` 5 + `jiff` spike) can run its pass bar against these pins. A `dst_pin_*` difference pauses it for the owner (D-08); a `pin_*` or other decision 4 difference falls back without asking.

## Self-Check: PASSED

- `crates/paladin-storage/src/cron.rs`: FOUND (12 new tests)
- `.planning/decisions/0065-chrono-chrono-tz-disposition.md`: FOUND (amendment section)
- Commits `a98a27e`, `cd82a85`, `759f218`: FOUND on `claude/inspiring-rubin-pf3kvg`
