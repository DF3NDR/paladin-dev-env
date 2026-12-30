---
phase: 70-ci-evidence-documentation-currency
verified: 2026-12-30T21:50:00Z
status: human_needed
score: 29/31 must-haves verified
behavior_unverified: 0
overrides_applied: 0
re_verification:
  previous_status: human_needed
  previous_score: 17/20
  gaps_closed:
    - "G-70-8-WR03: the garrison YAML examples in the docs load with the shipped loader"
    - "G-70-8-WR06: the troubleshooting page's kubectl commands for paladin-secrets leave the deployment working (cluster behaviour not run)"
    - "G-70-8-WR08: the onboarding page describes only behaviour the wizard has"
    - "D-20: CODEQL-DISMISSALS.md on origin/main has no review date in 2026"
  gaps_remaining: []
  regressions: []
human_verification:
  - test: "Rule on the new review findings of the same kind as test 8 (documented YAML and documented behaviour): WR-09, WR-10, WR-11, WR-12, WR-13, and WR-14"
    expected: "Each is a gap, has a todo marked settle_before phase 71, or is accepted. Recommended: fix the WR-12 sentence now (introduced by 3de45706); todos for the others. If the test-8 reading is applied to them as gaps, the phase status is gaps_found."
    why_human: "No roadmap criterion, plan truth or gap truth names them. Whether the goal sentence reaches them is the owner's call. None has a todo, and Phase 71 closes todos, not review findings."
  - test: "70-16 cluster check: with the k8s/ manifests and a secret made from k8s/secret.yaml.example, run the first pair of commands under 'Invalid API Key' with a throwaway value, then kubectl -n paladin get secret paladin-secrets -o jsonpath='{.data}'"
    expected: "All eight keys are still there, only OPENAI_API_KEY changed, and the new pod starts"
    why_human: "insufficient_spec (backstop). No kubectl and no cluster here."
  - test: "Open the CI and docs.yml runs for 43e0a55e (or the first run that contains it)"
    expected: "Step 'mdbook build docs/' is green with no broken link or undefined reference; CLI Snapshot Tests and the shell-guard step pass"
    why_human: "mdbook is not installed and the GitHub API is not enabled in this session."
  - test: "Resolve the 9 judgment-tier prohibitions of plans 70-15 to 70-18 (table under 'Prohibitions')"
    expected: "Each confirmed held, or raised"
    why_human: "unverified-prohibition - human review recommended. The verifier's verdicts are not authoritative."
---

# Phase 70: CI Evidence & Documentation Currency Verification Report

