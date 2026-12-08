# Phase 64 OSV-Scanner alerts 23-25: alert-to-crate mapping (SEC-17, D-14 to D-16)

**Phase:** 64-utoipa-trio-advisory-register-close-out
**Plan:** 64-03
**Written (UTC):** 2026-12-08T22:22:52Z (agent's offline attempt); **updated (UTC):** 2026-12-08T23:38:37Z (owner's mapping recorded)
**HEAD at first write:** `b837fedbe3b8a9397f8689034c5cbe6dde342d41`; **HEAD at update:** `53fab86462510a97dff362d6b7514913d7cf9c89` (branch `claude/inspiring-rubin-pf3kvg`)

This file records what could be mapped, with the source of every cell. Nothing is assumed: a cell with no source
says so. The fix-or-govern disposition for each alert is left to plan 64-04.

## Tool availability

| Tool | Available? | Evidence |
|------|-----------|----------|
| `osv-scanner` (local binary, this sandbox) | No, `not installed` | `command -v osv-scanner` printed nothing and exited 1. Per T-64-09 no binary was downloaded or installed. |
| RustSec advisory-db clone | Yes (offline use only) | `/root/.cargo/advisory-db` exists, clone HEAD `35cac1c5054654c38bccc4e77818412dd03f1f3d` (2026-12-08T12:47:55+01:00). Not fetched or updated. |
| Network to `api.osv.dev` (this sandbox) | No | Refused by the sandbox's agent proxy (stated in the plan's research and the run's sandbox notes); not retried, no workaround attempted. |
| `osv-scanner` (owner's devcontainer) | Yes, run by the owner via an agent there | See "Owner's osv-scanner run" below. |

Because `osv-scanner` is not installed in this sandbox, no osv-scanner version, command, exit code or result row
was produced by this session. The CI job (`.github/workflows/ci.yml`, job `osv-scanner`,
`google/osv-scanner-action@v1.9.1`, args `--lockfile=Cargo.lock --format=sarif`) is the scan that raised alerts
23-25; its output is not readable from this sandbox. The owner's run below is the source of the mapping.

## Owner's osv-scanner run (source A, 2026-12-08)

Recorded from the owner's reply. The facts below are attributed to the owner's run, not reproduced by this session.

Reply, verbatim:

```
alert 23: serde_with 3.20.0; fixed: 3.21.0; aliases: none; source: A, 2026-12-08
alerts 24/25: NOT as believed — the two are swapped. Alert 24 = RUSTSEC-2026-0205 (scc 2.4.0); alert 25 = RUSTSEC-2026-0221 (event-listener 5.4.1)
```

Supporting evidence the owner supplied:

- **Tool:** osv-scanner 2.7.1 (osv-scalibr 0.5.3, commit 02f96a4), run 2026-12-08 UTC, on a fresh clone.
- **Command:** `osv-scanner scan source --lockfile Cargo.lock --format json`, at HEAD `53fab86` (708 packages, exit 1,
  meaning findings) and at `18bc815` (711 packages, exit 1). All three ids are present in both scans with identical
  rows.
- **Result rows:**
  - `GHSA-7gcf-g7xr-8hxj`: `serde_with` (crates.io) 3.20.0; affected `>= 2.3.0, < 3.21.0`; fixed 3.21.0; aliases none;
    title "serde_with: KeyValueMap serialization panics on empty sequence or map entries"; CVSS 4.0
    `AV:L/AC:L/AT:N/PR:N/UI:N/VC:N/VI:N/VA:L` (availability impact only).
  - `RUSTSEC-2026-0221`: `event-listener` 5.4.1; affected `>= 5.1.0, < 5.4.2`; fixed 5.4.2.
  - `RUSTSEC-2026-0205`: `scc` 2.4.0; affected `< 3.8.4`; fixed 3.8.4.
- **GitHub code-scanning alerts, read via the API by the owner:** #23 open, rule `GHSA-7gcf-g7xr-8hxj`,
  `serde_with@3.20.0`; #24 open, rule `RUSTSEC-2026-0205`, `scc@2.4.0`; #25 open, rule `RUSTSEC-2026-0221`,
  `event-listener@5.4.1`. Tool `osv-scanner`, location `Cargo.lock` line 1, most recent instance `refs/heads/main`
  at `fe77f0c`.

## Offline RustSec cross-check

| Advisory id | Advisory file | `package` | `informational` | `[versions]` |
|-------------|---------------|-----------|-----------------|--------------|
| RUSTSEC-2026-0221 | `crates/event-listener/RUSTSEC-2026-0221.md` | `event-listener` | `unsound` | `patched = [">= 5.4.2"]`, `unaffected = ["< 5.1.0"]` |
| RUSTSEC-2026-0205 | `crates/scc/RUSTSEC-2026-0205.md` | `scc` | `unsound` | `patched = [">= 3.8.4"]` (no `unaffected` key) |

Search for `GHSA-7gcf-g7xr-8hxj` as an id or alias across the whole clone:
`grep -rl 'GHSA-7gcf-g7xr-8hxj' /root/.cargo/advisory-db` returned no file (exit 1). The id is not in RustSec under
any alias, consistent with the owner's "aliases: none".

**cargo-audit and cargo-deny cannot see alert 23.** `GHSA-7gcf-g7xr-8hxj` has no RUSTSEC alias, so it is not in
the RustSec advisory-db that `cargo-audit` and `cargo-deny` read. An ignore row in `.cargo/audit.toml` or
`deny.toml` cannot govern it. Plan 64-04 therefore cannot govern alert 23 with a cargo-deny or cargo-audit
exception; a lock bump to `serde_with >= 3.21.0` clears it, and any other governance has to be decided there on a
mechanism that OSV-Scanner itself honours.

Current lock state (`grep -A1 '^name = "<crate>"$' Cargo.lock`, one entry each, re-read at HEAD `53fab86`):

| Crate | Locked version | Relation to patched range |
|-------|----------------|---------------------------|
| `serde_with` | `3.20.0` (identical at `53fab86` and, per the owner's grep, at `18bc815`) | below fixed `3.21.0`, inside the affected `>= 2.3.0, < 3.21.0` |
| `event-listener` | `5.4.1` | below `>= 5.4.2`, and not below the `< 5.1.0` unaffected bound, so inside the advisory's affected range |
| `scc` | `2.4.0` | below `>= 3.8.4` (a major-version bump away); the advisory file states no affected lower bound |

## Mapping table

| Alert | Advisory id | Crate | Locked now | Affected / patched | Mapping source | Status |
|-------|-------------|-------|-----------|--------------------|----------------|--------|
| 23 | GHSA-7gcf-g7xr-8hxj | `serde_with` | `3.20.0` | affected `>= 2.3.0, < 3.21.0`; fixed `3.21.0`; aliases none | owner, A (osv-scanner 2.7.1 run, plus GitHub code-scanning API reading of alert #23), 2026-12-08 | MAPPED |
| 24 | RUSTSEC-2026-0205 | `scc` | `2.4.0` | affected `< 3.8.4`; patched `>= 3.8.4` | Alert number to id and crate: owner, A (osv-scanner 2.7.1) and GitHub code-scanning API reading of alert #24, 2026-12-08. Patched range: local RustSec advisory file (above) and the owner's run agree. | MAPPED (owner-corrected: the research's assumed 24/25 order was swapped) |
| 25 | RUSTSEC-2026-0221 | `event-listener` | `5.4.1` | affected `>= 5.1.0, < 5.4.2`; patched `>= 5.4.2` | Alert number to id and crate: owner, A (osv-scanner 2.7.1) and GitHub code-scanning API reading of alert #25, 2026-12-08. Patched range: local RustSec advisory file (above) and the owner's run agree. | MAPPED (owner-corrected: the research's assumed 24/25 order was swapped) |

Alert 23 mapping: MAPPED (serde_with, source: owner A 2026-12-08)

## Open items

- **A1 (research assumption, resolved):** the research assumed alerts 24 and 25 were RUSTSEC-2026-0221 and
  RUSTSEC-2026-0205 respectively, taken from the folded todo. Confirmed by the owner 2026-12-08 with a correction:
  the numbers are swapped. Alert 24 is RUSTSEC-2026-0205 (`scc`) and alert 25 is RUSTSEC-2026-0221
  (`event-listener`), read by the owner from the GitHub code-scanning API. The folded todo
  `2026-11-05-osv-scanner-alerts-23-25-no-governing-exception.md` lists the ids as RUSTSEC-2026-0221, RUSTSEC-2026-0205,
  GHSA, which is the order the research read as alerts 24, 25, 23 (it names no alert number per id); anything in plans
  64-04 and 64-07 that quotes alert numbers must use the corrected order above. Nothing remains open for the D-15
  checklist on A1.
- **Alert 23 (resolved):** mapped to `serde_with` by the owner's dated osv-scanner run. It is neither fixed nor
  governed yet; that is plan 64-04. Note the cargo-audit/cargo-deny blindness recorded above.
- **Dispositions (fix or govern):** left for plan 64-04; no disposition column is filled here.
