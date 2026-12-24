---
phase: 70-ci-evidence-documentation-currency
plan: 02
subsystem: cli
tags: [setup-check, insta, snapshot, docs, paladin-cli]

requires:
  - phase: 56-dogfood-first-run
    provides: the shared provider_probe module and the WR-03 value-free error texts
provides:
  - "setup-check output in the fixed order System, Environment, LLM Provider, Service, with a row for every check"
  - "Two child-process snapshots of the keyless output, and a parity test that ties the docs sample to the binary"
  - "A setup-check docs page that describes only what setup_check.rs and provider_probe.rs do"
  - "Two pending todos: .env is never loaded, --quiet is ignored"
affects: [70-06, 70-07, 70-08, cli]

tech-stack:
  added: []
  patterns:
    - "A docs output sample is the normalised stdout of the real binary, checked by a test that reads the page"

key-files:
  created:
    - tests/cli/setup_check_test.rs
    - tests/cli/snapshots/cli__setup_check_test__setup_check_keyless.snap
    - tests/cli/snapshots/cli__setup_check_test__setup_check_keyless_verbose.snap
    - .planning/todos/pending/2026-12-24-paladin-cli-does-not-load-dotenv.md
    - .planning/todos/pending/2026-12-24-paladin-cli-quiet-flag-is-ignored.md
    - .planning/phases/70-ci-evidence-documentation-currency/deferred-items.md
  modified:
    - src/application/cli/commands/setup_check.rs
    - tests/cli/mod.rs
    - docs/src/appendix/cli-setup-check.md
    - CHANGELOG.md
    - MIGRATION.md

key-decisions:
  - "The docs CI examples pass only exit codes 0 and 2 and fail on every other code, so a missing binary or an interrupt is not read as success"
  - "The page also states two behaviours found while checking it: a rustc that starts and fails still passes, and a terminal shows two extra progress lines"
  - "DOCS-11 is not marked complete: this plan covers only the setup-check page's share, and plans 70-06 to 70-08 also carry it"

requirements-completed: [DOCS-12]

coverage:
  - id: D1
    description: "A keyless setup-check prints four ordered sections with a row per unconfigured provider and service, identically on every run, with unchanged exit codes"
    requirement: "DOCS-12"
    verification:
      - kind: integration
        ref: "cargo test -p paladin-ai --features cli --test cli setup_check (7 passed, 0 failed)"
        status: pass
      - kind: unit
        ref: "cargo test -p paladin-ai --lib --features cli setup_check (11 passed, 3 ignored: they need API keys)"
        status: pass
    human_judgment: false
  - id: D2
    description: "The setup-check page describes only what the code does, and its sample is the binary's output"
    requirement: "DOCS-11"
    verification:
      - kind: integration
        ref: "tests/cli/setup_check_test.rs#the_docs_sample_is_the_keyless_output"
        status: pass
    human_judgment: true
    rationale: "The test covers the output sample only; whether every other sentence matches the source is a reading judgment"
  - id: D3
    description: "The unloaded .env file and the ignored --quiet flag are filed as pending todos"
    verification:
      - kind: other
        ref: "ls .planning/todos/pending/2026-12-24-paladin-cli-{does-not-load-dotenv,quiet-flag-is-ignored}.md"
        status: pass
    human_judgment: false

duration: 8min
completed: 2026-12-24
status: complete
---

# Phase 70 Plan 02: setup-check Output and Page Summary

**`paladin-cli setup-check` now prints the same four ordered sections on every run, names each unset
variable, and its documentation page is pinned to the real binary's output.**

## Performance

- **Duration:** about 8 min
- **Started:** 2026-12-24T19:58:06Z
- **Completed:** 2026-12-24T20:06:00Z
- **Tasks:** 2
- **Files modified:** 11 (including `deferred-items.md`)

## Accomplishments

