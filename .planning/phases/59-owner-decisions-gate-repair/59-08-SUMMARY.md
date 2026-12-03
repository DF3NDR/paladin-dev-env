---
phase: 59-owner-decisions-gate-repair
plan: 08
subsystem: security-governance
tags: [rustsec, advisory-register, gate, cargo-lock, review-date, shell-guard, adr-0024]
status: complete

requires:
  - phase: 59
    provides: "Plan 59-02 re-dated all 23 register rows to ISO dates later than 2026-12-02, so the date clause is green on arrival"
provides:
  - "scripts/check-advisory-register.sh with ADVISORY_REGISTER_ROOT and ADVISORY_REGISTER_TODAY seams"
  - "CLAUSE5: review_date must be a plain ISO real calendar date not earlier than today (UTC); 30-day ::warning"
  - "CLAUSE4: fails when every locked version of a row's crate is inside its patched or unaffected range; fail-closed comparator"
  - "patched and unaffected arrays on all 23 register rows, copied from RustSec [versions]"
  - "tests/scripts/check-advisory-register_test.sh, 27 assertions, picked up by make test-shell-guards"
  - "ADR-0024 amended 2026-12-02 (Phase 59)"
affects: [59-11, 60-rmcp-migration, 63-msrv-and-sqlx, 64-utoipa-register-close-out]

tech-stack:
  added: []
  patterns:
    - "Offline range data lives in the register, copied from the advisory, so the guard needs no advisory-db"
    - "Every-locked-version rule for multi-version crates; verdict independent of lock order"
    - "Unreadable requirement is a named failure, never a skip"

key-files:
  created:
    - tests/scripts/check-advisory-register_test.sh
  modified:
    - scripts/check-advisory-register.sh
    - SECURITY-EXCEPTIONS.md
    - .planning/decisions/0024-rustsec-exception-governance.md

key-decisions:
  - "Register rows carry patched and unaffected arrays (RESEARCH Open Question 1 / A3 taken); costly, not one-way"
  - "A review_date is red only when earlier than today (UTC); the review date itself is green; 0 to 30 days ahead warns"
  - "A prerelease sorts below its release; a bare version or any operator outside >=, >, <=, <, =, ^, ~ raises"

requirements-completed: [GATE-06]

duration: ~35min
completed: 2026-12-02
---

# Phase 59 Plan 08: Advisory Register Guard Teeth Summary

**The register guard now fails on a locked version already inside a row's patched range (CLAUSE4) and on a passed or non-ISO review date (CLAUSE5), is covered by a 27-assertion planted-defect harness, and is green on the real register.**

## Performance

- **Tasks:** 2 of 2 (Task 1 was the tracer)
- **Files:** 1 created, 3 modified. `deny.toml`, `.cargo/audit.toml`, `Cargo.toml` and `Cargo.lock` are unchanged.

## Accomplishments

- Task 1 (tracer): seams `ADVISORY_REGISTER_ROOT` and `ADVISORY_REGISTER_TODAY` (a non-ISO value is the named failure `BAD_TODAY`), `parse_review_date`, CLAUSE5 with `CLAUSE5_REVIEW_DATE_INVALID` and `CLAUSE5_REVIEW_DATE_PASSED`, a `::warning title=Advisory review due` on stderr for a date 0 to 30 days out, and the new harness. Tracer gate (auto mode): `<verify>` re-run after the commit, exit 0, so expansion proceeded.
- Task 2: `patched` / `unaffected` on all 23 rows, tomllib parse of every `[[package]]` in `Cargo.lock`, `_ver` and `satisfies`, CLAUSE4, harness cases, register prose (thirteen fields, five clauses), ADR-0024 amendment.
- Real tree: `make check-advisory-register` exits 0 on the real clock; with `ADVISORY_REGISTER_TODAY=2027-01-01` it is also green (two rmcp rows warn); with `2027-01-16` the two rmcp rows go red with `CLAUSE5_REVIEW_DATE_PASSED`.

## Task Commits

1. Task 1 (tracer): `76f2197` - seams, CLAUSE5 and the new harness
2. Task 2: `91c3ac2` - patched / unaffected schema, CLAUSE4 comparator, ADR-0024 amendment

## Red-first runs (D-04)

- **Task 1**, harness run against the unmodified guard (it ignores both seams): 7 of 12 assertions failed. The failing ones were past date, free text, `2026-02-30`, empty string, day-after, non-ISO TODAY and the warning case. After the CLAUSE5 change all 12 passed.
- **Task 2**, new CLAUSE4 cases run against the Task 1 guard with the register unchanged: `rmcp 3.12.0`, both `quick-xml` patched (forward order), both patched (reversed order) and `unaffected` all returned exit 0 instead of red, and the harness stopped at the first `set_field RUSTSEC-2026-0457 patched` because the key did not exist. After the register and guard change all 27 assertions passed.

## Patched / unaffected re-check against RustSec (T-59-22)

All 23 advisories were fetched read-only from `https://raw.githubusercontent.com/rustsec/advisory-db/main/crates/<crate>/<id>.md` on 2026-12-02 (HTTP 200 for every one) and the `[versions]` table was parsed with tomllib. **No value differed** from the RESEARCH table. Values written: rsa `>= 0.10.0`; lopdf `>= 0.42.0`; both quick-xml `>= 0.41.0`; zip 0367, 0368, 0369, 0429 `>= 9.0.0`; zip 0545 `>= 9.0.0` with unaffected `< 0.6.0`; zip 0548 `>= 9.0.5`; rmcp 0457 `>= 3.7.0` with `< 2.0.0`; rmcp 0462 `>= 3.9.0` with `< 0.2.0`; libsqlite3-sys `>= 0.39.0` with `< 0.6.0`; tokio-tar and the nine unmaintained rows `[]` (tokio-tar has no `informational` flag but its `patched` is `[]`, so CLAUSE4 skips it).

