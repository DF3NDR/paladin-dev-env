# Phase 64 OSV-Scanner alerts 23-25: alert-to-crate mapping (SEC-17, D-14 to D-16)

**Phase:** 64-utoipa-trio-advisory-register-close-out
**Plan:** 64-03
**Written (UTC):** 2026-12-08T22:22:52Z
**HEAD:** `b837fedbe3b8a9397f8689034c5cbe6dde342d41` (branch `claude/inspiring-rubin-pf3kvg`)

This file records what could be mapped offline, with the source of every cell. Nothing is assumed: a cell with no
source says so. The fix-or-govern disposition for each alert is left to plan 64-04.

## Tool availability

| Tool | Available? | Evidence |
|------|-----------|----------|
| `osv-scanner` (local binary) | No, `not installed` | `command -v osv-scanner` printed nothing and exited 1. Per T-64-09 no binary was downloaded or installed. |
| RustSec advisory-db clone | Yes (offline use only) | `/root/.cargo/advisory-db` exists, clone HEAD `35cac1c5054654c38bccc4e77818412dd03f1f3d` (2026-12-08T12:47:55+01:00). Not fetched or updated. |
| Network to `api.osv.dev` | No | Refused by the sandbox's agent proxy (stated in the plan's research and the run's sandbox notes); not retried, no workaround attempted. |

Because `osv-scanner` is not installed, no osv-scanner version, command, exit code or result row exists for this
run. The CI job (`.github/workflows/ci.yml`, job `osv-scanner`, `google/osv-scanner-action@v1.9.1`, args
`--lockfile=Cargo.lock --format=sarif`) is the scan that raised alerts 23-25; its output is not readable from
this sandbox.

## Offline RustSec cross-check

| Advisory id | Advisory file | `package` | `informational` | `[versions]` |
|-------------|---------------|-----------|-----------------|--------------|
| RUSTSEC-2026-0221 | `crates/event-listener/RUSTSEC-2026-0221.md` | `event-listener` | `unsound` | `patched = [">= 5.4.2"]`, `unaffected = ["< 5.1.0"]` |
| RUSTSEC-2026-0205 | `crates/scc/RUSTSEC-2026-0205.md` | `scc` | `unsound` | `patched = [">= 3.8.4"]` (no `unaffected` key) |

Search for `GHSA-7gcf-g7xr-8hxj` as an id or alias across the whole clone:
`grep -rl 'GHSA-7gcf-g7xr-8hxj' /root/.cargo/advisory-db` returned no file (exit 1). The id is not in RustSec under
any alias, so no crate can be derived for it offline.

Current lock state (`grep -A1 '^name = "<crate>"$' Cargo.lock`, one entry each):

| Crate | Locked version | Relation to patched range |
|-------|----------------|---------------------------|
| `event-listener` | `5.4.1` | below `>= 5.4.2`, and not below the `< 5.1.0` unaffected bound, so inside the advisory's affected range |
| `scc` | `2.4.0` | below `>= 3.8.4` (a major-version bump away); the advisory file states no affected lower bound |

## Mapping table

| Alert | Advisory id | Crate | Locked now | Affected / patched | Mapping source | Status |
|-------|-------------|-------|-----------|--------------------|----------------|--------|
| 23 | GHSA-7gcf-g7xr-8hxj | unknown | unknown | unknown | None. `osv-scanner` not installed, `api.osv.dev` refused, id absent from the local RustSec clone (grep above). | UNMAPPED, awaiting owner (plan 64-03 Task 2) |
| 24 | RUSTSEC-2026-0221 | `event-listener` | `5.4.1` | patched `>= 5.4.2`; unaffected `< 5.1.0` | Crate and ranges: local RustSec advisory file (above). Alert number 24 to this id: the folded todo `2026-11-05-osv-scanner-alerts-23-25-no-governing-exception.md`, not read from GitHub (open item A1). | Crate mapped; alert number unconfirmed |
| 25 | RUSTSEC-2026-0205 | `scc` | `2.4.0` | patched `>= 3.8.4` | Crate and ranges: local RustSec advisory file (above). Alert number 25 to this id: the same todo, not read from GitHub (open item A1). | Crate mapped; alert number unconfirmed |

Alert 23 mapping: UNMAPPED (osv-scanner not installed and not to be installed, api.osv.dev refused by the proxy, GHSA-7gcf-g7xr-8hxj absent from the local RustSec advisory-db as id or alias; owner input required)

## Open items

- **A1 (research assumption, open):** alert numbers 24 and 25 correspond to RUSTSEC-2026-0221 and
  RUSTSEC-2026-0205. This comes from the folded todo, not from GitHub. The owner confirms the numbers in the D-15
  checklist (plan 64-07).
- **Alert 23 crate (open, blocking plan 64-04's alert-23 task):** the owner supplies it from an osv-scanner run or
  the GitHub UI reading of code-scanning alert 23 (plan 64-03 Task 2). Until a dated source is recorded, no crate
  is named, and alert 23 is neither fixed nor governed.
- **Dispositions (fix or govern):** left for plan 64-04; no disposition column is filled here.
