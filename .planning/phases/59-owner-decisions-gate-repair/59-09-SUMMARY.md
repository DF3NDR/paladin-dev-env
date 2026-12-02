---
phase: 59-owner-decisions-gate-repair
plan: 09
subsystem: security-governance
tags: [secret-scan, key-shapes, gate, check-gates, ci, allowlist, shell-guard, gate-08]
status: complete

requires:
  - phase: 59
    provides: "Plan 59-03 migration-allowlist edits to the Makefile and cicd.md, and 59-07 ci.yml changes, so this plan built on the current files"
provides:
  - "scripts/check-key-shapes.sh: tracked-tree credential key-shape scan over git ls-files -z, .planning/ included, with KEY_SHAPES_ROOT and KEY_SHAPES_ALLOWLIST seams"
  - "Ten named shapes: AWS access key id, OpenAI project key, Anthropic key, generic sk- key, GitHub token, Slack token, Google API key, PEM private-key header, z.ai-style key, JWT"
  - "Named failures KEY_SHAPE, STALE_ALLOW, ALLOW_MALFORMED, ALLOW_NO_REASON, NO_TRACKED_FILES, GIT_MISSING"
  - "scripts/check-key-shapes.allowlist: 8 reasoned per-literal, per-path entries covering the 9 real fixture hits"
  - "tests/scripts/check-key-shapes_test.sh: 40 assertions, picked up by make test-shell-guards"
  - "Makefile check-key-shapes target in check-gates; ci.yml step 'Check tracked tree for credential key shapes (GATE-08)' in License & Dependency Policy; cicd.md row updated"
affects: [59-10, 60-rmcp-migration]

tech-stack:
  added: []
  patterns:
    - "Output carries path, line, shape and at most a 6-character prefix, never the value"
    - "Per-literal exemption in the check-doc-models.allowlist format; a tracked allowlist is exempt only in its own literal field"
    - "Planted harness values assembled at runtime from two halves, and every guard run is checked for leaking any of them"

key-files:
  created:
    - scripts/check-key-shapes.sh
    - scripts/check-key-shapes.allowlist
    - tests/scripts/check-key-shapes_test.sh
  modified:
    - Makefile
    - .github/workflows/ci.yml
    - docs/src/deployment/cicd.md

key-decisions:
  - "A tracked allowlist is exempt from the scan only on the literal field of a valid entry line; the same text in a comment or a reason still fails"
  - "AWS, GitHub fixed-length and Google shapes are token-bounded on both sides; open-ended shapes are bounded on the left only"
  - "Status token on line 1 (STATUS: OK, FAIL, NO_TRACKED_FILES or GIT_MISSING), one FAIL: line per finding, a summary line last"

requirements-completed: []

duration: ~25min
completed: 2026-12-02
---

# Phase 59 Plan 09: Tracked-Tree Key-Shape Scan Summary

**`make check-gates` and CI's License & Dependency Policy job now fail on any credential-shaped literal committed anywhere in the tracked tree (ten shapes, `.planning/` included); every existing hit is a reasoned per-literal exemption and output never shows more than a 6-character prefix.**

GATE-08 has two halves. This plan is the scan half; plan 59-10 finishes it, so GATE-08 is deliberately not marked complete here.

## Performance

- **Tasks:** 2 of 2 (Task 1 was the tracer)
- **Files:** 3 created, 3 modified.

## Accomplishments

- Task 1 (tracer): scanner with the AWS shape, per-literal allowlist engine, harness, Makefile target in `check-gates`, the named CI step and the cicd.md row. Tracer gate (auto mode): `<verify>` re-run after the commit (harness, `make check-key-shapes`, `make check-gates`, CI grep), all green, so expansion proceeded.
- Task 2: the other nine shapes, an allowlist entry with a reason for each of the six remaining real hits, and the full harness: one planted red case per shape (the five GitHub prefixes and `github_pat_` included, the PEM header with and without an algorithm word), `ALLOW_MALFORMED` (two forms), `ALLOW_NO_REASON` (empty and blank), `Cargo.lock` skip, non-UTF-8 skip, near-miss quiet case and a hostile-filename case.
- Real tree: `make check-key-shapes` reports `OK: 5050 file(s) scanned, 0 credential key shape(s) (allowlisted: 9)`. The harness file itself scans clean.

## Task Commits

1. Task 1 (tracer): `a5a7229` - scanner, allowlist, harness, Makefile target, CI step, cicd.md row
2. Task 2: `a01e62d` - nine more shapes, six allowlist entries, shape/syntax/skip/injection harness cases

## Red-first runs (D-04)

- **Task 1:** the harness was written before the guard existed and run: `ERROR: guard script not found at .../scripts/check-key-shapes.sh`, exit 1. After the scanner was added all 15 assertions passed.
- **Task 2:** the 15 new shape cases were added and run against the Task 1 scanner (AWS only): 15 of 40 assertions failed, one `expected non-zero exit ... (got 0)` per non-AWS shape (OpenAI, Anthropic, generic sk, ghp, gho, ghu, ghs, ghr, github_pat, Slack, Google, PEM with and without algorithm word, z.ai, JWT). After the shapes were added only the real-tree assertion failed (6 unexplained fixture hits); after the allowlist entries all 40 passed.

## Real-tree hits and exemptions

Nine hits in six files, all test fixtures, none a credential. Each is allowlisted by its exact literal in its exact path (8 entries; the two `minio.rs` lines share one literal):

