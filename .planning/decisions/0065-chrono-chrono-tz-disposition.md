# ADR-0065: chrono stays on 0.4.x under a governed exception; chrono-tz gets one timeboxed replacement spike

## Status

Accepted (amended 2026-12-08)

**Date:** 2026-12-02

**Phase:** 59 (Owner Decisions & Gate Repair), plan 59-01; spike executed by Phase 64 (SEC-16).

## Context

`chrono` is a direct dependency of every workspace crate. The workspace date-time type underlies
`Entity` timestamps in `paladin-core`, serde formats, `sqlx` column mapping and the OpenAPI schema.
Two advisories mark the family unmaintained, with no patched release listed for either:

- **RUSTSEC-2026-0543** (`chrono`, unmaintained). The register row in `SECURITY-EXCEPTIONS.md`
  currently defers the choice between a governed long-term exception and a migration to `jiff` or
  `time` to "the v0.12.0 milestone".
- **RUSTSEC-2026-0555** (`chrono-tz`, unmaintained). `chrono-tz` is used only by
  `crates/paladin-storage/src/cron.rs` (the `RunCron` type holds a `chrono_tz::Tz`, and
  `parse_run_cron` parses the timezone with `chrono_tz::Tz::from_str`).

Facts that bound the choice, verified in the Phase 59 research:

- The current `croner` requirement is 2.2 (`Cargo.toml`: `croner = "2.2"`). `croner` 5.0.1 offers
  `chrono` and `jiff` as optional features (`default = ["std", "chrono"]`, `jiff ^1.0.1`), so a
  replacement for `chrono-tz` is `croner` 5 with `jiff`. That is a three-major jump, which is the
  spike's real cost.
- `sqlx-core` 0.9.1 still carries optional `chrono` and `time` support, so the database layer does
  not force a date-time library change.
- Timestamps are persisted as RFC 3339 text in SQLite. Changing the workspace date-time type would
  touch every crate and put that persisted format at risk. That hazard is why no wider migration is
  proposed here.

The owner decided the disposition at scoping on 2026-12-02 (D-02, D-20, D-21, D-22) and it is not
re-opened.

Out of scope: the `sqlx` 0.9 move (a separate phase), the MSRV decision (ADR-0064) and the `rmcp`
pin policy (ADR-0066).

## Decision

1. **`chrono` stays on 0.4.x under the governed unmaintained-crate exception (D-02).** The
   RUSTSEC-2026-0543 register row keeps `chrono` as a long-term exception rather than a scheduled
   migration. The row's `revisit_condition` carries three event triggers; the decision is
   re-opened when any one occurs:
   - a maintained fork or successor release is announced;
   - a vulnerability-class advisory lands against `chrono`;
   - `sqlx`, `croner` or another direct dependency drops chrono.

   The row also carries a plain `review_date` about six months out, so the date guard forces a look
   if none of the events happens. Plan 59-02 sets that date in the register row; this ADR fixes
   only the rule.

2. **This ADR does not commit any future milestone to leaving `chrono` (D-20).** Only the three
   event triggers and the review date re-open the question. Nothing here schedules a migration.

3. **The `croner` 5 + `jiff` spike in `cron.rs` runs in Phase 64 under a timebox of one plan, one session, with a hard stop (D-21).** If the replacement is not green by the end of that plan,
   the fallback exception is written and the spike branch is dropped. There is no second attempt in
   v0.12.0.

4. **The spike is taken only if it is behaviour-identical (D-22).** All of these must hold:
   - `chrono-tz` leaves `Cargo.lock`;
   - `cargo clippy -- -D warnings` is clean;
   - the existing `cron.rs` tests pass unchanged;
   - DST-gap and DST-overlap cases and unknown-timezone input map to the same typed
     `CronParseError` variants as today;
   - no public signature changes (`cron_field_count`, `parse_run_cron`, `RunCron::next_after` and
     `CronParseError` keep their shapes).

   Anything less falls back to the governed exception for RUSTSEC-2026-0555 with a stale-tzdata
   note (the bundled IANA database ages without a maintainer to refresh it). Falling back is a
   valid outcome, not a failure.

   Amended 2026-12-08 by Phase 64 (D-08): a DST-pin difference goes to the owner; see "Phase 64 amendment (2026-12-08)" below.

