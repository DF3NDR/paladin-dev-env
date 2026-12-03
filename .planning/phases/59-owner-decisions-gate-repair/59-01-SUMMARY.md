---
phase: 59-owner-decisions-gate-repair
plan: 01
subsystem: decisions
tags: [adr, msrv, rmcp, chrono, rustsec, governance]

requires:
  - phase: 58
    provides: ADR numbering through 0063 and the PROMOTION.md index convention
provides:
  - ADR-0064 MSRV 1.94 with the full Phase 63 literal inventory
  - ADR-0065 chrono / chrono-tz disposition and the Phase 64 spike terms
  - ADR-0066 rmcp caret "3.12" pin policy
  - PROMOTION.md rows 0064-0066, three dated notes, next-free line 0067
affects: [60-rmcp-migration, 63-msrv-and-sqlx, 64-chrono-spike, 59-02, 59-06, 59-08]

tech-stack:
  added: []
  patterns:
    - "One ADR per owner decision, each indexed in PROMOTION.md with a dated numbering note"

key-files:
  created:
    - .planning/decisions/0064-msrv-1-94.md
    - .planning/decisions/0065-chrono-chrono-tz-disposition.md
    - .planning/decisions/0066-rmcp-pin-policy.md
  modified:
    - .planning/decisions/PROMOTION.md

key-decisions:
  - "MSRV rises 1.88 to 1.94 for 0.12.0; one-way; literals move in one Phase 63 commit (D-01)"
  - "chrono stays on 0.4.x under a governed exception with three event triggers; no milestone committed to leaving it (D-02, D-20)"
  - "croner 5 + jiff spike in Phase 64 is one plan, one session, behaviour-identical or fall back (D-21, D-22)"
  - "rmcp required as caret \"3.12\" (floor 3.12.0, lockfile exact); rmcp only; costly to reverse (D-07..D-09)"

patterns-established:
  - "ADR authored with the number check (ls 00NN-*.md) recorded in the PROMOTION dated note"

requirements-completed: [SEC-06]

coverage:
  - id: D1
    description: "Three separate Accepted ADRs (0064, 0065, 0066) exist and are indexed in PROMOTION.md; next-free line reads 0067"
    requirement: "SEC-06"
    verification:
      - kind: other
        ref: "ls .planning/decisions/006[456]-*.md | wc -l = 3; grep -c '^| 006[456] ' PROMOTION.md = 3; next-free 0067 appears once"
        status: pass
    human_judgment: false
  - id: D2
    description: "ADR content matches D-01, D-07..D-09 and D-20..D-22 (no workspace-wide pin rule; no milestone commitment to leave chrono)"
    requirement: "SEC-06"
    verification: []
    human_judgment: true
    rationale: "The two plan prohibitions are judgment items; a reviewer reads the Decision sections of ADR-0065 and ADR-0066."

status: complete
---

# Phase 59 Plan 01: Owner Decisions as ADRs Summary

**Three owner decisions are on the ADR record: MSRV 1.94 (ADR-0064), chrono 0.4.x under a governed exception with a one-plan chrono-tz spike (ADR-0065), and the rmcp caret "3.12" policy (ADR-0066), all indexed in PROMOTION.md.**

## Performance

- **Tasks:** 3 of 3 complete
- **Files:** 3 created, 1 modified (documentation only; no code, no manifest, no CI file touched)

## Accomplishments

