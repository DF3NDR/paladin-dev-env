---
phase: 70-ci-evidence-documentation-currency
plan: 04
subsystem: docs
tags: [cargo-features, shell-guard, cargo-metadata, crate-map, ci-gate]

requires:
  - phase: 54-first-run-usability
    provides: check-version-strings.sh, its EXEMPT list and its fixture harness
provides:
  - "Class 9 in check-version-strings.sh: every features = [...] entry of a workspace crate is checked against cargo metadata"
  - "Class 10: the first column of every Feature flag / Flag table is checked against cargo metadata"
  - "Failures UNKNOWN_FEATURE and FEATURES_UNREADABLE"
  - "A crate map whose snippet, feature tables and prose match the manifests"
affects: [70-05, docs, release-gates]

tech-stack:
  added: []
  patterns:
    - "Docs claims about Cargo features are checked against one `cargo metadata --no-deps --offline` call"
    - "A guard class that cannot be evaluated is skipped and the cause is its own named failure"

key-files:
  created: []
  modified:
    - scripts/check-version-strings.sh
    - tests/scripts/check-version-strings_test.sh
    - docs/src/api-reference/crate-map.md
    - .planning/todos/completed/2026-11-05-cargo-snippets-name-nonexistent-features.md

key-decisions:
  - "The migration guide is exempt from the version classes only; both feature classes (9 and 10) read it"
  - "Class 9 also reads features = [...] under a [dependencies.<name>] header and in commented-out snippets, so 'every entry' holds"
  - "A features = [...] written in prose with no crate to belong to is not read"

requirements-completed: [DOCS-10]

coverage:
  - id: D1
    description: "A docs snippet naming a feature its crate does not declare fails the required CI step"
    requirement: "DOCS-10"
    verification:
      - kind: other
        ref: "./tests/scripts/check-version-strings_test.sh (87 assertions passed); ./scripts/check-version-strings.sh (class 9: 71)"
        status: pass
    human_judgment: false
  - id: D2
    description: "A feature-flag table row naming no feature fails the same step"
    requirement: "DOCS-10"
    verification:
      - kind: other
        ref: "./scripts/check-version-strings.sh (class 10: 148); harness table-* cases"
        status: pass
    human_judgment: false
  - id: D3
    description: "crate-map.md states the real default set, storage composition, llm-all contents and per-crate feature lists"
    requirement: "DOCS-10"
    verification:
      - kind: other
        ref: "./scripts/check-version-strings.sh; make check-doc-models"
        status: pass
    human_judgment: true
    rationale: "The gate proves no named feature is missing; whether the descriptions and prose are accurate is a reading judgment"

duration: 7min
completed: 2026-12-24
status: complete
---

# Phase 70 Plan 04: Cargo Feature Names in Docs Summary

**The version-string gate now checks every Cargo feature the docs name, in snippets and in flag tables, against
`cargo metadata`, and the crate map no longer names `storage-sqlite`, `ml` or `pdf`.**

## Performance

- **Duration:** about 7 min (start not recorded; estimated from file and commit times)
- **Completed:** 2026-12-24T20:17Z
- **Tasks:** 2/2
- **Files modified:** 4

## Accomplishments

- Class 9 "Cargo feature names": 71 entries checked on the real tree (72 measured at planning, less the one removed).
  It reads multi-line arrays, `package =` renames, `//!` lines and the migration guide.
- Class 10 "Feature-flag table rows": 148 tokens checked on the real tree.
- Crate map: the Standard profile resolves, the default set and the `llm-all` and `storage` rows are correct, and the
  `paladin-llm`, `paladin-storage` and `paladin-web` tables list the features the manifests declare.

## Task Commits

1. **Task 1: a snippet naming a missing feature fails the gate** - `9fa58b40` (fix)
2. **Task 2: feature tables gated and corrected, todo closed** - `930d40bf` (docs)

Each task's RED and GREEN steps are in one commit, under the commit message the plan gives. The RED runs are quoted
below.

## TDD evidence

**Task 1 RED** (new harness cases against the unchanged guard): `13/82 assertion(s) failed`, all class 9. Examples:

