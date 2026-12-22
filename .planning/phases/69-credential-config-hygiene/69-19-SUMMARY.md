---
phase: 69-credential-config-hygiene
plan: 19
subsystem: config
tags: [notifications, settings-default, migration-guide, gap-closure]

requires:
  - phase: 69-credential-config-hygiene
    provides: "69-09 typed notification refusal and notifications_opted_in (D-15, D-20); 69-18 rustdoc fixes that let make doc-check pass"
provides:
  - "Settings::default() carries notifications: None, so a programmatic default Settings is not an opt-in"
  - "MIGRATION M-B-94, 12.8 item 42 and the CHANGELOG describe the new default and the real start-up order of the refusal"
  - "Decision D-22; FA-69-09-a marked decided in the phase records; the ordering half of WR-02 recorded as still open"
affects: [phase-69-verification, phase-71-docs]

tech-stack:
  added: []
  patterns:
    - "A programmatic default must not carry an enabled feature block: an opt-in rule reads the raw field"

key-files:
  created:
    - .planning/phases/69-credential-config-hygiene/69-19-SUMMARY.md
  modified:
    - src/config/settings.rs
    - src/config/setup/service_runner.rs
    - MIGRATION.md
    - CHANGELOG.md
    - .planning/phases/69-credential-config-hygiene/69-CONTEXT.md
    - .planning/phases/69-credential-config-hygiene/69-VERIFICATION.md
    - .planning/phases/69-credential-config-hygiene/69-09-PLAN.md
    - .planning/phases/69-credential-config-hygiene/69-09-SUMMARY.md
    - .planning/phases/69-credential-config-hygiene/69-17-SUMMARY.md

key-decisions:
  - "D-22 (owner, 2026-12-22, UAT test 4): Settings::default() carries notifications: None, so a programmatic default is not a notifications opt-in; NotificationConfig::default().enabled stays true and notifications_opted_in keeps its logic (D-15, D-20 stand). Closes FA-69-09-a."

patterns-established: []

requirements-completed: [HYG-09]

coverage:
  - id: D1
    description: "Settings::default() has no notifications block, is not an opt-in, and gets a service from notification setup"
    requirement: HYG-09
    verification:
      - kind: unit
        ref: "src/config/setup/service_runner.rs#notification_opt_in::default_settings_carry_no_block"
        status: pass
      - kind: unit
        ref: "src/config/setup/service_runner.rs#notification_opt_in::default_settings_are_not_an_opt_in"
        status: pass
      - kind: unit
        ref: "src/config/setup/service_runner.rs#notification_opt_in::default_settings_boot_with_a_service"
        status: pass
    human_judgment: false
  - id: D2
    description: "An explicit opt-in is still refused, and the resolved notification configuration of a default Settings is unchanged"
    requirement: HYG-09
    verification:
      - kind: unit
        ref: "src/config/setup/service_runner.rs#notification_opt_in::default_settings_with_env_opt_in_are_refused"
        status: pass
      - kind: unit
        ref: "src/config/setup/service_runner.rs#notification_opt_in::default_settings_resolve_to_the_default_notification_config"
        status: pass
    human_judgment: false
  - id: D3
    description: "MIGRATION M-B-94, 12.8 item 42 and the CHANGELOG tell an upgrader the new default, what to use instead of the raw field, and when the refusal happens"
    requirement: HYG-09
    verification:
      - kind: other
        ref: "make check-gates; greps for the retired wording (0 hits) and for notifications: None"
        status: pass
    human_judgment: true
    rationale: "The gates check the register and the version strings, not whether the upgrade text is accurate and clear. The start-up order was compared by reading run_services; no test asserts it."
  - id: D4
    description: "Phase records point to D-22 and 69-19, and keep the start-up ordering half of WR-02 open"
    requirement: HYG-09
    verification:
      - kind: other
        ref: "grep for D-22 in the five records; gsd-tools frontmatter.get on 69-VERIFICATION.md (status human_needed, 4 items)"
        status: pass
    human_judgment: true
    rationale: "Presence is checked by grep; that no record presents WR-02 as fully resolved is a reading judgment."

duration: 19min
completed: 2026-12-22
status: complete
---

# Phase 69 Plan 19: Default Settings Is Not a Notifications Opt-In Summary

**`Settings::default()` now carries `notifications: None`, so notification setup no longer refuses an embedder who asked for nothing; an explicit `enabled: true` or `APP_NOTIFICATIONS_ENABLED=true` is still refused.**

## Performance

- **Duration:** about 19 min, including the wait at the Task 1 checkpoint
- **Started:** 2026-12-22T20:15:51Z
- **Completed:** 2026-12-22T20:35:21Z
- **Tasks:** 3 of 3
- **Files modified:** 9, plus this summary

## Accomplishments

- G-69-4 closed: the `Settings::default()` half of review WR-02 (FA-69-09-a) is decided as D-22 and implemented.
- MIGRATION M-B-94 no longer says the refusal happens before any service is built; it names the services already started by then.
- The combined tree of 69-18 and 69-19 passed every gate listed below.

## Task Commits

1. **Task 1: A programmatic default Settings gets through notification setup** - `544b91fa` (fix)
2. **Task 2: MIGRATION and CHANGELOG describe the new default and the real start-up order** - `60229a87` (docs)
3. **Task 3: The records stop calling FA-69-09-a open, and the whole tree passes the gates** - `d9cf9296` (docs)

