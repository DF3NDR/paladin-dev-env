---
phase: 70-ci-evidence-documentation-currency
verified: 2026-12-26T22:06:00Z
status: gaps_found
score: 13/19 must-haves verified
behavior_unverified: 0
overrides_applied: 0
gaps:
  - truth: "Docs name only environment variables the product reads (phase goal; SC3; DOCS-11)"
    status: failed
    reason: "docs/src/appendix/cli-onboarding.md:167-169 shows MINIO_ENDPOINT, MINIO_ACCESS_KEY and MINIO_SECRET_KEY as file-storage settings, and the wizard writes the same lines into the user's .env. The product reads APP_MINIO_* only. The new gate passes the page because test code holds the unprefixed literals."
    artifacts:
      - path: "docs/src/appendix/cli-onboarding.md"
        issue: "Lines 167-169 name three variables that no product code reads"
      - path: "src/application/cli/templates/env.rs"
        issue: "Lines 59-61 write the same three names into the generated .env"
      - path: "scripts/check-doc-env.sh"
        issue: "tests/ string literals count as reads for operator-facing pages"
    missing:
      - "Use APP_MINIO_ENDPOINT, APP_MINIO_ACCESS_KEY and APP_MINIO_SECRET_KEY in the .env template and the onboarding page"
      - "Stop tests/ literals satisfying operator-facing pages (keep them for the testing guide or allowlist with a reason), with a harness case"
      - "Related, same names, outside the docs requirement: k8s/deployment.yaml:120-129 and k8s/secret.yaml.example:41-42"
  - truth: "The coverage Codecov receives for a commit is that commit's coverage or nothing (phase goal: the coverage upload is settled)"
    status: failed
    reason: "lcov.info is tracked in git (August 2026 report, 68.29%). The upload step runs under always(), so when Measure coverage fails before writing a report, the committed file is sent under the new commit SHA. This phase made the upload authenticated, so it is now expected to be accepted; before, it was rejected. Read from the tree and ci.yml, not observed in a failing run."
    artifacts:
      - path: "lcov.info"
        issue: "Tracked although .gitignore lists it"
      - path: ".github/workflows/ci.yml"
        issue: "Upload step condition is always() with no check that the run wrote the report"
      - path: "scripts/coverage.sh"
        issue: "Does not remove an old lcov.info before measuring"
    missing:
      - "git rm --cached lcov.info"
      - "rm -f lcov.info in scripts/coverage.sh before cargo llvm-cov, or gate the upload so a stale file cannot be sent"
      - "Simplify the three warnings in the testing guide that exist only because the file is tracked"
  - truth: ".planning/codebase/CONCERNS.md repeats no claim the tree disproves (70-09 must-have; DOCS-14)"
    status: failed
    reason: "CONCERNS.md:214-216 says the bare-host coverage path is not walked and has no recorded run. The walk was recorded by 70-11 after the maps were re-made. lcov.info being tracked is not listed."
    artifacts:
      - path: ".planning/codebase/CONCERNS.md"
        issue: "Stale 'Bare-host coverage path not walked' entry"
    missing:
      - "Replace the entry with the recorded result (walked 2026-12-26, no figure obtained)"
behavior_unverified_items: []
human_verification:
  - test: "URGENT. Get row 28 of CODEQL-DISMISSALS.md (review_date 2027-06-30) onto main before 2027-01-01, by either route in 70-01-SUMMARY.md"
    expected: "git show origin/main:CODEQL-DISMISSALS.md shows no review_date in 2026"
    why_human: "Merging is a maintainer action. On 2026-12-26 origin/main (d7b3bcbb) still has 2026-12-31 and no pull request is open. Five days remain."
  - test: "Accept or reject CIREL-12 as met by the recorded walk: no coverage figure, run on c3621020, which does not contain the runbook"
    expected: "Accept (keep Complete), or reopen and repeat runbook steps 1-6 on the current head with cargo-llvm-cov 0.8.7"
    why_human: "The requirement text and SC1 are met; 70-11 Task 1's runbook-in-commit condition and Task 2's done criterion are not. Only the owner can waive them."
  - test: "Decide the 70-11 truth 'guide, coverage.sh text and make help name the sequence that worked on that host'"
    expected: "Accept that the test-stack service steps are that sequence although make coverage still failed there, or require a completed bare-host run"
    why_human: "No sequence completed on the host. The guide says so. The cause of the two SQLite failures is not established."
  - test: "Open codecov.io for commit 189830c1f79e66889cb1f3963c666b0861ad0d40"
    expected: "A report exists, built from one file, lcov.info"
    why_human: "Needs the maintainer's login"
  - test: "FA-70-10-b (backstop): let a push run and a pull-request run of one commit upload, or cancel and re-run one"
    expected: "Each Coverage job's result depends only on its own upload"
    why_human: "insufficient_spec. No pull-request run exists for the branch; no evidence either way."
  - test: "Open a pull request from a fork (or accept the if: condition as read)"
    expected: "The upload step is skipped and the 82% floor still gates"
    why_human: "No fork pull request exists; the condition was read, not exercised"
  - test: "Resolve the 25 judgment-tier prohibitions listed under 'Prohibitions'"
    expected: "Each confirmed held, or raised"
    why_human: "unverified-prohibition - human review recommended. The verifier's verdicts are non-authoritative."