- ADR-0064 records the MSRV rise with the `sqlx` 0.9 evidence (`rust_version = 1.94.0`, RUSTSEC-2026-0459 cleared only through it), the one-way reversibility line, and the complete literal inventory Phase 63 must move in one commit: `Cargo.toml` line 18, the `msrv` job in `ci.yml` (name, `RUSTUP_TOOLCHAIN`, step name, `dtolnay/rust-toolchain@1.88`, cache key `msrv-1.88`), the README badge and prerequisites line, the docs phrases, the three Dockerfiles at `rust:1.93-slim-bookworm` (floor rule), and the devcontainer `sqlx-cli` lines.
- ADR-0065 records `chrono` 0.4.x under a governed exception with the three D-20 event triggers (fork or successor, vulnerability-class advisory, a direct dependency drops chrono) and a plain review date held in the register row (set by plan 59-02), the D-21 timebox (one plan, one session, hard stop, no second attempt) and the D-22 behaviour-identical acceptance list with the stale-tzdata fallback.
- ADR-0066 records the caret `"3.12"` requirement (floor 3.12.0, `Cargo.lock` exact) for both manifest entries, the four rmcp advisories with their patched bounds, the `auth` feature off, no size-cap-bypassing Streamable HTTP client, enforcement by GATE-06 plus Phase 60 tests with no new guard, and `fastembed =7.1.0` / `ort =2.0.0-rc.13` named out of scope for Phase 68.
- `PROMOTION.md` gained rows 0064, 0065 and 0066, three dated notes, and the next-free line moved 0064 to 0067.

## Task Commits

1. **Task 1 (tracer): ADR-0064 and index row** - `b5b4352` (docs)
2. **Task 2: ADR-0065** - `ddb0c8a` (docs)
3. **Task 3: ADR-0066** - `a29b4f4` (docs)

## Decisions Made

Recorded in the three ADRs; none new to this plan. The numbering check `ls .planning/decisions/00NN-*.md` was run before each file was written and each found the number free.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Path correction in the ADR-0064 inventory**
- **Found during:** Task 1
- **Issue:** The plan and research name `contributing-legacy.md` at the repo root; the file is `docs/src/appendix/contributing-legacy.md`.
- **Fix:** ADR-0064 cites the real path so Phase 63 does not look for a missing file.
- **Files modified:** `.planning/decisions/0064-msrv-1-94.md`
- **Commit:** `b5b4352`

**2. [Process] Tracer gate run non-interactively**
- The plan's Task 1 is `type="tracer"`. Auto mode was not active (`_auto_chain_active` false), which would normally return a human-verify checkpoint after the tracer commit. The orchestrator instructed this run to complete every task without pausing, so the tracer's automated `<verify>` was re-run end to end instead (it passed) and execution continued. No human sign-off on the tracer slice was taken.

## Issues Encountered

None. The Task 1 `<verify>` command, rerun after Tasks 2 and 3, still passes.

## Known Stubs

None.

## Threat Flags

None. Documentation only; the plan's threats T-59-01 (ADR-0066 names fastembed / ort out of scope), T-59-02 (number checks recorded in the PROMOTION notes) and T-59-03 (ADR-0066 decision 2 keeps `auth` off) are each mitigated in the records.

## Flagged Assumption (carried from the plan)

The plan's edge probe for SEC-06 could not classify a behavioural edge for a documentation-only requirement; none is asserted beyond the file and index checks. The two prohibitions (no workspace-wide pin rule in ADR-0066; no commitment to leave chrono in ADR-0065) are judgment items for the reviewer. The self-check below confirmed the text carries neither.

## Next Phase Readiness

- Plan 59-02 can set the chrono `review_date` and rewrite the RUSTSEC-2026-0543 / -0555 rows against ADR-0065.
- Plan 59-06 (GATE-09 MSRV class) and plan 59-08 (GATE-06) can cite ADR-0064 and ADR-0066.
- Phases 60, 63 and 64 each have their decision committed before they open (D-06).

## Self-Check: PASSED

- FOUND: `.planning/decisions/0064-msrv-1-94.md`, `0065-chrono-chrono-tz-disposition.md`, `0066-rmcp-pin-policy.md`
- FOUND commits: `b5b4352`, `ddb0c8a`, `a29b4f4`
- PROMOTION.md: exactly three `| 006[456] ` rows; `**Next free ADR number: 0067**` appears once
- All acceptance-criteria literals present in each ADR (checked with `grep -F`)
- ADR-0066 states no workspace-wide rule; ADR-0065 schedules no migration off chrono
