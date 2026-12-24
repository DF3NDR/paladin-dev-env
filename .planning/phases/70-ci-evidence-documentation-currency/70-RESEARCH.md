# Phase 70: CI Evidence & Documentation Currency - Research

**Researched:** 2026-12-24
**Domain:** CI configuration (GitHub Actions, Codecov), offline docs guard scripts, a Rust CLI output change, planning-record currency
**Confidence:** HIGH (codebase facts were measured on HEAD `84e9d2e2`; the few LOW items are listed in the Assumptions Log)

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

#### Codecov upload (CIREL-11)
- **D-01:** The upload is kept and authenticated. The removal branch of CIREL-11 is dropped; do not
  plan a `checkpoint:decision` between "authenticate" and "remove". (The owner asked why removal
  was being considered, then locked "authenticate now".)
- **D-02:** The upload step sets `fail_ci_if_error: true` and passes `CODECOV_TOKEN`, so an upload
  failure turns the job red.
- **D-03:** The upload is skipped on fork pull requests, which cannot read the secret. It runs and
  can fail only where the secret is available (pushes and same-repository PRs). Fork PRs remain
  gated by the 82% `cargo llvm-cov --fail-under-lines` floor.
- **D-04:** The upload sends only the coverage report and does not sweep other files (the Phase 47
  finding that the Codecov CLI picked up non-coverage JSON files).
- **D-05:** Ordering is secret first, then change. A `checkpoint:human-action` asks the maintainer
  to add the `CODECOV_TOKEN` repository secret before the `ci.yml` change is committed. The
  requirement is proven by one green, authenticated upload on a real CI run, recorded as evidence.
- **D-06:** Codecov's project and patch statuses stay informational (`.codecov.yml` unchanged in
  that respect). The single binding coverage figure remains the 82% floor of ADR-0006. The stale
  `ci.yml` comment that says `fail_ci_if_error` is deliberately unset is rewritten to match.

#### Keeping docs true (DOCS-09, DOCS-10, DOCS-11)
- **D-07:** DOCS-10 is fixed and guarded. Drop the nonexistent `storage-sqlite` feature from
  `docs/src/api-reference/crate-map.md` and correct any other snippet, then extend
  `scripts/check-version-strings.sh` so every `features = [...]` entry in the docs is verified
  against `cargo metadata` and CI fails on a feature that does not exist.
- **D-08:** DOCS-11 environment variables are fixed and guarded. A check script compares the
  environment variable names in `docs/src` and `README.md` against what the code reads, with a
  small allowlist file for justified exceptions, in the style of `scripts/check-doc-models.sh` and
  its `.allowlist`.
- **D-09:** DOCS-09 is a hand-written table in `docs/src/contributing/testing-guide.md` listing each
  ignored test and what it needs (API key, Docker service, Qdrant, MySQL, live MCP), plus a check
  script that fails CI when an `#[ignore]` site is missing from the table or the table names one
  that no longer exists.
- **D-10:** The `paladin-cli` rename is finished and guarded. A check fails on a bare
  `paladin <subcommand>` invocation left in the docs or in the CLI's own strings.
- **D-11:** Every new guard gets a Makefile target and runs in CI as a merge-blocking check,
  alongside the existing `check-*` scripts.

#### setup-check output (DOCS-11, DOCS-12)
- **D-12:** Sections print in the fixed order System, Environment, LLM Provider, Service, which is
  the order the `CheckCategory` enum already declares.
- **D-13:** On a keyless run, with or without `--verbose`, each skipped provider or service prints
  its own "not configured" row naming its variable (for example `OPENAI_API_KEY not configured`).
  No section heading is ever printed bare. Exit codes are unchanged.
- **D-14:** The `PALADIN_REQUEST_TIMEOUT=10000 paladin-cli setup-check` step is deleted from
  `docs/src/appendix/cli-setup-check.md`. The variable is not implemented; this phase adds no
  configuration surface.
- **D-15:** A CLI snapshot test pins the keyless `setup-check` output, and the sample output in
  `cli-setup-check.md` is copied from that snapshot, so a layout change shows up as a failing
  snapshot.

#### Evidence and refresh scope (CIREL-12, DOCS-14, DOCS-15)
- **D-16:** DOCS-15 rests on a quote fetched from OpenAI's documentation, not on a live API call
  and not on attestation. Record the verbatim text, the URL and the fetch date, and replace the
  2026-10-09 operator attestation. No API key and no spend.
- **D-17:** CIREL-12 is walked by the maintainer from a runbook. The plan writes a step-by-step
  runbook and a `checkpoint:human-action`; the executor does not attempt the walk in a container.
  The documentation plans do not wait on it.
- **D-18:** The raw evidence (host, commands, coverage figure, date, any trap hit, the OpenAI quote
  and its URL, the green Codecov run) goes in `70-CI-EVIDENCE.md` in the phase directory, following
  the `47-CI-EVIDENCE.md` and `58-CI-EVIDENCE.md` precedent. The testing guide and the Cadence
  rustdoc are corrected where the walk or the quote shows them wrong.
- **D-19:** Only `.planning/codebase/CONCERNS.md` and `.planning/codebase/TESTING.md` are re-mapped,
  with the codebase mapper. The other five maps are not refreshed in this phase.
- **D-20:** The stale `CODEQL-DISMISSALS.md` anchors are refreshed, and
  `scripts/check-codeql-dismissals.sh` is extended so an anchor that no longer points at the
  dismissed statement fails CI.

