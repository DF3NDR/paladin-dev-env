---
phase: 70-ci-evidence-documentation-currency
plan: 05
subsystem: documentation
tags: [testing, ignored-tests, docs-gate, shell-guard]

requires:
  - phase: 70-ci-evidence-documentation-currency
    provides: "plans 70-02 and 70-03, whose test and doctest changes precede the count of ignored tests"
provides:
  - "An 'Ignored tests' section in docs/src/contributing/testing-guide.md listing all 105 ignored tests, their needs and commands"
  - "scripts/check-ignore-inventory.sh: two-way comparison of that inventory with the sources"
  - "tests/scripts/check-ignore-inventory_test.sh: fixture harness with a real-tree case"
affects: [70-08, testing, ci]

tech-stack:
  added: []
  patterns:
    - "Docs inventory held between BEGIN/END markers and compared with the sources by an offline python3-in-bash gate with a *_ROOT test seam"

key-files:
  created:
    - scripts/check-ignore-inventory.sh
    - tests/scripts/check-ignore-inventory_test.sh
  modified:
    - docs/src/contributing/testing-guide.md
    - .planning/todos/completed/2026-11-05-ignore-inventory-in-testing-guide.md

key-decisions:
  - "Needs cells state what the test body does, including 'no setup makes it pass' and 'passes today', where the ignore message says otherwise"
  - "The gate fails closed on anything it cannot attribute: UNATTACHED_IGNORE, AMBIGUOUS_TEST and UNREADABLE_FILE were added to the planned failure names"
  - "Marker lines must stand alone on their own line, so prose can mention the markers without breaking the count"

patterns-established:
  - "Ignored-test rows are keyed on (file, test name); a macro_rules! template is counted separately and its invocations are the tests"

requirements-completed: []  # DOCS-09 is also declared by plan 70-08, which wires the gate in

coverage:
  - id: D1
    description: "The testing guide lists every ignored test by file and name with what it needs and the command for its group"
    requirement: "DOCS-09"
    verification:
      - kind: other
        ref: "./scripts/check-ignore-inventory.sh (OK: 105 tests, 1 template, 0 findings)"
        status: pass
      - kind: other
        ref: "cargo test ... -- --list --ignored for each documented command (counts sum to 105)"
        status: pass
    human_judgment: true
    rationale: "The gate checks completeness only; whether each Needs text is right is read by a person (FA-70-05-a), and the provider, Docker, Qdrant, MySQL, MCP and weights groups were not run"
  - id: D2
    description: "The gate fails on a missing, stale, duplicated or empty row and never passes on an empty scan"
    requirement: "DOCS-09"
    verification:
      - kind: unit
        ref: "tests/scripts/check-ignore-inventory_test.sh (35 assertions)"
        status: pass
    human_judgment: false

duration: 17min
completed: 2026-12-24
status: complete
---

# Phase 70 Plan 05: Ignored-test Inventory Summary

**The testing guide now lists all 105 `#[ignore]` tests with what each really needs, and an offline gate fails
on any difference between that list and the sources.**

## Performance

- **Duration:** 17 min
- **Started:** 2026-12-24T20:33:19Z
- **Completed:** 2026-12-24T20:50:50Z
- **Tasks:** 2
- **Files modified:** 4

## Accomplishments

- `## Ignored tests` in `docs/src/contributing/testing-guide.md`: ten groups, 105 rows, one command block per
  group, linked from the table of contents and from "The scope" (which now says five real-weights tests).
- `scripts/check-ignore-inventory.sh` compares both ways and prints a paste-ready row for a missing test.
- The harness covers every behaviour line of the plan on fixtures and asserts the real tree.

## Task Commits

1. **Task 1 (tracer): the gate and its harness** - `69b5a6dd` (test)
2. **Task 2: the inventory** - `6cacd52c` (docs)

Tracer gate pre-approved by the owner 2026-12-24. Task 1's verify was green (harness, `shellcheck -S warning`,
both files executable), so execution continued without a stop.

## Evidence

**RED** (harness before the gate existed, exit 1):

```text
ERROR: guard script not found at /home/user/paladin-dev-env/scripts/check-ignore-inventory.sh
```

**Real tree before Task 2** (exit 2):

```text
FAIL: MARKER_ERROR: docs/src/contributing/testing-guide.md: want one '<!-- BEGIN IGNORE INVENTORY -->' line followed by one '<!-- END IGNORE INVENTORY -->' line, found 0 and 0
SUMMARY: 1 finding(s); 105 ignored test(s) in the sources, 844 .rs file(s) scanned
```

**Real tree after Task 2** (exit 0). 106 attributes by `git grep`, less the one template, is 105:

```text
OK: 105 ignored test(s) in 19 file(s), 1 macro template(s), 0 findings (844 .rs file(s) scanned)
```

**One row deleted**, on a scratch copy through `IGNORE_INVENTORY_ROOT` (exit 1):

```text
FAIL: MISSING_ROW: tests/integration/qdrant_sanctum_tests.rs:49: not in the inventory; paste this row and fill in Needs:
| `tests/integration/qdrant_sanctum_tests.rs` | `test_qdrant_connection` |  |
```

