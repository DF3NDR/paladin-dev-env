---
phase: 70-ci-evidence-documentation-currency
verified: 2026-12-27T22:00:00Z
status: human_needed
score: 17/20 must-haves verified
behavior_unverified: 0
overrides_applied: 0
re_verification:
  previous_status: gaps_found
  previous_score: 13/19
  gaps_closed:
    - "Docs name only environment variables the product reads (DOCS-11)"
    - "The coverage Codecov receives for a commit is that commit's coverage or nothing"
    - ".planning/codebase/CONCERNS.md repeats no claim the tree disproves (DOCS-14)"
  gaps_remaining: []
  regressions: []
human_verification:
  - test: "URGENT. Get row 28 of CODEQL-DISMISSALS.md (review_date 2027-06-30) onto main before 2027-01-01, by either route in 70-01-SUMMARY.md"
    expected: "git show origin/main:CODEQL-DISMISSALS.md shows no review_date in 2026"
    why_human: "Merging is a maintainer action. On 2026-12-27T21:55Z origin/main (d7b3bcbb, confirmed with git ls-remote) still has 2026-12-31 and no pull request is open. About four days remain."
  - test: "Accept or reject CIREL-12 as met by the recorded walk: no coverage figure, run on c3621020, which does not contain the runbook, with cargo-llvm-cov 0.7.1 (CI pins 0.8.7)"
    expected: "Accept (keep Complete), or reopen and repeat runbook steps 1-6 on the current head with cargo-llvm-cov 0.8.7"
    why_human: "The requirement text and SC1 are met; 70-11 Task 1's runbook-in-commit condition and Task 2's done criterion are not. Only the owner can waive them."
  - test: "Decide the 70-11 truth 'guide, coverage.sh text and make help name the sequence that worked on that host'"
    expected: "Accept that the test-stack service steps are that sequence although make coverage still failed there, or require a completed bare-host run"
    why_human: "No sequence completed on the host. The guide says so. The cause of the two SQLite failures is not established."
  - test: "Open codecov.io for commit 189830c1f79e66889cb1f3963c666b0861ad0d40 (461fb4b2 is a second, later upload that can be checked the same way)"
    expected: "A report exists, built from one file, lcov.info"
    why_human: "Needs the maintainer's login. The GitHub side shows the upload queued; what codecov.io did with it cannot be seen from here."
  - test: "FA-70-10-b (backstop): let a push run and a pull-request run of one commit upload, or cancel and re-run one"
    expected: "Each Coverage job's result depends only on its own upload"
    why_human: "insufficient_spec. No pull request is open for the branch; no evidence either way."
  - test: "Open a pull request from a fork (or accept the if: condition as read)"
    expected: "The upload step is skipped and the 82% floor still gates"
    why_human: "No fork pull request exists. The condition is read and evaluated by tests/scripts/coverage_test.sh, not exercised by GitHub."
  - test: "Resolve the 31 judgment-tier prohibitions listed under 'Prohibitions'"
    expected: "Each confirmed held, or raised"
    why_human: "unverified-prohibition - human review recommended. The verifier's verdicts are non-authoritative."
  - test: "Decide what to do with the review findings judged outside this phase's criteria: CR-01 (onboarding Merge deletes API keys), WR-03 (garrison YAML does not load), WR-05 (REDIS_PASSWORD in k8s), WR-06 (troubleshooting kubectl commands), WR-08 (onboarding page describes resume and non-interactive modes that do not exist)"
    expected: "Each has a pending todo or a fix before Phase 71, or is accepted. If the goal sentence 'the docs name only the features the code supports' is meant to cover product behaviour and YAML schema, not only Cargo features, say so: WR-03, WR-08 and the CR-01 merge claim then become gaps."
    why_human: "Scope is the owner's call. Only CR-01 has a pending todo; Phase 71 closes pending todos, so a finding without one can be lost."
---

# Phase 70: CI Evidence & Documentation Currency Verification Report