## Considered Options

- **Migrate the whole workspace to `jiff` or `time` now.** Rejected: every crate is touched, the
  persisted RFC 3339 text format is put at risk, and `sqlx` 0.9.1 and `utoipa` still integrate
  with `chrono`, so the migration would fight the ecosystem for a notice that is not a
  vulnerability.
- **Keep `chrono-tz` with no spike.** Rejected by D-02: `chrono-tz` has a single consumer
  (`cron.rs`) and a credible replacement path through `croner` 5, so one bounded attempt is worth
  making before accepting a second long-term exception.
- **Leave the register's "decide in v0.12.0" wording as the plan.** Rejected: that wording defers
  the decision without a trigger, which is the drift ADR-0024's governance exists to prevent.

## Consequences

- The RUSTSEC-2026-0543 row's `why_not_fixable` and `revisit_condition` are rewritten to match
  this ADR (plan 59-02, SEC-18); the row no longer names the v0.12.0 milestone as the decision
  point.
- Phase 64 opens with fixed terms: a one-plan timebox, a pass bar, and a pre-authorised fallback.
  The planner does not re-decide any of it.
- If the spike succeeds, RUSTSEC-2026-0555 leaves the register and `chrono-tz` leaves
  `Cargo.lock`; `chrono` itself stays. If it falls back, the row stays with a stale-tzdata note and
  the next look is the review date.
- A reader of the register can no longer mistake the `chrono` exception for a promise to migrate.
- Phase 64 (D-08) softens decision 4 for DST-pin differences only: the owner sees them before any fallback.

## Phase 64 amendment (2026-12-08)

**(Amended by Phase 64, dated 2026-12-08, citing 64-CONTEXT.md D-08; the owner made this decision on 2026-12-08):**
The DST pin tests that plan 64-01 added to `crates/paladin-storage/src/cron.rs` (test names prefixed
`dst_pin_`) are the D-08 set. They record what `croner` 2.2.0 with `chrono-tz` 0.10.4 do today,
quirks included, and were committed before any `croner`, `chrono-tz` or `jiff` dependency moved. If
`croner` 5 with `jiff` gives a different answer for any of them, the spike pauses and the differing
cases are shown to the owner. The owner then chooses between accepting the new behaviour, recorded
as a `MIGRATION.md` 12.1 behavioural-change row, and falling back to the governed exception for
RUSTSEC-2026-0555.

This replaces decision 4's fall-back-without-asking for DST-gap and DST-overlap differences only.
Every other clause of decision 4 still falls back without asking: `chrono-tz` leaves `Cargo.lock`,
`cargo clippy -- -D warnings` is clean, the existing `cron.rs` tests and the `pin_` tests (unknown
timezone input and the `NoNextOccurrence` mapping) pass unchanged, unknown-timezone input and the
typed `CronParseError` mapping are unchanged, and no public signature changes. Decision 3's
one-plan, one-session timebox and its rule of no second attempt in v0.12.0 are unchanged.

Reversibility is costly. Accepting changed DST behaviour alters when persisted cron triggers fire for
existing deployments, and undoing it means reverting the dependency and re-adding `chrono-tz`.

## Code Locations

- `crates/paladin-storage/src/cron.rs` (the spike's only source file)
- `Cargo.toml` (`croner`, `chrono-tz`, `chrono` workspace entries)
- `SECURITY-EXCEPTIONS.md` (rows RUSTSEC-2026-0543 and RUSTSEC-2026-0555)
- `.planning/decisions/0024-rustsec-exception-governance.md` (the register schema these rows follow)
