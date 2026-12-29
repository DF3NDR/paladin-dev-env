---
phase: 69-credential-config-hygiene
plan: 20
subsystem: config
tags: [environment, non-unicode, credential-disclosure, cli, migration-guide, gap-closure]

requires:
  - phase: 69-credential-config-hygiene
    provides: "69-01 Settings::new_with over an injected variable map (D-09, D-11); 69-VERIFICATION.md gap CR-01"
provides:
  - "Settings::new() reads vars_os() and keeps only APP_* names; a non-Unicode APP_* value is refused by variable name only"
  - "Red-first proof through the real paladin-cli binary that no part of a bad value reaches stdout or stderr"
  - "MIGRATION M-B-97, the corrected 12.2 row, a CHANGELOG Security entry and three open items in deferred-items.md"
affects: [phase-69-verification, phase-71-docs]

tech-stack:
  added: []
  patterns:
    - "Read the process environment as OsString pairs, drop what is not ours before judging its value, and build the error from the name alone"

key-files:
  created:
    - tests/cli/arsenal_list_env_test.rs
    - .planning/phases/69-credential-config-hygiene/69-20-SUMMARY.md
  modified:
    - src/config/settings.rs
    - tests/cli/mod.rs
    - MIGRATION.md
    - CHANGELOG.md
    - .planning/phases/69-credential-config-hygiene/deferred-items.md

key-decisions:
  - "A variable without the APP_ prefix (any letter case) is dropped with its value unread; a non-Unicode APP_* value is refused, never skipped or converted"
  - "WR-05 stays open for an owner decision, because its fix changes how configuration loads"

patterns-established: []

requirements-completed: [HYG-07]

coverage:
  - id: D1
    description: "A non-Unicode variable without the APP_ prefix no longer crashes paladin-cli arsenal list or prints its value; a non-Unicode name is skipped"
    requirement: HYG-07
    verification:
      - kind: e2e
        ref: "tests/cli/arsenal_list_env_test.rs#a_non_unicode_provider_key_neither_leaks_nor_stops_the_command"
        status: pass
      - kind: e2e
        ref: "tests/cli/arsenal_list_env_test.rs#a_non_unicode_variable_name_is_skipped"
        status: pass
      - kind: unit
        ref: "src/config/settings.rs#app_vars_from_ignores_everything_without_the_prefix"
        status: pass
    human_judgment: false
  - id: D2
    description: "A non-Unicode APP_* value is refused by name, with no part of the value in the error"
    requirement: HYG-07
    verification:
      - kind: e2e
        ref: "tests/cli/arsenal_list_env_test.rs#a_non_unicode_app_variable_is_refused_by_name_only"
        status: pass
      - kind: unit
        ref: "src/config/settings.rs#app_vars_from_names_a_non_unicode_app_variable_and_never_its_value"
        status: pass
      - kind: unit
        ref: "src/config/settings.rs#app_vars_from_passes_unicode_values_through_unchanged"
        status: pass
    human_judgment: false
  - id: D3
    description: "MIGRATION M-B-97 and the CHANGELOG Security entry tell an upgrader what the error now says and when to rotate a key"
    requirement: HYG-07
    verification:
      - kind: other
        ref: "69-20-PLAN.md Task 2 verify command 1 (record greps and make check-gates), exit 0"
        status: pass
    human_judgment: true
    rationale: "The greps prove the rows exist and have the right shape, not that the wording is right for an upgrader"

duration: "about 100 min wall clock, including the wait at the tracer checkpoint"
completed: 2026-12-22
status: complete
---

# Phase 69 Plan 20: Non-Unicode Environment Variables in Settings::new() Summary

**`Settings::new()` now reads only `APP_*` variables and names a non-Unicode one without ever printing its value, closing CR-01, where a provider key could reach stderr through a panic.**

## Performance

- **Duration:** about 100 min wall clock (includes the wait at the tracer checkpoint)
- **Started:** 2026-12-22T21:42:21Z
- **Completed:** 2026-12-22T23:21Z
- **Tasks:** 2 of 2
- **Files modified:** 6 (excluding this SUMMARY and the state files)

## Accomplishments