| Shape | Location | What it is |
|---|---|---|
| aws-access-key-id | `crates/paladin-llm/src/redaction.rs` (1), `crates/paladin-storage/src/minio.rs` (2) | the AWS documentation's published placeholder id, used as redactor input and a dummy `MinioConfig` access key |
| anthropic-key | `crates/paladin-llm/src/redaction.rs`, `src/application/cli/tests/command_tests.rs`, `src/application/cli/tests/mod.rs`, `tests/cli/integration_tests.rs` | made-up Anthropic-shaped values in unit and integration tests |
| generic-sk-key | `src/application/cli/tests/command_tests.rs` | a placeholder asserted only to start with `sk-` |
| jwt-token | `crates/paladin-llm/src/redaction.rs` | a made-up JWT-shaped redactor input |

No hit was a real credential, so the STOP condition did not trigger. Values were extracted by program into the allowlist and were never printed in full during this plan.

## Decisions Made

- **Self-referential allowlist:** the allowlist is a tracked file that necessarily holds each literal, so scanning it would always fail. A match inside the allowlist file is exempt only when it is the literal field of a valid, non-comment entry line. A key in a comment or a reason still fails (harness case `aws-tracked-allowlist-comment`). This is narrower than skipping the file by name.
- **Bounded matching:** AWS, fixed-length GitHub tokens, Google and z.ai are rejected when a token character touches either end, so a longer token is not reported as a prefix hit. Open-ended shapes are bounded on the left only. All shapes are bounded on the left so `task-...` cannot read as `sk-...`.
- **Output layout:** line 1 is the status token; findings follow as `FAIL: KEY_SHAPE: <path>:<line>: <shape> (<prefix>...)`; the summary line is last. Malformed allowlist lines are reported by line number only, since the line may hold a value.
- **Exit codes:** 0 clean, 1 findings or a bad or stale allowlist, 2 usage error, `GIT_MISSING` or `NO_TRACKED_FILES`.

## Verification

- `bash tests/scripts/check-key-shapes_test.sh`: 40 assertions passed.
- `make check-key-shapes`: exit 0. `make check-gates`: exit 0. `make test-shell-guards`: exit 0.
- `grep -q 'run: ./scripts/check-key-shapes.sh' .github/workflows/ci.yml`: found.
- Allowlist: 8 entries, every one with three `|`-separated fields and a non-empty reason; zero `STALE_ALLOW` on the real tree.
- The harness holds no complete key-shaped literal: only the halves `"sk-proj-"` and `"sk-ant-"` appear, and the scanner reports the harness clean.
- Not run here: `shellcheck` and `make security` (not installed in this container). `bash -n` passes on both new scripts.

## Deviations from Plan

### Plan statements adjusted

- **Hit count differs from RESEARCH.** RESEARCH measured `AKIA` 9 hits in 4 files with an unbounded pattern. With the plan's word-bounded shape the real tree has 3 AWS hits in 2 files. The other 6 strings (all in `minio.rs` and two `.planning/` documents) begin `AKIA` but are 21 characters, one longer than an access key id, so they are not the shape. Total hits across all shapes are still 9, in 6 files. The two `.planning/` documents RESEARCH expected as hits are therefore not allowlisted, because they do not match.
- **Known limit of bounding:** a real AWS id embedded in a longer alphanumeric run (for example inside a base64 blob) is not reported. This is the cost of word-bounded matching the plan asks for; it removes the 21-character false positives.
- **Status token wording.** The plan says "a status token on line 1"; this is implemented as `STATUS: <token>`. Named failures also appear on their own `FAIL:` lines.
- The harness has 40 assertions against the plan's list of about 12 cases: it adds the per-path, tracked-allowlist, blank-reason, empty-literal, `Cargo.lock`, near-miss and hostile-filename (T-59-26) cases.

### Auto-fixed Issues

None. No Rule 1-3 fixes were needed.

**Total deviations:** 0 auto-fixed, 0 architectural.

## Issues Encountered

- `make test-shell-guards` first failed with `.github/workflows/ was mutated by this test run: M .github/workflows/ci.yml`. That harness compares `git status` for `.github/workflows/`, so it tripped on my uncommitted CI edit. It passed after Task 1 was committed (88 assertions).

## Known Stubs

None.

## Threat Flags

None. The scanner is read-only, opens no network endpoint and adds no auth path. Mitigations T-59-23 to T-59-26 are in place and tested: CI and `check-gates` scan on every PR (T-59-23), the harness fails any run whose output contains a complete planted value (T-59-24), a second literal in an exempt file still fails and a stale entry fails (T-59-25), and a hostile tracked filename is read as data with no command evaluated (T-59-26).

## Next Phase Readiness

- Plan 59-10 completes GATE-08. REQUIREMENTS.md still lists GATE-08 as pending, by instruction.
- Any later fixture that adds a credential-shaped literal to the tree needs an allowlist entry with a reason in the same commit, or the Policy job goes red.

## Self-Check: PASSED

- FOUND: scripts/check-key-shapes.sh (executable), scripts/check-key-shapes.allowlist, tests/scripts/check-key-shapes_test.sh (executable)
- FOUND: script contains `ls-files -z`, `KEY_SHAPES_ROOT`, `STALE_ALLOW`, `NO_TRACKED_FILES`, `GIT_MISSING`, `ALLOW_MALFORMED`, `ALLOW_NO_REASON`
- FOUND: Makefile `check-gates` line contains `check-key-shapes`; ci.yml contains `run: ./scripts/check-key-shapes.sh`
- FOUND commits: a5a7229, a01e62d
