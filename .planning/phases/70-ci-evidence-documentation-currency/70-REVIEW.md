---
phase: 70-ci-evidence-documentation-currency
reviewed: 2026-12-26T00:00:00Z
depth: standard
files_reviewed: 39
files_reviewed_list:
  - .codecov.yml
  - .github/workflows/ci.yml
  - Makefile
  - crates/paladin-core/src/platform/container/principal.rs
  - crates/paladin-llm/src/rate_limit_headers.rs
  - crates/paladin-ports/src/output/embedding_port.rs
  - crates/paladin-ports/src/output/sanctum_port.rs
  - docs/src/api-reference/crate-map.md
  - docs/src/appendix/cli-configuration.md
  - docs/src/appendix/cli-setup-check.md
  - docs/src/appendix/cli-usage.md
  - docs/src/appendix/sanctum-deployment.md
  - docs/src/contributing/testing-guide.md
  - docs/src/deployment/cicd.md
  - docs/src/deployment/docker.md
  - docs/src/getting-started/configuration.md
  - docs/src/user-guides/arsenal-tools.md
  - docs/src/user-guides/parley-and-chronicle.md
  - scripts/check-cli-name.sh
  - scripts/check-codeql-dismissals.sh
  - scripts/check-doc-env.allowlist
  - scripts/check-doc-env.sh
  - scripts/check-ignore-inventory.sh
  - scripts/check-version-strings.sh
  - scripts/coverage.sh
  - src/application/cli/commands/setup_check.rs
  - src/application/cli/config/paladin_config.rs
  - src/application/services/run/worker.rs
  - src/bin/paladin-cli.rs
  - tests/cli/command_name_test.rs
  - tests/cli/mod.rs
  - tests/cli/setup_check_test.rs
  - tests/cli/snapshots/cli__setup_check_test__setup_check_keyless.snap
  - tests/cli/snapshots/cli__setup_check_test__setup_check_keyless_verbose.snap
  - tests/scripts/check-cli-name_test.sh
  - tests/scripts/check-codeql-dismissals_test.sh
  - tests/scripts/check-doc-env_test.sh
  - tests/scripts/check-ignore-inventory_test.sh
  - tests/scripts/check-version-strings_test.sh
findings:
  critical: 2
  warning: 3
  info: 5
  total: 10
status: issues_found
---

# Phase 70: Code Review Report

**Reviewed:** 2026-12-26
**Depth:** standard (changes `11412be8..HEAD`)
**Files Reviewed:** 39
**Status:** issues_found

## Summary

The five guard scripts pass on the real tree, and their five harnesses pass. Two defects should be
fixed before this ships: the Codecov step can upload the stale, git-tracked `lcov.info` as the
coverage of a commit whose tests failed, and the new environment-name gate counts test-only string
literals as reads, so it passes names the product never reads (one such case is in the docs now).
The CLI-name gate also misses common invocation forms, and one rewritten YAML example does not load.

No defect was found in the `setup_check.rs` ordering change, the CLI rename, the Codecov token
handling (passed only as an action input, never printed) or the fork/Dependabot `if:` expression.

Limits of this review: no cargo build or test was run, so the restored rustdoc examples in
`embedding_port.rs` and `sanctum_port.rs` and the Rust tests under `tests/cli/` were read, not
compiled. The shell harnesses were executed rather than read line by line. No CI run was observed.

## Narrative Findings (AI reviewer)

## Critical Issues

### CR-01: A failed coverage run uploads the old committed `lcov.info` to Codecov

**File:** `.github/workflows/ci.yml:1686-1700` (with tracked `lcov.info` and `scripts/coverage.sh:119`)
**Issue:** `lcov.info` is tracked in git (commit `9786e62c`, 2026-08-13) although `.gitignore` lists
it, so every checkout holds it. The upload step runs under `always()`. When `Measure coverage` fails
before `cargo llvm-cov` writes a report (compile error, failing test, unreachable service) or the job
is cancelled, `Coverage summary` is skipped but the upload still runs and sends the August file,
produced on another machine (`SF:/home/jamatulli/...`), under the current commit SHA. On `main` this
would also corrupt the baseline that later PR comments compare against. The phase made the upload
authenticated, so it is now expected to succeed. `disable_search` and `files:` do not help, because
the stale file is the named file.

