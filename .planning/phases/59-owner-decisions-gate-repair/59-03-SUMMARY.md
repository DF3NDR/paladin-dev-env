---
phase: 59-owner-decisions-gate-repair
plan: 03
subsystem: release-gates
tags: [migration-guide, semver-allowlist, shell-guard, tomllib, heading-contract]
status: complete

requires:
  - phase: 52
    provides: "check-migration-allowlist.sh set-equality gate and its regression harness (PRIM-05)"
provides:
  - "MIGRATION.md section 12 (v0.11.1 -> v0.12.0) with subsections 12.1..12.8 and an empty 12.2 deliberate-break register; section 11 freeze note"
  - "check-migration-allowlist.sh reads 12.2 through the single constant OPEN_REGISTER=\"12\""
  - "Named failures HEADING_MISSING, HEADING_DUPLICATE, HEADING_ORDER, REGISTER_TABLE_MISSING (fence-aware)"
  - "tomllib crate-wide-allow mirror with WORKSPACE_LINT_OVERRIDE and MANIFEST_PARSE_ERROR"
  - "Harness grown from 23 to 51 assertions, each new failure mode red-first"
affects: [60-71 every phase recording a deliberate break, 71-release]

tech-stack:
  added: []
  patterns:
    - "A gate that reads a window first proves the window exists (count outside fences, then extract)"
    - "Manifest lint overrides are read structurally with python3 -I tomllib, never line-matched"

key-files:
  created: []
  modified:
    - MIGRATION.md
    - scripts/check-migration-allowlist.sh
    - tests/scripts/check-migration-allowlist_test.sh
    - .cargo/semver-checks-allowlist.toml
    - Makefile
    - docs/src/deployment/cicd.md

key-decisions:
  - "OPEN_REGISTER is a named constant edited once per milestone, not derived from the workspace version (still 0.11.1 until Phase 71)"
  - "Heading counting and extraction skip triple-backtick fences, so a heading only inside a fence is HEADING_MISSING"
  - "A workspace-level cargo-semver-checks lints table is a named failure rather than expanded per member (the allowlist forbids wildcards)"
  - "Old case 12d (missing terminator runs into frozen registers) was re-pinned: it is now the named HEADING_MISSING and the frozen row is asserted unread"

requirements-completed: [GATE-01, GATE-02, GATE-04]

duration: ~30min
completed: 2026-12-02
---

# Phase 59 Plan 03: Re-point the deliberate-break gate to 12.2 Summary

**check-migration-allowlist.sh now reads MIGRATION.md section 12.2 and fails with a named error on any missing, renamed, duplicated, misordered or fence-only heading or missing table header, and mirrors crate-wide lint overrides with tomllib instead of awk.**

## Accomplishments

- MIGRATION.md has a fourth part, `# 12. Upgrading from v0.11.1 to v0.12.0`, with `## 12.1` to `## 12.8` mirroring section 11 and an empty `## 12.2` register (exact header row `| Crate | Type / Trait | Change | Mitigation | Deliberate-breaking? | Req |`). The scope note now says four parts and a freeze note states section 11 is no longer read. Section 12 contains no placeholder token (`grep -c TBD MIGRATION.md` is 0).
- The guard reads the 12.2 window only. Before extraction it counts opener and terminator outside code fences and exits 1 with `HEADING_MISSING`, `HEADING_DUPLICATE` or `HEADING_ORDER`; after extraction it requires the exact table header once (`REGISTER_TABLE_MISSING`).
- The crate-wide-allow mirror is a `python3 -I` `tomllib` read of `Cargo.toml` and `crates/*/Cargo.toml`: every key under `package.metadata."cargo-semver-checks".lints` is collected whatever its value or spelling; a workspace-level lints table is `WORKSPACE_LINT_OVERRIDE`; an unparseable manifest is `MANIFEST_PARSE_ERROR`. The `comm -23` comparison is unchanged.
- Makefile help, `.cargo/semver-checks-allowlist.toml` header and `docs/src/deployment/cicd.md` name section 12.2.

## Task Commits

1. Task 1 (tracer): `dabb15d` - section 12 skeleton, guard re-pointed to 12.2, heading errors
2. Task 2: `f65cd2a` - REGISTER_TABLE_MISSING, remaining heading cases, idempotency case, help/doc text
3. Task 3: `8180333` - tomllib mirror and its eight cases

Tracer gate (auto mode): after `dabb15d` the tracer `<verify>` was re-run (`bash tests/scripts/check-migration-allowlist_test.sh && make check-migration-allowlist && grep -c '^## 12\.2 ' MIGRATION.md | grep -qx 1`) and passed, so expansion proceeded.

## Red-first evidence

**Task 1, renamed heading, against the unmodified guard** (harness fixtures re-pointed to section 12, guard still reading 11.2): the guard exits 0 on a register whose heading was renamed `## 12.2b `, comparing two empty sets.

```
FAIL: expected non-zero exit for: a renamed ## 12.2 heading is a named failure, not a silent empty-set pass (got 0)
  | MIGRATION.md §11.2 deliberate-breaking crate|type pairs:
  | Allowlist crate|type pairs:
  | Allowlist is set-equal to the MIGRATION.md §11.2 deliberate-breaking register (crate|type pairs).
  | Every crate-wide cargo-semver-checks allow is mirrored by an allowlist entry (crate|lint pairs).
FAIL: expected HEADING_MISSING in guard output for: the renamed-heading failure names HEADING_MISSING, got: ...
❌ 12/22 assertion(s) failed.
```

