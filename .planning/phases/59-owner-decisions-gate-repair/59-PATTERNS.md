# Phase 59: Owner Decisions & Gate Repair - Pattern Map

**Mapped:** 2026-12-02
**Files analyzed:** 30 new/modified (grouped below)
**Analogs found:** 30 / 30 (every file has an in-repo analog; two are role-match only)

This phase edits bash guards, their harnesses, ADRs, the advisory register and CI wiring. There is no Rust. Analogs are other guards, harnesses, allowlists and ADRs. Line numbers are from reads on 2026-12-02.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|---|---|---|---|---|
| `.planning/decisions/0064-msrv-1-94.md` | ADR | doc | `.planning/decisions/0063-thread-and-job-tenant-visibility.md` | exact |
| `.planning/decisions/0065-chrono-chrono-tz-disposition.md` | ADR | doc | `0063-...md` (+ `0024` for Considered Options) | exact |
| `.planning/decisions/0066-rmcp-pin-policy.md` | ADR | doc | `0063-...md` | exact |
| `.planning/decisions/PROMOTION.md` | index | doc | its own 0060-0063 rows (lines ~80-87) | exact |
| `.planning/decisions/0024-*.md`, `0044-*.md` ("Amended by") | ADR amend | doc | `0063` header line 7 and Decision 1 amendment paragraph | exact |
| `SECURITY-EXCEPTIONS.md`, `deny.toml`, `.cargo/audit.toml` | config / register | transform | existing 23 rows (e.g. row at line ~92 `review_date`) | exact |
| `MIGRATION.md` (new section 12, `## 12.2`, `## 12.3`) | doc / register | doc | `MIGRATION.md` section 11 (`# 11.` line 5, `## 11.2` line 44, `## 11.3` line 55) | exact |
| `scripts/check-migration-allowlist.sh` | guard | batch / transform | itself (re-point 11 to 12, add heading checks, tomllib mirror) | exact |
| `tests/scripts/check-migration-allowlist_test.sh` | test | request-response | itself (cases 12a-12f) | exact |
| `.cargo/semver-checks-allowlist.toml` (header comments) | config | doc | itself, lines 3-30 | exact |
| `scripts/check-findings-log.sh` + `tests/scripts/check-findings-log_test.sh` | guard + test | transform | itself (lines 91-97 regexes, 140-215 passes) | exact |
| `scripts/release-body-fit.sh`, `scripts/finalize-release-body.sh` (+ 3 tests) | utility lib | file-I/O | themselves (`*_LIB_ONLY` seam) | exact |
| `scripts/check-advisory-register.sh` | guard | transform | itself (python heredoc, lines 65-251) | exact |
| `tests/scripts/check-advisory-register_test.sh` (NEW) | test | request-response | `tests/scripts/check-version-strings_test.sh` | role-match |
| `scripts/check-version-strings.sh` + test (MSRV class) | guard + test | transform | itself | exact |
| `scripts/check-key-shapes.sh` (+ `.allowlist`) (NEW) | guard | batch / file-I/O | `scripts/check-doc-models.sh` + `check-doc-models.allowlist` | role-match |
| `scripts/check-first-log-line.sh` (NEW) | guard | transform | `scripts/check-no-stub-panics.sh` (static source scan) | role-match |
| `tests/scripts/check-key-shapes_test.sh`, `check-first-log-line_test.sh` (NEW) | test | request-response | `check-version-strings_test.sh` | role-match |
| `scripts/check-semver.sh`, `tests/scripts/check-semver_test.sh` | guard + test | batch | themselves (`CHECK_SEMVER_LIB_ONLY` seam, line 73) | exact |
| `.github/workflows/ci.yml` (new Semver job, new steps) | config | event-driven | `semver:` job (line ~409) and `License & Dependency Policy` steps (lines 126-200) | exact |
| `Makefile` (`check-gates`, new targets) | config | batch | `check-gates` line 285, `.PHONY` + `##` help style | exact |
| `.github/rulesets/protect-main-branch.json` + 4 docs (PR 2 only) | config / doc | doc | itself (line 159 context) | exact |

## Pattern Assignments

### ADRs 0064, 0065, 0066 and PROMOTION.md (doc)

**Analog:** `.planning/decisions/0063-thread-and-job-tenant-visibility.md`

