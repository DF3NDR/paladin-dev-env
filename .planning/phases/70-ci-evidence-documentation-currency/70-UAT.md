---
status: complete
phase: 70-ci-evidence-documentation-currency
source: [70-VERIFICATION.md]  # tests 9-12 from the re-verification of 2026-12-30
started: 2026-12-27T22:10:00Z
updated: 2026-12-31T00:30:00Z
---

## Current Test

[testing complete]

## Tests

### 1. Row 28 of CODEQL-DISMISSALS.md is on main before 2027-01-01 (urgent)
expected: `git show origin/main:CODEQL-DISMISSALS.md` shows no review_date in 2026. On 2026-12-27 origin/main (d7b3bcbb) still had 2026-12-31 and no pull request was open.
result: pass
note: Pull request #72 merged 2026-12-29T01:23:18Z; origin/main (cab84ffa) has no review_date in 2026 (5 rows 2027-03-31, 40 rows 2027-06-30).

### 2. Accept or reject CIREL-12 as met by the recorded bare-host walk
expected: Accept (keep Complete), or reopen and repeat runbook steps 1-6 on the current head with cargo-llvm-cov 0.8.7. The walk gave no coverage figure, ran on c3621020 (which does not contain the runbook) and used cargo-llvm-cov 0.7.1 (CI pins 0.8.7).
result: pass
note: Maintainer accepted CIREL-12 as met by the recorded bare-host walk; it stays Complete.

### 3. Decide the 70-11 truth "guide, coverage.sh text and make help name the sequence that worked on that host"
expected: Accept that the test-stack service steps are that sequence although `make coverage` still failed there, or require a completed bare-host run. The cause of the two SQLite failures is not established.
result: pass
note: Closed by the maintainer on 2026-12-31 as an accepted deferral. The truth is accepted for this phase on the test-stack service steps; `make coverage` has still not completed on the bare host and the cause of the two SQLite failures is not established. That work is carried by the todo under Deferred Follow-Ups, to settle before Phase 71. Earlier record: skipped, "defer: settle the SQLite failures on the bare host before Phase 71".

### 4. Confirm the Codecov report on codecov.io
expected: For commit 189830c1f79e66889cb1f3963c666b0861ad0d40 (or 461fb4b2, a later upload), a report exists and was built from one file, lcov.info. Needs the maintainer's login.
result: pass
note: Maintainer saw 93.47% on codecov.io for 189830c1 (equal to the CI figure) and one entry under "Coverage reports history" (.github/workflows/ci.yml - coverage, flag combined). The file list inside that upload was not opened on codecov.io; the one-file claim rests on the CI job log (Found 1 coverage files to report, lcov.info).

### 5. FA-70-10-b: two uploads of one commit do not turn each other red
expected: With a push run and a pull-request run of one commit, or a cancel and re-run, each Coverage job's result depends only on its own upload.
result: pass
note: Observed on pull request #72. For bc4af6ae the push run 52381954227 and the pull-request run 52381963669 had overlapping Coverage jobs (21:06-21:18Z and 21:10-21:21Z), both success, both with Upload coverage to Codecov success (21:18:17Z and 21:20:56Z). Same for acd9c35d (runs 52177689641 and 52362402297). Not observed: same-second uploads, or a cancel during the upload step followed by a re-run.

### 6. A fork pull request skips the Codecov upload
expected: The upload step is skipped and the 82% floor still gates; or the `if:` condition is accepted as read (it is evaluated by tests/scripts/coverage_test.sh, not exercised by GitHub).
result: pass
note: Maintainer accepted the `if:` condition as read. tests/scripts/coverage_test.sh (12 assertions, run 2026-12-29) evaluates it for a fork and a Dependabot pull request; no fork pull request has exercised it on GitHub.

### 7. Review the 31 judgment-tier prohibitions
expected: Each prohibition listed under "Prohibitions" in 70-VERIFICATION.md is confirmed held, or raised. The verifier's verdicts are not authoritative.
result: pass
note: Maintainer asked for an audit of the plan 05 prohibition (marked Not checked). Of 105 Needs cells, 98 held, 3 were wrong (the *_capabilities tests fail whatever key is set) and 4 were loose (pass on any error); 41 tests were run, 64 were read only. The seven rows were corrected in docs/src/contributing/testing-guide.md by maintainer direction, and a todo dated 2026-12-30 carries the stale tests. Plan 11 (walk record matches what was run) was not separately confirmed by the maintainer. The other prohibitions were accepted on the verifier's verdicts.

