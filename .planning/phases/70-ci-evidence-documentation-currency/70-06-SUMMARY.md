---
phase: 70-ci-evidence-documentation-currency
plan: 06
subsystem: cli
tags: [paladin-cli, clap, check-script, docs, rename]

requires:
  - phase: 70-ci-evidence-documentation-currency
    provides: "70-02's setup-check output, page and snapshots, already using paladin-cli"
provides:
  - "paladin-cli --version prints `paladin-cli <version>`; its messages and generated template comments name the same command"
  - "scripts/check-cli-name.sh with CLI_NAME, COMMAND_NAME, SUBCOMMANDS_UNREADABLE and ZERO_FILES, and its harness"
  - "Every documented command in docs/src and examples/ names paladin-cli"
  - "MIGRATION row M-B-99 and a CHANGELOG entry for the --version change"
affects: [70-07, 70-08, cli]

tech-stack:
  added: []
  patterns:
    - "A name guard reads its subcommand list from the clap `Commands` enum, so a new subcommand needs no guard edit"

key-files:
  created:
    - scripts/check-cli-name.sh
    - tests/scripts/check-cli-name_test.sh
    - tests/cli/command_name_test.rs
    - .planning/todos/completed/2026-11-02-setup-check-first-run-output.md
  modified:
    - src/bin/paladin-cli.rs
    - src/application/cli/ (10 files)
    - tests/cli/mod.rs
    - examples/ (cli_configs, README.md, eval_scenarios_demo.rs)
    - docs/src/ (12 pages)
    - CHANGELOG.md
    - MIGRATION.md

key-decisions:
  - "The guard fails ZERO_FILES when docs/src, examples or src/application/cli yields no file, so a moved tree cannot pass"
  - "Pre-existing invalid commands were corrected only where --help gives the form; `battalion run -i` lines were left and listed"
  - "DOCS-11 stays open in REQUIREMENTS.md: plans 70-07 and 70-08 also carry it"

requirements-completed: [DOCS-11]

coverage:
  - id: D1
    description: "The binary reports itself as paladin-cli in --version, --help and its messages"
    requirement: "DOCS-11"
    verification:
      - kind: integration
        ref: "cargo test -p paladin-ai --features cli --test cli (145 passed, 0 failed)"
        status: pass
      - kind: unit
        ref: "cargo test -p paladin-ai --lib --features cli application::cli (226 passed, 6 ignored)"
        status: pass
    human_judgment: false
  - id: D2
    description: "A guard fails on a bare paladin command or a different clap command name"
    requirement: "DOCS-11"
    verification:
      - kind: other
        ref: "tests/scripts/check-cli-name_test.sh (24 assertions, 0 failures, real tree included)"
        status: pass
    human_judgment: false
  - id: D3
    description: "Documented commands name the installed binary"
    requirement: "DOCS-11"
    verification:
      - kind: other
        ref: "./scripts/check-cli-name.sh (OK: 254 files scanned, 13 subcommands)"
        status: pass
    human_judgment: true
    rationale: "The guard checks the name only; several command lines are still rejected for other reasons (listed below)"
  - id: D4
    description: "The --version change is in the release notes"
    verification:
      - kind: other
        ref: "check-migration-allowlist.sh, check-changelogs.sh, make api-surface (4471 items, unchanged)"
        status: pass
    human_judgment: false

duration: 9min
completed: 2026-12-24
status: complete
---

# Phase 70 Plan 06: paladin-cli Rename and Name Guard Summary

**The binary, its messages, the examples and the docs now name the command `paladin-cli`, and
`scripts/check-cli-name.sh` fails on the old form.**

## Performance

