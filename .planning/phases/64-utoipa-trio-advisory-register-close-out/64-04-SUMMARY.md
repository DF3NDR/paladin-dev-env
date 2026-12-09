---
phase: 64-utoipa-trio-advisory-register-close-out
plan: 04
subsystem: security
tags: [cargo-audit, cargo-deny, rustsec, unsound, osv-scanner, serde_with, event-listener, rustix, scc, sec-17, d-12, d-13]

requires:
  - phase: 64-utoipa-trio-advisory-register-close-out
    provides: 64-OSV-ALERTS.md alert-to-crate mapping (plan 64-03) and the register guard behaviour (plan 64-02)
provides:
  - Three unsound warnings (event-listener RUSTSEC-2026-0221, rustix RUSTSEC-2026-0486, scc RUSTSEC-2026-0205) cleared by a lock-only bump, no register row
  - Standing unsound gate in .cargo/audit.toml and deny.toml, proven red on the pre-bump lock before green
  - OSV alert 23 (serde_with GHSA-7gcf-g7xr-8hxj) fixed by lockfile bump; alerts 24 and 25 fixed by the D-12 bump
  - Per-alert Disposition column in 64-OSV-ALERTS.md
affects: [64-07 D-15 owner checklist, every future make security / CI Security Audit run]

tech-stack:
  added: []
  patterns:
    - "Gate proven red on a pre-fix lock copy (cargo audit -f) and a pre-fix git archive export (cargo deny --manifest-path) before shown green"
    - "Unsound class denied in both tools: cargo-audit [output] deny, cargo-deny [advisories] unsound = all"

key-files:
  created:
    - .planning/phases/64-utoipa-trio-advisory-register-close-out/64-04-SUMMARY.md
  modified:
    - Cargo.lock
    - .cargo/audit.toml
    - deny.toml
    - .planning/phases/64-utoipa-trio-advisory-register-close-out/64-NEGATIVE-RUNS.md
    - .planning/phases/64-utoipa-trio-advisory-register-close-out/64-OSV-ALERTS.md

key-decisions:
  - "Gate wired through the two config files with no workflow edit, so make audit, make deny and both CI jobs pick it up"
  - "Alert 23 fixed with cargo update --precise 3.21.0 (the first fixed release) rather than the plain update to 3.25.0, which would add four new packages (darling 0.24, jiff-tzdb, jiff-tzdb-platform) to a dev-only transitive path"
  - "No SECURITY-EXCEPTIONS.md row, no ignore entry and no osv-scanner.toml: every warning and alert was cleared by a lockfile bump"

patterns-established:
  - "Prefer cargo update --precise to the first fixed release when the plain update would drag in new packages"

requirements-completed: [SEC-17]

duration: two sessions (tracer, then owner review, then Tasks 2 and 3)
completed: 2026-12-09
status: complete
---

# Phase 64 Plan 04: Unsound warnings, unsound gate and OSV alerts 23-25 Summary

**Three unsound-crate warnings and all three OSV alerts were cleared by lockfile bumps alone, and `make security` now fails on any new unsound advisory (cargo-audit `[output] deny` plus cargo-deny `unsound = "all"`), shown red on the pre-bump lock before green.**

## Commits

| Label | SHA | Subject |
|-------|-----|---------|
| BUMP_SHA | `bae2cdb` | fix(64-04): clear the event-listener, rustix and scc unsound warnings by lockfile bump (D-12) |
| GATE_SHA | `e2557ac` | build(64-04): fail make security on unsound advisories (D-13) |
| evidence | `f7053f7` | docs(64-04): record the unsound gate red and green runs |
| alert 23 | `65d8252` | fix(64-04): bump serde_with to 3.21.0 for OSV alert 23 (GHSA-7gcf-g7xr-8hxj) |
| dispositions | `2a52b21` | docs(64-04): record the OSV alert dispositions (D-14, D-16) |

`git merge-base --is-ancestor bae2cdb e2557ac` exits 0, so the gate never existed on a commit that still carried an unsound warning.

## Task 1 (tracer): lockfile bump, BUMP_SHA `bae2cdb`

**Before** (`cargo audit -n`): three `unsound` warnings, `event-listener` 5.4.1 (RUSTSEC-2026-0221), `rustix` 1.1.4 (RUSTSEC-2026-0486), `scc` 2.4.0 (RUSTSEC-2026-0205).

**Lock delta:**

| Package | Before | After |
|---------|--------|-------|
| `event-listener` | 5.4.1 | 5.4.2 (patched floor) |
| `rustix` | 1.1.4 | 1.1.6 |
| `serial_test`, `serial_test_derive` | 3.4.0 | 3.5.0 |
| `scc` | 2.4.0 | removed |
| `sdd` | 3.0.10 | removed |
| `concurrent-queue` | 2.5.0 | removed |

`pin-project-lite` was not touched (the yank is out of scope; D-13 covers unsound only). Only `Cargo.lock` changed.

**Pre-commit sequence on the BUMP_SHA tree, all exit 0:** `cargo audit -n` (0 unsound), `cargo check --locked --workspace --all-targets`, `cargo test --workspace` (8013 passed, 0 failed), `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo fmt --check`, `make api-surface` (unchanged), and the register guard (13 rows, 13 deny.toml entries, 4 audit.toml entries).

**Step 6 did not fire:** every bump cleared its warning, so no register row and no ignore entry was added.

**Tracer feedback gate:** the owner reviewed the tracer and replied "approved" before Tasks 2 and 3 started.

## Task 2: unsound gate, GATE_SHA `e2557ac`