### 8. Decide the review findings judged outside this phase's criteria
expected: CR-01 (onboarding Merge deletes API keys), WR-03 (garrison YAML does not load), WR-05 (REDIS_PASSWORD in k8s), WR-06 (troubleshooting kubectl commands) and WR-08 (onboarding page describes resume and non-interactive modes that do not exist) each have a pending todo or a fix before Phase 71, or are accepted. Only CR-01 has a pending todo today. If the goal sentence covers product behaviour and YAML schema, not only Cargo features and environment variables, then WR-03, WR-08 and the CR-01 merge claim are gaps.
result: pass
resolved_from: issue  # closed by the maintainer on 2026-12-31: gaps G-70-8-WR03, WR06 and WR08 are resolved by plans 70-15 to 70-18 and their follow-up checks are tests 10 to 12
reported: "WR-03, WR-06, WR-08 are gaps; CR-01 before Phase 71; WR-05 file a todo marked for phase 71"
severity: major
note: CR-01 is carried by todo 2026-12-27-onboarding-merge-drops-other-provider-keys and WR-05 by todo 2026-12-30-k8s-deployment-passes-redis-password-paladin-does-not-read, both marked settle_before phase 71. The maintainer read the goal sentence as covering documented YAML and documented behaviour.

### 9. Rule on the new review findings WR-09 to WR-14 (documented YAML and documented behaviour, as in test 8)
expected: Each is a gap, has a todo marked settle_before phase 71, or is accepted. The verifier recommends fixing the WR-12 sentence now (introduced by 3de45706) and filing todos for the others. If any is ruled a gap, the phase status is gaps_found. None has a todo today.
result: pass
note: Maintainer ruling 2026-12-30: fix WR-12 now, todos before Phase 71 for the other five; none is a gap. WR-12 sentence corrected in docs/src/appendix/cli-onboarding.md. Todos dated 2026-12-30, each marked settle_before phase 71: docs-full-config-yml-examples-stop-the-binary-at-startup (WR-09), garrison-section-of-config-yml-is-loaded-but-never-applied (WR-10), sentinel-page-agent-run-commands-are-rejected-by-the-cli (WR-11), example-agent-files-commented-sse-samples-are-rejected (WR-13), troubleshooting-step-prints-api-key-values (WR-14).

### 10. 70-16 cluster check of the paladin-secrets merge patch
expected: With the k8s/ manifests and a secret made from k8s/secret.yaml.example, run the first pair of commands under "Invalid API Key" with a throwaway value, then `kubectl -n paladin get secret paladin-secrets -o jsonpath='{.data}'`. All eight keys are still there, only OPENAI_API_KEY changed, and the new pod starts. Not run in the session: no kubectl, no cluster.
result: pass
note: Maintainer reported pass on 2026-12-31; the cluster check was run by the maintainer, not in the session.

### 11. CI and docs.yml runs for 43e0a55e (or the first run that contains it)
expected: Step `mdbook build docs/` is green with no broken link or undefined reference; CLI Snapshot Tests and the shell-guard step pass. mdbook is not installed in the session and CI runs were not read.
result: pass
note: Maintainer reported pass on 2026-12-31; the CI and docs.yml runs were read by the maintainer, not in the session.

### 12. Review the 9 judgment-tier prohibitions of plans 70-15 to 70-18
expected: Each prohibition in the table under "Prohibitions" in 70-VERIFICATION.md is confirmed held, or raised. The verifier found no violation; its verdicts are not authoritative. Plan 70-15 passed its tracer gate on the owner approval of 2026-12-24, which predates the gap plans.
result: pass
note: Maintainer reported pass on 2026-12-31; the nine prohibitions were accepted on the maintainer's review, none raised.

## Summary

total: 12
passed: 12
issues: 0
pending: 0
skipped: 0
blocked: 0

## Gaps