**Header shape** (lines 1-13):
```markdown
# ADR-0063: Threads and jobs are tenant-visible through the run-read rule

## Status

Accepted

Amended 2026-11-04 (Phase 57).

**Date:** 2026-10-31

**Phase:** 53 (Tenant Isolation Closure), plan 53-07; ...

**Amends ADR-0054** (...)

## Context
...
## Decision
1. **Bold rule sentence.** Supporting detail ...
## Consequences
```
Sections to copy: `Status`, `Date`, `Phase`, `Context`, `Decision` (numbered, bold lead sentence), `Consequences`, plus `Considered Options` / `Code Locations` from ADR-0024. Phase 59 ADRs state `Phase: 59`. Cite the evidence listed in RESEARCH "ADR authoring". Re-run `ls .planning/decisions/00NN-*.md` before writing (D-05).

**Reversibility lines (D-01, D-07):** copy the CONTEXT wording `Reversibility: one-way` / `costly` into the Consequences section.

**PROMOTION.md index row** (line ~83; one row per ADR, appended after 0063):
```markdown
| 0063 | `thread-and-job-tenant-visibility` | Thread and job tenant visibility, amending ADR-0054 -- ... (D-15, D-00e, Phase 53, plan 53-07) |
```
then change `**Next free ADR number: 0064**` (line 85) and add a dated note in the line-87 style: "the line advances by **one** ... `ls .planning/decisions/00NN-*.md` ... confirmed no other file held the number ... the 00NN row was appended after 00NN-1". Three ADRs advance it to 0067 (one note per ADR, or one note stating three).

**Amend, don't rewrite** (ADR-0024 schema fields `patched`/`unaffected`, plain-ISO `review_date`; ADR-0044 version-free `Semver Checks`): use the 0063 line 7 `Amended <date> (Phase 59).` plus an in-place paragraph that quotes the old sentence (0063 line 27 style).

---

### `scripts/check-advisory-register.sh` (guard, transform) - add CLAUSE4 patched range, CLAUSE5 review_date, seams

**Analog:** itself. Header documents the clauses (lines 4-37); add two clauses to that header.

**Seam pattern to add** (replaces hard-coded paths at lines 52-56; same style as `VERSION_STRINGS_ROOT`):
```bash
WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOT="${ADVISORY_REGISTER_ROOT:-${WORKSPACE_ROOT}}"
REGISTER="${ROOT}/SECURITY-EXCEPTIONS.md"
DENY_TOML="${ROOT}/deny.toml"
AUDIT_TOML="${ROOT}/.cargo/audit.toml"
CARGO_LOCK="${ROOT}/Cargo.lock"
TODAY="${ADVISORY_REGISTER_TODAY:-}"   # pass as a 5th python arg
```

**Named-failure accumulation pattern** (lines 241-248, append new clauses to the same `failures` list so nothing hides):
```python
failures.append(
    f"CLAUSE3_DEAD_CRATE: register row {rid}'s crate field ({crate_field!r}) names "
    "no crate present in Cargo.lock."
)
...
if failures:
    print("FAIL")
    for f in failures:
        print(f"FAIL: {f}")
    sys.exit(0)
print("OK")
```
Bash wrapper maps line 1 to exit (lines 254-272): `STATUS_LINE=$(head -n1 <<<"${REPORT}")`.

**Field list to extend** (lines 153-156): add `patched` (key presence, not truthiness, since `[]` is legal; the current `str(row.get(f,"")).strip()` test at line 208 treats `[]` as `"[]"`, which passes).

**Lock parsing:** current clause 3 uses a regex over `name = "..."` (lines 225-226). CLAUSE4 needs versions, so parse with `tomllib` (`lock["package"]` name/version) and collect all versions per crate. Fail only when EVERY locked version is patched/unaffected (`quick-xml` has 0.32.0 and 0.41.0). Use the `_ver` / `satisfies` / `parse_review_date` sketches in RESEARCH "Code Examples"; unparseable requirement is its own named failure, never a skip. `review_date` must be `^\d{4}-\d{2}-\d{2}$`, real calendar date, and `date < today` fails (the review date itself is green).

**Never-silent missing input** (lines 75-90) already exists: keep `MISSING_INPUT`.

---

### `tests/scripts/check-advisory-register_test.sh` (NEW test)

**Analog:** `tests/scripts/check-version-strings_test.sh` (no register test exists today).

**Header and scaffold** (lines 22-39):
```bash
set -uo pipefail
WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GUARD="${WORKSPACE_ROOT}/scripts/check-version-strings.sh"
if [ ! -f "${GUARD}" ]; then echo "ERROR: guard script not found at ${GUARD}" >&2; exit 1; fi
SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/check-version-strings-test.XXXXXX")"
cleanup() { rm -rf "${SCRATCH}"; }
trap cleanup EXIT
FAILED=0
ASSERTIONS=0
```