**Phase Goal:** What a contributor or operator reads and runs is true: the coverage upload and the bare-host coverage path are settled and recorded, the testing guide inventories every ignored test, and the docs name only the features, variables and wording the code supports.
**Verified:** 2026-12-27T22:00:00Z
**Status:** human_needed
**Re-verification:** Yes, after gap-closure plans 70-12 to 70-14 (commits 48ef2f75..fa308970 on 216f5e2c)
**Tree:** HEAD `7118f93f` (adds only the review report to `fa308970`; origin has the same commit)

The three earlier gaps are closed on the tree. Nothing verified before has regressed. What is left needs the maintainer, and the first item has a date.

## Goal Achievement

### The three earlier gaps

| Gap | Verdict | Evidence (observed here, not from the SUMMARYs) |
|-----|---------|--------------------------------------------------|
| 1. Three `MINIO_*` names the product ignores, invisible to the guard | Closed | Page and `env.rs` use `APP_MINIO_*` and `APP_REDIS_*`, the names `file_storage.rs` and `queue.rs` read. Guard is green on a copy of the tree and red on `cli-onboarding.md:167-169` when the pre-fix page is put back. `env.rs` tests pass (4/4) and apply the generated lines through the real config overlays. A separate broad scan of `docs/src` and `README.md` found no unread setting (the hits are placeholders, Rust constants, reader-chosen names and Secret keys). |
| 2. A failed coverage run would upload an August report | Closed | `git ls-files lcov.info` is empty and the name is ignored; `rm -f lcov.info` precedes every probe in `coverage.sh`; the upload needs `!cancelled()` and `hashFiles('lcov.info') != ''`; `coverage_test.sh` passes 12/12. Seen in CI, below. |
| 3. `CONCERNS.md` said the bare-host path was never walked | Closed | `CONCERNS.md:225-228` records the walk of 2026-12-26, no figure, cause not established, and names the open todo. It agrees with `70-CI-EVIDENCE.md`. `lcov.info` is no longer a concern to list. |

### The upload condition has now been seen running

The stated limit was that no Actions run could be observed. `gh api` could read them, so this was checked.

| Run | Commit | Coverage job |
|-----|--------|--------------|
| 52173149037 | `461fb4b2` (contains `62c6a1c9`) | `Measure coverage` success; `Upload coverage to Codecov` **ran and succeeded**. Job log 161332759575: `Found 1 coverage files to report`, the one file `lcov.info`, `--fail-on-error`, `Token length: 36`, `Upload queued for processing complete` |
| 52175750821 | `fa308970` | cancelled during measuring; upload step **skipped** (the old `always()` would have run it) |

This discharges the 70-13 backstop truth and its `<human-check>` on the Actions side. It was read from the log by the verifier; it is not a record that a person looked. The same run 52173149037 has 34 jobs successful (Unit Tests, Code Quality, CLI Snapshot Tests, API Surface and License among them), 4 cancelled (Integration, Docker Build, Kubernetes Smoke, End-to-End) and 1 skipped. Run 52176903696 for `7118f93f` was still queued or running.

### Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | SC1: the Codecov upload authenticates, fails the job on error, and sweeps no JSON (CIREL-11) | VERIFIED | `ci.yml` step keeps token, `fail_ci_if_error: true`, `disable_search: true`, `files: lcov.info`, `plugins: noop`; log above. No failing upload has been observed. |
| 2 | SC1: the bare-host path is walked and the result recorded (CIREL-12) | VERIFIED (as worded; owner acceptance requested) | Record unchanged except two appended sentences naming plan 70-13. No figure was obtained. |
| 3 | SC2: the testing guide inventories every `#[ignore]` test (DOCS-09) | VERIFIED (regression) | `check-ignore-inventory.sh`: 105 tests in 19 files, 0 findings |
| 4 | SC2: copy-paste Cargo snippets name only existing features (DOCS-10) | VERIFIED (regression) | `check-version-strings.sh` OK (71 snippet names, 148 table rows) |
| 5 | SC3: docs name no environment variable no code reads (DOCS-11) | VERIFIED | Gap 1 above |
| 6 | SC3: the `paladin-cli` rename is complete, including CLI messages | VERIFIED (regression) | `check-cli-name.sh` OK (254 files, 13 subcommands); `command_name` tests pass |
| 7 | SC3: `setup-check` has a stable section order and no bare headings (DOCS-12) | VERIFIED (regression) | `setup_check` tests pass, including five identical runs and the docs sample |
| 8 | SC4: doc comments and "latest run" wording fixed (DOCS-13) | VERIFIED (regression) | Those files are unchanged since the previous verification |
| 9 | SC4: CodeQL anchors current and enforced (DOCS-14) | VERIFIED (regression) | `check-codeql-dismissals.sh`: 45 dismissals, anchor clause passes |
| 10 | SC4: the OpenAI header evidence rests on a fetched quote (DOCS-15) | VERIFIED (regression) | Unchanged |
| 11 | The codebase maps repeat no disproved claim | VERIFIED | Gap 3 above. Only `CONCERNS.md` and `TESTING.md` changed; `last_mapped_commit` kept |
| 12 | Codecov receives only the commit's own coverage | VERIFIED | Gap 2 above; the removal and condition are exercised by `coverage_test.sh` |
| 13 | D-05: secret confirmed first, one green authenticated upload recorded | VERIFIED (regression) | Record unchanged |
| 14 | D-11: the guards are in `check-gates` and in the policy CI job | VERIFIED | `make check-gates` and `make test-shell-guards` exit 0; CI License job success on `461fb4b2` and `fa308970` |
| 15 | D-24: the rustdoc states where the parser departs from OpenAI's advice | VERIFIED (regression) | Unchanged |
| 16 | D-03: upload skipped on forks and Dependabot, floor gates in all cases | VERIFIED (by reading and harness) | Both clauses kept; truth table in `coverage_test.sh`. Skip not exercised by GitHub |
| 17 | FA-70-10-b: concurrent or re-run uploads do not turn each other red | UNCERTAIN (`insufficient_spec`) | Backstop truth with no evidence |
| 18 | D-20: the 70-01 commits reach `main` before 2027-01-01 | UNCERTAIN | Not on `origin/main`; no open pull request |
| 19 | D-18: guide and messages name the sequence that worked on the host | UNCERTAIN | Text names the test stack; `make coverage` still failed on it |
| 20 | 70-13 (backstop): on a CI run that wrote a report, the upload step runs and succeeds under the new condition | VERIFIED | Run 52173149037, explicit log evidence |

**Score:** 17/20 truths verified (0 present, behavior-unverified)

### Required Artifacts and Key Links

`verify.artifacts`: all artifacts of plans 70-12, 70-13 and 70-14 pass. Data-flow trace is not applicable (no UI).

`verify.key-links` reports three links unverified. Checked by hand, all three are WIRED: `check-doc-env.sh` names the testing guide in `TEST_READ_PAGE`; `ci.yml` has `hashFiles('lcov.info')`; `CONCERNS.md:226` cites `70-CI-EVIDENCE.md`.

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Offline gates | `make check-gates` | exit 0 | PASS |
| Guard harnesses | `make test-shell-guards` | exit 0 (73 doc-env and 12 coverage assertions) | PASS |
| Generated `.env` | `cargo test -p paladin-ai --features cli --lib templates::env` | 4 passed | PASS |
| `setup-check` and CLI name | `cargo test -p paladin-ai --features cli --test cli -- setup_check command_name` | 10 passed | PASS |
| Guard can fail | pre-fix onboarding page in a scratch copy | 3 `UNREAD_ENV`, exit 1 | PASS |
| Documented garrison YAML | `paladin-cli agent run -c` with the shape on `cli-configuration.md:378-381` | `garrison.config.path is required for type: sqlite` | FAIL (warning, see WR-03) |

No probes are declared by this phase. No workspace-wide test, clippy, coverage run or `cargo clean` was run here.

### Requirements Coverage

All nine IDs appear in plan frontmatter and in REQUIREMENTS.md. No orphaned requirement.