---

# Phase 70: CI Evidence & Documentation Currency Verification Report

**Phase Goal:** What a contributor or operator reads and runs is true: the coverage upload and the bare-host coverage path are settled and recorded, the testing guide inventories every ignored test, and the docs name only the features, variables and wording the code supports.
**Verified:** 2026-12-26T22:06:00Z
**Status:** gaps_found
**Re-verification:** No (initial verification)
**Tree:** local HEAD `091ea455` (adds only the review report to `c0c93841`, which is what origin has)

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | SC1: the Codecov upload authenticates, fails the job on error, and sweeps no JSON (CIREL-11) | VERIFIED | `ci.yml:1686-1699`: token, `fail_ci_if_error: true`, `disable_search: true`, `files: lcov.info`, `plugins: noop`. Log of job 160746723226 re-read: `Token length: 36`, `--fail-on-error`, `Found 1 coverage files to report`, `Upload queued for processing complete`. No failing upload has been observed. |
| 2 | SC1: the bare-host path is walked and the result recorded (CIREL-12) | VERIFIED (as worded; owner acceptance requested) | `70-CI-EVIDENCE.md` records host, commit, exit statuses and failures verbatim. `c3621020` is an ancestor of HEAD and has no runbook. `coverage.sh`, `docker/`, `Cargo.lock` and `crates/paladin-storage` differ from it only in `coverage.sh` echo text. No figure was obtained. |
| 3 | SC2: the testing guide inventories every `#[ignore]` test (DOCS-09) | VERIFIED | `check-ignore-inventory.sh`: 105 tests in 19 files, 1 macro template, 0 findings. Independent count: 106 attributes in 20 files, consistent. "Needs" text was not re-audited. |
| 4 | SC2: copy-paste Cargo snippets name only existing features (DOCS-10) | VERIFIED | `check-version-strings.sh` OK (71 snippet names, 148 table rows). An independent scan against `cargo metadata` found no unknown feature (its hits were test-name filters). |
| 5 | SC3: docs name only environment variables the product reads (DOCS-11) | FAILED | `MINIO_ENDPOINT`, `MINIO_ACCESS_KEY`, `MINIO_SECRET_KEY` in `cli-onboarding.md:167-169`; product reads `APP_MINIO_*` (`src/config/file_storage.rs:85-93`); only `tests/` reads the unprefixed names. |
| 6 | SC3: the `paladin-cli` rename is complete, including CLI messages | VERIFIED | Binary prints `paladin-cli 0.11.1` and `Usage: paladin-cli`; `check-cli-name.sh` OK (254 files); own grep found no bare `paladin <subcommand>`. |
| 7 | SC3: `setup-check` has a stable section order and no bare headings (DOCS-12) | VERIFIED | Ran the built binary five times keyless: identical stdout, System / Environment / LLM Provider / Service, a row under every heading, exit 2 without `.env`, 0 with. Matches the page sample. |
| 8 | SC4: doc comments and "latest run" wording fixed (DOCS-13) | VERIFIED | No literal `\n///` left in either port; `worker.rs:153-178` constants carry their own text; `principal.rs:13-15` says owner run. CI unit tests passed on `326c1ea3`. |
| 9 | SC4: CodeQL anchors current and enforced (DOCS-14) | VERIFIED | Guard passes; own parse: 45 rows, every anchor on its stated line; earliest review date 2027-03-31. Rows 95 and 96 use an anchor held by 16 lines (disclosed in 70-01-SUMMARY). |
| 10 | SC4: the OpenAI header evidence rests on a fetched quote (DOCS-15) | VERIFIED | Re-fetched the page (HTTP 200) and found the quoted sentences. Rustdoc cites it. |
| 11 | The codebase maps repeat no disproved claim (70-09) | FAILED | Maps stamped `948302af`, named paths exist, but `CONCERNS.md:214-216` is now false. |
| 12 | Codecov receives only the commit's own coverage (phase goal) | FAILED | Tracked `lcov.info` plus `always()` upload. See gaps. |
| 13 | D-05: secret confirmed first, one green authenticated upload recorded | VERIFIED | Run 51990232074 re-read: `Coverage` success. The run as a whole ended `cancelled` (superseded), which the record does not claim otherwise. |
| 14 | D-11: the guards are in `check-gates` and in the policy CI job, not advisory | VERIFIED | Makefile prerequisites and three `run:` steps; `make check-gates` exit 0; `make test-shell-guards` exit 0. |
| 15 | D-24: the rustdoc states where the parser departs from OpenAI's advice | VERIFIED | `rate_limit_headers.rs` module "Precedence" section and `RETRY_AFTER_MS`. |
| 16 | D-03: upload skipped on forks and Dependabot, floor gates in all cases | VERIFIED (by reading) | `if:` expression read; the floor is inside `Measure coverage`, which has no condition. Skip not exercised. |
| 17 | FA-70-10-b: concurrent or re-run uploads do not turn each other red | UNCERTAIN (`insufficient_spec`) | Backstop truth with no evidence. |
| 18 | D-20: the 70-01 commits reach `main` before 2027-01-01 | UNCERTAIN | Maintainer was told (70-01-SUMMARY). Not on `origin/main`; no open pull request. |
| 19 | D-18: guide and messages name the sequence that worked on the host | UNCERTAIN | Text names the test stack; `make coverage` still failed on it. |