## Decisions Made

- `patched` and `unaffected` live in the register, not in `deny.toml` / `.cargo/audit.toml` (A3). Removing the two keys later is a register edit plus a guard edit.
- `^` and `~` accept partial bounds (`^1.2`); the comparison operators and `=` require a full `MAJOR.MINOR.PATCH`. A bare version with no operator raises, so a requirement cannot silently read as "not patched".
- The comparator evaluates every comma clause even after one fails, so a malformed later clause cannot hide behind an early false.
- The CLAUSE4 failure message lists locked versions sorted by version, so reversed lock order produces byte-identical output.
- Prerelease matching is plain SemVer precedence, not Cargo's "a prerelease only matches a comparator that names one" rule. `0.10.0-rc.18` is below `>= 0.10.0` (the case the plan requires); a prerelease of a version above a bound counts as meeting that bound. This errs towards red, which is the safe side for a guard.

## Verification

- `bash tests/scripts/check-advisory-register_test.sh`: 27 assertions passed.
- `make check-advisory-register`: exit 0, 23 rows against 23 `deny.toml` and 14 `.cargo/audit.toml` entries.
- `make test-shell-guards`: exit 0. `make check-gates`: exit 0.
- Direct comparator check (not committed): caret, tilde, conjunction, prerelease identifiers and seven malformed requirements, all as expected.
- `grep -c '^patched = '` and `grep -c '^unaffected = '` on `SECURITY-EXCEPTIONS.md` both 23.
- `git diff --stat -- deny.toml .cargo/audit.toml Cargo.toml Cargo.lock` empty.
- Not run here: `make security` and `shellcheck` (cargo-audit, cargo-deny, shellcheck are not installed in this container). `bash -n` passes on the guard. CI's Security Audit and License & Dependency Policy jobs are that measurement.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Date regex accepted non-ASCII digits**
- **Found during:** Task 1, after the first green run
- **Issue:** `\d` in a Python `str` pattern matches Unicode digits, so a non-ASCII-digit string could pass the "plain ISO" check before `date.fromisoformat` ran.
- **Fix:** compile with `re.ASCII`.
- **Commit:** 76f2197

**2. [Rule 1 - Bug] Early return could hide a malformed later clause in `satisfies`**
- **Found during:** Task 2, before the first green run
- **Issue:** returning False on the first failing clause would let `">= 1.0, => 2"` pass the requirement syntax check, contrary to "never a skip".
- **Fix:** parse every clause, combine results at the end.
- **Commit:** 91c3ac2

### Plan statements adjusted

- Task 2 lists `patched = ["=> 1.0"]` and a locked-version-inside-`unaffected` case; both are in the harness. I also added an unparseable `unaffected` case, an unparseable locked version case, a missing `unaffected` key case, a combined empty-`review_date` plus missing-`patched` case, and a `rsa 0.10.0` release case (red) to pair with the `-rc.18` case (green). 27 assertions in total against the plan's minimum of about 20.
- The harness helper `set_lock` appends the rewritten crate blocks at the end of `Cargo.lock`, so the argument order is the lock order. This is what makes the reversed-order cases meaningful.
- The GATE-06 "concurrency" truth is `verification: backstop`: the guard is read-only and keeps no shared state, which the idempotency case demonstrates for sequential runs. No concurrent-run test was added.

**Total deviations:** 2 auto-fixed (both Rule 1), 0 architectural.

## Issues Encountered

- A first attempt to splice harness cases with a nested heredoc failed because the inner `PY` terminator ended the outer heredoc. Nothing was written; the cases were then added with the Edit tool.

## Known Stubs

None.

## Threat Flags

None. The guard is read-only, adds no network endpoint and no auth path.

## Next Phase Readiness

- Phase 60 (rmcp) moves the lock above `>= 3.7.0` and `>= 3.9.0`; the guard will then go red until the two rmcp rows are deleted in the same commit, which is the ADR-0066 enforcement (D-09). The rows are dated 2027-01-15 and begin warning on 2026-12-16.
- Phases 63 and 64 are enforced the same way for rsa, libsqlite3-sys and the six zip rows. Note the rsa row: if Phase 63 resolves `rsa 0.10.0-rc.18` rather than a release, the row correctly stays.
- Plan 59-11 should record the CI `Security Audit` and `License & Dependency Policy` results as the `make security` measurement.

## Self-Check: PASSED

- FOUND: tests/scripts/check-advisory-register_test.sh (executable), scripts/check-advisory-register.sh, SECURITY-EXCEPTIONS.md, .planning/decisions/0024-rustsec-exception-governance.md
- FOUND: script contains `ADVISORY_REGISTER_ROOT`, `ADVISORY_REGISTER_TODAY`, `CLAUSE5_REVIEW_DATE_PASSED`, `CLAUSE5_REVIEW_DATE_INVALID`, `CLAUSE4_PATCHED`, `CLAUSE4_BAD_REQUIREMENT`, `def satisfies`, `def _ver`
- FOUND: ADR-0024 contains `Amended 2026-12-02 (Phase 59)`
- FOUND commits: 76f2197, 91c3ac2