**Fixture helpers** (lines 51-111): `make_tree DIR` builds a passing fixture, `fresh NAME` sets `$FX`, `plant FILE TEXT`, `replace_in FILE OLD NEW`, `tree_sums`, `run_guard ROOT` which sets env seam and captures `LAST_OUTPUT`/`LAST_STATUS`:
```bash
run_guard() {
    LAST_OUTPUT="$(VERSION_STRINGS_ROOT="$1" "${GUARD}" 2>&1)"
    LAST_STATUS=$?
}
```
Adapt to `ADVISORY_REGISTER_ROOT` and `ADVISORY_REGISTER_TODAY`.

**Assertions** (lines 113-150): `assert_fire ROOT DESC NEEDLE...` (non-zero exit and every named token present) and `assert_silent`. Order: failing cases first, passing cases, real tree, closing checksum (`real_sums` lines 42-49, `BEFORE_SUMS`).

Planted cases to write (RESEARCH GATE-06): locked version inside `patched`; two-version crate with one patched stays green; both patched goes red; past date; free-text date; invalid calendar date (`2026-02-30`); date equal today green; unparseable requirement; missing `patched` key. Real-tree case pins `ADVISORY_REGISTER_TODAY` to a fixed in-window date. Use a root-safe approach (container is uid 0, never `chmod`).

---

### `scripts/check-migration-allowlist.sh` (guard, batch) - GATE-01/02/04

**Analog:** itself.

**Current open/close window to replace** (line 97):
```bash
awk '/^## 11\.2 /{flag=1; next} /^## 11\.3 /{flag=0} flag' "${MIGRATION_FILE}" \
    | { grep -E '^\| `' || test $? -eq 1; } \
    | awk -F'|' '{ ... }' | sort -u > "${MIGRATION_PAIRS}"
```
Re-point to `12.2`/`12.3` via one named constant (edit one token per milestone, as `check-findings-log.sh` does with `IN_RE`). Before extraction add an exactly-one check for each heading, mirroring the existing missing-input style (lines 55-62):
```bash
if [ ! -f "${MIGRATION_FILE}" ]; then
    echo "ERROR: MIGRATION.md not found at ${MIGRATION_FILE}" >&2
    exit 1