The defect is already recorded in
`.planning/todos/pending/2026-12-26-tracked-lcov-info-survives-a-failed-coverage-run.md` and
described in the testing guide, but it is not fixed. It was read from the workflow, not observed in a
CI run.
**Fix:**
```bash
git rm --cached lcov.info          # .gitignore already covers it
```
```bash
# scripts/coverage.sh, before the `exec cargo llvm-cov` line
rm -f lcov.info
```
```yaml
# ci.yml, upload step: a floor failure still has a fresh report and is uploaded
if: >-
  ${{ !cancelled()
      && hashFiles('lcov.info') != ''
      && github.actor != 'dependabot[bot]'
      && (github.event_name != 'pull_request'
          || github.event.pull_request.head.repo.full_name == github.repository) }}
```
Then remove the warnings about the tracked file from the testing guide ("Reading the output",
"Codecov behaviour", "Local figure lower than CI's").

### CR-02: `check-doc-env.sh` counts test literals as reads and passes variables the product never reads

**File:** `scripts/check-doc-env.sh:112, 231-241`
**Issue:** `code_reads` treats every exact all-caps string literal under `src`, `crates`, `tests`,
`examples` and `benches` as a read. A literal in an assertion, a fixture or an integration-test
helper therefore satisfies a documented name. Verified with a fixture: `export OPENAI_BASE_URL=x` in
docs plus `help.contains("OPENAI_BASE_URL")` in a test gives `OK`, exit 0.

There is a live instance. `docs/src/appendix/cli-onboarding.md:167-169` shows `MINIO_ENDPOINT`,
`MINIO_ACCESS_KEY` and `MINIO_SECRET_KEY` in the generated `.env`. The product reads
`APP_MINIO_ENDPOINT`, `APP_MINIO_ACCESS_KEY` and `APP_MINIO_SECRET_KEY`
(`src/config/file_storage.rs:85-93`). The unprefixed names are read by `tests/lib.rs:43-49` and test
code only, so the gate passes exactly the failure it exists to stop: an operator sets the name and
nothing happens. (`src/application/cli/templates/env.rs:59-61` and `k8s/deployment.yaml:120-129` use
the same unprefixed names.)
**Fix:** Do not let test trees satisfy operator-facing pages. Collect two sets, product reads
(excluding any `tests/` directory) and test reads, and let test reads satisfy only
`docs/src/contributing/testing-guide.md`. Other legitimate test-only mentions get allowlist entries.
Then correct the MinIO names in the onboarding page and the `.env` template.
```python
is_test = "/tests/" in "/" + rel(path)
(test_reads if is_test else reads).update(...)
```
Inline `#[cfg(test)]` modules remain a smaller gap; state it in the script header.

## Warnings

### WR-01: `check-doc-env.sh` treats ordinary `.env` lines as shell locals

**File:** `scripts/check-doc-env.sh:348-363`
**Issue:** A name assigned alone on a line is classed as a local unless it has one of the listed
prefixes or suffixes. That is the normal shape of a `.env` or shell-settings line. Verified with a
fixture: `GARRISON_TYPE=sqlite` and `LOG_LEVEL=debug` in a `# .env` block, neither read by any code,
give `OK`, exit 0. The classification is per file, so it also hides every `${NAME}` and backticked
use of the same name on that page. No live violation was found: the names currently suppressed are
all real script variables.
**Fix:** Treat a name as local only when the same fenced block also expands it (`$NAME` or
`${NAME}`), or when the block is a shell script and not an env listing (no `# .env` marker, fence
language not `env`/`dotenv`/`ini`). Add both fixtures to the harness.

### WR-02: `check-cli-name.sh` misses common forms of the bare command