- Replaced the `HashMap` walk with `CATEGORY_ORDER`, so the sections no longer come out in a random order.
- A keyless run shows one `○` row for each of the five unset variables, with or without `--verbose`.
  Exit codes are unchanged (2 without `.env`, 0 with an empty one, 1 on a failed service check).
- Rewrote `docs/src/appendix/cli-setup-check.md` from the source and removed the checks, fields,
  timings and the request-timeout step that the binary does not have.
- Recorded the output change as MIGRATION row M-B-98, checklist item 45 and a CHANGELOG bullet.

## Task Commits

1. **Task 1: ordered sections and a row per unconfigured provider** - `41b2ec03` (fix)
2. **Task 2: rewrite the page, file two CLI todos** - `c6261a18` (docs)

## Tracer Gate

Tracer gate pre-approved by the owner 2026-12-24, on condition that Task 1's own verification was
green. It was: the `cli` target tests (7 passed), the library tests (11 passed, 3 ignored), clippy
with `-D warnings` on `paladin-ai` with `--features cli --all-targets`, `cargo fmt --all --check`
and `./scripts/check-env-mutation.sh`. Execution continued to Task 2 without stopping.

## TDD: the RED run

`cargo test -p paladin-ai --features cli --test cli setup_check`, before any change to
`setup_check.rs`: **2 passed, 5 failed**.

- Failed: `five_runs_in_the_same_environment_print_the_same_stdout` (`run 2 differs from run 1`:
  run 1 printed `Service`, `System`, `Environment`, `LLM Provider`; run 2 printed `System`,
  `LLM Provider`, `Environment`, `Service`).
- Failed: `keyless_run_prints_ordered_sections_and_the_docs_show_them`,
  `keyless_verbose_run_prints_the_same_rows_and_a_skip_count`,
  `printed_lines_have_no_trailing_space_and_name_paladin_cli`,
  `the_docs_sample_is_the_keyless_output` (bare `LLM Provider:` and `Service:` headings, trailing
  spaces, `'paladin onboarding'`).
- Passed before the fix, as expected: the empty-`.env` exit 0 test and the failing-`REDIS_URL`
  exit 1 test. They pin behaviour that must not change.

The plan asked for one commit for Task 1, so there is no separate `test(70-02)` commit.

## Verification

- `grep -c 'HashMap' src/application/cli/commands/setup_check.rs` prints 0.
- No trailing space in either `.snap` file; no `lib__` twin was created.
- The exit-code block and the WR-03 tests are not in the diff.
- `check-doc-models.sh`, `check-migration-allowlist.sh`, `check-key-shapes.sh`: green.
- `make api-surface`: unchanged (4471 items).
- Task 2's commit touches nothing under `src/`.
- No git hooks are installed in this checkout, so the pre-commit checks did not run on these
  commits; formatting, clippy and trailing whitespace were checked by hand.
- The workspace-wide `cargo test` was not run (disk limit, 5.0G free at the end); only the targeted
  commands above were.

## Decisions Made

See `key-decisions` in the frontmatter.

## Deviations from Plan

None in the code. Two small choices beyond the plan's text:

- The page states the two extra behaviours listed under `key-decisions`, because D-23 requires every
  statement about what is printed to hold. Neither is changed in code.
- `DOCS-11` was left open in REQUIREMENTS.md although it is in this plan's `requirements`, because
  plans 70-06 to 70-08 still carry it.

## Issues Encountered

Found, not fixed, and logged in `deferred-items.md`: `check_rust_version` ignores the exit status of
`rustc`, and the header box border is two characters wider than its title row.

## Known Stubs

None.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Plans 70-06 to 70-08 still own the rest of the `paladin-cli` rename. `onboarding.rs` still prints
  `'paladin setup-check'` and `'paladin features'`.
- A change to the `setup-check` layout now needs both snapshots and the page sample refreshed.

---
*Phase: 70-ci-evidence-documentation-currency*
*Completed: 2026-12-24*

## Self-Check: PASSED

The six created files and commits `41b2ec03` and `c6261a18` were found.
