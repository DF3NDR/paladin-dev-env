# Phase 59 Owner Decisions and Gate Repair — CI Evidence Record (GATE-07 bridge)

**Phase:** 59-owner-decisions-gate-repair
**Plan:** 59-11 (maintainer checkpoint between PR 1 and PR 2, D-18 step 2)
**Branch:** `claude/inspiring-rubin-pf3kvg`
**Written:** 2026-12-02 (sections through `## Pre-swap read-back`); completed 2026-12-03 (`## PR 1` onward)

This record follows the `58-CI-EVIDENCE.md` house form (local sweep table, then CI tables). Every figure is the
output of a command run in this plan beside the SHA it ran on. Ruleset access in this plan is read-only
(`gh api` GET); no agent creates, updates or deletes a ruleset.

---

## Local sweep

**Date:** 2026-12-02 (UTC). **HEAD:** `160896d1d0113b55e8145a5383efe06cbf16528d` (phase branch, plans 59-01..59-10
committed; working tree clean before and after the sweep).

| Command | Exit | Result |
|---------|------|--------|
| `make test-shell-guards` | 0 | 88 assertion(s) passed; "PASS (no mutation)" on scripts and workflows |
| `make check-gates` | 0 | all offline release-gate guards green; key-shape scan: 5054 file(s), 0 credential key shape(s) (allowlisted: 9); first-log-line probe: 3 startup file(s) and 30 config source file(s), 0 config-rendering log lines, 0 credential fields in derived-Debug types |
| `make check-findings-log` | 0 | every entry's last Disposition is a final form (36 entries parsed from `.project/v0.11.1/02-dogfood-findings-log.md`) |
| `cargo fmt --check` | 0 | clean |
| `cargo clippy -- -D warnings` | 0 | clean (no Rust changed in this phase) |
| `make api-surface` | 0 | "API surface unchanged" (4331 items, toolchain per `PUBLIC_API_TOOLCHAIN`) |

**Tools absent from the sandbox (CI is the measurement):** `cargo-semver-checks` (both `Semver Checks (vs v0.11.0)`
and `Semver Checks` at baseline 0.11.1), `cargo-audit` (`Security Audit`), `cargo-deny`
(`License & Dependency Policy`), `shellcheck` / `actionlint` (pre-commit / `Workflow Lint`), `gitleaks`. None of
these was installed or run locally; their results are recorded under "PR 1" below.

## PR 1

PR #69 (`https://github.com/DF3NDR/paladin-dev-env/pull/69`), head branch `claude/inspiring-rubin-pf3kvg`, merged
2026-12-03 00:43:42Z by the maintainer (GitHub login `Am0rfu5`) as merge commit
`6d5d5dcce0d509eda89bf62970e2779b934b6bee`.

Two fixes were pushed to PR 1 before it merged, both surfaced by CI rather than the local sweep (the sandbox lacks
those tools):

| Commit | Fix | Why |
|--------|-----|-----|
| `75c7f26` | `url` 2.5.8 -> 2.5.9 in `Cargo.lock` | RUSTSEC-2026-0592 was published after the phase branch was cut and turned `Security Audit` and `License & Dependency Policy` red |
| `8d33376` | missing `# shellcheck source=` directive in `tests/scripts/finalize-release-body_test.sh` case 30c; one trailing-whitespace line in `59-PATTERNS.md` | caught by the pre-commit job (shellcheck, trailing-whitespace) |

Required contexts on PR 1 head `8d3337606d7ce54c313ac16ffd29534a95c60ac8` (`gh api .../commits/8d33376/check-runs`):

| Context | Conclusion |
|---------|------------|
| `Semver Checks (vs v0.11.0)` | success |
| `Semver Checks` (first semver run against 0.11.1) | success |
| `Security Audit` | success |
| `License & Dependency Policy` | success |
| `Workflow Lint` | success |
| `API Surface Tracking` | success |

RESEARCH assumption A4 (the first semver run against 0.11.1 could be red) did not materialise: both semver jobs were
green on the PR 1 head, so the bridge was not stopped.

Merge commit `6d5d5dc` on `main` (read back 2026-12-03, `gh api .../commits/6d5d5dc.../check-runs`): `Semver Checks`
status `completed`, conclusion **`success`**. `git merge-base --is-ancestor 6d5d5dc origin/main` exits 0 and
`origin/main` is `6d5d5dc`. The swap therefore happened onto a context that was green and reported on `main`.

---

## Maintainer confirmation

Date: 2026-12-03. The maintainer replied "Semver Checks passed and swapped 6d5d5dc": PR 1 merged as `6d5d5dc`,
`Semver Checks` confirmed green on the merge commit, and the required context in ruleset 20868126 replaced
(`Semver Checks (vs v0.11.0)` -> `Semver Checks`) by the maintainer. The agent made no ruleset write (no PUT, PATCH,
POST or DELETE against rulesets; GETs only).

**Deviation (PR 2 branch):** plan 59-11 Task 3 specified creating `chore/59-semver-bridge-close` from `origin/main`.
This session may push only to `claude/inspiring-rubin-pf3kvg`, which the orchestrator reset to `origin/main`
(`6d5d5dc`) and checked out. That branch is used as the PR 2 branch instead; no branch was created or switched. The
acceptance check becomes: current branch is `claude/inspiring-rubin-pf3kvg` and
`git merge-base --is-ancestor 6d5d5dc HEAD` exits 0 (both hold, see below).

---

## Post-swap read-back

**Read at:** 2026-12-03 (UTC), all calls GETs. Live ruleset `gh api repos/DF3NDR/paladin-dev-env/rulesets/20868126`:

| Property | Value |
|----------|-------|
| id / name | 20868126 / `Protect main branch` |
| enforcement | `active` |
| `required_status_checks` context count | **46** (unchanged: one context replaced, none added or dropped) |
| `Semver Checks` present | **yes** |
| `Semver Checks (vs v0.11.0)` present | **no** (absent) |
| `strict_required_status_checks_policy` | **true** |

`gh api repos/DF3NDR/paladin-dev-env/rulesets --jq length` = **3** rulesets.

Merge-commit `Semver Checks` conclusion on `6d5d5dc`: **success**.

PR 2 branch check: current branch `claude/inspiring-rubin-pf3kvg`; `git merge-base --is-ancestor 6d5d5dc HEAD` exits 0.

**Open pull requests at swap time** (`gh api 'repos/DF3NDR/paladin-dev-env/pulls?state=open'`):

| PR | Head branch | State |
|----|-------------|-------|
| #68 | `feature/local-embeddings` | 679 commits behind `main`, merge conflicts in `CHANGELOG.md`, `Cargo.lock`, `crates/paladin-llm/CHANGELOG.md`; its owner is updating it |

#68 must update from `main` to get a `Semver Checks` run (strict policy already requires an up-to-date branch);
until it does, the new required context is not reported on it. It is already blocked by the conflicts, so the swap
leaves no PR newly blocked.

**Committed ruleset record:** `.github/rulesets/protect-main-branch.json` still names `Semver Checks (vs v0.11.0)`
and now differs from the live ruleset; plan 59-12 (PR 2) brings the file back in line with the live state.