#### Folded Todos
All twelve pending todos tagged `resolves_phase: 70` are folded into scope:
- `2026-11-05-codecov-upload-fails-silently.md` (R-72) — CIREL-11; resolved by D-01..D-06.
- `2026-11-05-walk-bare-host-coverage-path.md` (R-55) — CIREL-12; D-17, D-18.
- `2026-11-05-ignore-inventory-in-testing-guide.md` (R-21) — DOCS-09; D-09.
- `2026-11-05-cargo-snippets-name-nonexistent-features.md` (R-26) — DOCS-10; D-07.
- `2026-11-05-docs-name-unread-paladin-request-timeout.md` (R-52) — DOCS-11; D-08, D-10, D-14.
- `2026-11-02-setup-check-first-run-output.md` (DF-16, DF-17) — DOCS-11, DOCS-12; D-10, D-12..D-15.
- `2026-11-05-embedding-port-rustdoc-literal-backslash-n.md` — DOCS-13.
- `2026-11-05-worker-doc-comment-split-across-wrong-item.md` (57-REVIEW IN-01) — DOCS-13.
- `2026-11-05-stale-latest-run-wording-after-d02-rename.md` (57-REVIEW IN-02) — DOCS-13.
- `2026-11-05-stale-codeql-dismissal-line-anchors.md` (R-12) — DOCS-14; D-20.
- `2026-11-05-refresh-codebase-concerns-and-testing-docs.md` (R-24) — DOCS-14; D-19.
- `2026-11-05-openai-429-header-name-fetched-quote.md` (R-88, V-13) — DOCS-15; D-16. The todo
  words the fix as a fetch "against the live API"; the owner chose the documentation quote instead.

### Claude's Discretion

- DOCS-13: the three rustdoc and wording fixes are mechanical; wording is the planner's and
  executor's call.
- The exact wording of the "not configured" rows and of the renamed CLI messages.
- How existing tests or snapshots that pin the old `setup-check` output are updated.
- Whether the new guards are new scripts or extensions of existing ones, beyond D-07 and D-20
  which name the script to extend.
- Which CI job hosts the new guards.

### Deferred Ideas (OUT OF SCOPE)

- Refreshing the other five codebase maps (ARCHITECTURE, CONVENTIONS, INTEGRATIONS, STACK,
  STRUCTURE). The drift check reports the whole map stale with no mapping commit on record; run
  `/gsd-map-codebase` outside this phase.
- A z.ai provider row in `paladin-cli setup-check` — a new check, not a docs-currency fix.
- Implementing `PALADIN_REQUEST_TIMEOUT` — rejected for this phase by D-14.
- Making Codecov's project and patch statuses gating — rejected by D-06; would add a second
  coverage gate beside ADR-0006.

#### Reviewed Todos (not folded)
Twenty-two other pending todos matched Phase 70 on generic keywords only (for example the Treasurer
webhook secret items, `AdmissionSettlement::drop`, worker nack redelivery, the fence-marker TTL cap,
the server image boot defect of 2026-12-24). None is tagged `resolves_phase: 70`, and each is a
code or configuration defect outside this phase's boundary. They stay pending.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| CIREL-11 | The Codecov upload authenticates and fails the job on error (removal dropped by D-01), and no longer sweeps non-coverage JSON files | Action inputs `fail_ci_if_error`, `disable_search`, `plugins`, `token` verified in `action.yml`; fork and Dependabot guard pattern (Pattern 1) |
| CIREL-12 | The bare-host coverage path is walked and recorded | Static analysis shows the documented steps cannot work as written (Pitfall 1); runbook outline (Pattern 7) |
| DOCS-09 | The testing guide has an `#[ignore]` inventory | 106 attributes in 20 files; key by `(file, fn)`, no duplicates (Pattern 5) |
| DOCS-10 | Copy-paste Cargo snippets name only features that exist | One bad `features = [...]` entry; three bad feature-table rows (Pattern 4a) |
| DOCS-11 | Docs name no unread env var; the `paladin-cli` rename is complete | 9 unread `APP_*` names plus `PALADIN_REQUEST_TIMEOUT`; 335 bare `paladin <sub>` hits; `--version` prints `paladin` (Patterns 4b, 4c) |
| DOCS-12 | `setup-check` prints sections in a stable order with no bare headings | Current output captured; code shape in Code Examples |
| DOCS-13 | `EmbeddingPort` backslash-n, `worker.rs` split doc comment, stale "latest run" | All three located; the reflow was test-compiled and passes (Code Examples) |
| DOCS-14 | `CODEQL-DISMISSALS.md` anchors current; `CONCERNS.md` and `TESTING.md` refreshed | 19 of 45 anchors are stale, not 2 (Pattern 6, table) |
| DOCS-15 | OpenAI 429 header-name evidence rests on a fetched quote | Quote fetched 2026-12-24; it contradicts two statements in the current rustdoc (Pitfall 3) |
</phase_requirements>

## Project Constraints (from CLAUDE.md)

- TDD (Red-Green-Refactor): write the failing test first. For guard scripts that means the `tests/scripts/*_test.sh` harness case before the script change.
- Coverage floor 82% workspace line coverage (ADR-0006), one number, gated by `cargo llvm-cov --fail-under-lines`.
- Dependencies flow inward only (core, ports, infrastructure). This phase changes no crate dependency.
- Use the Medieval Military terms in code, docs and comments.
- Before committing a parent task: `cargo test`, `cargo fmt --check`, `cargo clippy -- -D warnings`, `make api-surface` (an intentional public-surface change needs `make api-surface-update` plus a CHANGELOG entry), conventional-commit message. Stop after each major task.
- `make security` must pass before a phase is sealed. No Snyk step, ever.
- CodeQL is advisory-only; manual credential-handling review is the primary control.
- No `unwrap()`/`expect()`/`panic!` in library code.
- No project skills directory exists (`.claude/skills/`, `.agents/skills/` absent) [VERIFIED: ls].

## Summary

The phase is mostly mechanical, but measurement on the current tree shows that four items are larger than CONTEXT.md and the todos describe. (1) 19 of the 45 `CODEQL-DISMISSALS.md` anchors are stale, not only rows 40 and 49, and row 28's `review_date` of 2026-12-31 turns the existing guard red on 2027-01-01. (2) The documented bare-host coverage path cannot succeed: `make services-up` publishes Redis on 6379 (with a password) and RustFS on 9000, while `scripts/coverage.sh` probes only `redis:6379`, `localhost:6380`, `rustfs:9000` and `localhost:9010`. (3) The environment-variable guard finds real violations beyond `PALADIN_REQUEST_TIMEOUT`: `APP_LLM_DEFAULT_PROVIDER`, two `APP_ARSENAL_*` and six `APP_AUTONOMOUS_*` names in `configuration.md` are read by nothing. (4) The fetched OpenAI guide now documents `retry-after-ms` and says to prefer it over `Retry-After`; the current rustdoc says it is not documented, and the parser uses the opposite precedence.