**Score:** 13/19 truths verified (0 present, behavior-unverified)

### Required Artifacts and Key Links

`verify.artifacts`: every artifact in all 11 plans passes. Data-flow trace is not applicable (no UI).

`verify.key-links` reports several links unverified only because their `from` field is prose, not a path. Checked by hand: CI steps run `check-codeql-dismissals.sh`, `check-version-strings.sh` and the three new guards; `check-gates` lists them; `tests/cli/setup_check_test.rs:28,117` reads the docs page and `tests/cli/mod.rs` registers it; `ci.yml` passes `secrets.CODECOV_TOKEN`; the guide names the services `coverage.sh` probes; the rustdoc cites the evidence file. All WIRED.

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Offline gates | `make check-gates` | exit 0 | PASS |
| Guard harnesses | `make test-shell-guards` | exit 0 | PASS |
| CLI name | `paladin-cli --version`, `--help` | `paladin-cli` | PASS |
| Keyless setup-check | 5 runs compared | identical, exit 2 | PASS |
| Documented garrison YAML | `agent run -c` with the shape on `cli-configuration.md:377-380` | `garrison.config.path is required` | FAIL (warning) |
| Shipped example | `agent run -c examples/cli_configs/paladin_with_garrison.yaml` | ``garrison: missing field `type` `` | FAIL (warning) |
| CI on `326c1ea3` (all Rust changes) | run 51993092910 | success, including CLI Snapshot Tests | PASS |
| CI on `c0c93841` | run 52014050326 | Coverage, policy and CLI jobs success; run still in progress | PARTIAL |

No workspace-wide build or test was run here (disk limit). No probes are declared by this phase.

### Requirements Coverage

All nine IDs appear in plan frontmatter and in REQUIREMENTS.md. No orphaned requirement.

| Requirement | Plans | Status | Note |
|-------------|-------|--------|------|
| CIREL-11 | 70-10 | SATISFIED | Stale-file upload defect alongside (truth 12); codecov.io report to confirm |
| CIREL-12 | 70-03, 70-11 | NEEDS HUMAN | Met as worded; owner to accept the deviations |
| DOCS-09 | 70-05, 70-08 | SATISFIED | |
| DOCS-10 | 70-04, 70-08 | SATISFIED | |
| DOCS-11 | 70-02, 70-06, 70-07, 70-08 | BLOCKED | Rename done; three MINIO names remain. Read literally ("no code reads"), test code does read them; read against the phase goal, the product does not |
| DOCS-12 | 70-02 | SATISFIED | |
| DOCS-13 | 70-03 | SATISFIED | |
| DOCS-14 | 70-01, 70-09 | SATISFIED with one stale map entry | Truth 11 |
| DOCS-15 | 70-03 | SATISFIED | |

REQUIREMENTS.md marks all nine Complete; CIREL-12 and DOCS-11 should not be read as final until the items above are settled.

### Code Review Findings, Weighed

| Finding | Verdict here |
|---------|--------------|
| CR-01 stale `lcov.info` upload | Confirmed in the tree. Counted as a gap. |
| CR-02 test literals count as reads | Confirmed, with the live MINIO instance. Counted as a gap. |
| WR-01 `.env` lines treated as shell locals | Gate weakness; review found no live instance. Warning. |
| WR-02 CLI-name gate misses forms | Gate weakness; no live instance found. Warning. |
| WR-03 garrison YAML does not load | Confirmed by running the binary. Text the phase rewrote. Outside the nine requirements; warning, but it is documentation a reader runs. |
| IN-01 to IN-05 | Info. IN-02 and IN-05 are disclosed by the phase. |

