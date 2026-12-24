# Phase 70: CI Evidence & Documentation Currency - Pattern Map

**Mapped:** 2026-12-24
**Files analyzed:** 22 file groups (new and modified)
**Analogs found:** 21 / 22

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match |
|---|---|---|---|---|
| `scripts/check-doc-env.sh` (new) + `.allowlist` | utility (guard) | batch / file-I/O | `scripts/check-doc-models.sh` + `.allowlist` | exact |
| `scripts/check-cli-name.sh` (new) | utility (guard) | batch / file-I/O | `scripts/check-env-mutation.sh`; scan set from `check-doc-models.sh` | exact |
| `scripts/check-ignore-inventory.sh` (new) | utility (guard) | batch (two-way set compare) | `scripts/check-codeql-dismissals.sh` | role-match |
| `tests/scripts/check-{doc-env,cli-name,ignore-inventory}_test.sh` (new) | test | batch | `tests/scripts/check-codeql-dismissals_test.sh`, `check-version-strings_test.sh` | exact |
| `scripts/check-version-strings.sh` + harness | utility | batch | itself (classes 1-8) | exact |
| `scripts/check-codeql-dismissals.sh` + harness | utility | batch | itself (clauses 1-5) | exact |
| `CODEQL-DISMISSALS.md` | config (register) | file-I/O | its existing rows | exact |
| `Makefile` | config | batch | `check-*` targets, lines 224-246 and 301 | exact |
| `.github/workflows/ci.yml` | config | event-driven | gate steps in `cargo-deny` job; Codecov step | exact |
| `src/application/cli/commands/setup_check.rs` | controller (CLI command) | request-response | itself | exact |
| `tests/cli/setup_check_test.rs` (new), `tests/cli/mod.rs`, `tests/cli/snapshots/` | test | request-response | `tests/cli/arsenal_list_env_test.rs`, `run_export_test.rs` | exact |
| `src/bin/paladin-cli.rs`, `commands/onboarding.rs`, `templates/env.rs`, `cli/error_impl.rs`, `examples/*` | controller/utility | transform (string rename) | in place | exact |
| `crates/paladin-llm/src/rate_limit_headers.rs` | model (rustdoc) | transform | its own "Verified against" notes | exact |
| `crates/paladin-ports/.../embedding_port.rs` | port (rustdoc) | transform | none needed (mechanical reflow) | n/a |
| `src/application/services/run/worker.rs`, `crates/paladin-core/src/platform/container/principal.rs` | rustdoc | transform | in place | exact |
| `docs/src/contributing/testing-guide.md` | docs | file-I/O | existing tables; `CODEQL-DISMISSALS.md` marker pair | role-match |
| `docs/src/appendix/cli-setup-check.md`, `api-reference/crate-map.md`, other `docs/src` pages, READMEs | docs | file-I/O | in place | exact |
| `70-CI-EVIDENCE.md` (new) | evidence record | file-I/O | `58-CI-EVIDENCE.md`, `47-CI-EVIDENCE.md` | exact |
| CIREL-12 runbook (new) | docs (planning) | file-I/O | no close analog read | none |
| `.planning/codebase/{CONCERNS,TESTING}.md` | docs (generated) | batch | `gsd-codebase-mapper` output (D-19) | exact |

## Pattern Assignments

### New guard scripts (`check-doc-env.sh`, `check-cli-name.sh`, `check-ignore-inventory.sh`)

**Shell skeleton** (`scripts/check-env-mutation.sh` lines 64-80):
```bash
set -euo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOT="${ENV_MUTATION_ROOT:-${WORKSPACE_ROOT}}"

if [ "$#" -gt 0 ]; then
    echo "ERROR: unknown argument: $1" >&2
    echo "Usage: $0   (seam: ENV_MUTATION_ROOT)" >&2
    exit 2
fi
if ! command -v python3 >/dev/null 2>&1; then
    echo "ERROR: python3 is required for the probe." >&2
    exit 2
fi
```
The body is `exec python3 - "${ROOT}" ... <<'PY'`. `check-doc-models.sh` lines 93-137 show the alternative `--root/--allowlist` flag form. Use one seam style per script.

**Header comment convention:** purpose and requirement id, scanned set, rule, allowlist format, named failures, `Usage:` and `Exit:` lines (`check-doc-models.sh` lines 1-81).

**Scan discovery** (`check-doc-models.sh` lines 183-195). Walk directories explicitly, sorted:
```python
def discover():
    found = []
    readme = os.path.join(root, "README.md")
    if os.path.isfile(readme):
        found.append(readme)
    for top, suffixes in (("docs/src", (".md",)), ("examples", EXAMPLE_SUFFIXES)):
        base = os.path.join(root, top)
        for dirpath, dirnames, filenames in os.walk(base):
            dirnames.sort()
            for name in sorted(filenames):
                if name.endswith(suffixes):
                    found.append(os.path.join(dirpath, name))
    return found
```
For `check-doc-env.sh`, "read by code" needs string literals apart from comments. Reuse the lexer `rust_spans` / `split_rust` (`check-doc-models.sh` lines 302-378).

