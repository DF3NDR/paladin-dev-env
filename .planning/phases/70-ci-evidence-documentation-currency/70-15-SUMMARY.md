---
phase: 70-ci-evidence-documentation-currency
plan: 15
subsystem: docs
tags: [cli, garrison, yaml, docs-parity, gap-closure]

requires:
  - phase: 70-ci-evidence-documentation-currency
    provides: "UAT gap G-70-8-WR03 and the review finding behind it"
provides:
  - "tests/cli/doc_garrison_yaml_test.rs: documented and example agent YAML run through load_paladin_config and instantiate_garrison"
  - "Agent-file examples that load on cli-configuration.md, cli-usage.md, sentinel.md and in examples/cli_configs"
affects: [phase-70-verification, 70-17, 70-18, 71-crate-release]

tech-stack:
  added: []
  patterns:
    - "A docs YAML parity test reports ignored keys by round-tripping the loaded config, because serde drops unknown keys silently"

key-files:
  created:
    - tests/cli/doc_garrison_yaml_test.rs
  modified:
    - tests/cli/mod.rs
    - docs/src/appendix/cli-configuration.md
    - docs/src/appendix/cli-usage.md
    - docs/src/appendix/sentinel.md
    - examples/cli_configs/paladin_full_config.yaml
    - examples/cli_configs/paladin_with_garrison.yaml
    - examples/cli_configs/advanced_paladin.yaml
    - examples/cli_configs/basic_paladin.yaml
    - examples/cli_configs/paladin_with_arsenal.yaml

key-decisions:
  - "Docs and examples follow the shipped agent schema; no product code was changed"
  - "A whole example file is loaded as it is, never completed like a fragment, so paladin_with_rag.yaml's missing system_prompt stays visible"
  - "The pages say what the CLI does not do (config images and documents are not sent; the 4000-token limit counts nothing on the CLI path) and the gaps go to deferred-items.md"

requirements-completed: [DOCS-11]

coverage:
  - id: D1
    description: "Every agent YAML block with memory on the three CLI pages loads, builds its garrison and has no ignored key"
    requirement: DOCS-11
    verification:
      - kind: integration
        ref: "tests/cli/doc_garrison_yaml_test.rs#documented_agent_yaml_loads_as_written"
        status: pass
    human_judgment: false
  - id: D2
    description: "The example agent files and their commented garrison samples load, with paladin_with_rag.yaml as the one exception"
    requirement: DOCS-11
    verification:
      - kind: integration
        ref: "tests/cli/doc_garrison_yaml_test.rs#example_agent_files_load"
        status: pass
    human_judgment: false
  - id: D3
    description: "The prose about defaults, fixed limits, error messages and config images matches the code"
    requirement: DOCS-11
    verification:
      - kind: manual_procedural
        ref: "error messages captured from target/debug/paladin-cli; loader.rs, sqlite_garrison.rs, in_memory_garrison.rs and agent.rs read"
        status: pass
    human_judgment: true
    rationale: "No test compares the prose with the code"

duration: 10min
completed: 2026-12-30
status: complete
---

# Phase 70 Plan 15: Agent-file YAML that loads Summary

**The agent files shown on the three CLI pages and in `examples/cli_configs` now load with the shipped loader
and build the memory they describe, and a `cli` target test fails when one stops doing so.**

**Gap G-70-8-WR03 is closed only together with plan 70-17**, which does the garrison examples for `config.yml`.

## Performance

- **Duration:** about 10 min
- **Started:** about 2026-12-30T19:18Z (the phase-start stamp in STATE.md; no separate start time was taken)
- **Completed:** 2026-12-30T19:27Z
- **Tasks:** 3 of 3
- **Files modified:** 10

## Accomplishments

- The new test loads each block with `load_paladin_config`, builds it with `instantiate_garrison` on a path
  redirected to a temporary directory, and reports every top-level or `garrison` key that the loader drops.
- The CLI configuration page states the real defaults (100 entries for both types), has no `ttl_seconds`, and
  says what an agent file cannot set.
- Five example files corrected. In the real binary, `agent run -c` on `paladin_full_config.yaml`,
  `paladin_with_garrison.yaml`, `advanced_paladin.yaml`, `basic_paladin.yaml` and
  `paladin_with_arsenal.yaml` now stops at the missing API key, which is after the loader.

## Task Commits

1. **Task 1 (tracer): the CLI configuration page** - `ee1b9e7c` (docs)
2. **Task 2: the usage and vision pages** - `5a66d9db` (docs)
3. **Task 3: the example agent files** - `fbac0c88` (docs)

The plan prescribes one commit per task, so each RED state was run and is quoted below but was not committed
separately.

## Read before editing

`PaladinYamlConfig`, `GarrisonConfig`, `GarrisonTypeConfig` and `validate` in
`src/application/cli/config/paladin_config.rs`, and `load_paladin_config` and `instantiate_garrison` in
`loader.rs`, were read again before the first edit. They match the plan's description.

## RED output

Task 1, the page list holding `cli-configuration.md` only (7 blocks, 11 problems):

