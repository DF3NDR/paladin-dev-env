# Phase 70: CI Evidence & Documentation Currency - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-24
**Phase:** 70-CI Evidence & Documentation Currency
**Areas discussed:** Todos, Codecov upload fate, Keeping docs true, setup-check output, Evidence and refresh scope

The discussion was started from `/gsd-plan-phase 70`, whose context gate found no CONTEXT.md; the
owner chose "Run discuss-phase first" (and "Research first" for the later planning run).

---

## Todos

| Option | Description | Selected |
|--------|-------------|----------|
| Fold all 12 | The twelve todos tagged `resolves_phase: 70` become locked inputs; 22 keyword-only matches recorded as reviewed | ✓ |
| Fold none | Plan from requirement lines alone | |

**User's choice:** Fold all 12

---

## Codecov upload fate

### What happens to the upload step (CIREL-11)

| Option | Description | Selected |
|--------|-------------|----------|
| Remove the step | Delete the upload and `.codecov.yml`; the 82% floor is the only record | |
| Authenticate and fail | `CODECOV_TOKEN` secret, `fail_ci_if_error: true`, no file sweep | ✓ (after clarification) |
| Decide at execution | A `checkpoint:decision` inside the plan | initially |

**User's choice:** First "Decide at execution". When asked how far a removal would reach, the owner
replied "Why are we considering removing codecov?". After the explanation that CIREL-11 itself
offers removal as an either/or and that it was not being recommended, the owner answered
"lock authenticate now, skip on forks".
**Notes:** The removal-reach question (Everything Codecov / Step only / You decide) became moot.

### Fork pull requests

| Option | Description | Selected |
|--------|-------------|----------|
| Skip upload on forks | Run and fail only where the secret is available | ✓ |
| Fail everywhere | Fork PRs go red until re-run from a repository branch | |
| You decide | Planner's choice | |

### Ordering of secret and workflow change

| Option | Description | Selected |
|--------|-------------|----------|
| Secret first, then change | Human-action checkpoint before the `ci.yml` commit; proven by one green upload | ✓ |
| Change first | CI fails at the upload until the secret exists | |
| You decide | Planner's choice | |

### Codecov statuses

| Option | Description | Selected |
|--------|-------------|----------|
| Keep informational | Only an upload failure turns the job red; ADR-0006 floor stays the one gate | ✓ |
| Make statuses gating | Adds a second coverage gate | |

---

## Keeping docs true

### Cargo snippet features (DOCS-10)

| Option | Description | Selected |
|--------|-------------|----------|
| Add a guard | Extend `check-version-strings.sh` to verify `features = [...]` against `cargo metadata` | ✓ |
| Fix once, no guard | Hand correction only | |
| You decide | | |

### Environment variables in docs (DOCS-11)

| Option | Description | Selected |
|--------|-------------|----------|
| Guard with allowlist | Check script plus allowlist, in the style of `check-doc-models.sh` | ✓ |
| Fix once, no guard | | |
| You decide | | |

### `#[ignore]` inventory (DOCS-09)

| Option | Description | Selected |
|--------|-------------|----------|
| Table plus drift check | Hand-written table with a CI check for missing or stale rows | ✓ |
| Generated section | Regenerated from source; every ignore must carry a reason string | |
| Hand-written only | No automated check | |

### Rename guard and where guards run

| Option | Description | Selected |
|--------|-------------|----------|
| Guard it, all in CI | Bare `paladin <subcommand>` check; all new guards merge-blocking in CI | ✓ |
| No rename guard, others in CI | | |
| Guards local only | | |

---

## setup-check output

### Section order (DOCS-12)

| Option | Description | Selected |
|--------|-------------|----------|
| System, Environment, Provider, Service | The `CheckCategory` enum's declared order | ✓ |
| System, Provider, Service, Environment | The order the todo lists | |
| You decide | | |

### Keyless rows

| Option | Description | Selected |
|--------|-------------|----------|
| One row per skipped check | "not configured" row naming the variable, with or without `--verbose` | ✓ |
| One summary row per section | | |
| Hide empty sections | | |

### `PALADIN_REQUEST_TIMEOUT`

| Option | Description | Selected |
|--------|-------------|----------|
| Delete the docs step | No new configuration surface | ✓ |
| Implement the variable | | |

### Docs sample output

| Option | Description | Selected |
|--------|-------------|----------|
| Snapshot test is the source | CLI snapshot pins keyless output; docs sample copied from it | ✓ |
| Paste from one real run | | |
| You decide | | |

**Notes:** A possible z.ai row in `setup-check` was offered as a further question and not taken up;
recorded as a deferred idea.

---

## Evidence and refresh scope

### OpenAI 429 header evidence (DOCS-15)

| Option | Description | Selected |
|--------|-------------|----------|
| Quote from OpenAI's docs | Verbatim text, URL and fetch date replace the attestation | ✓ |
| Live 429 from the API | Needs the owner's key and a human-run step | |
| Attestation-only | | |

**Notes:** Earlier in the session the owner approved adding `platform.openai.com` and
`developers.openai.com` to the "Paladin V12" environment; the guide was confirmed reachable.

### Bare-host walk (CIREL-12)

| Option | Description | Selected |
|--------|-------------|----------|
| You walk it from a runbook | Runbook plus human-action checkpoint | ✓ |
| Try the cloud session first | | |
| You decide | | |

### Where evidence is recorded

| Option | Description | Selected |
|--------|-------------|----------|
| Phase evidence file plus the guide | `70-CI-EVIDENCE.md`, and user-facing docs corrected where wrong | ✓ |
| Evidence file only | | |
| User-facing docs only | | |

### Codebase map refresh (DOCS-14)

| Option | Description | Selected |
|--------|-------------|----------|
| The two required documents | CONCERNS.md and TESTING.md only | ✓ |
| The whole map | All seven documents | |
| You decide | | |

### CodeQL dismissal anchors (DOCS-14)

| Option | Description | Selected |
|--------|-------------|----------|
| Refresh and guard | Fix anchors and extend `check-codeql-dismissals.sh` | ✓ |
| Refresh only | | |

---

## Claude's Discretion

- The three DOCS-13 rustdoc and wording fixes.
- Wording of the "not configured" rows and the renamed CLI messages.
- How tests pinning the old `setup-check` output are updated.
- Script layout of the new guards and which CI job hosts them.

## Deferred Ideas

- Refreshing the other five codebase maps.
- A z.ai provider row in `setup-check`.
- Implementing `PALADIN_REQUEST_TIMEOUT`.
- Making Codecov statuses gating.