```text
FAIL: expected non-zero exit for: class 9: a one-line snippet naming a missing feature (got 0)
FAIL: expected non-zero exit for: class 9: a snippet in //! lines (got 0)
FAIL: expected non-zero exit for: no feature entry anywhere gives CLASS_UNMATCHED for class 9 (got 0)
FAIL: expected non-zero exit for: a root manifest cargo cannot read gives FEATURES_UNREADABLE with cargo's message (got 0)
FAIL: output for 'class 9: a non-workspace crate and empty arrays add no finding and no count' does not contain: class 9 Cargo feature names: 1;
```

**Task 1, real tree with the new guard, before the crate-map edit:**

```text
UNKNOWN_FEATURE: docs/src/api-reference/crate-map.md:201: paladin-ai has no feature 'storage-sqlite'
```

**Task 2 RED:** `5/87 assertion(s) failed`, all class 10:

```text
FAIL: expected non-zero exit for: class 10: a 'Feature flag' table row naming no feature (got 0)
FAIL: expected non-zero exit for: class 10: a heading naming a crate narrows a 'Flag' table to that crate (got 0)
FAIL: expected non-zero exit for: class 10: the exempt migration guide is not exempt from feature names (got 0)
FAIL: expected non-zero exit for: no feature-flag table anywhere gives CLASS_UNMATCHED for class 10 (got 0)
FAIL: output for 'class 10: command-line flags, plain cells, other tables and fenced tables are silent' does not contain: class 10 Feature-flag table rows: 4;
```

**Task 2, real tree with class 10, before the crate-map table edit:**

```text
UNKNOWN_FEATURE: docs/src/api-reference/crate-map.md:109: paladin-ai has no feature 'ml'
UNKNOWN_FEATURE: docs/src/api-reference/crate-map.md:117: paladin-ai has no feature 'storage-sqlite'
UNKNOWN_FEATURE: docs/src/api-reference/crate-map.md:160: paladin-content has no feature 'pdf'
```

**After:** harness `87 assertion(s) passed` (67 before this plan, 20 added). The gate, `shellcheck -S warning` on both
scripts, `make check-doc-models` and `cargo fmt --check` pass.

## Checkpoints

**Tracer gate (Task 1):** tracer gate pre-approved by the owner 2026-12-24. The condition was met: the task's verify
command was green before the commit, so execution continued without stopping.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing critical] `[dependencies.<name>]` tables and commented-out snippets are read**
- **Found during:** Task 1
- **Issue:** parsing inline tables only would leave a `features = [...]` entry under a dependency table header
  unchecked, against the plan's truth "every `features = [...]` entry of a workspace crate". A commented-out multi-line
  snippet would have had its entries stripped as comments.
- **Fix:** both forms are parsed, each with a firing case.
- **Commit:** `9fa58b40`

**2. [Rule 1 - Bug] Further false statements in the crate map**
- **Found during:** Task 2
- **Issue:** the page called `paladin-storage` an optional dependency (`Cargo.toml` depends on it unconditionally with
  `sqlite`), the Standard profile said it was adding Anthropic and DeepSeek beside an OpenAI-only default, and the
  `paladin-llm` table said `rand` is gated by a feature (it is a required dependency).
- **Fix:** prose, diagram edge, snippet comments and table column corrected. The note under the tables now also names
  the `paladin-herald` and `paladin-eval` features.
- **Commit:** `930d40bf`

**3. Class 10 reads the migration guide**
- **Found during:** Task 2
- **Issue:** the plan places class 10 over "the scan set", which leaves out the exempt guide, while its header text and
  prohibition say the exemption covers version classes only.
- **Fix:** class 10 reads the guide too, with a firing case. The stricter reading.
- **Commit:** `930d40bf`

---

**Total deviations:** 3 (1 missing coverage, 1 doc bug, 1 scope reading). No package added, no architecture change.

## Issues Encountered

`cargo test`, `cargo clippy` and `make api-surface` (the project's pre-commit protocol) were not run: the plan changes
no Rust source or manifest, and no Rust file includes the crate map or calls the guard. `cargo fmt --check` passes.

## Deferred

Recorded in `deferred-items.md`: the crate map's facade table and the architecture crate map still omit some real
features. Neither names a feature that does not exist.

## Known Stubs

None.

## Next Phase Readiness

Ready for 70-05. The guard runs in the existing CI step, so no workflow change is needed. It now requires `cargo` on
`PATH`, which that job already installs.

## Self-Check: PASSED

The four modified files exist and commits `9fa58b40` and `930d40bf` are in the history.
