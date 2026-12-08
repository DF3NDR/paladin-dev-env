---
phase: 63-sqlx-0-9-msrv-1-94
plan: 05
subsystem: testing
tags: [negative-runs, cargo-deny, libsqlite3-sys, gate-09, msrv, sqlx, sqlite, migrations, evidence]

requires:
  - phase: 63-01
    provides: D-02 writer contract and the 0.8.6 Garrison/Vault upgrade tests
  - phase: 63-02
    provides: 0.8.6 migrator and inline-DDL upgrade tests
  - phase: 63-03
    provides: sqlx 0.9.1, MSRV 1.94, libsqlite3-sys floor and ban
provides:
  - recorded red and green runs for the libsqlite3-sys floor and ban, GATE-09 at the floor boundary, the migration history check, unlock-notify and the busy timeout
  - the D-16 framing stated plainly (floor removal alone is not red in make deny; run b is the evidence)
affects: [63-06, phase verification of SEC-10, SEC-11, SEC-12]

tech-stack:
  added: []
  patterns:
    - "Scratch-export negative runs: git archive of HEAD into the session scratch dir, scratch CARGO_TARGET_DIR, restored and deleted, repository never edited"

key-files:
  created:
    - .planning/phases/63-sqlx-0-9-msrv-1-94/63-NEGATIVE-RUNS.md
  modified: []

key-decisions:
  - "No permanent manifest guard is added; run (b) is the evidence for a floor whose removal turns a check red (D-05, D-16)"
  - "The SEC-11 flagged assumption is carried into the evidence file unchanged"

requirements-completed: []
requirements-contributed: [SEC-10, SEC-11, SEC-12]

coverage:
  - id: D1
    description: "Floor present: cargo update --precise 0.30.1 fails to select a version; lock unchanged"
    requirement: "SEC-11"
    verification:
      - kind: unit
        ref: "63-NEGATIVE-RUNS.md run (a), exit 101"
        status: pass
    human_judgment: false
  - id: D2
    description: "Floor removed and lock regressed to 0.30.1: libsqlite3-sys:<0.39.0 ban turns cargo deny --locked check bans red (exit 2) and the full check red (exit 3); control is bans ok"
    requirement: "SEC-11"
    verification:
      - kind: unit
        ref: "63-NEGATIVE-RUNS.md runs (b), (c), (d)"
        status: pass
    human_judgment: false
  - id: D3
    description: "GATE-09 passes at rust:1.94, fails MSRV_BELOW_FLOOR at rust:1.93 (Dockerfile:10) and MSRV_MISMATCH on a 1.88 README badge (README.md:8)"
    requirement: "SEC-10"
    verification:
      - kind: unit
        ref: "63-NEGATIVE-RUNS.md runs (e), (f), (g)"
        status: pass
    human_judgment: false
  - id: D4
    description: "An edited migration 3 turns the storage (7 cases) and memory (Garrison, Vault) upgrade tests red with the modified-migration error"
    requirement: "SEC-12"
    verification:
      - kind: unit
        ref: "63-NEGATIVE-RUNS.md runs (h), (h')"
        status: pass
    human_judgment: false
  - id: D5
    description: "Removing sqlite-unlock-notify turns the shared-cache case red (code 262) in three runs with both WAL cases green; a 1 ms busy timeout turns both WAL cases red (code 5) in three runs"
    requirement: "SEC-11"
    verification:
      - kind: unit
        ref: "63-NEGATIVE-RUNS.md runs (i), (j)"
        status: pass
    human_judgment: false

duration: 55min
completed: 2026-12-08
status: complete
---

# Phase 63 Plan 05: Negative-Run Evidence Summary

**Every guard this phase relies on has been seen red on the regression it guards and green when restored: the libsqlite3-sys floor and ban, GATE-09 at the 1.94 boundary, the migration history check, unlock-notify and the busy timeout, all in scratch exports with the repository untouched.**

## Commits