**Group commands**, each run with `--list --ignored`. Every target compiled here:

| Group | Command (after `cargo test`) | Listed |
|-------|------------------------------|--------|
| Provider API keys | `--test lib --features "integration-tests live-api-tests cli" -- ... integration::{anthropic_provider_test, cli_real_providers_test, deepseek_provider_test, llm_live_api_tests, openai_content_analysis, openai_provider_test}` | 35 |
| Provider API keys | `--features content-processing --test content_ingestion_pipeline` | 1 |
| Docker services | `--test lib --features "cli s3-storage" -- ... integration::{cli_real_services_test, file_storage_integration_tests}` | 18 |
| Qdrant | `--features qdrant --test qdrant_sanctum_integration` | 15 |
| MySQL | `--features storage-mysql --test repository` | 1 |
| Live MCP server | `--test lib -- ... mcp_streamable_http_live` | 1 |
| Local weights | `-p paladin-llm --features local-embeddings --test local_embedding_real` | 5 |
| Network only | `--features cli --lib` | 6 |
| Scheduler runtime | `-p paladin-storage --features scheduler --lib` | 9 |
| Fixture generators | `-p paladin-memory --features sqlite --test sqlx_08_upgrade` | 1 |
| Fixture generators | `-p paladin-storage --features sqlite --test sqlx_08_upgrade` | 2 |
| Herald placeholders | `--features cli --test unit -- ... herald_consolidation_test` | 11 |
| **Total** | | **105** |

**Tests actually run** to check a Needs claim (nothing external involved): scheduler 9 passed; generators 3
passed with the variable unset, printing a skip; Herald 9 of 11 passed by default and 10 of 11 with
`--features cli`; `test_connection_error_on_wrong_port` passed; four CLI service tests panicked. The provider,
file storage, Qdrant, MySQL, MCP, weights and network-only tests were not run.

**Repository checks** before the Task 2 commit: `cargo fmt --check` ok; `cargo clippy -- -D warnings` ok;
`cargo test` 3388 passed, 0 failed; `make api-surface` unchanged; `check-doc-models.sh`, `check-key-shapes.sh`
and `check-version-strings.sh` OK; no `.rs` file changed.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] The Herald tests are not all impossible to pass**
- **Found during:** Task 2
- **Issue:** The plan and D-09 treat the 11 tests in `herald_consolidation_test.rs` as placeholders that no
  setup makes pass. Nine pass today, a tenth passes with `--features cli`, and one fails.
- **Fix:** Each row says which, and quotes the ignore message.
- **Committed in:** `6cacd52c`

**2. [Rule 1 - Bug] Four CLI "Docker services" tests always fail, and their ports are not `make services-up`'s**
- **Found during:** Task 2
- **Issue:** `service_available` panics on any `localhost:<port>`. The default ports are those of
  `docker/docker-compose.test.yml`.
- **Fix:** The rows say "no setup makes it pass"; the group command uses the test compose file.
- **Committed in:** `6cacd52c`

**3. [Rule 1 - Bug] CI does run some ignored tests**
- **Found during:** Task 2
- **Issue:** The plan asked the section to say CI never runs ignored tests. `ci.yml` runs the file storage
  suite with `--ignored`. The gate header committed in Task 1 had the same wrong sentence.
- **Fix:** The guide names the three jobs; the gate header is corrected.
- **Committed in:** `6cacd52c`

**4. [Rule 1 - Bug] The six key-validation tests do not strictly need the network**
- **Found during:** Task 2
- **Issue:** They assert only `is_err()`, so they pass offline without testing anything.
- **Fix:** Rows name the provider host, and the group text says they pass without it.
- **Committed in:** `6cacd52c`

**5. [Rule 2 - Missing Critical] Three extra failure names in the gate**
- **Found during:** Task 1
- **Issue:** An ignore attribute with no readable test name, two ignored tests of one name in a file, or an
  undecodable file could otherwise be dropped or covered by one row.
- **Fix:** `UNATTACHED_IGNORE`, `AMBIGUOUS_TEST`, `UNREADABLE_FILE`, each with a harness case.
- **Committed in:** `69b5a6dd`

---

**Total deviations:** 5 auto-fixed (4 bugs, 1 missing critical).
**Impact on plan:** The inventory says what the code does where the plan's notes did not. No test was added,
removed or un-ignored.

## Issues Encountered

- The first Task 2 commit held only the todo rename: `git add` aborted on the old pending path and the error
  was hidden by a redirect. The unpushed commit was amended with the other three files (`6cacd52c`).
- Pre-existing problems found while reading the tests are logged in `deferred-items.md`, "From plan 70-05".

## Known Stubs

None.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Plan 70-08 can wire `scripts/check-ignore-inventory.sh` into the Makefile and CI: it needs only `python3`
  and takes no arguments. The harness is already picked up by `make test-shell-guards` through its file name.
- DOCS-09 stays `Pending` until 70-08 finishes.

---
*Phase: 70-ci-evidence-documentation-currency*
*Completed: 2026-12-24*

## Self-Check: PASSED

The four files exist and commits `69b5a6dd` and `6cacd52c` are in the log.
