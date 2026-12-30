---
phase: 70-ci-evidence-documentation-currency
plan: 17
subsystem: docs
tags: [garrison, config, yaml, docs-parity, gap-closure]

requires:
  - phase: 70-ci-evidence-documentation-currency
    provides: "UAT gap G-70-8-WR03; the agent-file half and its test from 70-15"
provides:
  - "The config.yml garrison sections on seven docs pages load with Settings::load_from_file and pass GarrisonSettings::validate"
  - "A walk over docs/src that fails on a garrison key or garrison line that no check reads"
affects: [phase-70-verification, 70-18, 71-crate-release]

tech-stack:
  added: []
  patterns:
    - "A docs parity test keeps its own page list complete by walking the book and failing on unlisted matches and on unused exceptions"

key-files:
  created: []
  modified:
    - tests/cli/doc_garrison_yaml_test.rs
    - docs/src/user-guides/garrison-memory.md
    - docs/src/getting-started/configuration.md
    - docs/src/operations/performance-tuning.md
    - docs/src/operations/troubleshooting.md
    - docs/src/deployment/docker.md
    - docs/src/deployment/kubernetes.md
    - docs/src/deployment/production.md

key-decisions:
  - "Documented sections were completed to the shipped struct; GarrisonSettings got no serde defaults and no product code changed"
  - "A garrison key on a listed page at a path that no check reads fails the walk, so listing a page does not cover every key on it"
  - "The tokenizer table row gives the default as the cl100k_base encoding, not the literal the code holds, which check-doc-models.sh rejects as a deprecated model id"

requirements-completed: [DOCS-11]

coverage:
  - id: D1
    description: "Every config.yml garrison section on the seven pages loads, validates and has no ignored key"
    requirement: DOCS-11
    verification:
      - kind: integration
        ref: "tests/cli/doc_garrison_yaml_test.rs#documented_config_yml_garrison_sections_load"
        status: pass
    human_judgment: false
  - id: D2
    description: "A garrison example on a page or at a path that no check reads fails the test"
    requirement: DOCS-11
    verification:
      - kind: integration
        ref: "tests/cli/doc_garrison_yaml_test.rs#every_garrison_key_in_the_book_is_checked"
        status: pass
      - kind: unit
        ref: "tests/cli/doc_garrison_yaml_test.rs#the_walk_fires_on_a_page_that_is_not_listed"
        status: pass
    human_judgment: false
  - id: D3
    description: "The prose about required keys and about which file an example is for matches the code"
    requirement: DOCS-11
    verification:
      - kind: manual_procedural
        ref: "crates/paladin-memory/src/config/garrison.rs and src/config/settings.rs#load_from_file read"
        status: pass
    human_judgment: true
    rationale: "No test compares the prose with the code"

duration: 10min
completed: 2026-12-30
status: complete
---

# Phase 70 Plan 17: config.yml garrison sections that load Summary

**The `garrison` sections for the application's `config.yml` on seven docs pages now load with the application
loader, and a walk over `docs/src` fails when an example appears that no check reads.**

With plan 70-15 (agent files), this closes the text of gap G-70-8-WR03. Only the garrison sections are checked.
The complete `config.yml` examples around them are not loaded (FA-70-17-b).

## Performance

- **Started:** 2026-12-30T19:42:06Z (reported by the first executor)
- **Completed:** 2026-12-30T21:02Z
- **Duration:** about 10 min for Task 2 and the close-out. Task 1 and the wait at its tracer gate are not in
  this figure.
- **Tasks:** 2 of 2
- **Files modified:** 8, plus `deferred-items.md`

## Accomplishments

- All seven keys of `GarrisonSettings` in every section, `path` included where the backend is `sqlite`.
- The configuration guide says that a present section has no per-key defaults and lists the five required keys.
- The YAML section at the end of a `bash` block in `docker.md` is now its own `yaml` block.
- The test reads a `config.yml` held as a string in a ConfigMap block.
- The walk has two exceptions, each with a reason: `config.garrison` in the illustrative Helm values on
  `kubernetes.md`, and `replication.garrison` in the illustrative region plan on `production.md`.

## Task Commits

1. **Task 1 (tracer): guides and operations pages** - `bdc9ab9c` (docs)
   - `9f565d1e`: two findings outside the plan, into `deferred-items.md`
2. **Task 2: deployment pages and the walk** - `4e6e1ef6` (docs)
   - `34087a78`: wording fix on the Docker page (deviation 3)
   - `a06b94b2`: `deferred-items.md` names the Docker page too

The plan prescribes one commit per task, so each RED state was run and is quoted below but was not committed
separately.

## RED output

Task 1, as reported by the first executor (15 tests passed, 1 failed; `configuration.md:349` passed):

```text
docs/src/getting-started/configuration.md:914: missing configuration field "garrison.tokenizer"
docs/src/operations/performance-tuning.md:274: missing configuration field "garrison.tokenizer"
docs/src/operations/troubleshooting.md:150: missing configuration field "garrison.garrison_type"
docs/src/user-guides/garrison-memory.md:242: missing configuration field "garrison.garrison_type"
```