**Allowlist parsing** (`check-doc-models.sh` lines 219-243):
```python
parts = line.split("|", 2)
if len(parts) != 3 or not parts[0].strip() or not parts[1]:
    problems.append(f"ALLOW_MALFORMED: {allowlist_path}:{number}: "
                    "want '<path>|<line substring>|<reason>'")
    continue
if not parts[2].strip():
    problems.append(f"ALLOW_NO_REASON: ...")
    continue
entries.append({"path": parts[0].strip(), "needle": parts[1], "line": number, "used": 0})
```
**Exemption and stale entry** (lines 554-578):
```python
exempt = [e for e in entries if e["path"] == name and e["needle"] in raw]
...
stale = [e for e in entries if e["used"] == 0]
...
print(f"STALE_ALLOW: {allowlist_path}:{entry['line']}: entry "
      f"'{entry['path']}|{entry['needle']}' exempts no flagged line")
```
**Allowlist file header:** copy the comment block of `scripts/check-doc-models.allowlist` (path, substring, reason; a reason says why the line is deliberate; an unused entry fails).

**Never vacuous** (`check-doc-models.sh` lines 522-528):
```python
if not files:
    print(f"ZERO_FILES: no file to scan under {root} ...")
    print("FAIL: 0 file(s) scanned (ZERO_FILES); a gate that reads nothing proves nothing")
    sys.exit(2)
```
Also fail when zero env names, zero code reads or zero `#[ignore]` sites are parsed. Output ends with one `OK: ...` or `FAIL: ...` summary line.

**Ignore inventory, marker-bounded table** (`check-codeql-dismissals.sh` lines 92-108):
```python
BEGIN_MARKER = "<!-- BEGIN MACHINE-READABLE REGISTER -->"
END_MARKER = "<!-- END MACHINE-READABLE REGISTER -->"
...
if begin_count != 1 or end_count != 1:
    print("MARKER_ERROR")
    ...
between = register_text[begin_idx:end_idx]
```
Use `<!-- BEGIN IGNORE INVENTORY -->` / `END`. Key rows on `(file, fn)`. Accumulate every missing and extra row into one `failures` list before the verdict (lines 231-235).

### Harnesses `tests/scripts/check-*_test.sh`

**Analog:** `tests/scripts/check-codeql-dismissals_test.sh`. `make test-shell-guards` picks up any `*_test.sh` (Makefile lines 309-321), so no registration is needed. New scripts need the executable bit.

**Fixture lifecycle** (lines 26-44):
```bash
set -uo pipefail
WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GUARD="${WORKSPACE_ROOT}/scripts/check-codeql-dismissals.sh"
SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/check-codeql-dismissals-test.XXXXXX")"
cleanup() { rm -rf "${SCRATCH}"; }
trap cleanup EXIT
FAILED=0
ASSERTIONS=0
```
**Order:** failing cases first (each `assert_fire` pins a needle naming the clause, lines 104-120), then `assert_silent`, then the real tree, then a no-mutation check (lines 186-211).
`check-version-strings_test.sh` adds the `make_tree` / `fresh` / `plant` / `replace_in` helpers: one green fixture, one change per case. Committed fixture directories (`tests/scripts/fixtures/check-doc-models/<case>/`) are the other accepted form.

### `scripts/check-version-strings.sh` (D-07, new feature class)

**Extension points:**
- `CLASS_NAMES` dict: add `9: "Cargo feature names"`. It drives `counts`, `CLASS_UNMATCHED` and the OK line automatically.
- Name collection already loads every manifest with `tomllib`. Feature sets come from `cargo metadata --no-deps --offline` (research Pattern 4a).
- The class 1 regex is line-by-line:
```python
PIN_RE = re.compile(
    r'(?<![\w\-])([A-Za-z0-9_][A-Za-z0-9_\-]*)\s*=\s*'
    r'(?:"([^"\n]*)"|\{(.*?)(?:\}|$))'
)
PACKAGE_RE = re.compile(r'(?<![\w\-])package\s*=\s*"([^"]*)"')
```
  The new class needs its own multi-line parse over `texts[path]`.
- Named failures are appended as `(token, detail)` pairs; findings print `path:line: ...`.
- Header text "Offline: no network, no cargo" must change.
- Harness `make_tree` has no `[workspace] members` and no `src/`. `cargo metadata` needs both, plus one feature pin so the class is not unmatched.

### `scripts/check-codeql-dismissals.sh` (D-20)

