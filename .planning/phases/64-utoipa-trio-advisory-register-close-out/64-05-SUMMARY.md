---
phase: 64-utoipa-trio-advisory-register-close-out
plan: 05
subsystem: security
tags: [cargo-deny, rustsec, chrono-tz, croner, jiff, tzdata, sec-16, d-09, d-11, adr-0065]

requires:
  - phase: 64-utoipa-trio-advisory-register-close-out
    provides: ADR-0065 amendment (D-08) and the D-07 dst_pin_ / pin_ tests in cron.rs (plan 64-01); register guard (plan 64-02)
provides:
  - 64-SPIKE.md with the D-09 gate measurement, the FAIL verdict, the fallback record and the Outcome line
  - RUSTSEC-2026-0555 (chrono-tz) carried as a governed long-term exception with a stale-tzdata note and review_date 2027-06-30
  - deny.toml comment and a dated register note for the rewritten row
affects: [64-07 D-15 owner checklist, the first v0.12.0 follow-up that revisits croner 5 + jiff, SECURITY-EXCEPTIONS.md review on 2027-06-30]

tech-stack:
  added: []
  patterns:
    - "A gate whose evidence source is unreachable counts as FAIL and is recorded with the exact error, not assumed (T-64-19)"

key-files:
  created:
    - .planning/phases/64-utoipa-trio-advisory-register-close-out/64-SPIKE.md
    - .planning/phases/64-utoipa-trio-advisory-register-close-out/64-05-SUMMARY.md
  modified:
    - SECURITY-EXCEPTIONS.md
    - deny.toml

key-decisions:
  - "D-09 verdict FAIL: the Hexagon/croner-rust tracker was unreachable (gh GraphQL and REST both HTTP 403), so issue #70 and the timezone/DST issue scan could not be measured; the owner replied proceed on the FAIL verdict"
  - "Branch F (D-11 fallback) taken: no manifest, lockfile or cron.rs change; the croner 5 + jiff spike was not run"
  - "Fallback review_date 2027-06-30, basis ADR-0065 decision 1's six-month review for the chrono family, same date as the RUSTSEC-2026-0543 row"

patterns-established:
  - "Stale-tzdata note in a long-term exception row: bundled tzdata release read from the first Release line of tz/NEWS in the registry source"

requirements-completed: [SEC-16]

coverage:
  - id: D1
    description: "D-09 gate re-checked at execution time and its verdict (FAIL, with the unreachable-tracker reason) committed with commands and UTC timestamp"
    requirement: "SEC-16"
    verification:
      - kind: other
        ref: "grep -cE '^D-09 verdict: (PASS|FAIL \\(.+\\))$' 64-SPIKE.md returns 1"
        status: pass
    human_judgment: false
  - id: D2
    description: "RUSTSEC-2026-0555 row rewritten as a governed long-term exception with the stale-tzdata note, review_date 2027-06-30 and the croner >= 5.0.2 / issue #70 revisit condition; deny.toml comment updated"
    requirement: "SEC-16"
    verification:
      - kind: other
        ref: "./scripts/check-advisory-register.sh; bash tests/scripts/check-advisory-register_test.sh; make security"
        status: pass
    human_judgment: false
  - id: D3
    description: "The review date 2027-06-30 and the decision to carry chrono-tz rather than retry the spike are planner choices the owner should confirm"
    verification: []
    human_judgment: true
    rationale: "The date is a planner choice (research assumption A8) and the FAIL verdict rests on an unreachable tracker, not on a measured open issue"

duration: 20min
completed: 2026-12-09
status: complete
---

# Phase 64 Plan 05: chrono-tz disposition (SEC-16) Summary

**The D-09 gate could not be shown to hold (the croner-rust tracker returned HTTP 403), so chrono-tz stays under a governed long-term exception with a stale-tzdata note (bundled tzdata 2025b) and a 2027-06-30 review date; no dependency moved.**

## Performance