| Requirement | Plans | Status | Note |
|-------------|-------|--------|------|
| CIREL-11 | 70-10, 70-13 | SATISFIED | codecov.io report to confirm |
| CIREL-12 | 70-03, 70-11 | NEEDS HUMAN | Met as worded; owner to accept the deviations |
| DOCS-09 | 70-05, 70-08 | SATISFIED | |
| DOCS-10 | 70-04, 70-08 | SATISFIED | |
| DOCS-11 | 70-02, 70-06, 70-07, 70-08, 70-12, 70-14 | SATISFIED | |
| DOCS-12 | 70-02 | SATISFIED | |
| DOCS-13 | 70-03 | SATISFIED | |
| DOCS-14 | 70-01, 70-09, 70-14 | SATISFIED | |
| DOCS-15 | 70-03 | SATISFIED | |

State of `.planning/REQUIREMENTS.md` (not edited): the checkboxes of CIREL-11, DOCS-11 and DOCS-14 are ticked and the other six are not; all nine traceability rows (lines 283-291) still read `Gaps Found`. Both are stale against this report. CIREL-12 should not be read as final until the owner decides.

### Code Review Findings (70-REVIEW.md), Weighed

The contract used is the four success criteria and nine requirements. The goal's last clause is read through them: "features" as Cargo features (SC2, DOCS-10), "variables" as environment variables (SC3, DOCS-11), "wording" as the rename and the named wording fixes (SC3, SC4).

| Finding | Confirmed on the tree | Decision and reason |
|---------|-----------------------|---------------------|
| CR-01: onboarding Merge deletes `*_API_KEY` entries and comments | Yes, by reading `merge_env_content`; the pending todo holds a test run | **Outside.** A product defect older than the phase, in no criterion. It is the most serious open item: it destroys credentials, and the page promises comments are kept. Todo exists, severity `major`. |
| WR-03: garrison YAML does not load | Yes, by running the binary | **Outside, warning.** YAML schema is neither a Cargo snippet nor a variable name. This phase (70-07) rewrote the block and added `type:` but left `path` at the wrong level; it did not load before either. A one-line fix (`config:`). Noted in `deferred-items.md` and `CONCERNS.md`, no todo. |
| WR-05: deployment passes `REDIS_PASSWORD`, app reads `APP_REDIS_PASSWORD` | Yes, by reading `deployment.yaml:114` and `queue.rs:64` | **Outside, warning.** DOCS-11 covers docs, and `docker-compose.yml` does read `REDIS_PASSWORD`. The manifest is not a docs page and its command is a placeholder, so nothing consumes it. Recorded in `CONCERNS.md`, no todo. |
| WR-06: troubleshooting `kubectl` commands | Yes: `openai-api-key` against a required `OPENAI_API_KEY`; the third command omits it; none passes `-n paladin` | **Outside, warning.** Secret keys, not environment variables; the commands predate the phase (70-12 changed comments only). Following them can damage a deployment. No todo. |
| WR-08: onboarding page describes resume and non-interactive behaviour | Yes: no state file in the source, no `env::var` in the wizard, `examples/.env.template` absent, prompt order differs | **Outside, warning.** Product behaviour, not a Cargo feature or variable name; predates the phase. The broadest reading of the goal sentence would include it, which is why the owner is asked. No todo for the resume section. |
| WR-07: `setup-check` passes without loading `.env` | By reading | Outside (DOCS-12 is order and headings). Todo `2026-12-24-paladin-cli-does-not-load-dotenv.md` exists. |
| WR-01, WR-02, WR-04: guard blind spots | Not re-run | Warning. No live instance found: the broad env-name scan and a search for the missed command forms came up empty. |
| IN-01 to IN-06 | Not re-checked | Info |

### Anti-Patterns

No `TBD`, `FIXME` or `XXX` was added outside `.planning/` since `d7b3bcbb`.

| File | Issue | Severity |
|------|-------|----------|
| `docs/src/appendix/cli-configuration.md` | Garrison and agent YAML examples do not match the schema | Warning |
| `docs/src/operations/troubleshooting.md` | Secret commands with the wrong key names | Warning |
| `docs/src/appendix/cli-onboarding.md` | Merge, resume and non-interactive descriptions not supported by the code | Warning |
| `k8s/deployment.yaml` | Redis password under an unread name | Warning |

### Prohibitions

