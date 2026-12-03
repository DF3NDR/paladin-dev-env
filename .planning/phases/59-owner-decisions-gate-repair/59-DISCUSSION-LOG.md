# Phase 59: Owner Decisions & Gate Repair - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-02
**Phase:** 59-Owner Decisions & Gate Repair
**Areas discussed:** rmcp pin policy, Exception-row re-dating, Semver check naming, chrono-tz spike terms

---

## rmcp pin policy

### How should the workspace pin rmcp once it moves to 3.x?

| Option | Description | Selected |
|--------|-------------|----------|
| Caret "3.12" | Floor 3.12.0, lockfile holds the exact version; a future advisory fix is a lockfile bump. Compile-trialled by the stack researcher. | ✓ |
| Caret with 3.9.0 floor | `>=3.9.0, <4`; widest range for consumers, but 3.9-3.11 are not what CI builds. | |
| Exact "=3.12.x" | Keeps the exact-pin habit; every rmcp patch needs a manifest edit and a release. | |

**User's choice:** Caret "3.12"

### ADR scope: rmcp only, or a workspace-wide rule?

| Option | Description | Selected |
|--------|-------------|----------|
| rmcp only | Other exact pins (fastembed, ort) are settled in Phase 68 and named as out of scope. | ✓ |
| Workspace-wide rule | Caret by default, exact only with a written reason and review trigger. | |

**User's choice:** rmcp only

### What stops a later change re-opening the rmcp advisories?

| Option | Description | Selected |
|--------|-------------|----------|
| ADR rule + existing guards | ADR forbids `auth` and a custom client; GATE-06 and Phase 60's tests enforce. No new script. | ✓ |
| Add a mechanical feature check | A guard failing if `auth` is enabled anywhere; a new gate beyond GATE-01..09. | |
| You decide | Leave enforcement wording to the planner. | |

**User's choice:** ADR rule + existing guards

---

## Exception-row re-dating

### How to treat the interim rows whose free-text review_date lapses today?

| Option | Description | Selected |
|--------|-------------|----------|
| Re-date to owning phase | Today's planning counts as the review; each row gets an ISO date and a reason naming its deleting phase. Check lands green in Phase 59. | ✓ |
| Hold the date check for rmcp | Land the date check with Phase 60's deletion so the live-exposure row is never re-dated. | |
| Exempt interim rows | Check skips free-text rows; leaves it blind to them. | |

**User's choice:** Re-date to owning phase
**Notes:** The question named seven rows. A recount during the discussion found eleven free-text rows (four older `zip` rows say "next milestone"); the same treatment applies to all eleven.

### What date do re-dated rows get?

| Option | Description | Selected |
|--------|-------------|----------|
| Per-row, by owner phase | Retired-by-phase rows dated shortly after that phase; others on a longer horizon. | ✓ |
| One date: 2027-03-31 | Single quarter-end date; recreates the one-day cliff. | |
| One date: v0.12.0 tag + buffer | Review tied to release time. | |

**User's choice:** Per-row, by owner phase

### What should review_date hold?

| Option | Description | Selected |
|--------|-------------|----------|
| Plain ISO date only | Anything unparseable fails; conditions move to `revisit_condition`. | ✓ |
| ISO date + free-text suffix | Check parses the leading date and ignores the rest. | |

**User's choice:** Plain ISO date only

### How much re-checking for the ten long-lived rows?

| Option | Description | Selected |
|--------|-------------|----------|
| Re-measure each row | Confirm path with cargo tree, check for a patched version, update why_not_fixable; retire if now a lockfile bump. | ✓ |
| Re-date with a reason only | One-line reason, no re-measurement. | |

**User's choice:** Re-measure each row

### How far out are long-lived rows dated?

| Option | Description | Selected |
|--------|-------------|----------|
| About 6 months, staggered | Around 2027-06-30, spread by dependency family. | ✓ |
| About 3 months | Around 2027-03-31. | |
| You decide | Planner picks per row. | |

**User's choice:** About 6 months, staggered

---

## Semver check naming

### What should the required check be called after the re-pin?

| Option | Description | Selected |
|--------|-------------|----------|
| Version-free: "Semver Checks" | One last ruleset edit; no later re-pin needs one. | ✓ |
| Versioned: "Semver Checks (vs v0.11.1)" | Matches the requirement wording; every re-pin repeats the ruleset edit. | |

**User's choice:** Version-free: "Semver Checks"

### How is the rename sequenced with the ruleset edit?

| Option | Description | Selected |
|--------|-------------|----------|
| Bridge with both names | PR 1 adds the new job, maintainer swaps the context, PR 2 deletes the old job. | ✓ |
| Single PR, edit at merge | One PR; a window where open PRs are blocked. | |
| You decide | Planner picks, with an explicit maintainer checkpoint. | |

**User's choice:** Bridge with both names

### Which baseline does the old-named job use during the bridge?

| Option | Description | Selected |
|--------|-------------|----------|
| Same script, 0.11.1 | One source of truth; the old name is briefly inaccurate. | ✓ |
| Keep 0.11.0 until removed | Truthful name, needs a temporary override path. | |

**User's choice:** Same script, 0.11.1

---

## chrono-tz spike terms

### How big is the spike timebox?

| Option | Description | Selected |
|--------|-------------|----------|
| One plan, one session | Hard stop; fallback exception written if not green. No second attempt in v0.12.0. | ✓ |
| Two attempts | A second plan if the first failure looks fixable. | |
| You decide | Planner sizes it in Phase 64. | |

**User's choice:** One plan, one session

### What must the spike show to be taken?

| Option | Description | Selected |
|--------|-------------|----------|
| Behaviour-identical | chrono-tz out of the lock, clippy clean, existing tests unchanged, same typed errors, no public signature change. | ✓ |
| Compiles and tests pass | Small signature or error-text changes allowed with a MIGRATION row. | |
| Advisory retired, breaks allowed | Take it even at the cost of a registered deliberate break. | |

**User's choice:** Behaviour-identical

### What review trigger goes on the chrono exception?

| Option | Description | Selected |
|--------|-------------|----------|
| Event triggers + dated review | Fork/successor, vulnerability-class advisory, or a direct dependency dropping chrono; plus a review date about six months out. | ✓ |
| Dated review only | A date and nothing else. | |
| Commit to a migration milestone | ADR names v0.13.0 to evaluate moving off chrono. | |

**User's choice:** Event triggers + dated review

### How are the three decisions recorded?

| Option | Description | Selected |
|--------|-------------|----------|
| Three ADRs | ADR-0064 MSRV, ADR-0065 chrono / chrono-tz, ADR-0066 rmcp pin. | ✓ |
| One combined ADR | Single record with three sections. | |

**User's choice:** Three ADRs

---

## Claude's Discretion

- GATE-08 key shapes, fixture exemptions and what the first-log-line credential probe inspects
- Whether the allowlist script targets section 12.2 by hard-coded heading or derives it from the workspace version
- GATE-09's list of covered files and patterns
- Whether GATE-06 warns ahead of a lapse
- Exact per-row dates and reason wording
- Plan and wave breakdown

## Deferred Ideas

- Mechanical check that rmcp's `auth` feature is off (would belong with Phase 60)
- Workspace-wide pin policy ADR
- A milestone commitment to move the workspace off `chrono`