- A non-Unicode variable that is not ours (`OPENAI_API_KEY` in the test) no longer stops `paladin-cli arsenal list`: exit 0, value on neither stream.
- A non-Unicode `APP_*` value gives `environment variable "<NAME>" is not valid Unicode`, exit 1. The value is not in the error's `Display` or `Debug`.
- The change against 0.11.1 is on record (MIGRATION M-B-97, CHANGELOG), with the advice to rotate a credential that a 0.11.x log holds.

## Task Commits

1. **Task 1 (tracer): a non-Unicode variable no longer crashes `arsenal list` or prints its value** - `b9aa2339` (fix)
2. **Task 2: records, credential review and workspace gates** - `7a546111` (docs)

The tracer checkpoint after Task 1 was answered "approved", with no change requested.

## RED run (before the fix)

Copied from the first executor's run; the saved log was still readable and agrees.
`cargo test -p paladin-ai --offline --features cli --test cli arsenal_list_env_test` exited 101: 0 passed, 3 failed, 132 filtered out.

| Test | Failed on |
|------|-----------|
| `a_non_unicode_provider_key_neither_leaks_nor_stops_the_command` | "value on stderr": std `env.rs:162:83` printed ``called `Result::unwrap()` on an `Err` value: "test-key-not-a-secret-cr01\xFF-tail"`` |
| `a_non_unicode_app_variable_is_refused_by_name_only` | "value on stderr", the same panic |
| `a_non_unicode_variable_name_is_skipped` | exit `Some(101)` where `Some(0)` was expected, panicking on `"APP_\xFF"` |

## Files Created/Modified

- `src/config/settings.rs` - private `app_vars_from` filter, `Settings::new()` over `vars_os()`, rustdoc, three unit tests
- `tests/cli/arsenal_list_env_test.rs` - three end-to-end tests through the real binary
- `tests/cli/mod.rs` - declares the new module under `#[cfg(unix)]`
- `MIGRATION.md` - row M-B-97; the 12.2 `Settings::new_with` row now says what `Settings::new()` reads
- `CHANGELOG.md` - one Unreleased Security entry
- `.planning/phases/69-credential-config-hygiene/deferred-items.md` - section "From 69-20"

## Manual credential-handling review

Against `.github/instructions/security.instructions.md`, over the Task 1 diff. Line numbers are at commit `7a546111`.

1. **Redact before bound: not applicable.** The diff embeds no response body and truncates nothing, so there is no boundary to slice a secret across. The bad value is discarded at `src/config/settings.rs:157` (`let Ok(value) = value.into_string() else`): the failed `OsString` is never bound to a name.
2. **No value in a log line, `Debug` or error: holds.** The diff adds no log statement. The error is built from the name alone, escaped with `{name:?}` (`src/config/settings.rs:158-160`), and travels `settings.rs:185` (`?`), then `src/application/cli/commands/arsenal.rs:82-83` (formatted into `CliError::ValidationError`), then `src/bin/paladin-cli.rs:239-241` and `src/application/cli/error_impl.rs:91-99` (printed to stderr). The accepted values, `APP_LLM_API_KEY` among them, go into a local map that is passed to `new_with` (`settings.rs:186`) and is neither logged nor `Debug`-formatted. The unit test covers `Display` and `Debug`; the CLI tests cover both streams.
3. **Redirects and webhook: not applicable.** No HTTP client is touched; `git diff e93d4b61 --name-only -- src crates tests` lists only `src/config/settings.rs`, `tests/cli/arsenal_list_env_test.rs` and `tests/cli/mod.rs`.

**Sibling sweep, result: no second site in code outside tests.**

- Panicking iterator and error type: `grep -rnE 'env::vars\(|VarError|NotUnicode'` over `src` and `crates` finds 0 lines. The only `vars_os` read is `settings.rs:185`.
- Single-variable reads: 93 `env::var`/`env::var_os` lines. 54 discard the error on the same line (`.ok()`, `.is_ok`, `.is_err`, `.is_some`). The other 39 were read by hand: all discard it (`|_|`, `Err(_)`, `unwrap_or_default`, a comparison) except `crates/paladin-llm/tests/local_embedding_real.rs:28` and `:31`, which call `.expect()` on the result (see Open notes).
- The `config` crate's own environment source, which quotes a bad value, is used once (`settings.rs:223`) and sees only the injected map. `load_from_file` (`paladin-server`, `paladin`) reads no environment through it.

## Gate results