- `REQUIRED_FIELDS` (lines 144-148): add `"anchor"`.
- Add clause 6 after clause 5 (lines 209-229), appending `CLAUSE_ANCHOR: ...` to `failures`. Clause 5 already strips the suffix with `re.sub(r"(:[0-9]+){1,2}$", "", path_field)`. Code is in research "Anchor clause".
- Update the header clause list ("Five clauses", "eleven fields"), the `echo` banner, the OK sentence and the numbered help lines 259-267.
- Harness `one_entry` (lines 76-92) uses `path = "Makefile"` with no line number. Add `anchor = "..."` there, a drifted-line fire case and a matching-line silent case.

### `Makefile` (D-11)

Lines 228-230:
```make
.PHONY: check-doc-models
check-doc-models: ## Verify docs/src, examples/, ... carry no deprecated ... model id (DF-18, D-17)
	@./scripts/check-doc-models.sh
```
Append each new target name to the `check-gates` prerequisite list (line 301).

### `.github/workflows/ci.yml`

**Guard step** in job `cargo-deny` ("License & Dependency Policy"). CI does not call `make check-gates`, so each guard needs its own step:
```yaml
      # Phase 69 HYG-07 / D-10: <what it enforces>. CI runs each gate script
      # itself and does not call `make check-gates`, so the gate needs its own step.
      - name: Check tests do not mutate the process environment (HYG-07)
        run: ./scripts/check-env-mutation.sh
```
The job installs stable Rust and runs `chmod +x scripts/*.sh`, so `cargo metadata` is available there.

**Current Codecov step** (near line 1645, job `coverage`). Replace comment and step with research Pattern 1:
```yaml
      # Report-only: .codecov.yml sets informational: true on both status
      # blocks, so this upload never gates a build. Without CODECOV_TOKEN
      # an upload can fail silently (especially on fork PRs), which is why
      # fail_ci_if_error is deliberately not set here (D-02) -- ...
      - name: Upload coverage to Codecov
        if: always()
        uses: codecov/codecov-action@v5
        with:
          files: lcov.info
          flags: combined
          token: ${{ secrets.CODECOV_TOKEN }}
```
The `cli-tests` job (`CLI Snapshot Tests`) already runs the whole `cli` target with a zero-tests guard. The new snapshot needs no CI edit.

### `src/application/cli/commands/setup_check.rs` (D-12, D-13)

**Current defect** (lines 293-334): `HashMap<String, Vec<&CheckResult>>` iteration; `Skip` printed only `if verbose`; trailing space in `"  ✓ {} "`, `⚠`, `✗`, `○`.
```rust
for (category, checks) in &categorized {
    println!("{}:", category);
    for check in checks {
        match &check.status {
            ...
            CheckStatus::Skip(msg) => {
                if verbose {
                    println!("  ○ {} ", check.name);
                    formatter.info(&format!("  {}", msg));
                }
            }
```
- `CheckCategory` (lines 30-36) derives `Debug, Clone, Copy`; add `PartialEq, Eq`. Remove `use std::collections::HashMap;` (line 15).
- Skip messages already read `<VAR> not configured` (lines 175, 194, 213, 234, 255). No new wording is needed.
- Keep the `Skipped:` summary line gated on `verbose` (line 362) and the exit-code block (lines 367-377).
- Rename strings at line 156 and lines 383-385.
- Keep the unit tests' injected-lookup style (no env mutation) and the WR-03 no-echo tests (lines 490-547):
```rust
let none = |_: &str| None;
let result = check_openai(&none).await;
assert!(matches!(result.status, CheckStatus::Skip(_)));
```
- The three `#[ignore] // Requires valid API key` tests (lines 422-441) send an invalid key. Their inventory rows should say "network".

### `tests/cli/setup_check_test.rs` (new, D-15)

**Spawn pattern** (`tests/cli/arsenal_list_env_test.rs`):
```rust
Command::new(env!("CARGO_BIN_EXE_paladin-cli"))
    .args(["arsenal", "list"])
    .current_dir(dir.path())   // tempfile::tempdir()
    .env_clear()
    .env(name, value)
    .output()
    .expect("run paladin-cli")
```
**Exit assertion:**
```rust
assert_eq!(output.status.code(), Some(expected), "stderr:\n{}",
    String::from_utf8_lossy(&output.stderr));
```
**Snapshot** (`tests/cli/run_export_test.rs:174`): `insta::assert_snapshot!("name", rendered);`. No filter or `with_settings` use was found under `tests/`, so normalise version and toolchain with plain string replacement before the assertion.
**Registration** (`tests/cli/mod.rs`): add `mod setup_check_test;` with the other modules. Do not call `ensure_no_color()` for the child; pass `NO_COLOR=1` through `.env(...)`.
Snapshot file: `tests/cli/snapshots/cli__setup_check_test__<name>.snap` (no `lib__` twin).