Task 2, run before the page edits (22 passed, 2 failed):

```text
docs/src/deployment/docker.md:192: missing configuration field "garrison.tokenizer"
docs/src/deployment/kubernetes.md:408: missing configuration field "garrison.tokenizer"
docs/src/deployment/production.md:255: missing configuration field "garrison.tokenizer"
docs/src/deployment/docker.md:782: `garrison:` in a `bash` block is not checked; move it into a `yaml` block
```

The walk on a scratch copy of `troubleshooting.md` under an unlisted name (file removed after the run):

```text
docs/src/operations/zz-scratch-unlisted.md:150: `garrison` is read by no check; list the page in PAGES or CONFIG_PAGES, or add an exception with its reason
```

The plan-checker case, a `yaml` block that says `garrison:` and does not parse, is covered by
`the_walk_fires_on_a_garrison_block_that_does_not_parse`, both as a block and as a ConfigMap string.

## Read against the code

The plan asks for the struct and the loader to be read again before editing. In this run they were read
after the Task 2 page edits, before the wording fix: `GarrisonSettings` has the seven fields, `path` and
`max_tokens` are optional, there is no `#[serde(default)]`, and `load_from_file` reads the file only. That
matches the plan.

## Verification

Run here, each exit 0, on the tree at `a06b94b2`:

- `make test-cli` (169 passed; 24 of them in `doc_garrison_yaml_test`)
- `make check-gates`
- `./tests/scripts/doc-secret-commands_test.sh` (16 assertions)
- `cargo fmt --all --check`

Run here, exit 0, on the tree at `4e6e1ef6` (only two Markdown files changed afterwards):

- Task 2's `<automated>` verify command, after its commit
- `cargo clippy -p paladin-ai --features cli --test cli -- -D warnings`

Run here on the content of `34087a78`: `check-doc-config.sh` (162 YAML blocks, 0 failed), `check-doc-env.sh`,
`check-doc-models.sh` and the 24 garrison tests.

`git diff bdc9ab9c~1 bdc9ab9c -- docs/src/operations/troubleshooting.md` changes the "Garrison Too Large" code
block only. No file under `src`, `crates` or `k8s`, and not `config.test.yml`, differs from `bdc9ab9c~1`.

Not run: the full workspace `cargo test`, `make api-surface` and `make security` (no product code and no
dependency changed), and the mdBook build (`mdbook` is not installed).

## Tracer gate

Execution stopped after Task 1. The repository owner approved on 2026-12-30 ("Approve 70-17 and 70-18"). No
answer was given on the `tokenizer` wording, so it stays as committed.

## Decisions Made

See `key-decisions` above.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] The tokenizer default could not be written as the code has it**
- **Found during:** Task 1
- **Issue:** `check-doc-models.sh` rejects the literal `gpt-4` in the new `tokenizer` table row.
- **Fix:** the row says "`cl100k_base` encoding". No allowlist entry was added.
- **Committed in:** `bdc9ab9c`

**2. [Rule 2 - Missing critical] The walk is stricter than the plan's wording**
- **Found during:** Task 2
- **Issue:** "belongs to a listed page" would let a nested `garrison` key on a listed page pass unread.
- **Fix:** only the two paths that a check reads pass (`garrison`, and on `config.yml` pages
  `data.config.yml.garrison`). Blocks with several YAML documents are read, and the new fence parser closes a
  fence at a run of backticks at least as long as the opening one (`design-patterns.md` has a four-backtick
  fence).
- **Committed in:** `4e6e1ef6`

**3. [Rule 1 - Bug] My first sentence on the Docker page overstated what is required**
- **Found during:** Task 2, after the commit
- **Issue:** it said the application does not start without "the other keys"; `path` and `max_tokens` are
  optional.
- **Fix:** the sentence names the five required keys and says that loading the file fails without them.
- **Committed in:** `34087a78`

---

**Total deviations:** 3 auto-fixed (1 each of Rules 1, 2, 3)
**Impact on plan:** Test and documentation only.

## Known limits of the walk

- Outside a `yaml` fence, only a `garrison:` at the fence's left edge fails. An indented one, for example in a
  shell heredoc, passes; matching indented lines would also match Rust struct fields.
- A `yaml` block that does not parse fails only if it contains the text `garrison:`.
- It reads `docs/src` only. A search of the repository's Markdown found no `garrison:` block in a README.

## Issues Encountered

A `cargo test` filter for the scratch-page run matched no test (wrong module name). It was rerun with the test
name; only the second run is quoted.

## Known Stubs

None.

## Next Phase Readiness

Plan 70-18 is next. `deferred-items.md` has two findings under "From plan 70-17": the application loads the
`garrison` section but does not use it, so the reduced limits on the troubleshooting and Docker pages change
nothing at run time; and the "GarrisonConfig" table in `garrison-memory.md` gives wrong defaults. Both were
read from the code, not measured in a run.

---
*Phase: 70-ci-evidence-documentation-currency*
*Completed: 2026-12-30*

## Self-Check: PASSED

Commits `bdc9ab9c`, `9f565d1e`, `4e6e1ef6`, `34087a78` and `a06b94b2`, the test file and this summary were found.