All 31 are `verification: judgment`. Each is **unverified-prohibition - human review recommended**. The verdicts are a non-authoritative LLM judgment.

| Plan | Prohibition (short) | Judge verdict |
|------|---------------------|---------------|
| 01 | No review date moved without a re-read | Held (reading recorded) |
| 01 | No anchor weakened to match an unrelated line | Held with a limit: rows 95 and 96 use `"{line}"`, disclosed |
| 01 | No pull request opened or merged for the deadline | Held (none open) |
| 02 | A missing optional key is not a failure | Held |
| 02 | No configured key or URL printed in new rows | Held |
| 02 | No unreproducible claim on the setup-check page | Held |
| 03 | No paraphrase inside quotation marks | Held |
| 03 | Divergence stated wherever advice is quoted | Held |
| 03 | Runbook predictions not written as observed | Held |
| 04 | No docs file exempted from the feature class | Held |
| 05 | "Needs" read from the test body | Not checked |
| 05 | No test added, removed or un-ignored to fit | Held |
| 06 | Daemon name, namespace, crate name not rewritten | Held |
| 06 | Released history not edited | Held |
| 07 | No Paladin setting allowlisted | Held (the MINIO pass through test literals is closed) |
| 07 | No code added to make docs true | Held |
| 07 | A removed override names the real setting | Held |
| 08 | No new check advisory or conditional | Held |
| 09 | No secret in a planning map | Held (`check-key-shapes.sh`) |
| 09 | No fixed concern listed open | Held now (the bare-host entry is corrected) |
| 10 | Upload not recorded as proven from a green step | Held |
| 10 | Codecov not made a second gate | Held |
| 10 | No red upload answered by turning the flag off | Held |
| 11 | No unperformed walk recorded or field invented | Held as far as the record shows |
| 11 | No failed step softened | Held |
| 12 | No page-presented Paladin setting allowlisted | Held (8 new entries, each a test switch or another tool's variable; none for the onboarding page) |
| 12 | No code added to read the unprefixed names | Held (only `env.rs` changed among Rust files) |
| 13 | The new condition does not hide a failed upload | Held (`fail_ci_if_error` kept) |
| 13 | A skip after a failed CI run not recorded as observed | Held |
| 14 | Walk not described as a success, no cause named | Held |
| 14 | No human item recorded as done | Held |

### Human Verification Required

1. **Row 28 on `main` before 2027-01-01 (urgent).** Merge this branch through a pull request, or make the one-row pull request from `main` (70-01-SUMMARY). After that date the dismissal-register step fails on `main`.
2. **CIREL-12 acceptance.** Accept the walk with no figure on a pre-runbook commit, or reopen.
3. **"Sequence that worked".** Accept the guide's test-stack steps, or require a completed bare-host run.
4. **codecov.io report** for commit `189830c1` (or `461fb4b2`).
5. **Concurrent or re-run uploads** (FA-70-10-b).
6. **Fork skip**, not exercised.
7. **Prohibitions**, the table above.
8. **Review findings outside the criteria.** File todos or fix CR-01, WR-03, WR-05, WR-06, WR-08; say if the goal sentence is meant more broadly than read here.

No item above has evidence in the repository that a person did it.

### Not checked

- What codecov.io holds for any commit.
- Kubernetes Smoke, Docker Build, Integration and End-to-End jobs on a commit that holds `a0e389a0`: cancelled in the two earlier runs, not finished in the current one. The last fully green `ci.yml` run is 52035078057 on `216f5e2c`, before the gap closure.
- Any manifest on a cluster; any service against a real Redis or object store; `mdbook` links; `actionlint`; a local coverage measurement.
- Whether each "Needs" cell of the ignored-test inventory is right.

### Summary

The gap closure did what it set out to do. The three `MINIO_*` names are gone and the guard now fails if they come back; Codecov can only receive a report the same run wrote, and CI has shown the step running under the new condition; the codebase map records the bare-host walk. No automated gap remains. The status is `human_needed` because of the owner decisions above, one of which expires with the year.

---

_Verified: 2026-12-27T22:00:00Z_
_Verifier: Claude (gsd-verifier)_
