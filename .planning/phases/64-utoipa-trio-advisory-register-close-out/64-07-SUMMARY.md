---
phase: 64-utoipa-trio-advisory-register-close-out
plan: 07
subsystem: security
tags: [advisory-register, cargo-deny, cargo-audit, osv-scanner, chrono, close-out, sec-15, sec-20, d-15, d-18]

requires:
  - phase: 64-utoipa-trio-advisory-register-close-out
    provides: the settled lock (plans 64-02, 64-04, 64-05), the OSV alert dispositions (64-04), the chrono-tz long-term exception (64-05) and the D-17 section of 64-CLOSEOUT.md (64-06)
provides:
  - A dated register note in SECURITY-EXCEPTIONS.md closing the 2026-11-20 interim framing row by row, no row field changed
  - 64-CLOSEOUT.md sections D-18 (seven rows, commit each), SEC-15 (chrono row quoted at FINAL_SHA), SEC-20 (ten gates, idempotency, six intermediate commits) and D-15 (alert checklist with the owner's dated replies)
affects: [phase 64 verification, v0.12.0 milestone audit, the merge of branch claude/inspiring-rubin-pf3kvg to main]

tech-stack:
  added: []
  patterns:
    - "Gate evidence is taken on one named SHA, rerun from the first gate after a failed pass, and an owner-reported external state is recorded verbatim with the statement that the executor did not verify it"

key-files:
  created:
    - .planning/phases/64-utoipa-trio-advisory-register-close-out/64-07-SUMMARY.md
  modified:
    - SECURITY-EXCEPTIONS.md
    - .planning/phases/64-utoipa-trio-advisory-register-close-out/64-CLOSEOUT.md

key-decisions:
  - "chrono (RUSTSEC-2026-0543) and chrono-tz (RUSTSEC-2026-0555) count as converted to long-term governed exceptions, not deleted; the other five of the seven 2026-11-20 rows are deleted"
  - "The owner's pending-merge replies leave alerts 23, 24 and 25 open in the record; no disposition was changed and none is recorded as closed or dismissed"
  - "Assumption A1 (24 is RUSTSEC-2026-0205, 25 is RUSTSEC-2026-0221) is left as settled by the owner's 2026-12-08 run; the 2026-12-09 replies do not restate what the alert pages show, so they are not counted as a fresh confirmation"

patterns-established:
  - "Intermediate-commit check: export the four register-input files at each commit into a scratch dir and run the guard through ADVISORY_REGISTER_ROOT"

requirements-completed: [SEC-15, SEC-17, SEC-20]

coverage:
  - id: D1
    description: "The seven interim exceptions added 2026-11-20 are each shown deleted (five) or long-term governed (chrono, chrono-tz), with the commit that did it, and the register note closes the interim framing without changing a row field"
    requirement: "SEC-20"
    verification:
      - kind: integration
        ref: "./scripts/check-advisory-register.sh (exit 0, 13 rows, 13 deny.toml, 4 .cargo/audit.toml on 49e9d2e); git show --numstat 49e9d2e: 8 added, 0 deleted in SECURITY-EXCEPTIONS.md"
        status: pass
    human_judgment: false
  - id: D2
    description: "The chrono exception's governance (owner, review_date 2027-06-30, compensating control, three ADR-0065 event triggers, deny.toml mirror) is evidenced at FINAL_SHA"
    requirement: "SEC-15"
    verification:
      - kind: other
        ref: "64-CLOSEOUT.md ## SEC-15 chrono exception, quoted from SECURITY-EXCEPTIONS.md and deny.toml:138 at 49e9d2e"
        status: pass
    human_judgment: false
  - id: D3
    description: "make security, the guard, its test, both workflow checks, cargo check, clippy, fmt, api-surface and cargo test exit 0 on FINAL_SHA 49e9d2e, rerun from scratch after a disk-full first pass; make security and the guard are idempotent and make openapi leaves openapi.json byte-identical"
    requirement: "SEC-20"
    verification:
      - kind: integration
        ref: "64-CLOSEOUT.md ## SEC-20 gates on FINAL_SHA (ten rows, exit 0) and Idempotency table"
        status: pass
      - kind: integration
        ref: "64-CLOSEOUT.md ## SEC-20 intermediate commits (six commits, guard exit 0 on each)"
        status: pass
    human_judgment: false
  - id: D4
    description: "OSV alerts 23, 24 and 25 each have a fix on the branch (65d8252 for 23, bae2cdb for 24 and 25); the owner replied pending-merge for all three and GitHub state was not verified by the executor"
    requirement: "SEC-17"
    verification:
      - kind: other
        ref: "64-CLOSEOUT.md ## D-15 OSV alert checklist, Owner reply column and Owner confirmation subsection"
        status: unknown
    human_judgment: true
    rationale: "The alerts live in GitHub code-scanning, which the agent token cannot read (HTTP 403). They close only after the branch merges to main and a later OSV-Scanner CI run stops reporting them; only the owner or that CI run can confirm it."

duration: 22min
completed: 2026-12-09
status: complete
---

# Phase 64 Plan 07: Advisory register close-out evidence Summary

**All ten SEC-20 gates are green on FINAL_SHA 49e9d2e with none of the seven 2026-11-20 interim exceptions left interim (five deleted, chrono and chrono-tz under long-term governed rows), but OSV alerts 23, 24 and 25 stay open until the branch merges to main.**

## Performance

- **Duration:** about 22 min of recorded commit time (continuation agent finished Task 3 and the close-out; the earlier agent's tasks 1 and 2 are included in the commit span)
- **Started:** 2026-12-09T01:08Z (approximate)
- **Completed:** 2026-12-09T01:30Z
- **Tasks:** 3 of 3 (Task 2 was the owner checkpoint)
- **Files modified:** 2 (plus this summary)

## Accomplishments

- Closed the 2026-11-20 interim framing in `SECURITY-EXCEPTIONS.md` with a dated note (8 lines added, 0 deleted, no row field changed), and recorded the per-row D-18 table: `-0457` and `-0462` deleted at `311de5b`, `-0459` at `5484bfc`, `-0545` and `-0548` at `4419331`, `-0543` long-term at `9ce69e4`, `-0555` long-term at `5f924b8`.
- Ran all ten SEC-20 gates on `49e9d2e` (exit 0 each), the idempotency checks (`make security`, the guard, `make openapi` then `git diff --exit-code`), and the guard on every register- or lock-touching commit since the planning commit (six commits, all exit 0).
- Recorded the owner's dated `pending-merge` replies for alerts 23, 24 and 25 verbatim and kept all three open, with the statement that the executor did not verify GitHub code-scanning state.

## Task Commits

1. **Task 1a: register note closing the interim framing (D-18)** - `49e9d2e` (docs)
2. **Task 1b: close-out evidence on the final tree (D-18, SEC-15, SEC-20)** - `acb6676` (docs)
3. **Task 2: D-15 owner checklist** - checkpoint, no commit; owner replied 2026-12-09
4. **Task 3: record the owner's D-15 confirmation** - `d6b3e1f` (docs, 64-CLOSEOUT.md only)

**Plan metadata:** the final docs commit that carries this file, STATE.md, ROADMAP.md and REQUIREMENTS.md.

## Files Created/Modified

- `SECURITY-EXCEPTIONS.md` - dated Phase 64 (SEC-20, D-18) note; no row changed
- `.planning/phases/64-utoipa-trio-advisory-register-close-out/64-CLOSEOUT.md` - D-18, SEC-15, SEC-20, intermediate-commit and D-15 sections, owner replies

## Decisions Made

- chrono and chrono-tz count as converted, not deleted. Both carry `review_date = "2027-06-30"` and a revisit condition; chrono has ADR-0065's three event triggers.
- The three `pending-merge` replies are recorded as open items. The checklist's expected action ("closes after the fixing commit reaches `main` and a later OSV-Scanner run no longer reports it") is the condition, not an assumption that it will happen.
- A1 was not re-marked "confirmed" off the new replies, because they say nothing about what the alert pages show. It stays as settled by the owner's 2026-12-08 run.

## Deviations from Plan

**1. [Rule 3 - Blocking] Disk full on the first gate pass**
- **Found during:** Task 1 (SEC-20 gates)
- **Issue:** `cargo test` stopped with `No space left on device` while compiling `paladin-ai`.
- **Fix:** deleted `target/debug/incremental` (a build cache, not tracked) and reran the whole gate script from gate 1; no row is carried over from the failed pass. Recorded in 64-CLOSEOUT.md.
- **Files modified:** none tracked
- **Verification:** the rerun table, all ten exit 0

**2. [Plan wording superseded] Alert 24 and 25 mapping**
- The plan's A1 text assumed 24 is RUSTSEC-2026-0221 and 25 is RUSTSEC-2026-0205. The owner's 2026-12-08 run (64-OSV-ALERTS.md) gave the opposite order, and the checklist uses the owner's order. Not a code change.

Otherwise the plan was executed as written.

## Issues Encountered

- Alerts 23, 24 and 25 cannot close from this branch: the fixing commits are on `origin/claude/inspiring-rubin-pf3kvg` only, not on `origin/main`, and the agent token gets HTTP 403 on code-scanning alerts. This is the expected `pending-merge` state, not a defect.
- `cargo-audit` and `cargo-deny` cannot see GHSA-7gcf-g7xr-8hxj (alert 23, no RUSTSEC alias), so a green `make security` says nothing about it. Only a later OSV-Scanner run can.

## Open Items

- **Alerts 23, 24, 25 are open** until the branch merges to `main` and a later OSV-Scanner CI run no longer reports them (fixing commits `65d8252` for 23, `bae2cdb` for 24 and 25). After merge, the owner or that CI run should confirm; if an alert persists, dismiss it as fixed citing the commit.
- **Requirement status.** SEC-15 and SEC-20 are complete on the plan's own criteria (governance evidenced, all gates green on FINAL_SHA, none of the seven left interim); neither depends on the alert state. SEC-17 reads "each have a fix or a governing exception", which the three fixing commits satisfy, and REQUIREMENTS.md already marked it complete from plan 64-04; the plan's criteria record `pending-merge` as an open item, not as a requirement failure, so it stays complete. The GitHub-side closure is still outstanding and is the one claim this phase cannot make.

## Folded Todos

Both declare `resolves_phase: 64` and close at phase completion, not in this plan:

- `2026-11-18-security-advisory-upgrade` (steps 1 to 7): rmcp to 3.12 and its two rows deleted (Phase 60), sqlx 0.9.1 with `libsqlite3-sys` 0.40.0 and its row deleted (Phase 63), utoipa 6 and utoipa-swagger-ui 10 with the six zip rows deleted (64-02), chrono and chrono-tz disposed as governed long-term exceptions (64-05 D-11 fallback, this plan's D-18 table), the three unsound warnings cleared by lockfile bump and `make security` made to fail on unsound (64-04), and `make security` plus the guard green on the final tree (this plan). All seven steps are delivered.
- `2026-11-05-osv-scanner-alerts-23-25-no-governing-exception`: the alerts were identified and each lifted by a lockfile bump (64-03, 64-04), so no governing exception row was needed. The only part not done is the GitHub-side closure, which waits on merge (see Open Items).

## Known Stubs

None.

## Threat Flags

None. This plan changed one register note and one evidence file; no endpoint, auth path or file-access surface was added.

## Self-Check: PASSED

- `49e9d2e`, `acb6676` and `d6b3e1f` are ancestors of HEAD on `claude/inspiring-rubin-pf3kvg`.
- `64-CLOSEOUT.md` holds the D-18, SEC-15, SEC-20, intermediate-commit and D-15 sections; the Task 3 verify grep returns 1.
- `d6b3e1f` touches only `64-CLOSEOUT.md`.