### Anti-Patterns and Other Observations

No `TBD`, `FIXME` or `XXX` was added by the phase.

| File | Issue | Severity |
|------|-------|----------|
| `docs/src/appendix/cli-configuration.md` | Garrison and agent YAML examples do not match the schema | Warning |
| `examples/cli_configs/paladin_with_garrison.yaml`, `paladin_full_config.yaml` | `garrison_type:` where the loader needs `type:` (predates the phase) | Warning |
| `docs/src/appendix/sentinel.md` and others in `deferred-items.md` | Commands and flags that do not exist (predate the phase) | Info |

### Prohibitions

All 25 are `verification: judgment`, descriptor-less. Each is **unverified-prohibition - human review recommended**. The verdicts are a non-authoritative LLM judgment.

| Plan | Prohibition (short) | Judge verdict |
|------|---------------------|---------------|
| 01 | No review date moved without a re-read | Held (reading recorded) |
| 01 | No anchor weakened to match an unrelated line | Held with a limit: rows 95 and 96 use `"{line}"` (16 matches), disclosed |
| 01 | No pull request opened or merged for the deadline | Held (none open) |
| 02 | A missing optional key is not a failure | Held (exit codes observed) |
| 02 | No configured key or URL printed in new rows | Held (code read) |
| 02 | No unreproducible claim on the setup-check page | Held (checked against code) |
| 03 | No paraphrase inside quotation marks | Held (quotes spot-checked) |
| 03 | Divergence stated wherever advice is quoted | Held |
| 03 | Runbook predictions not written as observed | Held |
| 04 | No docs file exempted from the feature class | Held |
| 05 | "Needs" read from the test body | Not checked |
| 05 | No test added, removed or un-ignored to fit | Held (no `#[ignore]` line changed) |
| 06 | Daemon name, namespace, crate name not rewritten | Held (no instance seen) |
| 06 | Released history not edited | Held (CHANGELOG and MIGRATION only gain lines) |
| 07 | No Paladin setting allowlisted | Held for the allowlist; the MINIO names pass by test literals instead (gap) |
| 07 | No code added to make docs true | Held |
| 07 | A removed override names the real setting | Held (CHANGELOG entry checked, pages not all re-read) |
| 08 | No new check advisory or conditional | Held |
| 09 | No secret in a planning map | Held (`check-key-shapes.sh`) |
| 09 | No fixed concern listed open | Not held: the bare-host entry (gap) |
| 10 | Upload not recorded as proven from a green step | Held |
| 10 | Codecov not made a second gate | Held |
| 10 | No red upload answered by turning the flag off | Held |
| 11 | No unperformed walk recorded or field invented | Held as far as the record shows; unfilled fields say "not supplied" |
| 11 | No failed step softened | Held |

### Human Verification Required

1. **Row 28 on `main` before 2027-01-01 (urgent).** Merge this branch through a pull request, or make the one-row pull request from `main` (70-01-SUMMARY). After that date the dismissal-register step fails on `main`.
2. **CIREL-12 acceptance.** Accept the walk with no figure on a pre-runbook commit, or reopen.
3. **"Sequence that worked".** Accept the guide's test-stack steps, or require a completed bare-host run.
4. **codecov.io report** for commit `189830c1`.
5. **Concurrent or re-run uploads** (FA-70-10-b).
6. **Fork skip**, not exercised.
7. **Prohibitions**, the table above.

### Gaps Summary

Most of the phase is in the tree and works: the authenticated single-file upload, the ignored-test inventory, the feature-name and dismissal-anchor guards, the CLI rename, the `setup-check` output and the fetched OpenAI quote. Three things keep the goal from being met, all small to fix:

1. The docs and the generated `.env` still offer three `MINIO_*` variables the product ignores, and the new gate cannot see it.
2. A failed coverage run would now upload an August report as the commit's coverage.
3. One codebase-map entry became false when the last plan recorded the walk.

No later-phase success criterion covers any of them specifically (Phase 71 only requires pending todos to be closed or re-homed), so none is deferred.

**If the second gap is judged acceptable for now**, add an override to this file's frontmatter (a pending todo already records it):

```yaml
overrides:
  - must_have: "The coverage Codecov receives for a commit is that commit's coverage or nothing"
    reason: "{why a stale upload on a failed run is acceptable until the todo is taken}"
    accepted_by: "{name}"
    accepted_at: "{ISO timestamp}"
```

---

_Verified: 2026-12-26T22:06:00Z_
_Verifier: Claude (gsd-verifier)_