- **Duration:** about 9 min
- **Started:** 2026-12-24T20:56:45Z
- **Completed:** 2026-12-24T21:05:19Z
- **Tasks:** 3
- **Files modified:** 51 (including this plan's todo move and `deferred-items.md`)

## Accomplishments

- `--version` prints `paladin-cli 0.11.1`; 40 strings in ten `src/application/cli` files were renamed.
- 289 command invocations in 30 documentation and example files were renamed, `cli-usage.md` shows the
  real `--help` listing (with `treasury`), and its invented `setup-check` sample is gone.
- The new guard reads the 13 subcommands from the `Commands` enum. It is not yet wired into the
  Makefile or CI; plan 70-08 does that.

## Task Commits

1. **Task 1: the binary says paladin-cli, and a guard** - `14c813eb` (feat)
2. **Task 2: every documented command** - `85a0b1bd` (docs)
3. **Task 3: release notes and the todo** - `855aebb1` (docs)

## Tracer Gate

Tracer gate pre-approved by the owner 2026-12-24, on condition that Task 1's own verification was
green. It was: the harness (23 assertions), the `cli` test target (145 passed), the library tests
(226 passed, 6 ignored), clippy with `-D warnings`, `cargo fmt --all --check` (after one reflow) and
shellcheck. Execution continued to Task 2 without stopping.

## TDD: the RED runs

Both before the guard existed and before any source change:

- `./tests/scripts/check-cli-name_test.sh`: `ERROR: guard script not found at
  /home/user/paladin-dev-env/scripts/check-cli-name.sh`, exit 1. This shows the harness needs the
  guard; no single case was seen to fail against a wrong guard.
- `cargo test -p paladin-ai --features cli --test cli command_name`: **1 passed, 2 failed**
  (`version_names_the_installed_command`, `features_examples_can_be_typed_as_written`). The `--help`
  usage test passed, as planned: clap takes the usage name from the executable.

Task 1 has one commit, so there is no separate `test(70-06)` commit.

## Guard counts

- Real tree with the new guard and the old source: 330 findings (329 `CLI_NAME`, 1 `COMMAND_NAME`).
- After Task 1: 289 findings, 222 under `docs/src` and 67 under `examples/`, none elsewhere.
- After Task 2: `OK: 254 files scanned, 13 subcommands, command name paladin-cli`.

## Prose outside the match rule

Only the two planned sentences named the command-line tool by the daemon's name
(`troubleshooting.md:356`, `reasoning-effort.md:807`). A second search of the guard's scope found no
other. `docs/src/deployment/docker.md` is unchanged.

## Commands that were invalid before the rename

Corrected, because `--help` gives the form:

- Positional names to `--name`: `flow-dsl-guide.md:117`, `conclave-pattern.md:524`,
  `commands/battalion.rs:13,16`, `commands/agent.rs:11`.
- `battalion validate` to `maneuver validate`, and `maneuver visualize --flow` to `-c`:
  `examples/README.md`, `examples/cli_configs/maneuver.yaml`.
- `run` to `battalion run`: two sentences in `cli-council.md`. `run -c` to `agent run -c`:
  `paladin_with_rag.yaml:87`.
- Missing `--type`: `cli-muster.md:246,362`, `campaign.yaml:3`, `chain_of_command.yaml:3`,
  `formation.yaml:149`.

Left as they are (no form is plain from `--help`):

- `battalion run ... -i` (there is no `-i`; `--type` is missing too): `examples/README.md:1099`;
  `campaign.yaml:188,191,194`; `chain_of_command.yaml:190,194,198,202`; `council_basic.yaml:7`;
  `council_moderated.yaml:7`; `formation.yaml:7,137,141,145`; `grove_keyword.yaml:7`;
  `grove_llm.yaml:7`; `grove_semantic.yaml:7`; `maneuver.yaml:7,330`; `phalanx.yaml:7,188,192,196,200`;
  `templates/battalion_template.rs:76,140,214,290,406,407,483`.
- `commands/muster.rs:132`: the printed follow-up lacks `--type`.
- `commands/maneuver.rs:18`: `maneuver execute` does not exist.
- `paladin_with_rag.yaml:97`: `run -c ... --interactive`.
- `cli-usage.md:1064`: `agent run --stream`.
- `sentinel.md:434,440,451,459,468`: positional agent name, `--image`, `--task`.

## Findings outside scope

- `docs/src/appendix/cli-onboarding.md` shows output that `onboarding.rs` does not print: model lists
  (lines 102, 118), `Response time: 342ms` (119) and "Measures response time" (130). Confirmed with
  `grep` over `src/application/cli`. The page is outside D-23.
- The other items are in `deferred-items.md` under "From plan 70-06".

## Decisions Made

See `key-decisions` in the frontmatter.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing Critical] A moved directory cannot pass the guard**
- **Found during:** Task 1
- **Issue:** the source file is itself in scope, so "no file to scan" alone would miss a moved docs tree.
- **Fix:** each of `docs/src`, `examples` and `src/application/cli` must yield a file, else `ZERO_FILES`.
  The guard also honours a `#[command(name = "...")]` on a variant.
- **Committed in:** `14c813eb`

**2. [Rule 1 - Bug] Invalid commands with a plain correct form**
- **Found during:** Task 2
- **Issue and fix:** listed above. This touched rustdoc in `commands/agent.rs` and `commands/battalion.rs`
  in the Task 2 commit.
- **Committed in:** `85a0b1bd`

---

**Total deviations:** 2 auto-fixed (1 missing critical, 1 bug).
**Impact on plan:** no change to what any command does.

## Issues Encountered

- The `-t campaign` and `-t chain-of-command` headers now parse, but the CLI answers "not yet
  implemented" for both types.
- The workspace-wide `cargo test` was not run (disk limit, 15G free at the end). The targeted tests
  above, the `application::cli` doc tests (20 passed), `check-codeql-dismissals`,
  `check-version-strings`, `check-ignore-inventory`, `check-doc-models.sh` and `make api-surface` were.
- No git hooks are installed in this checkout.

## Known Stubs

None.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Plan 70-08 wires `scripts/check-cli-name.sh` into the Makefile and CI.
- Plan 70-07 edits `cli-usage.md` and `cli-configuration.md` on top of this.

---
*Phase: 70-ci-evidence-documentation-currency*
*Completed: 2026-12-24*

## Self-Check: PASSED

The created files and commits `14c813eb`, `85a0b1bd` and `855aebb1` were found.