No new package or library is needed. Everything is shell plus `python3` guard scripts in the house style, a small Rust change in `setup_check.rs` and CLI strings, rustdoc edits, one `ci.yml` step change and planning records. Each guard already has a working precedent in `scripts/` with a regression harness under `tests/scripts/`.

**Primary recommendation:** plan the CodeQL register first (time-boxed by 2026-12-31), put all `ci.yml` edits in one serialized chain, order the CLI work as source change, then snapshot, then docs sample, and write the CIREL-12 runbook so it records the expected failure before the working fallback.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Codecov upload (CIREL-11) | CI workflow | Repository secret (maintainer) | `ci.yml` `coverage` job; only the maintainer can add the secret |
| Bare-host walk (CIREL-12) | Maintainer host | Docs | D-17: not an executor step |
| Docs guards (DOCS-09/10/11/14) | Offline scripts (`scripts/`) | CI `License & Dependency Policy` job, Makefile | Existing home of every offline gate |
| `setup-check` output (DOCS-12) | CLI application layer (`src/application/cli/commands/setup_check.rs`) | CLI test target | Presentation only; no port or domain change |
| CLI name strings (DOCS-11) | CLI application layer and `src/bin/paladin-cli.rs` | `examples/`, docs | Printed and generated text |
| Rustdoc fixes (DOCS-13, DOCS-15) | `paladin-ports`, `paladin-core`, `paladin-llm`, facade | — | Comment-only edits |
| Codebase maps (DOCS-14) | `.planning/codebase/` | `gsd-codebase-mapper` | D-19 |

## Standard Stack

No new dependency in any ecosystem.

| Tool | Version | Purpose | Status |
|------|---------|---------|--------|
| `codecov/codecov-action` | `v5` (already used) | Coverage upload | [CITED: github.com/codecov/codecov-action/blob/v5/action.yml] |
| `python3` with `tomllib` | 3.13.18 here | Guard script bodies | [VERIFIED: codebase] house pattern |
| `cargo metadata --no-deps --offline` | cargo of rustc 1.97.1 | Feature-name source of truth (D-07) | [VERIFIED: ran offline] |
| `insta` | `1.34` (dev-dependency) | D-15 snapshot | [VERIFIED: Cargo.toml] |
| `tempfile` | already a dev-dependency | Isolated CWD for the snapshot test | [VERIFIED: `tests/cli/arsenal_list_env_test.rs`] |

**Installation:** none.

## Package Legitimacy Audit

No external packages are installed in this phase, so the gate was not run.

**Packages removed due to [SLOP] verdict:** none. **Packages flagged [SUS]:** none.

## Architecture Patterns

### System Architecture Diagram

```
contributor edit (docs, CLI string, #[ignore], Cargo snippet, dismissal row)
        |
        v
  make check-gates (local)  ---->  scripts/check-*.sh  <---- truth sources:
        |                                                     cargo metadata (features)
        v                                                     *.rs string literals, scripts, CI (env vars)
  CI job "License & Dependency Policy" (required)             *.rs #[ignore] sites
        |  one step per guard + `make test-shell-guards`      source line at path:N (dismissals)
        v
  CI job "CLI Snapshot Tests"  <-- paladin-cli setup-check (clean env, temp CWD) --> .snap --> docs sample
        |
        v
  CI job "Coverage" --> scripts/coverage.sh --> lcov.info --> 82% floor (binding gate)
        |                                             |
        |                              fork PR / Dependabot? -- yes --> skip upload
        |                                             | no
        |                                             v
        |                       codecov-action (token, fail_ci_if_error, disable_search) --> Codecov (informational)
        v
  70-CI-EVIDENCE.md  <-- maintainer: secret added, green run, bare-host walk; agent: OpenAI quote
```

### Component Responsibilities

| File | Change | Requirement |
|------|--------|-------------|
| `.github/workflows/ci.yml` (step near line 1650, comment above it) | Upload config; new guard steps beside the other offline gates (near lines 137-230) | CIREL-11, D-11 |
| `scripts/check-version-strings.sh` + harness | New feature-name class | DOCS-10 |
| `scripts/check-doc-env.sh` + `.allowlist` + harness (new) | Env var names | DOCS-11 |
| `scripts/check-cli-name.sh` + harness (new) | Bare `paladin <sub>` | DOCS-11 |
| `scripts/check-ignore-inventory.sh` + harness (new) | Table vs source | DOCS-09 |
| `scripts/check-codeql-dismissals.sh` + harness, `CODEQL-DISMISSALS.md` | Anchor clause, 19 refreshed lines | DOCS-14 |
| `Makefile` | One target per new guard, added to `check-gates` (line ~301) | D-11 |
| `src/application/cli/commands/setup_check.rs` | Ordered sections, always print skip rows, no trailing spaces, rename | DOCS-11, DOCS-12 |
| `tests/cli/setup_check_test.rs` (new), `tests/cli/mod.rs`, `tests/cli/snapshots/` | Snapshot | DOCS-12, D-15 |
| `crates/paladin-llm/src/rate_limit_headers.rs` | Rustdoc evidence lines (this is the "Cadence rustdoc"; `cadence.rs` itself carries no OpenAI attestation) | DOCS-15 |
| `docs/src/contributing/testing-guide.md` | Inventory table, Codecov section (lines ~615-641), bare-host steps, "three real-weights tests" (there are 5) | DOCS-09, CIREL-11/12 |

### Pattern 1: Codecov upload (CIREL-11, D-02 to D-04)

```yaml
# Source: inputs from codecov/codecov-action v5 action.yml
- name: Upload coverage to Codecov
  if: >-
    ${{ always()
        && github.actor != 'dependabot[bot]'
        && (github.event_name != 'pull_request'
            || github.event.pull_request.head.repo.full_name == github.repository) }}
  uses: codecov/codecov-action@v5
  with:
    files: lcov.info
    disable_search: true     # D-04: the fix for the JSON sweep
    plugins: noop            # no gcov/pycoverage plugin output either
    flags: combined
    token: ${{ secrets.CODECOV_TOKEN }}
    fail_ci_if_error: true   # D-02
```

