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

| Alert | Advisory id | Crate | Locked at mapping | Affected / patched | Mapping source | Status | Disposition |
|-------|-------------|-------|-------------------|--------------------|----------------|--------|-------------|
| 23 | GHSA-7gcf-g7xr-8hxj | `serde_with` | `3.20.0` | affected `>= 2.3.0, < 3.21.0`; fixed `3.21.0`; aliases none | owner, A (osv-scanner 2.7.1 run, plus GitHub code-scanning API reading of alert #23), 2026-12-08 | MAPPED | fixed by `65d8252` (lockfile bump, `serde_with` 3.20.0 to 3.21.0, outside the affected range) |
| 24 | RUSTSEC-2026-0205 | `scc` | `2.4.0` | affected `< 3.8.4`; patched `>= 3.8.4` | Alert number to id and crate: owner, A (osv-scanner 2.7.1) and GitHub code-scanning API reading of alert #24, 2026-12-08. Patched range: local RustSec advisory file (above) and the owner's run agree. | MAPPED (owner-corrected: the research's assumed 24/25 order was swapped) | fixed by BUMP_SHA `bae2cdb` (`scc` 2.4.0 removed from `Cargo.lock`) |
| 25 | RUSTSEC-2026-0221 | `event-listener` | `5.4.1` | affected `>= 5.1.0, < 5.4.2`; patched `>= 5.4.2` | Alert number to id and crate: owner, A (osv-scanner 2.7.1) and GitHub code-scanning API reading of alert #25, 2026-12-08. Patched range: local RustSec advisory file (above) and the owner's run agree. | MAPPED (owner-corrected: the research's assumed 24/25 order was swapped) | fixed by BUMP_SHA `bae2cdb` (`event-listener` 5.4.1 to 5.4.2, the patched floor) |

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
- **Dispositions (fix or govern):** recorded by plan 64-04 in the section below; nothing remains open.

## Dispositions (plan 64-04, 2026-12-09)

**Updated (UTC):** 2026-12-09. Lock state read from `Cargo.lock` at HEAD after commit `65d8252`. No alert was
suppressed: all three are fixed by lockfile bumps, none is governed, and no ignore entry was added to
`.cargo/audit.toml` or `deny.toml`.

| Alert | Advisory id | Crate | Locked before | Locked now | Affected range | Disposition | Commit |
|-------|-------------|-------|---------------|-----------|----------------|-------------|--------|
| 23 | GHSA-7gcf-g7xr-8hxj | `serde_with` (and `serde_with_macros`) | 3.20.0 | 3.21.0 | `>= 2.3.0, < 3.21.0` | fixed | `65d8252` |
| 24 | RUSTSEC-2026-0205 | `scc` | 2.4.0 | not in `Cargo.lock` | `< 3.8.4` | fixed | `bae2cdb` (BUMP_SHA) |
| 25 | RUSTSEC-2026-0221 | `event-listener` | 5.4.1 | 5.4.2 | `>= 5.1.0, < 5.4.2` | fixed | `bae2cdb` (BUMP_SHA) |

### Alert 23 (GHSA-7gcf-g7xr-8hxj, `serde_with`): branch (b), lockfile bump

- **Parent path:** `cargo tree --locked --workspace --all-features -e normal,build,dev -i serde_with` shows
  `serde_with 3.20.0` reached only through `bollard-stubs 1.47.1-rc.27.3.1` and `testcontainers 0.24.0` (a
  dev-dependency of `paladin-ai`, reached from `paladin-doc-examples`). No manifest in the repository names
  `serde_with` as a direct dependency.
- **In-range release exists:** `cargo update --dry-run -p serde_with@3.20.0` proposed 3.25.0, so the existing
  requirement chain admits releases above the fixed 3.21.0 and branch (b) applies; branch (c) (govern) was not needed.
- **Version chosen:** `cargo update -p serde_with@3.20.0 --precise 3.21.0`, the first fixed release. The plain
  update to 3.25.0 also adds `darling` 0.24, `jiff-tzdb` and `jiff-tzdb-platform` (four new packages) to a
  dev-only transitive path; `--precise 3.21.0` moves only `serde_with` and `serde_with_macros` (plus a cosmetic
  `ahash` to `getrandom 0.3.4` edge that was already in the lock). Newest release at the time: 3.25.0.
- **Evidence (tree at `65d8252`):** `grep -A1 '^name = "serde_with"$' Cargo.lock` prints `version = "3.21.0"`,
  which is outside `>= 2.3.0, < 3.21.0` (a version exactly at the fixed floor counts as fixed).
  `cargo check --locked --workspace --all-targets`, `cargo test --workspace` (8013 passed, 0 failed),
  `cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `make api-surface`
  (unchanged), `make security` and `./scripts/check-advisory-register.sh` (13 rows, all clauses satisfied) all
  exit 0.
- **Scanner visibility:** `cargo audit` and `cargo deny` cannot see this GHSA (no RUSTSEC alias, not in the
  advisory-db), so `make security` is neutral to it. The fix is evidenced by the locked version leaving the
  affected range, not by a scanner going quiet. `osv-scanner` is not installed in this sandbox; re-scan result
  is for CI or the owner's run to confirm.

### Alerts 24 and 25 (RUSTSEC-2026-0205 `scc`, RUSTSEC-2026-0221 `event-listener`): fixed by BUMP_SHA `bae2cdb`

- `scc` 2.4.0 (with `sdd` 3.0.10 and `concurrent-queue` 2.5.0) left `Cargo.lock`: `grep -c '^name = "scc"$' Cargo.lock`
  returns 0. It was pulled in by `serial_test` 3.4.0, which moved to 3.5.0.
- `event-listener` 5.4.1 became 5.4.2, equal to the advisory's patched floor `>= 5.4.2`.
- `cargo audit -n` on the bump tree reports neither RUSTSEC-2026-0221 nor RUSTSEC-2026-0205 (nor
  RUSTSEC-2026-0486 for `rustix`, the third unsound warning cleared by the same commit).

### No governed alerts

No alert is governed, so no SECURITY-EXCEPTIONS.md row exists for any of them and no cargo-audit or cargo-deny
ignore acceptance measurement applies.

- **Dismissal comment for D-15, alert 23:** not a dismissal; fixed by `65d8252` (`serde_with` 3.21.0, outside the
  affected range `>= 2.3.0, < 3.21.0`). No SECURITY-EXCEPTIONS.md row, because the alert is fixed rather than governed.
- **Dismissal comment for D-15, alert 24:** not a dismissal; fixed by `bae2cdb` (`scc` removed from `Cargo.lock`). No
  SECURITY-EXCEPTIONS.md row.
- **Dismissal comment for D-15, alert 25:** not a dismissal; fixed by `bae2cdb` (`event-listener` 5.4.2, the patched
  floor). No SECURITY-EXCEPTIONS.md row.

### Suppression checks

- `test ! -e osv-scanner.toml` succeeds and `git ls-files | grep -c 'osv-scanner.toml'` returns 0.
- `grep -cE 'RUSTSEC-2026-0(221|486|205)' deny.toml .cargo/audit.toml` returns 0 for both files.
