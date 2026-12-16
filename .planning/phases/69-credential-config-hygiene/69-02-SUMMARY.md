---
phase: 69-credential-config-hygiene
plan: 02
subsystem: tooling
tags: [shell-guard, env-mutation, set_var, remove_var, allowlist, python3-stdlib]

requires: []
provides:
  - "scripts/check-env-mutation.sh: D-10 offline gate (seam ENV_MUTATION_ROOT; findings ENV_MUTATION, STALE_ALLOW, ALLOW_MALFORMED, ALLOW_NO_REASON; status PROBE_TARGET_MISSING)"
  - "scripts/check-env-mutation.allowlist: <path>|<snippet>|<reason> format header, zero entries"
  - "tests/scripts/check-env-mutation_test.sh: 34-assertion red-first fixture harness, discovered by make test-shell-guards"
affects: [69-16, 69-17]

tech-stack:
  added: []
  patterns:
    - "Comment-stripping lexer that keeps string text (strings are lexed only so // inside one is not a comment)"
    - "Per-line, per-path allowlist with staleness (copied from check-key-shapes)"

key-files:
  created:
    - scripts/check-env-mutation.sh
    - scripts/check-env-mutation.allowlist
    - tests/scripts/check-env-mutation_test.sh
  modified: []

key-decisions:
  - "Scope is src/, tests/, crates/ (required) and benches/ (when present); examples/ excluded on purpose, reason in the script header"
  - "Directories named target and symlinked files are skipped"
  - "A missing allowlist file means no entries (stricter, never looser); the harness fixtures rely on this"
  - "Allowlist findings print the allowlist path and line, never the entry text"
  - "Tracer gate pre-approved by user (2026-12-16)"

patterns-established:
  - "Value-free output: findings carry path and line only, so a credential set through the environment cannot land in a gate log"

requirements-completed: []  # HYG-07 contribution recorded below; plan 69-17 (phase gate) ticks every HYG requirement

duration: n/a
completed: 2026-12-16
status: complete
---

# Phase 69 Plan 02: Env-mutation gate Summary

**A Python-stdlib gate that fails on every `set_var` / `remove_var` under `src/`, `tests/`, `crates/` (and `benches/`), with a per-line reasoned allowlist that fails when stale, proven red on planted fixtures before green. Not wired yet.**

## Accomplishments

- Task 1 (tracer): `scripts/check-env-mutation.sh` and its harness. The rule is a word-boundary match on `set_var` / `remove_var` after `//` and nested `/* */` comments are removed. It catches calls, multi-line calls, `use ... as` aliases (at the import), `macro_rules!` bodies, `#[cfg(test)]` code, and a call after a `//` inside a string. It stays silent on `//`, `///`, `//!` mentions and on look-alikes (`offset_variance`, `test_set_var_count`, `unset_vars`). Missing root or zero `.rs` files is `PROBE_TARGET_MISSING`, exit 2.
- Task 2: allowlist parsing (`<path>|<snippet>|<reason>`), `STALE_ALLOW`, `ALLOW_MALFORMED`, `ALLOW_NO_REASON`, and the format-only `scripts/check-env-mutation.allowlist`.
- Boundary cases are harness cases: zero occurrences gives `STATUS: OK` exit 0; exactly one gives `STATUS: FAIL`, exit 1, one `FAIL: ENV_MUTATION:` line; an entry matching one finding exempts it; the same entry with the call removed gives `STALE_ALLOW`.
- One extra case beyond the plan: the value of a planted call (`inert-planted-value-9f2c`) never appears in the output (T-69-05).

## HYG-07 contribution

Provides the D-10 guard that will hold the tree at zero process-env mutations. The gate is deliberately not in `make check-gates` or CI (`grep -c check-env-mutation Makefile .github/workflows/ci.yml` prints 0 and 0). Plan 69-16 adds the reasoned entries and wires it; plan 69-17 ticks HYG-07. At HEAD the real tree reports 356 mutations in 35 files, which is why the harness never asserts on it.

## Task Commits

1. Task 1 (tracer): `c242e162` test(69-02): env-mutation gate proven red on planted fixtures (HYG-07, D-10)
2. Task 2: `cf4d039c` test(69-02): env-mutation allowlist with staleness (HYG-07, D-10)

Tracer gate pre-approved by user. Its `<verify>` (`bash tests/scripts/check-env-mutation_test.sh && bash -n scripts/check-env-mutation.sh`) was re-run after the Task 1 commit and passed.

## RED runs (quoted)

**Task 1, harness against a placeholder script that exits 0** (`FAILED: 21 of 23 assertion(s) failed`; the two passes were the vacuous negative leak check and the checksum check):