(The other 11 failures in that run are the fixture-reading cases, which are red for the same reason: the unmodified guard reads an absent 11.2 window.) After the guard change: `✅ 23 assertion(s) passed.`

**Task 2.** `REGISTER_TABLE_MISSING` was red against the Task 1 guard:

```
FAIL: expected REGISTER_TABLE_MISSING in guard output for: the missing-header failure names REGISTER_TABLE_MISSING, got:
  | ... ::error::Allowlist and MIGRATION.md §12.2 deliberate-breaking crate|type pairs are not set-equal ...
❌ 1/36 assertion(s) failed.
```

The cases for missing opener, duplicate opener, missing terminator, misordered headings and fence-only opener passed immediately because Task 1 had already implemented those checks (see Deviations). To show they are not vacuous, they were run against a scratch mutant guard with the checks removed: renamed, missing-opener, duplicate-opener, missing-terminator and fence-only cases all failed with `(got 0)`, and removing the order block alone produced `FAIL: expected HEADING_ORDER in guard output ...`. The mutant files lived in the scratchpad and were deleted.

**Task 3.** All seven mirror spellings were red against the awk mirror (each `expected non-zero exit ... (got 0)`):

```
FAIL: expected non-zero exit for: a crate-wide lint set to "warn" is not mirrored (got 0)
FAIL: ... single-quoted literal 'allow' ... (got 0)
FAIL: ... spelled as a dotted key ... (got 0)
FAIL: ... spelled in an inline table ... (got 0)
FAIL: ... set through a { level = ... } table ... (got 0)
FAIL: expected non-zero exit for: a workspace-level cargo-semver-checks lints table (got 0)
FAIL: expected non-zero exit for: an unparseable crate manifest (got 0)
❌ 14/51 assertion(s) failed.
```

After the tomllib change: `✅ 51 assertion(s) passed.`

## Verification

- `bash tests/scripts/check-migration-allowlist_test.sh`: 51 assertions passed
- `make check-migration-allowlist`, `make check-gates`, `make test-shell-guards`: exit 0
- `grep -c '^## 12\.[1-8] ' MIGRATION.md` = 8; `grep -c '^# 12\. ' MIGRATION.md` = 1; exactly one `## 12.2 ` and one `## 12.3 `
- Idempotency (GATE-01): harness case 13h runs the guard twice on one fixture and asserts identical status and output; the closing BEFORE/AFTER checksum of MIGRATION.md and the allowlist still passes.
- Concurrency (GATE-01, backstop): the guard writes only inside its own `mktemp -d` scratch removed by an EXIT trap; the new window file lives in that scratch too.
- Existing failure modes (missing MIGRATION.md, missing allowlist, set mismatch, row-level pairs, wildcard-free entries) are all still asserted by the original cases and still pass; none was weakened.

## Deviations from Plan

**1. [Rule 3 - Blocking] Fixture helpers re-pointed to section 12 in Task 1, not Task 2.**
- **Found during:** Task 1
- **Issue:** Once the guard reads 12.2, every harness fixture written with `## 11.2 ` (helpers `write_migration`, `write_migration_three_parts`, cases 12a-12f) would be red, and the plan requires no commit to leave `make test-shell-guards` red. The renamed-heading case also cannot be red for the right reason until the fixtures use 12.2.
- **Fix:** Renamed section numbers 11->12, 10->11, 9->10 in the helpers and cases 12a-12f within Task 1 (the Task 2 rename work, done earlier). Task 2 then added the remaining cases.
- **Commit:** `dabb15d`

**2. [Rule 1 - Bug] Case 12d re-pinned.**
- **Issue:** 12d asserted that a missing terminator makes the window run on into a frozen register and read its row. With the heading contract that path is gone: a missing terminator is `HEADING_MISSING`.
- **Fix:** 12d now asserts the named `HEADING_MISSING` and that the frozen pair is not read. Strictly stronger than the old assertion.
- **Commit:** `dabb15d`

**3. [Rule 2 - Missing functionality] Task 2 heading cases were not independently red against the committed guard.**
- The plan asked each case to be run red first. Task 1 (the tracer) legitimately had to ship the full opener/terminator/fence logic, so only `REGISTER_TABLE_MISSING` could be shown red against it. The rest were proven non-vacuous with the scratch mutant guard described above; the idempotency case is a property check and has no meaningful red form.

**4. Harness header row.** The fixtures' table header row was changed to the exact 12.2 header (`Type / Trait`, `Deliberate-breaking?`) held in one `REGISTER_HEADER` variable, because the guard now requires that exact row; the previous fixture header used different wording.

Tooling: shellcheck is not installed in this container, so `shellcheck --severity=warning` was not run on the changed scripts (CI's pre-commit job is the authoritative run). `bash -n` passes on both scripts.

## Known Stubs

None.

## Threat Flags

None. The only new surface is the `python3 -I` tomllib parse of maintainer-reviewed repository manifests (T-59-09, accepted: parse only, no eval).

## Self-Check: PASSED

- Files: MIGRATION.md, scripts/check-migration-allowlist.sh, tests/scripts/check-migration-allowlist_test.sh, .cargo/semver-checks-allowlist.toml, Makefile, docs/src/deployment/cicd.md all present and modified.
- Commits `dabb15d`, `f65cd2a`, `8180333` exist on the branch.
