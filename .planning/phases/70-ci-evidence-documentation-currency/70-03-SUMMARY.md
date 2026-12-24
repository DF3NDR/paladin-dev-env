---
phase: 70-ci-evidence-documentation-currency
plan: 03
subsystem: docs
tags: [rustdoc, rate-limits, openai, evidence, coverage, runbook]

requires:
  - phase: 43-rate-pacing
    provides: the retry-header parser and the 2026-10-09 attestation this plan replaces
provides:
  - 70-CI-EVIDENCE.md, with OpenAI's verbatim retry-header wording, URL, status and fetch time
  - Retry-header rustdoc that rests on the quote and states where the parser departs from the guide
  - Rendering doc comments on EmbeddingPort and SanctumPort; corrected worker.rs and principal.rs comments
  - 70-BARE-HOST-RUNBOOK.md for the maintainer's walk
affects: [70-10, 70-11, cadence]

tech-stack:
  added: []
  patterns:
    - "A vendor claim in rustdoc cites a fetched quote with its date and evidence file"

key-files:
  created:
    - .planning/phases/70-ci-evidence-documentation-currency/70-CI-EVIDENCE.md
    - .planning/phases/70-ci-evidence-documentation-currency/70-BARE-HOST-RUNBOOK.md
    - .planning/todos/pending/2026-12-24-openai-retry-header-precedence-and-should-retry.md
  modified:
    - crates/paladin-llm/src/rate_limit_headers.rs
    - crates/paladin-ports/src/output/embedding_port.rs
    - crates/paladin-ports/src/output/sanctum_port.rs
    - src/application/services/run/worker.rs
    - crates/paladin-core/src/platform/container/principal.rs

key-decisions:
  - "The retry-header rustdoc states three divergences from OpenAI's guide, not two: the reset-header fallback also goes against it (D-24 extended, documentation only)"
  - "The identical literal backslash-n defect on SanctumPort was repaired with EmbeddingPort, as planned"

requirements-completed: [DOCS-13, DOCS-15]

coverage:
  - id: D1
    description: "OpenAI retry-header names rest on a dated verbatim quote, and the parser's divergence is stated"
    requirement: "DOCS-15"
    verification:
      - kind: unit
        ref: "cargo test -p paladin-llm --lib rate_limit_headers (24 passed); --doc (5 passed)"
        status: pass
    human_judgment: true
    rationale: "Whether the quotations match the vendor page and are not paraphrased is a reading judgment"
  - id: D2
    description: "The EmbeddingPort, SanctumPort, worker.rs and principal.rs doc comments render and describe the right item"
    requirement: "DOCS-13"
    verification:
      - kind: unit
        ref: "cargo test -p paladin-ports --doc (248 passed, 0 failed, 97 ignored); make doc-check; make api-surface"
        status: pass
    human_judgment: false
  - id: D3
    description: "Runbook for the bare-host coverage walk"
    verification: []
    human_judgment: true
    rationale: "Only the maintainer's walk at plan 70-11 shows whether the runbook can be followed"

duration: 12min
completed: 2026-12-24
status: complete
---

# Phase 70 Plan 03: Retry-header quote, doc comments and bare-host runbook Summary

**OpenAI's own retry-header wording, fetched and dated, now backs the rustdoc, which says where Paladin's parser does the opposite; four broken doc comments are repaired and the bare-host coverage walk has a runbook.**

## Performance

- **Duration:** about 12 min
- **Started:** 2026-12-24T19:34Z
- **Completed:** 2026-12-24T19:46Z
- **Tasks:** 3 of 3
- **Files modified:** 12

## Accomplishments

- Fetched the rate-limits guide (HTTP 200, final URL on `developers.openai.com`, 2026-12-24T19:34:55Z) and
  recorded the header rows and retry sentences verbatim in `70-CI-EVIDENCE.md`. No key, no paid call.
- Replaced the 2026-10-09 operator attestation on the OpenAI header constants. The Anthropic quote and the
  notes on the Anthropic constants are unchanged. The source diff is comment lines only.
- Re-flowed the one-line doc comments on `EmbeddingPort` and `SanctumPort`. Six more doctests compile and
  pass and three more `rust,ignore` blocks show as ignored; no example needed a change.
- Wrote the bare-host runbook, with predictions marked as predictions.

`cargo test -p paladin-ports --doc` before: 242 passed, 0 failed, 94 ignored. After: 248 passed,
0 failed, 97 ignored.

## Task Commits

1. **Task 1: OpenAI retry-header documentation rests on a fetched quote** - `e3b39e42` (docs, tracer)
2. **Task 2: Broken doc comments render and say what is true** - `45d6ce7d` (docs)
3. **Task 3: Bare-host coverage runbook** - `f4f36326` (docs)

**Tracer gate:** tracer gate pre-approved by the owner 2026-12-24, on condition that Task 1's own checks
were green. They were (`rate_limit_headers` lib and doc tests, the grep assertions,
`check-key-shapes.sh`), so execution continued without a checkpoint.

## Verification

- `cargo test -p paladin-llm --lib rate_limit_headers` and `--doc rate_limit_headers`: pass
- `make doc-check` (default and all-features docs, workspace doctests): pass
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`: pass
- `cargo fmt --all --check`, `make api-surface` (unchanged), `./scripts/check-key-shapes.sh`: pass
- `grep -rnF '\n///' crates src --include=*.rs`: no hits (FA-70-03-a)
- A full `cargo test` was not run: the Rust changes are comment-only, their doctests ran under
  `make doc-check`, and the orchestrator asked for targeted runs to save disk.

## Decisions Made

- The reset-header divergence is recorded beside the other two (see Deviations).

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing critical] A third divergence from the guide, not named in the plan**
- **Found during:** Task 1
- **Issue:** The sentence block the plan asked to quote also says "Don’t use x-ratelimit-reset-* to
  schedule a retry." The parser's hints do fall back to a reset value when no explicit delay exists. Quoting
  the advice without saying so would break the plan's prohibition on leaving a reader to believe Paladin
  follows it.
- **Fix:** Stated in the module's "Precedence" section, in `70-CI-EVIDENCE.md` and in the new todo. The
  precedence list also gained the fourth fallback the code has (the smallest reset when no dimension
  reports a remaining count), which the old text left out.
- **Files modified:** `rate_limit_headers.rs`, `70-CI-EVIDENCE.md`, the new todo
- **Commit:** `e3b39e42`

**Smaller differences from the plan's wording:**
- The todo says a precedence change would affect every adapter that calls `hints_from_headers`, not only
  OpenAI-compatible ones: the two explicit headers are read before the family match.
- The old `RETRY_AFTER_MS` text about Azure OpenAI and `openai-python` (an unverified research assumption,
  A3) was dropped with the rest of that paragraph.

---

**Total deviations:** 1 auto-fixed (1 missing critical).
**Impact on plan:** Documentation only; no parser line changed.

## Issues Encountered

- `lcov.info` is not ignored by git. The runbook tells the maintainer not to commit it. Not changed here.

## Known Stubs

None.

## User Setup Required

The bare-host walk in `70-BARE-HOST-RUNBOOK.md` can be done at any time; plan 70-11 stops to collect it.

## Next Phase Readiness

- `70-CI-EVIDENCE.md` has empty sections waiting for plans 70-10 (Codecov) and 70-11 (bare-host walk).
- CIREL-12 is not ticked: a runbook does not settle it.

## Self-Check: PASSED

The three task commits and the seven created or moved files exist.