**Phase Goal:** What a contributor or operator reads and runs is true: the coverage upload and the bare-host coverage path are settled and recorded, the testing guide inventories every ignored test, and the docs name only the features, variables and wording the code supports.
**Verified:** 2026-12-30T21:50:00Z
**Status:** human_needed
**Re-verification:** Yes, after the UAT gap-closure plans 70-15 to 70-18 (9c807535..43e0a55e)
**Tree:** HEAD `82e2c2d6` (adds only the review report to `43e0a55e`; origin's branch is at `43e0a55e`, `origin/main` at `cab84ffa`)

The three UAT gaps are closed on the tree. No declared must-have has failed. The review run today also found documentation that is still wrong outside those gaps; none of it is a declared must-have, and the owner has to say whether the goal sentence reaches it.

## Decision needed: new findings outside the must-haves

The maintainer ruled in UAT test 8 that the goal covers documented YAML and documented behaviour, and made three named findings gaps. The findings below are of the same kind. **No one of them leaves a declared must-have unmet:** the gap truths are limited to garrison YAML, the `paladin-secrets` commands and the wizard, and the four roadmap criteria name Cargo features, environment variables and specific wording.

| Finding | Checked here | Why it is not a must-have failure | Under the test-8 reading |
|---------|--------------|-----------------------------------|--------------------------|
| WR-09: whole `config.yml` examples stop the binary | Run: `docker.md:192` (`queue.redis_db` missing), `kubernetes.md:408` (`arsenal.default_timeout_seconds`), and also `configuration.md:921` "Complete Example" (`herald.json`), which the review does not list | The WR03 truth is about garrison YAML; those sections load. Predates the phase. | Documented YAML that does not load. The most serious of the set. |
| WR-10: the `garrison` section and `APP_GARRISON_*` have no effect in the binary | Read: `get_garrison_config` has no caller outside tests | SC3 asks that some code read the variable; a public library function does. | Two "reduce the limits" remedies do nothing. |
| WR-11: Sentinel page commands | Run: `agent run vision_analyzer` is rejected. `--image` needs the `vision` feature (read) | The command forms predate the phase and are in `deferred-items.md`. | Documented commands that do not exist. |
| WR-12: "These commands replace existing files of the same name" | Run: `agent new` and `battalion new` refused without a terminal and left the files unchanged; read: both ask first | The sentence is about two other commands, not the wizard. It errs on the cautious side. | A false statement on the gap's own page, introduced by `3de45706`. |
| WR-13: commented `sse` samples are rejected | Run: `type 'sse' is deprecated` | Not garrison YAML. | Example YAML that does not load when used as told. |
| WR-14: a troubleshooting step prints every API key | Read | A hygiene defect, not a truth claim. Predates the phase. | Not covered by it. |

## Goal Achievement

### The three UAT gaps

| Gap | Verdict | Evidence (observed here) |
|-----|---------|--------------------------|
| G-70-8-WR03, garrison YAML | Closed | Independent of the phase's test: every `yaml` block with a garrison in tracked Markdown under `docs/` and every agent file in `examples/cli_configs` was run through the built binaries. Agent blocks pass the loader and build the garrison (they stop later at MCP servers that are not installed, or at the network). All nine `config.yml` sections load with `paladin --config`. Controls fail as expected. Only `paladin_with_rag.yaml`, the named exception, is rejected. |
| G-70-8-WR06, secret commands | Closed, cluster run open | The three commands are `patch --type merge -n paladin` of keys the manifests read, each with the restart. The harness passes 16/16, fails on the old page (3 unsafe commands) and fails when `-n paladin` is removed from one command. |
| G-70-8-WR08, onboarding page | Closed, with WR-12 | The wizard was driven through a pseudo-terminal with no network: screens, option order, no-provider and declined paths, no-terminal exit 2, Skip, Overwrite and Merge results match the page. Merge dropped the comment, `ZAI_API_KEY`, the `export` line and the line without `=`. The successful validation screen was not seen (no network). |

### Observable Truths

Basis: **Run** and **Read** were done in this verification; **Earlier** is the report of 2026-12-27 on files unchanged since; **Maintainer** is the UAT record and was not checked here.

| # | Truth | Status | Basis and evidence |
|---|-------|--------|--------------------|
| 1 | SC1: the Codecov upload authenticates, fails on error, sweeps no JSON (CIREL-11) | VERIFIED | Earlier; `ci.yml` unchanged. No failing upload was ever observed. |
| 2 | SC1: the bare-host path is walked and recorded (CIREL-12) | VERIFIED | Maintainer accepted it (test 2). No coverage figure was obtained. |
| 3 | SC2: the testing guide inventories every `#[ignore]` test (DOCS-09) | VERIFIED | Run: 105 tests, 19 files, 0 findings |
| 4 | SC2: Cargo snippets name only existing features (DOCS-10) | VERIFIED | Run: `check-version-strings.sh` OK |
| 5 | SC3: docs name no environment variable no code reads (DOCS-11) | VERIFIED | Run: `check-doc-env.sh` OK. See WR-10 for a variable that is read but unused. |
| 6 | SC3: the `paladin-cli` rename is complete | VERIFIED | Run: `check-cli-name.sh` OK, `command_name` tests pass |
| 7 | SC3: `setup-check` order, no bare headings (DOCS-12) | VERIFIED | Run: `setup_check` tests pass |
| 8 | SC4: doc comments and "latest run" wording fixed (DOCS-13) | VERIFIED | Earlier; no file under `src` or `crates` changed |
| 9 | SC4: CodeQL anchors current and enforced (DOCS-14) | VERIFIED | Run: 45 dismissals, all clauses pass |
| 10 | SC4: OpenAI header evidence rests on a fetched quote (DOCS-15) | VERIFIED | Earlier; unchanged |
| 11 | The codebase maps repeat no disproved claim | VERIFIED | Read: the 70-18 edits to `CONCERNS.md` and `TESTING.md` agree with the runs here |
| 12 | Codecov receives only the commit's own coverage | VERIFIED | Run: `coverage_test.sh` 12/12; `lcov.info` not tracked |
| 13 | D-05: secret confirmed first, one green upload recorded | VERIFIED | Earlier; unchanged |
| 14 | D-11: the guards are in `check-gates` and the policy CI job | VERIFIED | Run: `make check-gates` and `make test-shell-guards` exit 0. CI result on `43e0a55e` not seen. |
| 15 | D-24: rustdoc states where the parser departs from OpenAI's advice | VERIFIED | Earlier; unchanged |
| 16 | D-03: upload skipped on forks and Dependabot, floor gates | VERIFIED | Harness run; maintainer accepted the condition as read (test 6). No fork run exists. |
| 17 | FA-70-10-b: two uploads of one commit do not turn each other red | VERIFIED | Maintainer (test 5, pull request #72). Same-second and cancel-during-upload cases not observed. |
| 18 | D-20: the 70-01 commits reach `main` before 2027-01-01 | VERIFIED | Run: `origin/main` `cab84ffa` has 5 rows 2027-03-31 and 40 rows 2027-06-30; the 2026 dates left are prose |
| 19 | D-18: guide and messages name the sequence that worked on the host | UNCERTAIN | Deferred by the maintainer (test 3); todo due before Phase 71. `make coverage` has not completed on that host. |
| 20 | 70-13 (backstop): the upload step runs under the new condition | VERIFIED | Earlier (CI job log); not re-read |
| 21 | Agent-file garrison examples load and build a garrison (70-15) | VERIFIED | Run, gap table above |
| 22 | `config.yml` garrison sections load and validate (70-17) | VERIFIED | Run: binary load here; `validate` through the passing test |
| 23 | No key is silently ignored, and an unlisted example fails the test | VERIFIED | Run: tests and their firing cases pass. Limits: `~~~` fences and indented lines in non-YAML fences are not seen; no page uses them. |
| 24 | The pages state the real garrison defaults, which file each example is for, and that there are no per-key defaults | VERIFIED | Read |
| 25 | Example agent files with a garrison load, one named exception | VERIFIED | Run |
| 26 | Secret commands change only named keys, restart, cannot replace or create; other key names are mentioned (70-16) | VERIFIED | Run and read |
| 27 | On a cluster the patch keeps the other keys and the new pod sees the value (backstop) | UNCERTAIN (`insufficient_spec`) | Nothing was run against an API server |
| 28 | The onboarding page describes only behaviour the wizard has (70-18) | VERIFIED | Run, gap table above; WR-12 concerns other commands |
| 29 | Merge losses stated; prompts and order match; copied files exist; `cli-usage.md` promises no resume | VERIFIED | Run and read |
| 30 | A CR-01 fix makes a test fail until the page is corrected, and the todo says so | VERIFIED | Read: the test compares both directions against `EnvTemplate::generate`; the todo names it |
| 31 | Maps and deferred list are true, and the local gate was run on the tree (D-19) | VERIFIED | Run here: fmt, `check-gates`, shell guards, doc config, clippy on the `cli` target, 39 `cli` tests. Orchestrator: `make build`, `make test` (6149 passed). Workspace clippy, `doc-check`, `api-surface`, `security` rest on the 70-18 SUMMARY. |

**Score:** 29/31 truths verified (0 present, behavior-unverified)

### Required Artifacts

| Artifact | Status | Details |
|----------|--------|---------|
| `tests/cli/doc_garrison_yaml_test.rs` | VERIFIED | Substantive, registered in `tests/cli/mod.rs`, passes |
| `tests/cli/onboarding_page_test.rs` | VERIFIED | Registered, passes |
| `tests/scripts/doc-secret-commands_test.sh` | VERIFIED | Picked up by `make test-shell-guards` (CI step at `ci.yml:303`) |
| Seven `config.yml` pages, three agent-file pages, five example files | VERIFIED | Loaded as above |
| `docs/src/operations/troubleshooting.md`, `docs/src/appendix/cli-onboarding.md` | VERIFIED | See gap table |

`verify.artifacts` passes for plans 70-15 to 70-18. Data-flow trace does not apply (no rendered data).

### Key Link Verification

`verify.key-links` reports four links unverified. Read by hand, all four are wired: the harness names both manifests (lines 38-39), the troubleshooting page names `k8s/secret.yaml.example`, the garrison test reads `config.test.yml` (line 315), and the onboarding test reads `onboarding.rs` (line 23). The other links pass the tool. The `cli` target runs in CI (`ci.yml:1732`).

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Phase CLI tests | `cargo test -p paladin-ai --features cli --test cli -- doc_garrison_yaml onboarding_page setup_check command_name` | 39 passed | PASS |
| Offline gates | `make check-gates` | exit 0 | PASS |
| Guard harnesses | `make test-shell-guards` | exit 0 | PASS |
| Docs YAML, format, lint | `check-doc-config.sh`; `cargo fmt --all --check`; `cargo clippy -p paladin-ai --features cli --test cli -- -D warnings` | 162 blocks, 0 failed; clean; clean | PASS |
| Links on changed pages | scripted file and heading-anchor check | 11 pages, 200 relative links, 0 missing | PASS (not the mdBook check) |
| Whole documented `config.yml` blocks | `paladin --config` | 3 of 3 fail to load | FAIL (not a must-have, see WR-09) |

No probes are declared by this phase. No workspace-wide test, coverage run or `cargo clean` was run here.

### Requirements Coverage

All nine IDs appear in plan frontmatter and in REQUIREMENTS.md. No orphaned requirement. The gap plans add to DOCS-11 (70-15 to 70-18) and DOCS-14 (70-18).

| Requirement | Plans | Status |
|-------------|-------|--------|
| CIREL-11 | 70-10, 70-13 | SATISFIED (maintainer saw the codecov.io report) |
| CIREL-12 | 70-03, 70-11 | SATISFIED (maintainer accepted) |
| DOCS-09 | 70-05, 70-08 | SATISFIED |
| DOCS-10 | 70-04, 70-08 | SATISFIED |
| DOCS-11 | 70-02, 70-06, 70-07, 70-08, 70-12, 70-14, 70-15, 70-16, 70-17, 70-18 | SATISFIED |
| DOCS-12 | 70-02 | SATISFIED |
| DOCS-13 | 70-03 | SATISFIED |
| DOCS-14 | 70-01, 70-09, 70-14, 70-18 | SATISFIED |
| DOCS-15 | 70-03 | SATISFIED |

`.planning/REQUIREMENTS.md` is stale and was not edited: only CIREL-11, DOCS-11 and DOCS-14 are ticked, and all nine traceability rows read `Gaps Found`.

### Anti-Patterns and Review Findings

No `TBD`, `FIXME`, `XXX`, `TODO` or `HACK` line was added outside `.planning/` by the gap plans.

| Item | State | Severity here |
|------|-------|---------------|
| CR-01: onboarding Merge deletes keys and comments | Carried by todo, due before Phase 71 (maintainer). Reproduced here. | Not a gap of this phase |
| WR-05: `REDIS_PASSWORD` in k8s | Carried by todo, due before Phase 71 (maintainer) | Not a gap of this phase |
| WR-07: `setup-check` does not load `.env` | Todo exists | Warning |
| WR-01, WR-02, WR-04: guard blind spots | Scripts unchanged; not re-run | Warning |
| WR-09 to WR-14 | Table at the top | Warning, owner decision |
| `k8s/configmap.yaml` garrison section has the wrong shape | In `deferred-items.md` only; the WR-05 todo does not mention it | Info (manifest, not docs) |
| `.github/copilot-instructions.md:434` garrison YAML is rejected by the loader | Found here | Info (agent instructions, not the book) |
| IN-01 to IN-11 | Not re-checked | Info |

### Process record: tracer gates

The owner approved 70-16's gate ("Approve 70-16") and those of 70-17 and 70-18 ("Approve 70-17 and 70-18") on 2026-12-30. The 70-15 executor did not stop at its tracer gate. It relied on an owner approval of 2026-12-24 ("Approve, and later tracer gates"), which predates the gap plans.

### Prohibitions

The 31 prohibitions of plans 70-01 to 70-14 were put to the maintainer (UAT test 7, passed) and are not reopened. That record says the plan 05 one was audited (seven "Needs" cells corrected in `d03950b7`) and the plan 11 one was not separately confirmed.

The nine below are new, all `verification: judgment`, each **unverified-prohibition - human review recommended**.

| Plan | Prohibition (short) | Judge verdict |
|------|---------------------|---------------|
| 15 | No product code changed to make an example load | Held (no `src` or `crates` file in the range) |
| 15 | The test opens no documented database path | Held (read; a firing case asserts it) |
| 16 | No file under `k8s/` changed | Held |
| 16 | Commands not recorded as run on a cluster | Held |
| 17 | No serde defaults or other product change | Held |
| 17 | Complete `config.yml` examples not described as loadable | Held in the plan's records and test header; the older headings "Complete Example" and "Example config.yml" remain over blocks that do not load (WR-09) |
| 18 | `env.rs`, `onboarding.rs`, `wizard.rs` unchanged | Held |
| 18 | Merge losses not presented as intended or fixed | Held ("a known defect") |
| 18 | No gate command recorded as passed that was not run | No contradicting evidence; not all ten were re-run |

### Human Verification Required

1. **Scope ruling on WR-09 to WR-14.** See the table at the top. Recommended: fix WR-12 now, file todos due before Phase 71 for the rest.
2. **Cluster check of the secret patch** (70-16).
3. **CI and mdBook on `43e0a55e`.**
4. **Nine prohibitions** of the gap plans.

Already decided and not asked again: UAT tests 1, 2, 4, 5, 6, 7 passed; test 3 is deferred to the bare-host todo; test 8's CR-01 and WR-05 are carried by todos.

### Not checked

- Any CI run; any command on a cluster; the mdBook build; what codecov.io holds.
- A successful provider key validation in the wizard; any request to a provider.
- Workspace clippy, `make doc-check`, `make api-surface`, `make security`, a coverage measurement, and tests needing Redis, MinIO or Postgres.

### Summary

The gap closure did what it was for: the documented garrison YAML loads in both formats, the secret commands patch instead of replace, and the onboarding page matches the wizard, including what Merge destroys. No automated gap remains against the declared must-haves. The documentation is not yet free of false statements: whole `config.yml` examples on three pages do not load, and one new sentence on the onboarding page is wrong. Whether those block this phase is the owner's decision.

---

_Verified: 2026-12-30T21:50:00Z_
_Verifier: Claude (gsd-verifier)_