### CLI name strings (D-10)

Sites seen: `src/bin/paladin-cli.rs:22` (`#[command(name = "paladin")]`); `templates/env.rs:32,104`; `commands/onboarding.rs:173,556,558`; `commands/setup_check.rs:156,383-385`; the assertion at `error_impl.rs` about line 411 (`formatted.contains("paladin agent new")`). The guard finds the rest. `tests/cli/help_output_test.rs` holds hand-built `paladin init` strings and is outside the guard scope.

### `rate_limit_headers.rs` (DOCS-15)

**Evidence note form** to keep, with the new date and `70-CI-EVIDENCE.md`:
```rust
/// Verified against <https://platform.openai.com/docs/guides/rate-limits> ("Rate limits in headers") on 2026-10-09 (plan 43-12; evidence: .planning/phases/43-rate-pacing/43-PROVIDER-HEADER-EVIDENCE.md).
pub const OPENAI_LIMIT_REQUESTS: &str = "x-ratelimit-limit-requests";
```
Sites: `RETRY_AFTER` (OpenAI quote and attestation paragraph, about lines 72-83), `RETRY_AFTER_MS` (about lines 85-95, now false), the six `x-ratelimit-*` constants. Parser precedence (about line 480, `// Retry-After first, then retry-after-ms`) is unchanged; state the divergence in rustdoc. The Anthropic quote and the `error-codes` page evidence keep their dates.

### DOCS-13 rustdoc

- `worker.rs:153` sits on `RUN_ERROR_CHAR_BUDGET` (line 158). Move it to the top of the block above `const AGENT_RUN_FINGERPRINT` (line 177):
```rust
/// The `graph_fingerprint` an agent run's `TraceEvent::RunStarted` carries.
/// Character budget for a failed run's persisted `error` ...
```
- `principal.rs:13-14`: "a thread belongs to the tenant of its latest run".
- `embedding_port.rs:442`: research Pitfall 4.

### `docs/src/contributing/testing-guide.md`

- Coverage section: `### Local generation` (step 1 `make services-up`), `### The scope` (says "three real-weights tests"; there are 5), `### Codecov behaviour`, and the last Troubleshooting entry "Codecov upload fails or is silently skipped". The last two contradict D-02/D-03 and must be rewritten.
- The inventory goes near `## Test Coverage`; add it to the Table of Contents (line 28). Bold-lead troubleshooting entries are the local style.

### `70-CI-EVIDENCE.md`

**Analog:** `.planning/milestones/v0.11.1-phases/58-crate-release/58-CI-EVIDENCE.md`:
```markdown
# Phase 58 v0.11.1 Crate Release — CI Evidence Record

**Phase:** 58-crate-release
**Branch:** `...`
**Written:** 2026-11-05 (plan 58-01 onward)

... Every number in it is the output of a command run in the plan that records it, beside the SHA it ran on ...

## Provenance
- **Branch:** ...
- **Toolchain:** ...
```
Follow with a local table, a CI-run table (run id, SHA, result), then the bare-host walk, the OpenAI quote (verbatim, URL, fetch time) and "Findings carried forward". `scripts/check-key-shapes.sh` scans `.planning/`, so use placeholders for passwords and tokens.

## Shared Patterns

| Pattern | Source | Apply to |
|---|---|---|
| Guard = script + allowlist (if needed) + harness + Makefile target + `check-gates` member + `ci.yml` step | `check-env-mutation.sh` chain | all three new guards |
| Named failure on an empty scan or parse | `check-doc-models.sh` lines 508-528 | all guards and new classes |
| Accumulate all findings, then one verdict | `check-codeql-dismissals.sh` lines 231-239 | all guards |
| Test seam (env var or flag); harness never mutates the real tree | `check-version-strings.sh` `VERSION_STRINGS_ROOT` | all guards |
| Never echo values, only names, paths and lines | `check-env-mutation.sh` header; `setup_check.rs` WR-03 | `check-doc-env.sh`, CLI output |
| Child-process env isolation, no `set_var` | `arsenal_list_env_test.rs` | new CLI test (HYG-07 guard stays green) |
| Guard lands after the fixes that make it green | research Pitfall 6 | plan ordering |

## No Analog Found

| File | Role | Reason |
|---|---|---|
| CIREL-12 maintainer runbook | docs | No prior runbook was read as an analog; use the steps in research Pattern 7 |

## Metadata

**Analog search scope:** `scripts/`, `tests/scripts/`, `tests/cli/`, `src/application/cli/`, `.github/workflows/ci.yml`, `Makefile`, `docs/src/contributing/`, `crates/paladin-llm/src/`, phase evidence files
**Not re-verified here:** counts and line numbers taken from RESEARCH.md (stale anchors, `#[ignore]` total, env-var triage)
**Pattern extraction date:** 2026-12-24
