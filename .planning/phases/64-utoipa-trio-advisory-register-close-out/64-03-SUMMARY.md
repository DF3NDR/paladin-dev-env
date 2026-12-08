---
phase: 64-utoipa-trio-advisory-register-close-out
plan: 03
subsystem: security
tags: [osv-scanner, rustsec, ghsa, serde_with, scc, event-listener, sec-17, d-14]

requires:
  - phase: 64-utoipa-trio-advisory-register-close-out
    provides: 64-RESEARCH.md Open Question 1 and assumption A1 (alert-to-id mapping unverified)
provides:
  - 64-OSV-ALERTS.md with a sourced crate mapping for all three OSV-Scanner alerts (23, 24, 25)
  - Alert 23 (GHSA-7gcf-g7xr-8hxj) identified as serde_with 3.20.0, fixed in 3.21.0, no aliases
  - Corrected alert numbering for 24 and 25 (the research order was swapped)
  - The cargo-audit and cargo-deny blind spot for alert 23, recorded for plan 64-04
affects: [64-04 fix-or-govern for alerts 23-25, 64-07 D-15 owner checklist]

tech-stack:
  added: []
  patterns:
    - "Mapping rows carry a dated Mapping source cell; an agent-unreachable fact comes from a human-action checkpoint, never from a guess or an installed binary"

key-files:
  created:
    - .planning/phases/64-utoipa-trio-advisory-register-close-out/64-OSV-ALERTS.md
  modified: []

key-decisions:
  - "Alert 23 is recorded as MAPPED to serde_with only because the owner's dated osv-scanner 2.7.1 run supports it; the agent's own offline attempt had recorded UNMAPPED"
  - "Assumption A1 is closed in this file (confirmed with correction), not carried to the 64-07 checklist"
  - "Alert 23 cannot be governed by a cargo-audit or cargo-deny ignore row because the GHSA has no RUSTSEC alias; 64-04 must fix it by a lock bump or choose a mechanism OSV-Scanner honours"

patterns-established:
  - "Evidence the agent cannot reproduce is recorded verbatim and attributed to the owner's run, with tool version, command, package counts and exit code"

requirements-completed: []

duration: two sessions, split by the D-14 checkpoint
completed: 2026-12-08
status: complete
---

# Phase 64 Plan 03: OSV alert 23-25 mapping Summary

**All three OSV-Scanner alerts are now tied to a crate with a dated source: alert 23 is `serde_with` 3.20.0 (fixed in 3.21.0), alert 24 is `scc` 2.4.0, alert 25 is `event-listener` 5.4.1. The agent could not map alert 23 itself, so the mapping came from the owner's osv-scanner run.**

## Checkpoint outcome

The D-14 human-action checkpoint (Task 2) **fired**. Task 1 recorded `Alert 23 mapping: UNMAPPED`: `osv-scanner` is not installed in this sandbox (and was not installed, per T-64-09), `api.osv.dev` is refused by the proxy, and `GHSA-7gcf-g7xr-8hxj` is absent from the local RustSec advisory-db under any alias.