**File:** `scripts/check-cli-name.sh:216-221, 227-228`
**Issue:** The subcommand must follow `paladin` directly, and matching is per line. Verified with a
fixture in which all of the following pass with exit 0:
```text
paladin --quiet agent run -c a.yaml
paladin --verbose setup-check
cargo run --bin paladin --features cli -- \
  agent run
paladin help agent
paladin \
  agent run
command: ["paladin", "agent", "run"]
```
`--quiet` and `--verbose` are global flags of this CLI, and backslash continuation is common in the
docs. No live instance of these forms was found in the scanned paths.
**Fix:** Join backslash-continued lines before matching (report the first line number), allow the
global flags, and add `help` to the word list. `paladin --config` stays silent.
```python
words = sorted(set(names) | {"--help", "--version", "help"}, key=len, reverse=True)
bare = re.compile(
    r"(?<![\w\-.:=@])paladin(?:[ \t\u00a0]+--(?:quiet|verbose))*[ \t\u00a0]+(?:%s)(?![\w\-])" % sub
)
```
The exec-array form can be a second pattern, or a documented non-goal.

### WR-03: The rewritten garrison YAML example does not load

**File:** `docs/src/appendix/cli-configuration.md:378-381` (same shape at 70-76, 222-226, 246-249, 298-302)
**Issue:** The example the phase wrote puts `path:` directly under `garrison:`. The CLI schema is
`garrison.config.path` (`src/application/cli/config/paladin_config.rs:137-158`), and the loader fails
with `garrison.config.path is required for type: sqlite`
(`src/application/cli/config/loader.rs:154-160`). The unknown top-level `path` is silently ignored
first. The phase fixed this same mistake in the `paladin_config.rs` module docs but not on this page.
`max_entries` in the older examples is ignored for the same reason, and `ttl_seconds` is not a field.
**Fix:**
```yaml
garrison:
  type: "sqlite"
  config:
    path: "/var/lib/paladin/memory/agent.db"
```
Apply the same nesting to the other four blocks on the page. Outside this review's file list,
`examples/cli_configs/paladin_full_config.yaml:108` and `paladin_with_garrison.yaml:61` use
`garrison_type:` where the struct expects `type:`; check those too.

## Info

### IN-01: The action that receives `CODECOV_TOKEN` is referenced by a mutable tag

**File:** `.github/workflows/ci.yml:1692`
**Issue:** `codecov/codecov-action@v5` can be moved to other code. The step now depends on a
repository secret and gates a required job.
**Fix:** Pin to a full commit SHA with the version in a comment.

### IN-02: `setup-check` reports a failing `rustc` as passing

**File:** `src/application/cli/commands/setup_check.rs:131-146`
**Issue:** The exit status is ignored, so a `rustc` that starts and fails (for example a rustup shim
with no default toolchain) prints a check mark with empty parentheses. This predates the phase; the
rewritten docs page describes it rather than fixing it.
**Fix:** Add `.filter(|o| o.status.success())` after `.ok()`.

### IN-03: The feature gate does not read command-line or title-case forms

**File:** `scripts/check-version-strings.sh:359, 501`
**Issue:** `--features <name>` in commands, probably the most copied form, is not checked. A table
headed `Feature Flag` (capital F) is skipped silently. A scan of the current README files and
`docs/src` found no unknown name in `--features` arguments, so both gaps are latent.
**Fix:** Compare the header case-insensitively, and consider a class for `--features` values.

### IN-04: Public rustdoc points into internal planning files

**File:** `crates/paladin-llm/src/rate_limit_headers.rs:85-86, 111-112` (and the other header constants)
**Issue:** Published crate documentation cites `.planning/phases/...` evidence files and a pending
todo. Readers of docs.rs cannot open them, and the paths move when phases are archived (the phase had
to repair one such path).
**Fix:** Keep the URL and fetch date in `///`; move evidence paths to `//` comments.

### IN-05: Two CodeQL anchors are not unique in their files

**File:** `scripts/check-codeql-dismissals.sh:268-280` (register `CODEQL-DISMISSALS.md`)
**Issue:** Clause 6 checks containment only. For 2 of the 45 rows the anchor text also occurs on
another line, so a row could drift onto the twin and still pass.
**Fix:** Require a unique anchor, or record which occurrence is meant.

---

_Reviewed: 2026-12-26_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
