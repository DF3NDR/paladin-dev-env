# Phase 64: utoipa Trio & Advisory Register Close-Out - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-08
**Phase:** 64-utoipa Trio & Advisory Register Close-Out
**Areas discussed:** Spec-diff verdict rules, chrono-tz spike proof bar, Unsound warnings and OSV alerts, Close-out proof

---

## Spec-diff verdict rules

### A hunk that is not the predicted reordering

| Option | Description | Selected |
|--------|-------------|----------|
| Classify and stop on wire changes | Three classes; any wire-visible hunk stops the plan for the owner before the baseline is committed | ✓ |
| Classify and document, never stop | A wire-visible hunk is accepted with a MIGRATION.md §12.6 row and a CHANGELOG entry | |
| Zero wire change or pin it back | Annotate Rust types until the spec matches the old shape | |

**User's choice:** Classify and stop on wire changes

### Where the review lives

| Option | Description | Selected |
|--------|-------------|----------|
| Phase evidence file | `64-SPEC-DIFF.md`: raw diff, one row per hunk, before and after hashes | ✓ |
| Evidence file plus a public summary | Also a MIGRATION.md §12.6 note for consumers | |
| Commit message only | Classification in the commit body | |

**User's choice:** Phase evidence file

### Mechanical proof of equivalence

| Option | Description | Selected |
|--------|-------------|----------|
| Order-insensitive compare | One-off comparison ignoring array order inside oneOf / anyOf, recorded in the evidence file | ✓ |
| Compare plus generated-client check | Also diff the generated Python client before and after | |
| Manual reading is enough | Baseline test and v0.9 golden are the only mechanical checks | |

**User's choice:** Order-insensitive compare

### Reading of "in one change"

| Option | Description | Selected |
|--------|-------------|----------|
| One commit for all of it | Manifest, lockfile, regenerated baseline and six zip row deletions together | ✓ |
| One plan, several commits | Easier review, red intermediate commits | |
| You decide | Planner chooses the commit shape | |

**User's choice:** One commit for all of it

---

## chrono-tz spike proof bar

### Proving DST behaviour is "the same as today"

| Option | Description | Selected |
|--------|-------------|----------|
| Pin DST tests first | Add and commit DST tests on the current code before any dependency moves; they stay either way | ✓ |
| Pin DST tests inside the spike | Written during the one-session spike; lost if the branch is dropped | |
| Existing 11 tests are the bar | DST clause covered by review only | |

**User's choice:** Pin DST tests first
**Notes:** The scout found `cron.rs` has 11 tests and none covers a DST gap or overlap.

### A DST difference that is arguably more correct

| Option | Description | Selected |
|--------|-------------|----------|
| Fall back, no exceptions | Any difference fails the spike, as ADR-0065 says | |
| Stop and ask me | The spike pauses; the owner chooses between accepting the new behaviour and falling back | ✓ |

**User's choice:** Stop and ask me
**Notes:** This amends ADR-0065 decision 4. CONTEXT.md D-08 requires a dated amendment note on the ADR.

### Age of croner 5

| Option | Description | Selected |
|--------|-------------|----------|
| Accept if 5.0.1 or later | At least the first patch release and no open upstream issue on timezone or next-occurrence logic | ✓ |
| Accept whatever passes | Version age is not a criterion | |
| Too new, skip the spike outcome | Carry the exception regardless | |

**User's choice:** Accept if 5.0.1 or later

### Two croner majors in the lockfile

| Option | Description | Selected |
|--------|-------------|----------|
| Acceptable, note it | Fine as long as chrono-tz leaves Cargo.lock and the bans check passes | ✓ |
| Only if chrono-tz truly leaves | Pre-check with cargo tree and fall back immediately if anything re-introduces it | |
| Not acceptable | Two majors is a reason to fall back | |

**User's choice:** Acceptable, note it

---

## Unsound warnings and OSV alerts

### A warning a lockfile bump cannot clear

| Option | Description | Selected |
|--------|-------------|----------|
| Full register row | Normal row mirrored in audit.toml and deny.toml | ✓ |
| Separate warnings section | Lighter section with no tool mirror; guard needs a new clause | |
| Stop and ask me | Owner sees the dependency path first | |

**User's choice:** Full register row

### Should unsound warnings fail `make security` after this phase

| Option | Description | Selected |
|--------|-------------|----------|
| No, out of scope | Clear or govern the three; a new gate is deferred | |
| Yes, deny unsound now | Add the gate in this phase, proven red first | ✓ |

**User's choice:** Yes, deny unsound now
**Notes:** Presented as a new guard beyond SEC-17; the owner chose it in scope.

### Width of the new gate (follow-up)

| Option | Description | Selected |
|--------|-------------|----------|
| Unsound only | Yanked and notice-class stay warnings | ✓ |
| Unsound and yanked | A yank upstream can turn main red overnight | |
| All cargo-audit warnings | Every informational class fails without a row | |

**User's choice:** Unsound only

### Identifying and closing alerts 23-25

| Option | Description | Selected |
|--------|-------------|----------|
| Offline scan, you dismiss | Local osv-scanner maps ids to crates; owner confirms or dismisses on GitHub | ✓ |
| You paste alert details first | Owner copies alert details into the phase folder before planning | |
| Repo-side only | GitHub alert state out of scope | |

**User's choice:** Offline scan, you dismiss
**Notes:** The session token returned HTTP 403 on the code-scanning alerts API.

### What counts as a governing exception for an OSV alert

| Option | Description | Selected |
|--------|-------------|----------|
| Register row is the record | The dismissal comment points to the row | ✓ |
| Register row plus osv-scanner ignore | A fourth mirrored file | |

**User's choice:** Register row is the record

---

## Close-out proof

### SEC-19 completeness

| Option | Description | Selected |
|--------|-------------|----------|
| One-off checked table | Four known cases plus a fresh public-API search | ✓ |
| Standing guard script | New offline gate | |
| Table now, guard deferred | Table plus a deferred idea | |

**User's choice:** One-off checked table

### Reading "none of the seven interim exceptions remaining"

| Option | Description | Selected |
|--------|-------------|----------|
| Rewritten row counts as retired | Each of the seven shown as deleted or converted to long-term, with its commit | ✓ |
| Rows must carry an explicit marker | Add a "long-term, not interim" field or note | |

**User's choice:** Rewritten row counts as retired

### The paste row if paste leaves the lockfile

| Option | Description | Selected |
|--------|-------------|----------|
| Delete now, Phase 68 restores | Delete with the lock move; note in Phase 68 scope | ✓ |
| Stop and ask me | Owner reviews the churn first | |

**User's choice:** Delete now, Phase 68 restores

---

## Todo cross-reference

Forty candidates matched. The two declaring `resolves_phase: 64` were folded without a prompt
(`2026-11-18-security-advisory-upgrade.md`, `2026-11-05-osv-scanner-alerts-23-25-no-governing-exception.md`).
The other 38 were keyword matches from unrelated areas and were not folded.

## Claude's Discretion

- Plan count, wave layout and ordering within the stated constraints
- The tool for the order-insensitive spec comparison
- The exact DST instants and zones pinned, beyond the minimum
- The wiring of the unsound-warning gate
- Whether the `serial_test` lockfile bump rides with the other bumps

## Deferred Ideas

- A standing guard for dependency majors in public signatures
- Failing on yanked or notice-class warnings
- An `osv-scanner.toml` ignore file
- A consumer-facing note for reorder-only spec changes and a generated-client diff
- Making the `osv-scanner` CI job blocking