```
FAIL: expected non-zero exit for: a plain set_var call in src/ is red (got 0)
FAIL: expected non-zero exit for: a remove_var call in tests/ is red (got 0)
FAIL: expected non-zero exit for: a set_var inside a #[cfg(test)] module is red (got 0)
FAIL: expected non-zero exit for: a call split across lines is red at the identifier (got 0)
FAIL: expected non-zero exit for: a use import of set_var with an alias is red (got 0)
FAIL: expected non-zero exit for: a macro_rules! body holding the call is red (got 0)
FAIL: expected non-zero exit for: a call under crates/x/src/ is red (got 0)
FAIL: expected non-zero exit for: a // inside a string literal does not hide a later call on the line (got 0)
FAIL: expected non-zero exit for: line numbers stay correct after a multi-line block comment (got 0)
FAIL: expected non-zero exit for: a call under benches/ is red when benches/ exists (got 0)
FAIL: expected exit 1 for: exactly one occurrence is STATUS: FAIL exit 1 (got 0)
FAIL: expected exit 2 for: a missing tests/ root is PROBE_TARGET_MISSING exit 2 (got 0)
FAIL: expected exit 2 for: a missing src/ root is PROBE_TARGET_MISSING exit 2 (got 0)
FAIL: expected exit 2 for: a missing crates/ root is PROBE_TARGET_MISSING exit 2 (got 0)
FAIL: expected exit 2 for: a tree with the roots but zero .rs files is PROBE_TARGET_MISSING (got 0)
(plus 6 silent-case and count failures: no "STATUS: OK" line from the placeholder)
```

I then added a firing assertion to the leak case so it is not vacuous.

**Task 2, new allowlist cases against the Task 1 script** (`FAILED: 8 of 34 assertion(s) failed`):

```
FAIL: expected non-zero exit for: an entry whose call was deleted fails STALE_ALLOW (got 0)
FAIL: output for 'an entry naming the right snippet but another path does not exempt' does not name: FAIL: STALE_ALLOW: scripts/check-env-mutation.allowlist:1:
FAIL: expected non-zero exit for: a line with two fields is ALLOW_MALFORMED (got 0)
FAIL: output for 'an empty third field is ALLOW_NO_REASON' does not name: FAIL: ALLOW_NO_REASON: scripts/check-env-mutation.allowlist:1:
FAIL: 'only the un-exempted line is reported' wanted 1 line(s) with 'FAIL: ENV_MUTATION:', got 2
FAIL: expected zero exit (silent) for: an entry matching exactly one finding exempts it and the run is OK (got 1)
FAIL: expected zero exit (silent) for: # lines and blank lines in the allowlist are ignored (got 1)
FAIL: expected zero exit (silent) for: a reason that itself holds a pipe is still one reason (got 1)
```

## Verification

- `bash tests/scripts/check-env-mutation_test.sh`: `OK: all 34 assertions passed`, including the `git ls-files | cksum` before/after check.
- `bash -n scripts/check-env-mutation.sh`: clean.
- `test "$(grep -vcE '^\s*(#|$)' scripts/check-env-mutation.allowlist)" = 0`: true.
- `grep -c 'examples/' scripts/check-env-mutation.sh`: 1 (exclusion stated in the header).
- `make test-shell-guards`: `check-env-mutation_test.sh` passes (34 assertions) in the run, but the target as a whole exits 1 because of a pre-existing, unrelated failure; see below.

## Deviations from Plan

None in scope. Beyond the plan's case list I added: `examples/` stays silent, a `//` inside a string does not hide a later call, line numbers survive a multi-line block comment, a `benches/` firing case, missing `src/` and `crates/` roots, header-only and comment-ignored allowlists, a reason containing a pipe, and the no-value-leak case. Acceptance counts (7 firing, 5 silent or probe) are met or exceeded.

## Issues Encountered

**`make test-shell-guards` is red at HEAD for a reason outside this plan.** `tests/scripts/check-key-shapes_test.sh` fails its real-tree assertion: `FAIL: KEY_SHAPE: .planning/phases/69-credential-config-hygiene/69-03-PLAN.md:146: aws-access-key-id`. Plan 69-03's committed text (commit `9e67b407`, the phase planning commit) quotes the AWS documentation placeholder access-key id literally. The loop runs guards alphabetically and stops at the first failure, so every guard after `check-key-shapes` (for example `check-migration-allowlist`, `check-version-strings`) did not run in my invocation. I did not touch it: it belongs to plan 69-03's text, not to this plan. Logged in `deferred-items.md`; 69-03's executor or the phase gate should reword that line, because it will also fail `make check-gates` (`check-key-shapes`) and any commit-time scan.

## Known Stubs

None.

## Threat Flags

None. The gate reads source files and prints path and line only.

## Self-Check: PASSED

- scripts/check-env-mutation.sh, scripts/check-env-mutation.allowlist, tests/scripts/check-env-mutation_test.sh: all FOUND.
- Commits c242e162 and cf4d039c: FOUND in `git log`.