```text
cli-configuration.md:29: Invalid YAML syntax in configuration file: missing field `model`
cli-configuration.md:51: `garrison.max_entries` is ignored by the loader
cli-configuration.md:70: `garrison.path` is ignored by the loader
cli-configuration.md:70: `garrison.max_entries` is ignored by the loader
cli-configuration.md:70: `garrison.ttl_seconds` is ignored by the loader
cli-configuration.md:70: Garrison configuration error: garrison.config.path is required for type: sqlite
cli-configuration.md:208: Invalid YAML syntax in configuration file: missing field `model`
cli-configuration.md:231: Invalid YAML syntax in configuration file: missing field `model`
cli-configuration.md:277: Invalid YAML syntax in configuration file: missing field `model`
cli-configuration.md:378: `garrison.path` is ignored by the loader
cli-configuration.md:378: Garrison configuration error: garrison.config.path is required for type: sqlite
```

Task 2:

```text
cli-usage.md:774: `user_name` is ignored by the loader
cli-usage.md:774: `garrison.path` is ignored by the loader
cli-usage.md:774: `garrison.max_entries` is ignored by the loader
cli-usage.md:774: Garrison configuration error: garrison.config.path is required for type: sqlite
sentinel.md:475: Invalid YAML syntax in configuration file: missing field `provider`
sentinel.md:493: Invalid YAML syntax in configuration file: missing field `provider`
```

Task 3 (11 problems): `advanced_paladin.yaml` had `garrison.path` and `garrison.max_entries` ignored and no
`garrison.config.path`; `paladin_full_config.yaml` (file and line 119), `paladin_with_garrison.yaml` (file and
lines 78, 104, 108, 202) and `paladin_with_arsenal.yaml` (line 257) failed with
``garrison: missing field `type` ``.

`basic_paladin.yaml` has a doubly commented SQLite alternative that removing one comment level does not reach.
It was corrected by hand, as the plan-checker note asks, and no test covers it.

## Verification

Run here, each exit 0, on the tree at `fbac0c88`:

- `make test-cli` (154 passed, 9 of them in `doc_garrison_yaml_test`)
- `cargo clippy -p paladin-ai --features cli --test cli -- -D warnings`
- `cargo fmt --all --check`
- `./scripts/check-doc-config.sh` (162 YAML blocks, 0 failed)
- `make check-gates`
- each task's `<automated>` verify command

Not run: the full workspace `cargo test`, `make api-surface` and `make security` (no file under `src` or
`crates` and no dependency changed), and the mdBook build (`mdbook` is not installed, so the new link to
`getting-started/configuration.md#garrison-short-term-memory` was checked against the heading only).

## Tracer gate

Auto mode is off. Execution did not stop after Task 1: the Phase 70 summaries record the repository owner's
approval of 2026-12-24, "Approve, and later tracer gates", used by later plans on condition that Task 1's own
verification was green. It was green before the commit. That approval predates these gap-closure plans.

## Decisions Made

See `key-decisions` above.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing critical information] The vision examples would still read as if config images were used**
- **Found during:** Task 2
- **Issue:** `agent run` checks `images:` and `documents:` but sends only what `--image` and `--document` name.
- **Fix:** two sentences above the two agent files in `sentinel.md`; the product gap is in `deferred-items.md`.
- **Committed in:** `5a66d9db`

**2. [Rule 1 - Bug] The token limit does not act on the CLI path**
- **Found during:** Task 1, the plan's "check both in the code first"
- **Issue:** stored entries carry no token count, so the fixed limit of 4000 tokens never fires.
- **Fix:** the new paragraph on the CLI configuration page says so; only the docs changed.
- **Committed in:** `ee1b9e7c`

**3. [Rule 1 - Bug] Other false statements beside the edited YAML**
- **Found during:** Tasks 1 and 3
- **Issue:** Example 3's system prompt claimed scheduled execution after its `scheduler` section went; a
  missing `name` was documented with a message the CLI does not print; `paladin_with_garrison.yaml` quoted a
  "Garrison eviction threshold reached" warning that no source file contains; `advanced_paladin.yaml` offered
  a commented `semantic_search` setting that the struct does not have.
- **Fix:** removed or replaced each.
- **Committed in:** `ee1b9e7c`, `fbac0c88`

The test also holds three cases beyond the plan's five firing ones: a correct fragment passes and its
documented path is not created, the comment extractor is checked on a string, and the example files have their
own test function.

---

**Total deviations:** 3 auto-fixed (1 Rule 2, 2 Rule 1)
**Impact on plan:** Text only, all on pages and files the plan already edits.

## Issues Encountered

The first edit script for the examples stopped at `paladin_with_garrison.yaml` because one pattern also matched
a commented line. Two files were already written; the pattern was anchored and the rest applied. `git diff` of
`examples/` was read afterwards.

## Known Stubs

None.

## Next Phase Readiness

Plan 70-17 does the `config.yml` garrison examples. Three items are recorded in `deferred-items.md` under
"From plan 70-15".

State notes: `requirements mark-complete DOCS-11` applied nothing (the checkbox was already ticked, and the
traceability row still reads `Gaps Found`; plans 70-16 to 70-18 also carry DOCS-11). `state advance-plan` wrote
"Plan: 2 of 18" after the phase restart had reset the counter; the line was corrected by hand to 16 of 18.
`.planning/WINDOWS.md` was not appended to: there is no stub, skipped test or unrun verify.

---
*Phase: 70-ci-evidence-documentation-currency*
*Completed: 2026-12-30*

## Self-Check: PASSED

Commits `ee1b9e7c`, `5a66d9db` and `fbac0c88` and the new test file were found.