- **Duration:** about 20 min in this continuation (Task 1 ran in the earlier session)
- **Completed:** 2026-12-09
- **Tasks:** 2 of 4 executed (Tasks 3 and 4 skipped by the plan's own rule)
- **Files modified:** 2 code-tree files (`SECURITY-EXCEPTIONS.md`, `deny.toml`) plus `64-SPIKE.md`

## Accomplishments

- Task 1 (tracer, commit d786005): measured the newest croner on the crates.io sparse index (5.0.1; locked 2.2.0), found
  `Hexagon/croner-rust` unreachable (gh GraphQL and REST both HTTP 403), and recorded `D-09 verdict: FAIL (...)`.
  The owner reviewed the tracer and replied `proceed`.
- Task 2 Branch F (commit 5f924b8): rewrote the RUSTSEC-2026-0555 row. `why_present` was re-measured with
  `cargo tree --locked --workspace --all-features -e normal,build,dev -i chrono-tz` (only parent `paladin-storage`, only
  consumer `cron.rs`). The stale-tzdata note names IANA tzdata 2025b of 2025-03-22, read from `tz/NEWS` in the chrono-tz
  0.10.4 registry source. The revisit condition names croner >= 5.0.2 with `FixedTimeRule::All` and issue #70 closed.
  `deny.toml` comment updated and a dated register note added (13 rows, 13 `deny.toml` entries, 4 `.cargo/audit.toml`
  entries, as measured by the guard).
- Appended `Outcome: FALLBACK (...)` with the commit hash to `64-SPIKE.md` (commit f78c7d3).
- `cargo test -p paladin-storage --lib cron::` passes on the final tree (23 tests, including the D-07 `dst_pin_` and `pin_` tests).

## Task Commits

1. **Task 1: Tracer, D-09 gate check** - `d786005` (docs)
2. **Task 2: Branch F, D-11 fallback** - `5f924b8` (chore); outcome record `f78c7d3` (docs)
3. **Task 3 / Task 4:** skipped. `D-08 checkpoint not triggered: D-09 verdict FAIL, fallback taken`

## Files Created/Modified

- `.planning/phases/64-utoipa-trio-advisory-register-close-out/64-SPIKE.md` - gate measurement, verdict, fallback record, outcome line
- `SECURITY-EXCEPTIONS.md` - RUSTSEC-2026-0555 row rewritten, dated note added; the RUSTSEC-2026-0543 row is byte-identical to its state at d786005
- `deny.toml` - comment on the RUSTSEC-2026-0555 ignore entry

## Decisions Made

See `key-decisions` in the frontmatter. No manifest, lockfile or `cron.rs` line changed, and the RUSTSEC-2026-0543 chrono
row was not edited (SEC-15 / ADR-0065 decisions 1 and 2).

## Deviations from Plan

None - plan executed as written on Branch F. The only wording choice: the row cites issue #70's earlier state as "seen open
on 2026-12-08 in Phase 64 research" rather than as a measurement, because the tracker was unreachable on the execution date.

## Issues Encountered

- `gh` access to `Hexagon/croner-rust` is blocked in this session (GraphQL unavailable; REST says repository access is not
  enabled). This is the sole reason for the FAIL verdict.
- `make security` prints pre-existing `advisory-not-detected` warnings for unrelated ignore entries; it exits 0 and they are
  out of scope.

## Flags for the Owner

- **D-09 verdict (2026-12-09): FAIL, because the tracker was unreachable, not because an open issue was measured.** If the
  spike should be retried when the tracker is reachable, that conflicts with ADR-0065 decision 3 (no second attempt in
  v0.12.0), so it is an owner decision.
- **Fallback `review_date = "2027-06-30"`** is a planner choice (research assumption A8); basis ADR-0065 decision 1's
  six-month review, same date as the RUSTSEC-2026-0543 row.
- **SEC-16 is marked complete** because the plan's success criteria accept "carried under a governed exception with a
  stale-tzdata note". Un-mark it if the owner wants SEC-16 to require the replacement itself.

## Known Stubs

None.

## Threat Flags

None. No new network endpoint, auth path, file access pattern or schema change.

## Self-Check: PASSED

- `64-SPIKE.md` found; `Outcome: FALLBACK (...)` line present (1 match); commits d786005, 5f924b8, f78c7d3 found.
- `git diff d786005 HEAD --name-only -- Cargo.toml Cargo.lock crates/paladin-storage` prints nothing.
- Row 0555 contains `review_date = "2027-06-30"`, `tzdata` and `5.0.2`; `grep -c RUSTSEC-2026-0555 deny.toml` returns 1.
- `./scripts/check-advisory-register.sh`, `tests/scripts/check-advisory-register_test.sh` (27 assertions) and `make security` exit 0.