Task 2, on the final tree (the content committed as `7a546111`). Each command was run separately and its exit code recorded.

| Command | Exit | Note |
|---------|------|------|
| Verify 1: record greps and `make check-gates` | 0 | M-B-97 row has four cells; one M-B-97 line in the CHANGELOG Security section; 0 env mutations, 2 allowlisted |
| Verify 2: `test -d src && test -d crates && test "$(grep -rnE ... \| wc -l)" = 0` | 0 | |
| `cargo fmt --all --check` | 0 | |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | 0 | |
| `test ! -e database.db` | 0 | |
| `cargo test --workspace` | 0 | 8543 passed, 0 failed, 232 ignored; the three `app_vars_from_*` tests are `ok` |
| `cargo test -p paladin-ai --features cli --test cli` | 0 | 135 passed, the three `arsenal_list_env_test` tests among them |
| `make doc-check` | 0 | |
| `make check-api-examples` | 0 | |
| `make api-surface` | 0 | unchanged, 4471 items; no baseline or allowlist diff against `e93d4b61` |
| `make security` | 0 | advisories, bans, licenses and sources ok; the known `pin-project-lite` yanked warning remains |

Task 1 (run by the first executor, all exit 0): `cargo test -p paladin-ai --offline --features cli --test cli` (135 passed), `cargo test -p paladin-ai --offline --lib config::settings` (13 passed), `cargo clippy -p paladin-ai --offline --features cli --lib --tests -- -D warnings`, `cargo fmt --all --check`, `./scripts/check-env-mutation.sh` (845 files, 0 mutations, 2 allowlisted), `make api-surface`.

The static acceptance criteria of Task 1 still hold: 0 `env::vars(` calls in `settings.rs`, one `app_vars_from(std::env::vars_os())`, and no `lossy`, `unwrap`, `expect` or `panic` in `app_vars_from`.

Not run here: CI's "CLI Snapshot Tests" job, which runs after the push.

## Decisions Made

- None beyond the plan. The filter follows the `config` crate's own prefix rule, as 0.11.1 did; only the error text differs.

## Deviations from Plan

No auto-fixed issues. Process differences, all from Task 1:

1. `cargo clean -p paladin-ai` ran before the first build instead of at Task 2 step 6, removing 23.4 GiB of build output. It was not needed again (24 GB free at the start of the gates, 16 GB after).
2. The RED run used the CLI half of the first verify command, with a name filter.
3. RED and GREEN are in one commit, as plan step 6 asks. The three `app_vars_from_*` unit tests were written after the fix and were never seen failing.

**Impact on plan:** none on what was delivered.

## Issues Encountered

None.

## Known Stubs

None.

## Open notes

Nothing below is fixed by this plan.

- **WR-05 (open, owner decision).** `notifications: { enabled: false }`, the block our own warning recommends, does not load, and neither message names `APP_NOTIFICATIONS_ENABLED`. Details in `deferred-items.md`, "From 69-20".
- **Two `APP_*` names that differ only in case (open).** The winner is random per load since 69-01. Recorded in `deferred-items.md`.
- **A wrong-typed value is quoted by the `config` crate (open).** Confirmed on the built binary: `APP_MAX_FILE_SIZE` set to a word prints that word in `invalid type: string "..."`. Recorded in `deferred-items.md`.
- **CLI wording.** The new error is printed under "Configuration validation failed" with the suggestion to review the configuration file, which points at the file when the cause is an environment variable. It comes from the CLI's generic `ValidationError` formatting, outside this plan.
- **Test-only `.expect()` on a variable read.** `crates/paladin-llm/tests/local_embedding_real.rs:28` and `:31` would print a non-Unicode value in the panic message. Both variables are local paths, not credentials.
- **Outbound calls during the gates.** The agent proxy refused 3 connections to `api.openai.com` while the gate script ran (between `cargo fmt` and `make check-api-examples`). Every step passed. Which step or test made the calls was not traced.

`69-VERIFICATION.md`, `69-REVIEW.md` and `69-UAT.md` were not edited: the next verification closes the gap.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

CR-01 is ready for re-verification of phase 69.

## Self-Check: PASSED

The created files exist, commits `b9aa2339` and `7a546111` are in the log, and `scripts/check-key-shapes.sh` exits 0 with this file on disk.