- `disable_search` defaults to `false`, and `files` only *adds* to what search finds [CITED: action.yml]. That is why `files: lcov.info` alone swept "9 coverage files". The `ignore:` list in `.codecov.yml` filters report contents, not the upload search.
- The action has its own fork detection and can upload tokenless for fork PRs [CITED: action README]. D-03 locks skip-on-fork, so use the `if:` guard.
- The repository is public and no `.github/dependabot.yml` exists; 50 recent PRs are all by one user [VERIFIED: gh api]. Dependabot-triggered runs do not receive Actions secrets [ASSUMED], so the `github.actor` clause is a defensive addition beyond D-03's wording; state it in the plan.
- `fail_ci_if_error: true` in the required `Coverage` check means a Codecov outage blocks merges. That follows from D-02; write it in the step comment and the testing guide.
- Order (D-05): `checkpoint:human-action` (add `CODECOV_TOKEN`, activate the repo on codecov.io [ASSUMED]) before the commit. The sandbox cannot read the secrets list (403 from the proxy), so the maintainer's confirmation is the only signal.
- Proof: with `fail_ci_if_error: true` a `success` step is the authentication proof. The "Found N coverage files" log line proves D-04; job logs were unreadable from the sandbox in Phase 47 (blob host blocked). Try the GitHub MCP `get_job_logs` tool; fall back to asking the maintainer to paste the line [ASSUMED that the MCP route works].

### Pattern 2: `setup-check` output (DOCS-12, D-12, D-13)

Measured current keyless output [VERIFIED: ran with `env -i`]: sections in random order; `LLM Provider:` and `Service:` bare without `--verbose`; `.env` warning says `paladin onboarding`; Next Steps box says `paladin`; exit 2.

Change three things only: iterate a fixed category array; delete the `if verbose` guard around `Skip` rows; drop the trailing space in the `"  ✓ {} "` family of format strings. Exit codes and the Summary block stay.

The trailing space matters: the pre-commit `trailing-whitespace` hook runs on `.snap` and `.md` files [VERIFIED: `.pre-commit-config.yaml`], so a snapshot or docs sample with trailing spaces would be rewritten by the hook and stop matching.

### Pattern 3: Snapshot as the docs source (D-15)

Spawn the real binary (`env!("CARGO_BIN_EXE_paladin-cli")`, the pattern in `arsenal_list_env_test.rs`) with `env_clear()`, a temp `current_dir` (so no `.env`), `NO_COLOR=1`, and only `PATH`, `HOME`, `RUSTUP_HOME`, `CARGO_HOME` passed through. Replace the version with `[VERSION]` and the `✓ Rust Toolchain (...)` line with a placeholder. Snapshot stdout for both plain and `--verbose`; assert exit code 2. No process-env mutation (the HYG-07 guard stays green).

Recommended extra: in the same test, assert that `docs/src/appendix/cli-setup-check.md` contains the normalized plain output. Then D-15's "copied from that snapshot" stays true without a second guard, and placeholders avoid a docs edit at every version bump.

Snapshot file name: `tests/cli/snapshots/cli__setup_check_test__<name>.snap`. The `lib__cli__*.snap` files are leftovers; `tests/lib.rs` no longer compiles the CLI tests, so create no `lib__` twin.

### Pattern 4: Docs guards

**4a. Features (D-07).** Current violations [VERIFIED: script over `cargo metadata`]:

| Place | Defect | Covered by the `features = [...]` rule |
|-------|--------|----------------------------------------|
| `crate-map.md:198-204` | `storage-sqlite` in a multi-line array | yes |
| `crate-map.md:117,119` | `storage-sqlite` table row; `storage` composition wrong (it is `storage-mysql` + `storage-postgres`) | no (table) |
| `crate-map.md:109` | row for nonexistent `ml` | no (table) |
| `crate-map.md:160` | row for nonexistent `paladin-content` `pdf` | no (table) |
| `crate-map.md:100,107` | `default = ["llm-openai"]` and "All three LLM providers" are wrong | no (prose) |

Fix all of them in the DOCS-10 task (the phase goal says docs name only supported features). Extending the guard to the first column of "Feature flag" tables is cheap and recommended.

Guard design: feature sets per workspace package from `cargo metadata --no-deps --offline --format-version 1`; parse inline tables across lines (the existing class 1 regex is line-by-line and would miss line 198); resolve `package = "..."` renames; strip `#` comments inside arrays; ignore non-workspace crates (`tokio = { features = ["full"] }`); allow `//!` prefixes (`feature-flags.md:366,395`). The harness fixtures have no `[workspace] members` and no `src/`, so `cargo metadata` fails on them: add both to `make_tree`, and add one feature pin so the new class is not `CLASS_UNMATCHED`. Update the header text "Offline: no network, no cargo". No `--features a,b` command line in the docs is wrong today (only the `llm-<provider>` placeholder in `crates/paladin-llm/README.md:132`).

**4b. Environment variables (D-08).** Do not flag every ALL_CAPS token (constants and status codes swamp it). A prototype with these two rules found 182 names in `docs/src` and `README.md`, 46 unread:

- Context patterns: `export X=`, `${X`, `$X`, `X=value`, `env::var("X"`, k8s `- name: X`, indented `X:`.
- Backticked names with prefix `APP_|PALADIN_|TEST_|OTEL_|RUST_` or suffix `_API_KEY|_URL|_TOKEN|_SECRET|_ENDPOINT|_PASSWORD`.

"Read by code" = string literals on non-comment lines of `*.rs`, plus `env!("X")`, plus `$X`/`${X}`/`secrets.X` in `scripts/`, `Makefile`, workflows, `docker/`, `k8s/`, `Dockerfile*`, plus the flat `Settings` fields readable through `Environment::with_prefix("APP")` (`APP_ENV`, `APP_LLM_TYPE`, `APP_LLM_URL`, `APP_LLM_API_KEY`, `APP_MAX_FILE_SIZE`).

Triage of the 46 [VERIFIED: scan; per-name classification is judgement]:

