# Phase 64 Plan 05: SEC-16 spike record (D-07 to D-11)

Written: 2026-12-09T00:52:08Z (UTC)
HEAD at measurement: `ec06bf3453c3c44b99036847a8e05765cf36c231`
Locked croner at measurement: `2.2.0` (`grep -A1 '^name = "croner"$' Cargo.lock`)

This file records the D-09 gate check for replacing `chrono-tz` (RUSTSEC-2026-0555) with `croner` 5 + `jiff`
(ADR-0065 as amended by D-08), and the outcome that follows from it.

## D-09 gate check

### Leg 1: newest croner on the crates.io sparse index

Command:

```
curl -sS https://index.crates.io/cr/on/croner
```

then `python3 -I` over the JSON lines, reporting the highest non-yanked `vers`.

Result (reachable, exit 0): 35 versions published, yanked `1.0.1` and `1.0.2` only. Newest non-yanked: **5.0.1**.
Tail of the index: `3.0.0, 3.0.1, 4.0.0, 4.0.1, 4.0.2, 4.0.3, 5.0.0, 5.0.1`.

Locked croner is 2.2.0 (via `tokio-cron-scheduler` and the direct requirement), so the "croner >= 5.0.1" leg of
D-09 can only be met by the spike's own bump. The index leg itself: **met** (5.0.1 >= 5.0.1).

### Leg 2: state of Hexagon/croner-rust issue #70

Commands, in the order tried:

```
gh issue view 70 --repo Hexagon/croner-rust --json number,title,state,stateReason,updatedAt,url
gh api repos/Hexagon/croner-rust/issues/70
```

Result: **not reachable.**

- `gh issue view` exited 1 with `HTTP 403: GitHub GraphQL is not available from Claude Code sessions; use the
  REST API (gh api repos/{owner}/{repo}/...)`.
- The REST fallback `gh api repos/Hexagon/croner-rust/issues/70` exited 1 with `gh: GitHub access to this
  repository is not enabled for this session ... (HTTP 403)`. This session has no `add_repo` tool, so access to
  `Hexagon/croner-rust` could not be requested, and the session's access block was not worked around.

Issue #70's title and state were therefore not measured on 2026-12-09. For context only, not as a measurement:
64-RESEARCH.md recorded #70 ("Opt-in 2.x DST behaviour for interval jobs (for migrating from 2.2)") as open on
2026-12-08 with its fix targeted at the unreleased 5.0.2.

### Leg 3: other open issues touching timezone, DST or next-occurrence logic

Commands:

```
gh issue list --repo Hexagon/croner-rust --state open --limit 200 --json number,title,labels,updatedAt
gh api --paginate "repos/Hexagon/croner-rust/issues?state=open&per_page=100"
```

Result: **not reachable**, same two errors as Leg 2 (GraphQL 403; REST 403 "GitHub access to this repository is
not enabled for this session"). The open-issue scan for time zone, timezone, tz, DST, daylight, next occurrence
and fixed time could not be run; the list of matching issues is therefore "not measured", not "none".

## Verdict

The newest croner is 5.0.1 (leg 1 met), but the issue tracker cannot be reached, so "no open issue touches
timezone or next-occurrence logic" cannot be shown to hold. Per D-09 and T-64-19, an unreachable source counts as
FAIL.

D-09 verdict: FAIL (issue tracker Hexagon/croner-rust unreachable from this session: gh GraphQL and REST both HTTP 403, so issue #70 and the open timezone/DST issue scan could not be measured)

Consequence: Task 2 takes Branch F (D-11 fallback). No manifest, lockfile or `cron.rs` change; the spike is not
run; Tasks 3 and 4 (the D-08 owner checkpoint) are skipped.

## Owner review of the tracer

The owner reviewed the Task 1 tracer and replied `proceed` on the recorded D-09 verdict FAIL, so Branch F ran.

D-08 checkpoint not triggered: D-09 verdict FAIL, fallback taken

## Fallback record (Branch F, D-11)

Written: 2026-12-09 (UTC). No manifest, lockfile or `cron.rs` change.

- Register row `RUSTSEC-2026-0555` rewritten in `SECURITY-EXCEPTIONS.md`: consumer re-measured with
  `cargo tree --locked --workspace --all-features -e normal,build,dev -i chrono-tz` (only parent `paladin-storage`,
  only consumer `crates/paladin-storage/src/cron.rs`).
- Stale-tzdata note: chrono-tz 0.10.4 bundles IANA tzdata release 2025b of 2025-03-22, read from the first `Release`
  line of `tz/NEWS` in the 0.10.4 registry source.
- `review_date = "2027-06-30"` (ADR-0065 decision 1's about-six-months review; same date as the RUSTSEC-2026-0543 row).
  This is a planner choice for the owner to confirm.
- Revisit condition: croner >= 5.0.2 with `FixedTimeRule::All` and issue #70 closed; advisory upgraded to a
  vulnerability class; or a used zone changes its DST rules after tzdata 2025b.
- `deny.toml` comment updated; dated register note added (13 rows, 13 `deny.toml` entries, 4 `.cargo/audit.toml`
  entries, all measured by `./scripts/check-advisory-register.sh`).
- Gates on the committed tree: `./scripts/check-advisory-register.sh` exit 0, `bash tests/scripts/check-advisory-register_test.sh`
  exit 0 (27 assertions), `make security` exit 0.

Outcome: FALLBACK (D-09 gate not shown to hold: Hexagon/croner-rust tracker unreachable from the executing session, HTTP 403; ADR-0065 decision 3 allows no second attempt in v0.12.0) at commit 5f924b8