fi
```
New failures use the same `echo "ERROR: ..." >&2; exit 1` shape (`ERROR: ... exactly one ...`). Keep POSIX awk (mawk locally): no `\s`, no gawk extensions. Keep the Y-marker scan over fields 6..NF (lines 103-107).

**Crate-wide mirror (GATE-04): replace the awk loop at lines 158-175** with python/`tomllib` over `Cargo.toml` plus `crates/*/Cargo.toml`, reading `package.metadata."cargo-semver-checks".lints` and `workspace.metadata."cargo-semver-checks"` and collecting every key regardless of value or spelling. Emit `crate | lint` into `MANIFEST_LINTS` (same file formats), keep the `comm -23` compare (line 177). A workspace-level override is a named failure `WORKSPACE_LINT_OVERRIDE` (open decision A7). Scratch-dir convention to keep (lines 64-65):
```bash
SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/check-migration-allowlist.XXXXXX")"
trap 'rm -rf "${SCRATCH}"' EXIT
```
Update the two echo lines (128, 135, 188) and the header text from 11.2 to 12.2.

**Harness** `tests/scripts/check-migration-allowlist_test.sh`: planted-defect idiom (RESEARCH, from this file):
```bash
sed -i 's/^## 12\.2 /## 12.2b /' "${f_mig}"
write_allowlist "${f_allow}" ""
assert_fire "${f_mig}" "${f_allow}" "a renamed register heading with a Y row and an empty allowlist"
```
Rename 11->12, 10->11, 9->10 in cases 12a-12e; move real-tree case 12f; keep a case proving a `Y` row in frozen section 11.2 is not read. Add cases: missing, renamed, duplicated opener, missing/misordered terminator, one per mirror spelling (`warn`, `'allow'`, workspace table, dotted key, inline table).

**MIGRATION.md section 12 skeleton:** copy section 11's eight subsection headings and the `## 11.2` table header row (`| Crate | Type / Trait | Change | Mitigation | Deliberate-breaking? | Req |`), empty. Update the "three parts, newest first" note at line 3 to four parts and add a freeze note for 11. Section 12 text must not contain the four-letter placeholder token that CI greps for. Land skeleton, guard and harness together (Pitfall 4).

---

### `scripts/check-findings-log.sh` (GATE-03) and its test

**Analog:** itself.

**Regexes to tighten** (lines 91-97):
```python
HEAD_RE = re.compile(r"^### (DF-(\d+))\b")
ANY_HEAD_RE = re.compile(r"^#{1,3} ")
IN_RE = re.compile(r"^in v0\.11\.1\b(.*)$", re.DOTALL)
OUT_REASON_RE = re.compile(r"^\((.+)\)", re.DOTALL)  # greedy: nested parentheses work
```

**Heading drop to repair** (lines 149-158): the `else: current = None` branch silently drops a malformed `### DF-` heading. Replace with a finding appended to `findings` (same tuple shape `(line, token, id, hint)`):
```python
findings.append((entry["line"], "DUPLICATE_ID", entry["id"], "this id already heads an earlier entry ..."))
```
New tokens: `BAD_HEADING`, plus vacuous `out`, `duplicate of` cycles/chains, stop-list pointers (`TBD`, `TODO`, `none`, `n/a`, `tbc`, `-`). Extend the pass-3 branches at lines 201-215 (`NO_POINTER`, `BAD_OUT`). The fence logic at lines 141-148 already skips the template heading; keep it. Verify against the real log (36 entries, must stay green) with `make check-findings-log`.

---

### `scripts/release-body-fit.sh` / `scripts/finalize-release-body.sh` (GATE-05) and three tests

**Analog:** themselves; sourcing seam `RELEASE_BODY_FIT_LIB_ONLY` (line 60, 323).

**Unchecked write to fix** (`release-body-fit.sh` 274-277):
```bash
if [ "${original}" -le "${limit}" ]; then
    cp -- "${in_file}" "${out_file}"
    return 0
fi
```
Pattern to apply (house style already used nearby for non-zero returns, e.g. `|| return 1` at lines 270-272, 283):
```bash
cp -- "${in_file}" "${out_file}" || { echo "ERROR: cannot write ${out_file}" >&2; return 1; }
```
**Also fix** in `finalize-release-body.sh` `_frb_fit_composed_body_in` (line 404): `printf '%s' "${curated_out}" > "${curated_file}"` (line ~430), the second `compose_release_body ... "${output}"` call, and the `cat "${err_file}" >&2` / `fitted="$(cat ...)"` reads. The python helper path (`sizes="$(_rbf_python_fit ...)" || return 1`) is already correct; leave it.

**Tests:** call `release_body_fit_for_create`, `_frb_fit_composed_body_in`, `compose_release_body` through the LIB_ONLY seams with an unwritable target. Use a nonexistent directory (reproduced `rc=0` today), never `chmod` (uid 0).

---

### `scripts/check-version-strings.sh` + test (GATE-09, MSRV class)

**Analog:** itself (306 lines; same python-heredoc, `CLASS_UNMATCHED` never-vacuous convention, `VERSION_STRINGS_ROOT` seam). Read it at implementation time for the class table to extend. Source of truth: `workspace.package.rust-version` in root `Cargo.toml` line 18, parsed with `tomllib` (already parsed by the script).

Rules from RESEARCH: equality classes (manifest literal, `ci.yml` msrv job parsed as YAML, anchored README/docs phrases), a floor class for `Dockerfile*` (`FROM rust:1.93-...` must be >= MSRV major.minor), a bare `1.88` substring is wrong (`async-trait = "0.1.88"`; transcripts like `rustc 1.88.0 (...)`). Each class matches at least one real site or fails `CLASS_UNMATCHED`. Test: `make_tree` extends with MSRV fixture files; one planted disagreement per class using `plant` / `replace_in`.

---

### `scripts/check-key-shapes.sh` + allowlist (NEW, GATE-08)

**Analog:** `scripts/check-doc-models.sh` and `scripts/check-doc-models.allowlist`.

**Allowlist file format to copy exactly** (`check-doc-models.allowlist`):
```
# <path>|<line substring>|<reason>
# <path> is relative to the repository root. ... Every entry needs a reason ...
# an entry that exempts no hit fails the gate as STALE_ALLOW ...
# Blank lines and lines starting with '#' are ignored.
docs/src/appendix/sentinel.md|// Not .model("gpt-4")  // ❌ No vision|troubleshooting line that ...
```
Named failures to reuse from `check-doc-models.sh` (lines 34-41, 152-158, 205-212): `ALLOW_MALFORMED`, `ALLOW_NO_REASON`, `STALE_ALLOW`, summary line `FAIL: <M> ... in <F> file(s)[; <S> STALE_ALLOW ...]`. Adapt the entry to `<path>|<literal>|<reason>` (per-literal exemption). Enumerate with `git -C "${KEY_SHAPES_ROOT:-$WORKSPACE_ROOT}" ls-files -z` (not `find`), skip `Cargo.lock` and non-UTF-8 files, scan `.planning/` too (A10). Output must not echo the secret: `path:line: <shape> (<first 6 chars>…)`. Do not copy `CLASS_UNMATCHED` from `check-version-strings.sh`; prove regexes with planted fixtures (`git init` + `git add` in scratch).

---

### `scripts/check-first-log-line.sh` (NEW, GATE-08)

**Analog (role-match):** `scripts/check-no-stub-panics.sh` (static source scan guard; read it at implementation time for the report format) with python-heredoc shape from `check-advisory-register.sh`.

Rule 1 (whole-config in a log macro, planted `info!("Loaded configuration: {:?}", config);`) over `src/main.rs`, `src/bin/*.rs`, `src/config/setup.rs`. Rule 2 (credential-named fields only in types with manual redacting `Debug`) is droppable if measurement is noisy (A6). Test is `tests/scripts/check-first-log-line_test.sh`, copied from the `check-version-strings_test.sh` scaffold.

---

### `scripts/check-semver.sh`, `tests/scripts/check-semver_test.sh` (GATE-07 PR 1)

**Analog:** itself.

**One-line re-pin** (line 86): `SEMVER_BASELINE_VERSION="0.11.0"` to `"0.11.1"`. The test hard-codes the baseline at line 67 (`BASELINE="0.11.0"`); replace with a read through the existing seam, same technique the test already uses for the crate list:
```bash
done < <(
    # shellcheck source=scripts/publish-crates.sh
    PUBLISH_CRATES_LIB_ONLY=1 source "${REAL_PUBLISH_CRATES}"
    printf '%s\n' "${CRATES[@]}"
)
BASELINE="0.11.0"      # replace: source the script with CHECK_SEMVER_LIB_ONLY=1 and read SEMVER_BASELINE_VERSION
```
Update the `CLEAN_LINE` / notice text at lines 67-69 consistently. Header comment and `Makefile` line 277 comment mention the old name.

---

### `.github/workflows/ci.yml` (GATE-07 job, new guard steps)

**Analog:** the existing `semver:` job (name at line ~409, comments 368-407) and `License & Dependency Policy` steps.

**PR 1:** add a second job with a NEW job id and `name: Semver Checks` that runs `./scripts/check-semver.sh`; leave the old `name: Semver Checks (vs v0.11.0)` job and the ruleset JSON untouched (`check-workflow-triggers.sh` clause 3 requires every ruleset context to resolve to a job name). **PR 2** deletes the old job and edits `.github/rulesets/protect-main-branch.json` (line 159 `"context": "Semver Checks (vs v0.11.0)"`) in the same commit, plus `docs/src/appendix/{branch-protection,release-checklist,release-automation}.md` and `docs/src/deployment/cicd.md`. Leave `MIGRATION.md` line 7 alone.

**New guard step shape** (lines 144-145, 181-182):
```yaml
      - name: Check advisory exception register
        run: ./scripts/check-advisory-register.sh
      ...
      - name: Check user-facing version strings (FIRST-03)
        run: ./scripts/check-version-strings.sh
```
Every new guard (key shapes, first-log-line, register test via `make test-shell-guards` already in CI) needs its own named step in this job; CI does not call `make check-gates`. `check-doc-models` already lacks a step (open question 4). The `msrv` job name `MSRV (Rust 1.88)` is a covered literal, rename left to Phase 63.

---

### `Makefile` (new targets, `check-gates`)

**Analog:** `check-gates` line 285 and the `.PHONY` + `##` help + one-line recipe style (lines 250-257):
```make
.PHONY: check-findings-log
# Deliberately NOT part of check-gates: ...
check-findings-log: ## Verify every DF-nn entry ... 
	@./scripts/check-findings-log.sh
...
check-gates: check-changelogs check-crate-names check-advisory-register ... check-doc-models ## Run all offline release-gate guards
```
Append `check-key-shapes check-first-log-line` to the `check-gates` prerequisite list and add a `.PHONY` target each. Keep builds out of `check-gates`. `test-shell-guards` globs `tests/scripts/*_test.sh`, so new tests need no list edit. Update the help text mentioning section 11.2 (Makefile ~213) and the semver comment (line 277).

---

### Register rows: `SECURITY-EXCEPTIONS.md`, `deny.toml`, `.cargo/audit.toml` (SEC-18)

**Analog:** the 23 existing rows. Row keys (11 fields): `id class crate path why_present why_not_fixable owner review_date scope compensating_control revisit_condition`; add `patched` and `unaffected` (GATE-06). Example row shape (`SECURITY-EXCEPTIONS.md`, ~line 150):
```toml
id = "RUSTSEC-2026-0367"
class = "vulnerability"
crate = "zip"
path = "zip 3.0.0 -> utoipa-swagger-ui 9.0.2 [build-dependencies] -> paladin-web (...)"
...
review_date = "2026-12-31"
```
Set `review_date` to a plain ISO date per row (RESEARCH proposed dates), move the "or the first planning day of ..." wording to `revisit_condition`, correct stale `why_not_fixable` and the prose comments in `deny.toml` / `.cargo/audit.toml` in the same commit (D-16, Pitfall 8). Land data BEFORE the date clause (Pitfall 1). Patched/unaffected values: RESEARCH table "Patched-range data".

## Shared Patterns

### Fixture seam + planted defect (every guard change)
**Source:** `tests/scripts/check-version-strings_test.sh` (lines 22-150) and `check-migration-allowlist_test.sh`.
**Apply to:** every guard edit and new guard. Failing case first, then passing, then real tree, then no-mutation checksum. Seam names: `VERSION_STRINGS_ROOT`, `MIGRATION_FILE`/`ALLOWLIST_FILE`/`MANIFEST_ROOT`, `*_LIB_ONLY`. New seams: `ADVISORY_REGISTER_ROOT`, `ADVISORY_REGISTER_TODAY`, `KEY_SHAPES_ROOT`.

### Report-everything, named-failure python block
**Source:** `scripts/check-advisory-register.sh` lines 73-90, 241-272.
**Apply to:** register, findings-log, version-strings, key-shapes, first-log-line. Line 1 is a status token (`OK`, `FAIL`, `MISSING_INPUT`, `MARKER_ERROR`); one `FAIL:` line per finding; bash wrapper maps to exit code. Missing input is a named failure, never an empty pass. Run python as `python3 -I` when reading fixture input.

### Allowlist with reasons and STALE detection
**Source:** `scripts/check-doc-models.allowlist` and `check-doc-models.sh` (lines 34-41, 152-158, 205-212).
**Apply to:** key-shape scan.

### CI wiring
**Source:** `.github/workflows/ci.yml` lines 144-198.
**Apply to:** every new/changed guard, one named step in `License & Dependency Policy`; also list it in `docs/src/deployment/cicd.md` row ~61.

### Register-edit commit shape (ADR-0024 mirroring)
**Source:** `SECURITY-EXCEPTIONS.md` machine block between `BEGIN/END MACHINE-READABLE REGISTER` markers, plus `deny.toml` and `.cargo/audit.toml`.
**Apply to:** all SEC-18 edits; one commit touches all three when text or ids change; re-run `grep -c <id>` across the three after each commit.

## No Analog Found

| File | Role | Data Flow | Reason |
|---|---|---|---|
| `tests/scripts/check-advisory-register_test.sh` | test | request-response | No harness exists for this guard; only the scaffold from `check-version-strings_test.sh` is reusable. |
| Semver-range comparator in `check-advisory-register.sh` | utility | transform | No stdlib semver; use the RESEARCH `_ver`/`satisfies` sketch and fail closed. |
| Maintainer ruleset swap (D-18 step 2) | process | human action | Not scriptable; the plan must carry an explicit human checkpoint with recorded date and `gh api repos/DF3NDR/paladin-dev-env/rulesets/20868126` read-back (precedent: `58-CI-EVIDENCE.md`). |

## Metadata

**Analog search scope:** `scripts/`, `tests/scripts/`, `.planning/decisions/`, `Makefile`, `.github/workflows/ci.yml`, `.github/rulesets/`, `SECURITY-EXCEPTIONS.md`
**Files read in full or by range:** about 14 (guards, harness scaffold, ADR-0063, PROMOTION.md, ci.yml, Makefile, allowlist)
**Not re-read (RESEARCH.md already holds the facts):** `check-version-strings.sh` body, `check-doc-models.sh` body, `check-no-stub-panics.sh`, `check-semver.sh` body. Read these at implementation time.
**Pattern extraction date:** 2026-12-02
