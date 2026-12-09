---
phase: 64-utoipa-trio-advisory-register-close-out
reviewed: 2026-12-09T00:00:00Z
depth: standard
files_reviewed: 5
files_reviewed_list:
  - .cargo/audit.toml
  - crates/paladin-storage/src/cron.rs
  - crates/paladin-web/CHANGELOG.md
  - crates/paladin-web/Cargo.toml
  - crates/paladin-web/openapi.json
findings:
  critical: 0
  warning: 2
  info: 2
  total: 4
status: issues_found
---

# Phase 64: Code Review Report

**Reviewed:** 2026-12-09
**Depth:** standard
**Files Reviewed:** 5
**Status:** issues_found

## Summary

Reviewed `git diff 137eb65..HEAD` for the five files. I also checked behaviour by running things, not only by reading the diff.

- **cron.rs DST pin tests.** `cargo test -p paladin-storage --lib cron::` passes 23 of 23. I recomputed the UTC expectations by hand for the Berlin, New York and Lord Howe cases. They are correct.
- **audit.toml gate.** `cargo audit --no-fetch` (cargo-audit 0.23.0) exits 0 on the current lock. It reports 9 allowed warnings: 8 unmaintained and 1 yanked, with no unsound advisory. As a negative control I swapped `deny = ["unsound"]` for `deny = ["unmaintained"]` in a scratchpad copy of the config and passed it with `-c`. That run exited 2, so the `[output] deny` table is parsed and does gate.
- **Manifest and lock.** `Cargo.lock` carries utoipa 6.0.0, utoipa-axum 0.3.0, utoipa-swagger-ui 10.0.2 and zip 9.4.1. No stray utoipa 5 remains, and `crates/paladin-web/src` has no diff.
- **openapi.json.** The nine hunks are pure member reorders of nullable `oneOf` lists (null moved last), which is semantically equivalent. `cargo test -p paladin-web --lib openapi` passes 12 of 12, including `openapi_matches_committed_baseline`.

No bugs or security defects were found. The findings below are a documentation-convention gap and test-intent concerns.

## Warnings

### WR-01: paladin-web CHANGELOG entry hides a breaking change under plain "Changed"

**File:** `crates/paladin-web/CHANGELOG.md:10-13`
**Issue:** The entry says consumers that name `OpenApiRouter`, `OpenApi` or `ToSchema` through `paladin-web` "move their own `utoipa` and `utoipa-axum` to match". That is a compile-time break for downstream code. The same phase registers it in `MIGRATION.md` 12.2 and 12.3, and item 14 of the migration checklist covers it. Every other breaking change in the paladin-web and root changelogs is flagged `**BREAKING ...**` (for example `CHANGELOG.md:274-278`, and `crates/paladin-web/CHANGELOG.md:170`). Readers who scan for BREAKING will miss this one. The `semver` / migration gate keys on the MIGRATION table, so this is a changelog-convention gap only.
**Fix:** Prefix the bullet, for example: `- **BREAKING (paladin-web): utoipa 5.5.0 to 6.0.0, utoipa-axum 0.2.0 to 0.3.0 and utoipa-swagger-ui 9.0.2 to 10.0.2 ...` and keep the `MIGRATION 12.2, 12.3, 12.8` reference. The paladin-web version is still 0.11.1, so the entry stays under Unreleased.

### WR-02: Pin tests lock in schedule-correctness defects without flagging them as defects

**File:** `crates/paladin-storage/src/cron.rs:279-305, 365-382`
**Issue:** Three tests assert behaviour that is a real defect for operators.
- `dst_pin_berlin_fall_overlap_hourly_skips_repeated_hour` and `dst_pin_berlin_fall_overlap_every_15_minutes` pin a full hour with no fires: `*/15` produces nothing between 00:45Z and 02:00Z, and a `0 * * * *` schedule skips 01:00Z.
- `dst_pin_apia_skipped_day_is_invalid` pins `next_after` returning `CronParseError::Invalid` rather than skipping the day.

The comments say "Quirk pinned as it is" and name D-08. The test names and assertions do not mark these as known-wrong behaviour. A future maintainer who sees red after a croner bump could "fix" the test by updating the expected values without escalating, which is the opposite of the D-08 intent. The comment in the hourly test also cites "croner 5.0.1 gives 01:00Z", a claim the register says could not be verified (the croner issue tracker was unreachable, HTTP 403 in the SEC-16 outcome).
**Fix:** Add a short `// KNOWN DEFECT (D-08): ...` line to each of the three tests, and an ignorable marker such as a `known_defect` segment in the test name or a pointer to ADR-0065. Drop or soften the unverifiable "croner 5.0.1 gives 01:00Z" sentence, or cite where it was measured.

## Info

### IN-01: Yanked crates stay warning-only under the new gate

**File:** `.cargo/audit.toml:44-50`
**Issue:** `deny = ["unsound"]` is deliberately narrow (D-13). The current audit run reports `pin-project-lite` as yanked and still exits 0. That is by design and documented in the new comment. Note that a yanked release in the lock is never gated by `make audit` or the CI Security Audit job.
**Fix:** None required. Optionally add `"yanked"` to `deny` once the yanked `pin-project-lite` is cleared. Otherwise record the intent in `SECURITY-EXCEPTIONS.md` so the gap is not mistaken for coverage.

### IN-02: Helper comment in cron.rs mixes two pin-prefix conventions

**File:** `crates/paladin-storage/src/cron.rs:262-264, 359`
**Issue:** `dst_pin_` and `pin_` prefixes carry different escalation rules ("goes to the owner" versus "falls back without asking"). The rule is written only in two inline comments, not near the helpers or the module header. A reader adding a new pin test has no single place to learn which prefix to use.
**Fix:** Move the two-line convention into the `mod tests` doc comment.

---

_Reviewed: 2026-12-09_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