Task 1 was the tracer. Its `checkpoint:human-verify` was approved (relayed by the orchestrator), and a continuation agent ran Tasks 2 and 3. RED and GREEN are in the one Task 1 commit, as the task's step 4 asked.

## RED run (Task 1)

The five new tests on `addf8e0f`, before the change: exit 101, `52 passed; 3 failed`.

- `default_settings_carry_no_block`: `assertion failed: Settings::default().notifications.is_none()`
- `default_settings_are_not_an_opt_in`: `assertion failed: !notifications_opted_in(&Settings::default(), &lookup_over(&[]))`
- `default_settings_boot_with_a_service`: `got: Some(ChannelAdaptersNotWired)`

The two controls passed (`default_settings_with_env_opt_in_are_refused`, `default_settings_resolve_to_the_default_notification_config`).

GREEN on the committed Task 1 content: `cargo test -p paladin-ai --offline --features notifications --lib -- config::setup config::notifications config::settings config::user_config` exit 0, 55 passed; clippy `-D warnings` with and without `--features notifications` exit 0. `cargo fmt --all --check` exited 1 first (one `assert_eq!`), then 0 after `cargo fmt --all`, with both verify commands re-run.

## Gate results (final tree)

Run on the tree with the content of all three tasks (Task 3 records not yet committed).

| Command | Result |
|---------|--------|
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | exit 0 |
| `test ! -e database.db && cargo test --workspace --lib --bins` | exit 0, 6146 passed, 0 failed |
| `cargo test --workspace --lib --no-default-features --features notifications` | exit 0, 6149 passed, 0 failed; the five new tests are `ok` |
| `make doc-check` | exit 0 |
| `make check-api-examples` | exit 0, 105 entry points |
| `make api-surface` | exit 0, unchanged, no baseline refresh |
| `make check-gates` | exit 0 (also run at Task 2) |
| `make security` | exit 0; `cargo audit` reports 9 allowed warnings (8 unmaintained, 1 yanked); `cargo deny` advisories, bans, licenses and sources ok |
| frontmatter check on `69-VERIFICATION.md` | exit 0 (`human_needed`, 4 items) |
| `cargo test --workspace` (asked by `CLAUDE.md`, beyond the plan) | exit 0, 8540 passed, 0 failed, 232 ignored |

The agent proxy rejected 9 connections to `api.openai.com` (HTTP 403) during the gate run. Every command exited 0. Which test opened them was not identified.

**Not run:** `make test-all`, the Docker integration targets (no Docker daemon), `make coverage`, `make check-semver`, and the separate `cargo check` and `cargo build` steps of the `notifications` leg in `feature-flags.yml` (its test command ran). No CI run exists for these commits, which are not pushed.

## Files Created/Modified

- `src/config/settings.rs` - `Settings::default().notifications` is `None`; doc comment on the field
- `src/config/setup/service_runner.rs` - five tests on a plain `Settings::default()`; one sentence in the docs of `notifications_opted_in`
- `MIGRATION.md` - M-B-94 and 12.8 item 42 corrected in place
- `CHANGELOG.md` - Unreleased, Changed entry corrected in place
- `69-CONTEXT.md` - decision D-22
- `69-VERIFICATION.md` - `resolution:` on the fourth human item and a post-verification note
- `69-09-PLAN.md`, `69-09-SUMMARY.md`, `69-17-SUMMARY.md` - FA-69-09-a marked decided

## Decisions Made

D-22 (see `key-decisions`). The owner made it at UAT test 4; this plan implemented it.

## Deviations from Plan

No deviation rule was applied. Small departures from the plan text:

- The resolve test also asserts `retry_delay_seconds`, `enable_delivery_tracking` and `global_rate_limit_per_minute`.
- `make api-surface` was also run before the Task 1 commit.
- M-B-94's required action says "assign `Some(..)` with a `NotificationConfig` to the field" (the field is an `Option`), where the plan says "assign a `NotificationConfig`".
- `cargo test --workspace` was run in addition to the plan's commands.

**Total deviations:** 0 auto-fixed.

## Open notes

1. **WR-02 is only half closed.** The opt-in refusal still fires after live services have started (database, log adapter, Redis queue and object-store adapters when their features are on, message service, event service), and a refused start does not shut them down. Not planned in this phase. MIGRATION M-B-94 and `69-VERIFICATION.md` say so.
2. **Two tests in `src/config/setup/mod.rs` accept any result** (`test_setup_and_run_with_default_config`, `test_setup_and_run_config_wrapping`: `assert!(result.is_err() || result.is_ok())`). They stop today at the missing `database.db`. With a `database.db` in the repository root and a build without Redis and S3, they would now start every service and wait for a shutdown signal. Not changed here.

## Issues Encountered

None.

## Known Stubs

None added.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

This is the last plan of Phase 69. `69-VERIFICATION.md` stays `human_needed`: the live News API check, the cluster apply and the two new CI steps are still unproven. `69-UAT.md` was not edited; verify-work reconciles G-69-4 from this plan's `gap_ids`.

---
*Phase: 69-credential-config-hygiene*
*Completed: 2026-12-22*

## Self-Check: PASSED

The modified files exist and commits 544b91fa, 60229a87 and d9cf9296 are in the history.
