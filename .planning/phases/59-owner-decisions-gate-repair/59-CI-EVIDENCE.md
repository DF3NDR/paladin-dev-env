# Phase 59 Owner Decisions and Gate Repair — CI Evidence Record (GATE-07 bridge)

**Phase:** 59-owner-decisions-gate-repair
**Plan:** 59-11 (maintainer checkpoint between PR 1 and PR 2, D-18 step 2)
**Branch:** `claude/inspiring-rubin-pf3kvg`
**Written:** 2026-12-02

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
these was installed or run locally; their results are recorded under `## PR 1` once CI reports.

Note: `make api-surface` compiled and installed `cargo-public-api v0.52.0` into `~/.cargo/bin` (its own script
behaviour, outside the repository); the working tree stayed clean.

---

## Pre-swap read-back

**Read at:** 2026-12-02 (UTC), HEAD `160896d1d0113b55e8145a5383efe06cbf16528d`. All calls are GETs.

Live ruleset, `gh api repos/DF3NDR/paladin-dev-env/rulesets/20868126`:

| Property | Value |
|----------|-------|
| id / name | 20868126 / `Protect main branch` |
| enforcement | `active` |
| `required_status_checks` context count | **46** |
| `Semver Checks (vs v0.11.0)` present | **yes** (old context still required) |
| `Semver Checks` present | **no** (new context not yet required) |
| `strict_required_status_checks_policy` | **true** |

`gh api repos/DF3NDR/paladin-dev-env/rulesets --jq length` = **3** rulesets.

Committed record `.github/rulesets/protect-main-branch.json`: 46 contexts (matches the live count; it still names
the old context until PR 2).

Open pull requests at read time (`gh api 'repos/DF3NDR/paladin-dev-env/pulls?state=open'`):

| PR | Head branch |
|----|-------------|
| #68 | `feature/local-embeddings` |

After the swap, the author of #68 must update the branch from `main` so a `Semver Checks` run exists for it
(strict policy already requires an up-to-date branch); otherwise the new required context is never reported on
that PR.

---

## PR 1

Pending. To be filled after the maintainer pushes the phase branch and opens PR 1: PR number, head sha, every
required context result on the head (specifically `Semver Checks (vs v0.11.0)`, `Semver Checks`, `Security Audit`,
`License & Dependency Policy`, `Workflow Lint`, `API Surface Tracking`), merge sha, and the `Semver Checks`
check-run conclusion on the merge commit.

---

## Maintainer confirmation

Pending. To be filled with the date, merge sha, who swapped the required context, and the authorisation to create
the PR 2 branch from `origin/main`.

---

## Post-swap read-back

Pending. To be filled by plan 59-11 Task 3 (after the maintainer's swap): `Semver Checks` present, `Semver Checks
(vs v0.11.0)` absent, 46 contexts, strict policy on, three rulesets, merge-commit `Semver Checks` conclusion
`success`, open-PR list with the update-from-main note.