| Class | Names | Action |
|-------|-------|--------|
| Real violations | `PALADIN_REQUEST_TIMEOUT` (D-14); `APP_LLM_DEFAULT_PROVIDER` (`configuration.md:127,206`, and in its export example); `APP_ARSENAL_DEFAULT_TIMEOUT_SECONDS`, `APP_ARSENAL_MAX_CONCURRENT_TOOLS` (`:432`); six `APP_AUTONOMOUS_*` (`:870-872`); `OPENAI_API_KEY_FILE`, probably `AWS_REGION`/`SECRET_NAME` (`docker.md:722-729`) | fix the docs |
| User-chosen placeholder names | `BRAVE_API_KEY`, `SLACK_*`, `COMPANY_API_TOKEN`, `MY_API_SERVER_TOKEN`, `MYPROVIDER_*`, `CUSTOM_API_KEY*`, `VAR_NAME`, `WORKSPACE_DIR`, `GARRISON_DB_PATH`, `API_SERVER_URL`, `PALADIN_MODEL`, `PALADIN_TEMPERATURE` (reader's own code) | allowlist |
| Third-party tool variables | `QDRANT__*`, `QDRANT_API_KEY`, `GF_SECURITY_ADMIN_PASSWORD`, `CARGO_REGISTRY_TOKEN`, `GITHUB_TOKEN`, `GITHUB_USER`, `CODECOV_TOKEN` (matches `secrets.` once the rule includes it) | allowlist or covered by the reads rule |
| Shell locals, non-variables, deliberate "does not exist" mentions | `START_NS`, `END_NS`, `BACKUP_DIR`, `SNAPSHOT_FILE`, `PRETTY_NAME`, `ANTHROPIC_DEFAULT_BASE_URL`, `RUST_LOG_FORMAT`, `SNYK_TOKEN` | allowlist |

`config::Environment::with_prefix("APP")` sets no nesting separator, so `APP_ARSENAL_X` becomes the flat key `arsenal_x`, which no `Settings` field has; only sections with their own `apply_env_overrides_from` read nested names [VERIFIED: `src/config/settings.rs:220-224`, no literal match]. Allowlist format follows `check-doc-models.allowlist` (`path|name|reason`), with stale entries failing.

**4c. CLI name (D-10).** Proposed pattern: `(?<![\w\-.:=@])paladin[ \t]+((agent|battalion|arsenal|maneuver|onboarding|setup-check|features|muster|eval|graph|run|treasury|council)(?![\w\-])|--(help|version)\b)`, plus `--bin paladin ... -- <sub>` (one hit: `examples/eval_scenarios_demo.rs:248`). This avoids `kubectl ... -n paladin`, `--bin paladin --features cli` (the legitimate daemon binary) and `paladin --config`.

Hits in the recommended scope [VERIFIED]: `docs/src` 225, `examples/` 67, `src/application/cli` 43 (335 total). Scope: `README.md`, `crates/*/README.md`, `docs/src`, `examples/`, `k8s/`, `src/application/cli`, `src/bin/paladin-cli.rs`. Exclude `CHANGELOG.md` and `MIGRATION.md` (history) and `tests/`.

Also: `src/bin/paladin-cli.rs:22` has `#[command(name = "paladin")]`, so `paladin-cli --version` prints `paladin 0.11.1` [VERIFIED: ran]. Change it; the guard should pin that line too. Update the assertion at `error_impl.rs:411`. Renaming `### paladin features` style headings in `cli-usage.md` changes their anchors: update the table of contents (lines 11-21).

### Pattern 5: `#[ignore]` inventory (D-09)

There are **106** `#[ignore]` attributes (50 bare, 56 with a reason) in 20 files, not 64 as CONTEXT.md says [VERIFIED: `git grep -E '^\s*#\[ignore\b'`]. One is inside the never-invoked `integration_test!` macro (`tests/integration/mod.rs:263`, `fn $test_name`), leaving 105 real tests with unique `(file, fn)` keys.

| Group | Count | Needs |
|-------|-------|-------|
| `qdrant_sanctum_tests.rs` | 15 | Qdrant |
| `llm_live_api_tests.rs` | 12 | API keys, `--features live-api-tests` |
| `file_storage_integration_tests.rs` | 12 | Docker (testcontainers or RustFS), `s3-storage` |
| `herald_consolidation_test.rs` | 11 | Nothing to provide: placeholders ("Will pass after ...") |
| `scheduler.rs` | 9 | Multi-thread scheduler engine, `--features scheduler` |
| anthropic/deepseek/openai provider tests | 16 | API keys |
| `cli_real_services_test.rs` / `cli_real_providers_test.rs` | 6 / 5 | Docker services / API keys |
| `local_embedding_real.rs` | 5 | Model weights and ONNX Runtime |
| `setup_check.rs`, `onboarding.rs` | 3 + 3 | Network to the provider only: they send an *invalid* key, although the comment says "Requires valid API key" |
| `sqlx_08_upgrade.rs` (memory, storage) | 3 | Fixture generators (`PALADIN_WRITE_SQLX_086_FIXTURES`) |
| `openai_content_analysis`, `content_ingestion_pipeline`, `mcp_streamable_http_live`, `mysql_content_repository` | 2, 1, 1, 1 | `OPENAI_API_KEY`; network + key; `ETHERSCAN_API_KEY`; MySQL |
| macro template | 1 | not a test |

Table columns: File, Test, Needs, Run with; bounded by `<!-- BEGIN IGNORE INVENTORY -->` markers. The script scans `*.rs` for `#[ignore`, also `cfg_attr(..., ignore)` and `#![ignore]` (none today), takes the next `fn` name (attributes can span two lines, as in `scheduler.rs`, and can precede `#[tokio::test]`), and compares both directions. Handle the `$` macro name explicitly. The executor verifies each "Run with" command with `-- --list --ignored`, which lists without executing.

### Pattern 6: CodeQL anchors (D-20)

Add a required `anchor = "<text on that line>"` field to each row; the guard checks line N of `path` contains it and, on failure, prints the lines where it is now (every edit above an anchor will trip this, so the message must make the fix one step). Parsing `why_present` prose instead is too fragile. The schema grows from 11 to 12 fields: update `REQUIRED_FIELDS`, the header prose, the harness `one_entry`, and add a drifted-line case. Run this after all source edits of the phase.

Stale rows [VERIFIED: grep on HEAD]; also update the line numbers quoted inside `why_present`:

| Alert | File | Old line | Current line |
|-------|------|----------|--------------|
| 40 | `rag_retrieval_service.rs` | 106 | 360 |
| 43, 44 | `paladin_builder.rs` | 1518, 1591 | 1522, 1595 |
| 79 | `paladin_builder.rs` | 1558 | 1562 |
| 49 | `paladin-server.rs` | 387 | 581 (todo said 522; it moved again) |
| 65-69 | `src/config/treasurer.rs` | 1555, 1556, 1566, 1567, 1583 | 2022, 2023, 2033, 2034, 2050 |
| 80, 81 | `paladin-llm/src/config/layers.rs` | 700, 750 | 836, 886 |
| 94-99 | `run_api_wiring.rs` | 2934, 2937, 2941, 2943, 2944, 2945 | 3642, 3645, 3649, 3651, 3652, 3653 |
| 100 | `run_api_wiring.rs` | 1377 | 1696 (not 805, a different `log::warn!("{line}")`) |

The other 26 rows still point at a matching line; verify each while writing its `anchor`.

### Pattern 7: CIREL-12 runbook (D-17, D-18)

1. Preconditions: Docker with compose, the pinned toolchain, `llvm-tools-preview`, `cargo-llvm-cov 0.8.7`, free ports 6379/9000/9001/8080. Record `git rev-parse HEAD`, host OS, and `env | grep '^TEST_'` (should be empty).
2. `make services-up`. It also builds and starts `paladin-app` from the root `Dockerfile` (not behind a profile); record if that fails.
3. `make coverage`. Expected by static reading: `ERROR: Redis unreachable ...`. Record verbatim.
4. `redis-cli -h localhost -p 6379 ping` (expected `NOAUTH`), to record trap 2.
5. Fallback: `docker compose -f docker/docker-compose.test.yml up -d redis-test rustfs-test`, then `make coverage`. Record the `Lines:` figure with the guide's Python snippet.
6. Tear both stacks down.

Then correct the guide (recommended: bare-host step 1 becomes the test-compose command; devcontainer text stays). Changing `scripts/coverage.sh` to probe 6379 with a password is the larger alternative and also needs the password passed into the tests' `REDIS_URL`; prefer the docs fix.

### Anti-Patterns to Avoid
- Guards that pass on zero matches. Every house script names a failure (`ZERO_FILES`, `PROBE_TARGET_MISSING`, `CLASS_UNMATCHED`).
- A blind `sed s/paladin /paladin-cli /`: it would rewrite kubectl namespaces and the daemon's `--bin paladin`.
- Executor walking CIREL-12 in a container (D-17).
- Editing `.codecov.yml` status blocks (D-06).

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Feature enumeration | TOML walk of `[features]` | `cargo metadata` | Includes implicit optional-dependency features; D-07 names it |
| Guard skeleton | New conventions | `check-env-mutation.sh` shape (python3, status line, allowlist, `*_ROOT` seam, harness) | Reviewed, tested pattern |
| Codecov upload | Curl or CLI script | `codecov-action@v5` inputs | Has the flags needed |
| Snapshot comparison | String constants in a test | `insta::assert_snapshot!` | Already in the CLI test target |

## Runtime State Inventory

This phase completes a rename (`paladin <sub>` to `paladin-cli <sub>`), so:

| Category | Items Found | Action Required |
|----------|-------------|------------------|
| Stored data | None: the string is CLI invocation text, not a key, collection or ID | none |
| Live service config | None found: no workflow or compose file invokes `paladin <sub>` [VERIFIED: regex scan] | none |
| OS-registered state | None: no unit, cron or scheduler registration in the repo uses the CLI name | none |
| Secrets/env vars | `CODECOV_TOKEN` is new (maintainer adds); no rename of any variable | human checkpoint |
| Build artifacts | `.env` files and YAML templates already generated on users' machines keep "paladin" comments; harmless text | none (code edit only) |

## Common Pitfalls

### Pitfall 1: The bare-host path fails by construction
`docker-compose.yml` maps 6379 and 9000 and sets `--requirepass ${REDIS_PASSWORD:-changeme}`; the test compose maps 6380 and 9010 without a password; `coverage.sh` probes only the latter pair and the devcontainer names [VERIFIED: files]. Phase 56 logged this as an unverified hypothesis ("trap 2"). Plan the guide correction as an expected follow-up of the walk, not a surprise.

### Pitfall 2: Row 28 expires on 2026-12-31
`CLAUSE_STALENESS` fails when `review_date < today`, so every CI run is red from 2027-01-01. Extending it is a governance act: put a maintainer confirmation in the plan and set the new date in the CodeQL task. Rows 40, 45, 46, 47, 49 are next, on 2027-03-31.

### Pitfall 3: The OpenAI quote contradicts the current rustdoc and the parser
Fetched [CITED: developers.openai.com/api/docs/guides/rate-limits], 2026-12-24T17:53:08Z, HTTP 200 (redirected from platform.openai.com). Verbatim:

- Table "Rate limits in headers": `retry-after-ms` / `56000` / "How long to wait before retrying, in milliseconds."
- `Retry-After` / `56` / "When to retry, expressed as a delay in seconds or an HTTP date."
- `x-ratelimit-limit-requests`, `-limit-tokens`, `-remaining-requests`, `-remaining-tokens`, `-reset-requests` (`1s`), `-reset-tokens` (`6m0s`), each with a one-line description; also `x-should-retry` and three `*-project-tokens` headers.
- "Retry-After may be present on 429 responses caused by a temporary rate limit and 503 responses caused by temporary model overload."
- "For a temporary failure, prefer a valid retry-after-ms in milliseconds, then Retry-After in seconds or as an HTTP date. If neither is valid, use bounded exponential backoff with jitter."
- "Stop on x-should-retry: false, even with a delay."

Consequences: (a) `rate_limit_headers.rs:86-95` ("**not** an OpenAI-documented header ... Confirmed by the operator") is now false; (b) the quoted "minimum number of seconds to wait ..." at `:74-75` is not on the fetched page; (c) the parser reads `Retry-After` first, the opposite of the guide (`rate_limit_headers.rs:480-488`); `x-should-retry` is not read at all. (a) and (b) are in scope (D-18). (c) is a behaviour change outside this phase: the rustdoc should state the divergence factually, and a todo should be filed. The verification notes on the six `x-ratelimit-*` constants should cite 2026-12-24 and `70-CI-EVIDENCE.md`. The `error-codes` page was not fetched, so do not re-date the `insufficient_quota` evidence.

### Pitfall 4: Reflowing `EmbeddingPort` turns inline text into doctests
The doc comment is one 7,277-character line with literal `\n` and `\"`. Reflowing creates real `rust` blocks that have never compiled. I applied the transform in a scratch copy: `cargo test -p paladin-ports --doc -- embedding_port` gave 13 passed, 2 ignored, and `RUSTDOCFLAGS="-D warnings" cargo doc -p paladin-ports` exited 0 [VERIFIED]. Unescape `\"` as well as splitting on `\n`, and only on that line.

### Pitfall 5: Shared files force serialization
`ci.yml`, `Makefile`, `testing-guide.md` and `cli-setup-check.md` are each touched by several requirements. Do not put two writers of one of these in the same wave.

### Pitfall 6: Guards must pass when wired
Each guard lands in the same plan as the fixes that make it green, after those fixes. The DOCS-09 guard fails on any new `#[ignore]` elsewhere in the phase, and the CodeQL anchor guard on any line shift.

### Pitfall 7: Evidence must not contain key shapes
`check-key-shapes.sh` scans `.planning/` too. The runbook and evidence file use placeholders for passwords and tokens.

## Code Examples

### Ordered setup-check rendering
```rust
// CheckCategory gains: #[derive(PartialEq, Eq)]; drop the HashMap import.
const CATEGORY_ORDER: [CheckCategory; 4] = [
    CheckCategory::System,
    CheckCategory::Environment,
    CheckCategory::Provider,
    CheckCategory::Service,
];

for category in CATEGORY_ORDER {
    println!("{}:", category.label());
    for check in results.iter().filter(|r| r.category == category) {
        match &check.status {
            // ... Pass / Warn / Fail as today, without the trailing space
            CheckStatus::Skip(msg) => {
                println!("  ○ {}", check.name);
                formatter.info(&format!("  {}", msg)); // "OPENAI_API_KEY not configured"
            }
        }
    }
    println!();
}
```

### Anchor clause
```python
m = re.match(r"^(.*?):([0-9]+)(?::[0-9]+)?$", path_field)
if m and os.path.isfile(os.path.join(repo_root, m[1])):
    lines = open(os.path.join(repo_root, m[1]), encoding="utf-8").read().split("\n")
    n, anchor = int(m[2]), str(row.get("anchor", ""))
    if n > len(lines) or anchor not in lines[n - 1]:
        now = [i for i, l in enumerate(lines, 1) if anchor in l]
        failures.append(f"CLAUSE_ANCHOR: alert {num}: line {n} of {m[1]} does not "
                        f"contain the anchor; it is at {now or 'no line'}")
```

### DOCS-13 edits
- `embedding_port.rs:442`: reflow (Pitfall 4).
- `worker.rs:153`: the line "The `graph_fingerprint` an agent run's `TraceEvent::RunStarted` carries." sits on `RUN_ERROR_CHAR_BUDGET`; move it to the top of the `AGENT_RUN_FINGERPRINT` doc block (`worker.rs:173`).
- `principal.rs:14`: "tenant of its latest run" becomes "tenant of its owner run (its earliest attributed run)". Leave the test name and its explanatory note near line 434. The other "latest run" hits (`thread_busy`, submission) are about the latest run and are correct.

## State of the Art

| Old Approach | Current Approach | Impact |
|--------------|------------------|--------|
| `retry-after-ms` undocumented by OpenAI (2026-10-09 attestation) | Documented, and preferred over `Retry-After` | Pitfall 3 |
| Upload with default file search | `disable_search: true` | CIREL-11 |

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Dependabot-triggered runs do not receive Actions secrets | Pattern 1 | The extra `actor` clause is merely redundant |
| A2 | The repo must be activated on codecov.io and a repo upload token created | Pattern 1 | Checkpoint instructions incomplete |
| A3 | GitHub MCP `get_job_logs` can read the upload log line | Pattern 1 | Maintainer pastes the line instead |
| A4 | A CHANGELOG entry (and possibly a MIGRATION register row, as M-B-48 did) is wanted for the output change | Open Questions | Release-note gap |

## Open Questions (RESOLVED)

1. **May row 28's review date be extended, and to what?** Recommend 2027-06-30 (the batch date), confirmed by the maintainer inside the plan.
   - RESOLVED: D-21. The maintainer set 2027-06-30; plan 70-01 re-reads the statement and moves the date in the same task.
2. **Retry precedence and `x-should-retry`.** Recommend: document in rustdoc, file a todo, no behaviour change here.
   - RESOLVED: D-24. The rustdoc states the parser's real precedence next to the quote and a todo is filed; no parser change (plan 70-03).
3. **`paladin-cli` does not load `.env`** (`dotenv` is called only in `src/main.rs` and `paladin-server.rs`) [VERIFIED: grep], yet its Next Steps and docs tell users to check `.env`. Also `--quiet` is parsed and ignored (`let _quiet = cli.quiet;`). Recommend: correct the claims on `cli-setup-check.md` during the D-15 rewrite; file todos for the behaviour.
   - RESOLVED: D-23. The page says `.env` is not loaded and `--quiet` has no effect; both gaps are filed as todos and not fixed (plan 70-02).
4. **Other false claims on `cli-setup-check.md`** (MinIO check, Redis PING/version/memory, API-key rows under `Environment:`, model lists, timings). The code does none of these. Recommend rewriting those blocks in the same plan.
   - RESOLVED: D-23. The whole page is rewritten to match the code (plan 70-02).
5. **CLI `${VAR}` placeholders.** `cli-configuration.md` says `"${VAR}"` values are substituted; no expansion code was found in `src/application/cli` [MEDIUM]. Out of DOCS-11's wording; file a todo or correct the text.
   - RESOLVED: plan 70-07, Task 2. The text is corrected in `cli-configuration.md` and `cli-usage.md`: CLI YAML is not expanded. No todo is needed.
6. **Some renamed examples are invalid anyway** (`paladin run -c`, `paladin agent run <name> --image`, `battalion validate`). The rename guard does not check syntax. Recommend: note in the SUMMARY, fix only the trivially fixable.
   - RESOLVED: plan 70-06, Task 2. Each such command is listed in the SUMMARY and corrected only where `--help` makes the right form plain.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| rustc / cargo | tests, metadata | yes | 1.97.1 | — |
| python3 (`tomllib`) | guards | yes | 3.13.18 | — |
| shellcheck | new scripts | yes | present | — |
| Docker daemon | CIREL-12 | **no** (CLI only) | — | maintainer host (D-17) |
| cargo-llvm-cov | CIREL-12 | no | — | not needed by the executor |
| mdbook | docs build | no | — | CI `Docs` workflow |
| actionlint | `ci.yml` edit | no | — | CI `Workflow Lint` job (1.7.12) |
| developers.openai.com | DOCS-15 | yes | — | already captured above |
| `CODECOV_TOKEN` | CIREL-11 | unknown (proxy blocks the secrets API) | — | maintainer checkpoint |

**Blocking with no agent fallback:** the two human steps (secret plus green run; bare-host walk). No documentation task depends on them except the testing-guide edits that record their results.

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | `cargo test` with `insta`; bash harnesses `tests/scripts/*_test.sh` |
| Config | `Cargo.toml` `[[test]] name = "cli"` (`required-features = ["cli"]`) |
| Quick run | `cargo test -p paladin-ai --features cli --test cli setup_check` (about 30 s incremental) |
| Full suite | `make check-gates && make test-shell-guards && make test-cli && cargo test && make doc-check` |

### Phase Requirements to Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|--------------|
| CIREL-11 | step has token, fail flag, `disable_search`, fork guard | static | `grep -n 'disable_search: true\|fail_ci_if_error: true' .github/workflows/ci.yml` | yes (inline) |
| CIREL-11 | authenticated upload succeeds | manual | CI run id recorded in `70-CI-EVIDENCE.md` | manual only: needs the secret |
| CIREL-12 | bare-host walk | manual | runbook; result in evidence file | manual only: needs a Docker host |
| DOCS-09 | table matches sources | harness + gate | `./tests/scripts/check-ignore-inventory_test.sh && ./scripts/check-ignore-inventory.sh` | no, Wave 0 |
| DOCS-10 | bad feature fails | harness + gate | `./tests/scripts/check-version-strings_test.sh && ./scripts/check-version-strings.sh` | extend |
| DOCS-11 | unread env var fails | harness + gate | `./tests/scripts/check-doc-env_test.sh && ./scripts/check-doc-env.sh` | no, Wave 0 |
| DOCS-11 | bare `paladin <sub>` fails | harness + gate | `./tests/scripts/check-cli-name_test.sh && ./scripts/check-cli-name.sh` | no, Wave 0 |
| DOCS-12 | fixed order, no bare heading, exit 2 | snapshot | `cargo test -p paladin-ai --features cli --test cli setup_check` | no, Wave 0 |
| DOCS-13 | rustdoc renders and compiles | doctest | `cargo test -p paladin-ports --doc && make doc-check` | yes |
| DOCS-14 | anchors match | harness + gate | `./tests/scripts/check-codeql-dismissals_test.sh && ./scripts/check-codeql-dismissals.sh` | extend |
| DOCS-14 | maps refreshed | static | `grep -n 'Analysis Date\|last_mapped_commit' .planning/codebase/{CONCERNS,TESTING}.md` | yes (inline) |
| DOCS-15 | attestation replaced | static | `! grep -n 'Confirmed by the operator' crates/paladin-llm/src/rate_limit_headers.rs` plus quote, URL, date in evidence | yes (inline) |

### Sampling Rate
- Per task commit: the touched guard and its harness, or the quick CLI test; `cargo fmt --check` and clippy for Rust edits.
- Per wave merge: `make check-gates && make test-shell-guards && make test-cli`.
- Phase gate: full suite plus `make api-surface` and `make security`.

### Wave 0 Gaps
- [ ] `tests/scripts/check-ignore-inventory_test.sh`, `check-doc-env_test.sh`, `check-cli-name_test.sh` (picked up by `make test-shell-guards` automatically)
- [ ] `tests/cli/setup_check_test.rs` registered in `tests/cli/mod.rs`
- [ ] fixture extensions in the version-strings and codeql harnesses

### DOCS-14 codebase maps (D-19)
Spawn `gsd-codebase-mapper` with focus `concerns` (writes `CONCERNS.md`) and focus `quality`. The `quality` focus writes `CONVENTIONS.md` **and** `TESTING.md`, so the prompt must say to write `TESTING.md` only, and the task must confirm with `git status` that no other map changed [VERIFIED: agent definition]. Do not use `/gsd-map-codebase` full mode. `CONCERNS.md` carries dated amendments (for example the Phase 4 edition-2024 note) that a rewrite will drop; that is acceptable if the refreshed text no longer repeats the wrong claim. Run it last so it sees the finished tree.

## Security Domain

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|------------------|
| V2 Authentication | yes (upload token) | GitHub Actions secret; never echoed |
| V3 Session Management | no | — |
| V4 Access Control | yes | secret withheld from fork runs; keep `pull_request`, never `pull_request_target` |
| V5 Input Validation | minor | guard scripts parse repo files structurally, `python3 -I` |
| V6 Cryptography | no | — |

### Known Threat Patterns

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Secret exposed to fork code | Information disclosure | `pull_request` trigger plus the head-repo guard |
| Third-party action receives a token | Tampering | existing `@v5` tag pin (matches the repo's convention); no new action |
| CLI output echoes a credential | Information disclosure | `setup-check` prints variable *names* only; keep the WR-03 tests |
| Password or token pasted into evidence | Information disclosure | placeholders; `check-key-shapes.sh` |

Phase gate: `make security` and the manual credential-handling review.

## Sources

### Primary (HIGH)
- Repository at HEAD `84e9d2e2`: files and commands cited inline.
- `https://developers.openai.com/api/docs/guides/rate-limits` (curl, 2026-12-24).

### Secondary (MEDIUM)
- `https://raw.githubusercontent.com/codecov/codecov-action/v5/action.yml` and `README.md` (summarised by WebFetch).

### Tertiary (LOW)
- Assumptions Log items.

## Metadata

**Confidence breakdown:** Standard stack HIGH (no new dependencies); Architecture HIGH (every integration point read); Pitfalls HIGH for 1-7 as static facts, the bare-host failure is not yet observed on a host.

The research-plan cache seam was not used; sources were read directly.

**Research date:** 2026-12-24
**Valid until:** 2026-12-31 for the CodeQL item (row 28); about 2027-01-07 for line numbers and counts.