| Task | Commit | Content |
|------|--------|---------|
| 1 (tracer) | `249506b` | floor, ban and GATE-09 runs (a)-(g), D-16 note, flagged SEC-11 assumption |
| 2 | `9e2b1dc` | migration, unlock-notify and busy-timeout runs (h), (h'), (i), (j) |

Both commits touch only `.planning/phases/63-sqlx-0-9-msrv-1-94/63-NEGATIVE-RUNS.md`. Exported SHAs: `a0f933920c4314e7f9b319b38d496182a2c3f142` (Task 1) and `249506b4aae01ba96f2a0246a41f938f4892c73b` (Task 2; same source tree).

## Results

| Run | Expected | Observed |
|-----|----------|----------|
| (c) control `cargo deny check bans` | `bans ok` | `bans ok`, exit 0 |
| (a) floor present, `--precise 0.30.1` | resolution fails | `failed to select a version for the requirement libsqlite3-sys = ">=0.39.0"`, exit 101, lock unchanged |
| (d) floor removed alone | `--locked` metadata fails; `deny check bans` green | exit 101 `cannot update the lock file`; `bans ok` |
| (b) floor removed, lock regressed | `error[banned]`, exit 2 | `error[banned]: crate 'libsqlite3-sys = 0.30.1' is explicitly banned`, exit 2 |
| (g) Dockerfile:10 `rust:1.94` | pass | exit 0 |
| (f) Dockerfile:10 `rust:1.93` | `MSRV_BELOW_FLOOR` | `MSRV_BELOW_FLOOR: Dockerfile:10: 1.93 is below rust-version 1.94`, exit 1 |
| (e) README.md:8 badge `1.88` | `MSRV_MISMATCH` | `MSRV_MISMATCH: README.md:8: MSRV badge states 1.88, workspace rust-version is 1.94`, exit 1 |
| (h) storage migration 3 edited | upgrade cases red | 7 failed, 5 passed (history-only, fresh-file, 3 inline-DDL) |
| (h') memory migration 3 edited | Garrison and Vault red | both failed, fresh-file passed |
| (i) no `sqlite-unlock-notify`, x3 | shared-cache red, WAL green | `(code: 262) database table is locked` each run; both WAL cases ok |
| (j) `BUSY_TIMEOUT` 1 ms, x3 | WAL red | both WAL cases red each run, `(code: 5) database is locked` (2330 to 2691 of 3200 writes failed); 0 ms retry not needed |

Restored-green confirmation in the scratch tree: writer contract 3 passed, storage upgrade 12 passed (2 ignored), memory upgrade 3 passed (1 ignored).

## Deviations from Plan

None. The plan was executed as written; two results differed in detail from the RESEARCH guidance and are recorded in the evidence file.

### Results that differed from the RESEARCH expectation (not plan deviations)

- **Run (b), full check:** `cargo deny --locked check` exits 3, not just a bans failure. With the lock at 0.30.1 the advisory check also fires (`error[vulnerability]` for RUSTSEC-2026-0459), so the full `make deny` equivalent is red on both checks. The bans-only run is exit 2 as expected.
- **Run (d):** `cargo deny check bans` without `--locked` is green but rewrites two `"libsqlite3-sys",` dependency edges in the scratch `Cargo.lock` (the package stays locked at 0.40.0 through `sqlx-sqlite`). `cargo deny --locked check bans` on the stale lock exits 1 with the same "cannot update the lock file" error as `cargo metadata --locked`. This tightens the D-16 statement: floor removal alone is red only under `--locked`, never in the unlocked `make deny`.

## Issues Encountered

While appending the Task 2 sections I truncated the evidence file once (an `index()` match on the heading text inside a note line cut off the D-16 and flagged-assumption sections). It was caught by the acceptance check before any commit; the file was rebuilt from the committed Task 1 version and the Task 2 text, and the final file has every required section. The per-run headings were also changed from `##` to the plan's `###` in the same pass.

## Cleanliness

- `git status --porcelain` over the scoped path list was empty before each commit; the full working tree was clean after each.
- Both commits list only the evidence file (`git diff-tree`).
- `git worktree list` shows only the main tree (no worktree was created; `git archive` exports were used).
- `neg-floor`, `neg-gate09`, `neg-compile` and the scratch `neg-target` directories are deleted; disk free returned to 20 GB.

## Known Stubs

None.

## Threat Flags

None. No source, test or endpoint changed. T-63-19 (repository tampering) is mitigated as recorded above; T-63-20 by the SHAs and verbatim output in the evidence file; T-63-21 by the single deleted scratch target.

## Next Phase Readiness

- 63-06 can cite this file for SEC-10 (GATE-09 boundary), SEC-11 (floor, ban, unlock-notify, busy timeout) and SEC-12 (migration history check).
- SEC-10 stays Pending until 63-06 records the Docker build evidence; SEC-11 and SEC-12 were already Complete from 63-03 and this plan adds their red-run evidence.
- The SEC-11 flagged assumption (floor removal alone is not red in `make deny`) remains an open owner decision, recorded in the evidence file.

## Self-Check: PASSED

- FOUND: .planning/phases/63-sqlx-0-9-msrv-1-94/63-NEGATIVE-RUNS.md (sections: Local sweep, runs a-j, Verification note (D-16), Flagged assumption (SEC-11), Compile-time negative runs)
- FOUND: commit 249506b, commit 9e2b1dc
- FOUND: no scratch tree or scratch target directory remains