The owner ran osv-scanner 2.7.1 (osv-scalibr 0.5.3) in their devcontainer through an agent there, on 2026-12-08 UTC, against a fresh clone, at HEAD `53fab86` (708 packages) and at `18bc815` (711 packages). Both scans exited 1 (findings) and returned identical rows for all three ids. The owner also read the three code-scanning alerts through the GitHub API (#23, #24 and #25, all open, tool osv-scanner, location `Cargo.lock` line 1, most recent instance `refs/heads/main` at `fe77f0c`). The reply is recorded verbatim in `64-OSV-ALERTS.md`.

**Who mapped what:** the agent mapped the crates and patched ranges for RUSTSEC-2026-0221 and RUSTSEC-2026-0205 from the local advisory files (Task 1). The owner supplied alert 23's crate and the alert-number-to-id mapping for 24 and 25 (Task 2 reply, recorded in Task 3).

## Result

| Alert | Advisory id | Crate | Locked now | Affected / fixed | Source |
|-------|-------------|-------|------------|------------------|--------|
| 23 | GHSA-7gcf-g7xr-8hxj | `serde_with` | 3.20.0 | `>= 2.3.0, < 3.21.0` / 3.21.0; aliases none | owner, A, 2026-12-08 |
| 24 | RUSTSEC-2026-0205 | `scc` | 2.4.0 | `< 3.8.4` / 3.8.4 | owner, A, 2026-12-08; local advisory file agrees |
| 25 | RUSTSEC-2026-0221 | `event-listener` | 5.4.1 | `>= 5.1.0, < 5.4.2` / 5.4.2 | owner, A, 2026-12-08; local advisory file agrees |

Alert 23's advisory title is "serde_with: KeyValueMap serialization panics on empty sequence or map entries"; CVSS 4.0 `AV:L/AC:L/AT:N/PR:N/UI:N/VC:N/VI:N/VA:L`, an availability-only impact. `grep -A1 '^name = "serde_with"$' Cargo.lock` gives 3.20.0 at both `53fab86` and `18bc815`.

The verdict line in `64-OSV-ALERTS.md` reads `Alert 23 mapping: MAPPED (serde_with, source: owner A 2026-12-08)`.

## Findings that change plan 64-04

1. **Alerts 24 and 25 are swapped relative to the research assumption (A1).** The research and the folded todo's id order implied 24 = RUSTSEC-2026-0221 and 25 = RUSTSEC-2026-0205. The owner's reading is 24 = RUSTSEC-2026-0205 (`scc`) and 25 = RUSTSEC-2026-0221 (`event-listener`). A1 is resolved in `64-OSV-ALERTS.md` as "confirmed by owner 2026-12-08 with correction", so it is no longer an open item for the 64-07 D-15 checklist. Any text in plans 64-04 and 64-07 that quotes alert numbers against ids needs the corrected order.
2. **cargo-audit and cargo-deny cannot see alert 23.** The GHSA has no RUSTSEC alias, so it is not in the RustSec database those tools read. A `deny.toml` or `.cargo/audit.toml` ignore row cannot govern it. A lock bump to `serde_with >= 3.21.0` clears it; otherwise 64-04 needs a governance mechanism that OSV-Scanner itself honours.
3. **SEC-17 stays open.** This plan only identifies the crates. Fixing or governing each alert is plan 64-04, so `requirements-completed` is empty here.

## Commits

| Task | Name | Commit |
|------|------|--------|
| 1 | Tracer: offline OSV mapping attempt (D-14) | `18bc815` |
| 2 | Owner identifies the crate behind alert 23 (checkpoint) | no commit; fired, owner replied |
| 3 | Record the owner's alert-23 mapping (D-14) | `674dc7e` |

Task 1 was a `type="tracer"` task; its gate in an interactive run was the checkpoint itself, which is what Task 2 was. Every commit touches only `64-OSV-ALERTS.md`.

## Deviations from Plan

None to the plan's tasks. Two notes on handling, not deviations:

- The owner's reply went beyond the requested format (it corrected alerts 24 and 25 and supplied tool version, package counts and GitHub alert states). Task 3 step 1 already provides for updating the 24 and 25 rows and A1 when the owner confirms or corrects them; the extra evidence was recorded in a dedicated section of `64-OSV-ALERTS.md`, attributed to the owner's run.
- While recording the correction, a first draft said the folded todo "had 24 and 25 swapped". The todo names no alert number per id (it lists the ids in order), so the wording was softened to "the research's assumed 24/25 order" before the commit.

## Threat model

- T-64-09 (osv-scanner binary): mitigated. No binary was downloaded or installed in this sandbox; the owner ran it in their own environment.
- T-64-10 (mapping repudiation): mitigated. All three rows carry a dated Mapping source and the verdict line names its source.
- T-64-11 (alert-number table, A1): mitigated, and the risk materialised: the assumed order was wrong. The owner's check caught it before any fix or exception was written against the wrong alert.

## Known Stubs

None. The plan produced a documentation file only.

## Threat Flags

None.

## Issues Encountered

None beyond the expected checkpoint. The offline attempt could not map alert 23, which is why the checkpoint existed.

## Next Phase Readiness

Plan 64-04 can now plan a disposition for each alert: `scc` 2.4.0 to `>= 3.8.4` (a major bump), `event-listener` 5.4.1 to `>= 5.4.2`, and `serde_with` 3.20.0 to `>= 3.21.0`. Whether each bump is reachable through the dependency tree is for 64-04 to establish.

## Self-Check: PASSED

- `64-OSV-ALERTS.md` exists and `grep -cE '^Alert 23 mapping: MAPPED \(' ` returns 1.
- Commits `18bc815` and `674dc7e` exist on `claude/inspiring-rubin-pf3kvg`; `674dc7e` touches only `64-OSV-ALERTS.md`.