- gap_id: G-70-8-WR03
  truth: "The garrison YAML examples in the docs load with the shipped loader"
  status: resolved        # was: failed
  resolved_by: 70-15-PLAN.md, 70-17-PLAN.md
  resolved_at: 2026-12-30
  reason: "User reported: WR-03, WR-06, WR-08 are gaps; CR-01 before Phase 71; WR-05 file a todo marked for phase 71"
  severity: major
  test: 8
  root_cause: "docs/src/appendix/cli-configuration.md puts path (and max_entries, ttl_seconds) directly under garrison; the schema is garrison.config.path (GarrisonConfig in paladin_config.rs), so the loader fails with 'garrison.config.path is required for type: sqlite'. examples/cli_configs/paladin_full_config.yaml:108 uses garrison_type where the struct requires type."
  artifacts:
    - path: "docs/src/appendix/cli-configuration.md"
      issue: "garrison blocks at 71-76, 378-381 and the page's other garrison blocks use a shape the loader rejects"
    - path: "examples/cli_configs/paladin_full_config.yaml"
      issue: "line 108 uses garrison_type"
  missing:
    - "Rewrite every garrison block to type plus config.path, drop fields the struct does not have"
    - "A check that the documented garrison YAML loads"
  debug_session: ""  # root cause taken from 70-REVIEW.md WR-03 and the 70-VERIFICATION.md behaviour check; no debug agent run
  resolution_requires: [70-15-SUMMARY.md, 70-17-SUMMARY.md]  # both plans list this gap; it is resolved only when both have a SUMMARY. If 70-17 is dropped, narrow the truth to the paladin-cli agent YAML and file a todo for the config.yml pages.

- gap_id: G-70-8-WR06
  truth: "The troubleshooting page's kubectl commands for paladin-secrets leave the deployment working"
  status: resolved        # was: failed
  resolved_by: 70-16-PLAN.md
  resolved_at: 2026-12-30
  reason: "User reported: WR-03, WR-06, WR-08 are gaps; CR-01 before Phase 71; WR-05 file a todo marked for phase 71"
  severity: major
  test: 8
  root_cause: "docs/src/operations/troubleshooting.md uses the key openai-api-key where k8s/deployment.yaml requires OPENAI_API_KEY (one command pipes into kubectl apply and can replace the secret), creates paladin-secrets with the four store keys and no OPENAI_API_KEY, and passes no -n paladin."
  artifacts:
    - path: "docs/src/operations/troubleshooting.md"
      issue: "lines 92-94, 397-398 and 506-510"
  missing:
    - "Replace the three commands with kubectl -n paladin patch secret ... --type merge on only the keys that change, then a restart"
  debug_session: ""  # root cause taken from 70-REVIEW.md WR-06; no debug agent run

- gap_id: G-70-8-WR08
  truth: "The onboarding page describes only behaviour the wizard has"
  status: resolved        # was: failed
  resolved_by: 70-18-PLAN.md
  resolved_at: 2026-12-30
  reason: "User reported: WR-03, WR-06, WR-08 are gaps; CR-01 before Phase 71; WR-05 file a todo marked for phase 71"
  severity: major
  test: 8
  root_cause: "docs/src/appendix/cli-onboarding.md documents a resumable state file (.paladin/onboarding.state) that no code reads or writes, a non-interactive mode although ApiKeyInputStep always prompts, examples/.env.template which does not exist, Merge listed first although the code offers Overwrite first, and a merge that preserves settings and comments (it does not, CR-01)."
  artifacts:
    - path: "docs/src/appendix/cli-onboarding.md"
      issue: "lines 137-148, 231-252, 295-301 and 327-341"
  missing:
    - "Delete the resume and non-interactive sections, use cp .env.example .env, correct the prompt order"
    - "State what Merge does today; the code fix for CR-01 is out of this gap and is carried by a todo before Phase 71"
  debug_session: ""  # root cause taken from 70-REVIEW.md WR-08; no debug agent run

## Deferred Follow-Ups

- test: 3
  idea: "defer: settle the SQLite failures on the bare host before Phase 71"
  deferred_at: 2026-12-29
  todo: .planning/todos/pending/2026-12-26-bare-host-coverage-run-has-never-completed.md