- `.cargo/audit.toml`: `[output]` table with `deny = ["unsound"]` and `quiet = false` (`quiet` is required once an `[output]` table exists), with a comment block saying the gate covers the unsound class only and that a future unsound advisory a bump cannot clear needs a register row.
- `deny.toml` `[advisories]`: `unsound = "all"`, because cargo-deny's default unsound scope is workspace crates only.
- No file under `.github/workflows` changed (`git diff bae2cdb e2557ac --name-only -- .github/workflows` prints nothing). CI's bare `cargo audit` and `cargo deny check` read the two config files.

Evidence is in 64-NEGATIVE-RUNS.md, runs (c), (d), (e):

- **(c) red, cargo audit:** `cargo audit -n -f <pre-bump Cargo.lock>` with the gate config exits 1 with `error: 3 denied warnings found!`. The unmaintained notices and the yanked `pin-project-lite` stay warnings.
- **(d) red, cargo deny:** on a `git archive bae2cdb^` export carrying the gate `deny.toml`, `cargo deny --locked check advisories` prints three `error[unsound]` diagnostics (scc, event-listener, rustix) and exits 1; the yanked crate stays `warning[yanked]`.
- **(e) green on the gate tree:** `cargo audit -n` exit 0 (9 allowed warnings: 8 unmaintained, 1 yanked, 0 unsound), `cargo deny check` exit 0, `make security` exit 0, register guard exit 0, `make check-workflow-suppressions` exit 0 (one `cargo audit` invocation), and both script test suites pass (21 and 27 assertions).

## Task 3: OSV alert dispositions

| Alert | Advisory | Crate | Disposition | Commit |
|-------|----------|-------|-------------|--------|
| 23 | GHSA-7gcf-g7xr-8hxj | `serde_with` 3.20.0 to 3.21.0 | fixed, branch (b) lockfile bump | `65d8252` |
| 24 | RUSTSEC-2026-0205 | `scc` 2.4.0, removed from the lock | fixed | `bae2cdb` |
| 25 | RUSTSEC-2026-0221 | `event-listener` 5.4.1 to 5.4.2 | fixed | `bae2cdb` |

**Alert-23 branch taken: (b).** `serde_with` is transitive only (`testcontainers 0.24.0` -> `bollard` / `bollard-stubs` -> `serde_with`, dev-dependency of `paladin-ai`); no manifest names it. A newer in-range release exists (latest 3.25.0), so the fix is a lockfile bump and no governing row was needed. No review date was chosen, because nothing was governed.

`cargo audit` and `cargo deny` cannot see this GHSA (no RUSTSEC alias), so `make security` is neutral to alert 23. The fix is evidenced by the locked version leaving the affected range `>= 2.3.0, < 3.21.0`, recorded in 64-OSV-ALERTS.md. `osv-scanner` is not installed in this sandbox, so the re-scan itself is for CI or the owner to confirm.

No `osv-scanner.toml` exists, and `grep -cE 'RUSTSEC-2026-0(221|486|205)' deny.toml .cargo/audit.toml` returns 0 for both files. 64-OSV-ALERTS.md gained the `Disposition` column and a dispositions section with a `Dismissal comment for D-15` line per alert. Because every alert is fixed rather than governed, each line says no dismissal and no register row is needed.

Pre-commit sequence on the `65d8252` tree, all exit 0: `cargo check --locked --workspace --all-targets`, `cargo test --workspace` (8013 passed, 0 failed), `cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `make api-surface` (unchanged), `make security`, and the register guard.

## Deviations from Plan

### Auto-fixed / judgement calls

**1. [Rule 3 - Blocking-adjacent choice] Alert 23 bumped with `--precise 3.21.0`, not a plain update**
- **Found during:** Task 3, branch (b)
- **Issue:** the plan's command `cargo update -p serde_with@3.20.0` would move to 3.25.0 and add four new packages (`darling` 0.24 replacing 0.23, `jiff-tzdb` twice, `jiff-tzdb-platform` twice) to a dev-only transitive path. The plan's threat T-64-SC calls for a minimal, named dependency delta.
- **Fix:** `cargo update -p serde_with@3.20.0 --precise 3.21.0`, the first fixed release. Only `serde_with` and `serde_with_macros` move; cargo also re-resolved `ahash`'s existing `getrandom 0.3.4` edge (both getrandom versions were already locked, so no new package).
- **Files modified:** `Cargo.lock`
- **Commit:** `65d8252`

### Other notes

- Run (d) used `--locked` on the scratch tree. cargo-deny 0.22.3 has no `--disable-fetch` for `check`; the advisory database was the local clone (1629 advisories, not fetched).
- No disk-space problem occurred; `cargo clean` and incremental-cache deletion were not needed.
- The test run printed three proxy refusals to `api.openai.com` (the sandbox proxy blocks that host). No test failed.

Otherwise the plan was executed as written.

## Known Stubs

None.

## Threat Flags

None. No new network endpoint, auth path, file access pattern or schema was introduced; the plan changed a lockfile and two advisory-config files.

## Self-Check: PASSED

- `.planning/phases/64-utoipa-trio-advisory-register-close-out/64-NEGATIVE-RUNS.md` and `64-OSV-ALERTS.md` exist; `grep -c 'Disposition'` in the latter is 4.
- Commits `bae2cdb`, `e2557ac`, `f7053f7`, `65d8252`, `2a52b21` are all on `claude/inspiring-rubin-pf3kvg` (`git log` lists each).
- `git show --name-only --format=` shows `bae2cdb` touches only `Cargo.lock`, `e2557ac` only `.cargo/audit.toml` and `deny.toml`, `65d8252` only `Cargo.lock`.
- `grep -c '^name = "scc"$' Cargo.lock` returns 0; `serde_with` and `serde_with_macros` are 3.21.0; `event-listener` is 5.4.2.
- `test ! -e osv-scanner.toml` succeeds; `make security` and `./scripts/check-advisory-register.sh` exit 0.
