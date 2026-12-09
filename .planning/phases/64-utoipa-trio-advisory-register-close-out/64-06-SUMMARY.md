---
phase: 64-utoipa-trio-advisory-register-close-out
plan: 06
subsystem: docs
tags: [migration, changelog, utoipa, utoipa-axum, zip, sec-19, d-17, semver, manual-rows]

requires:
  - phase: 64-utoipa-trio-advisory-register-close-out
    provides: the settled lock (plans 64-02, 64-04, 64-05) and the 64-SPEC-DIFF, 64-SPIKE and 64-OSV-ALERTS outcomes this plan writes up
provides:
  - Three paladin-web `N` rows in MIGRATION.md 12.2 (routers, OpenApi functions, ToSchema derive impls), no allowlist entry
  - 12.3 bullets for the utoipa trio and zip, the unsound bumps and gate, chrono-tz, and OSV alert 23; 12.8 item 14
  - CHANGELOG and paladin-web CHANGELOG [Unreleased] Changed and Security entries
  - 64-CLOSEOUT.md opened with the D-17 SEC-19 completeness table and the recorded multi-line sweep
affects: [64-07 D-15 owner checklist and D-18 table (appends to 64-CLOSEOUT.md), the v0.12.0 release notes]

tech-stack:
  added: []
  patterns:
    - "A dependency major in a public trait impl (derive output) is a SEC-19 case the signature grep cannot see; sweep derive attributes as well as signatures"

key-files:
  created:
    - .planning/phases/64-utoipa-trio-advisory-register-close-out/64-CLOSEOUT.md
  modified:
    - MIGRATION.md
    - CHANGELOG.md
    - crates/paladin-web/CHANGELOG.md

key-decisions:
  - "The D-17 sweep found a case the research grep missed (47 paladin-web `#[derive(ToSchema)]` impls and the generated `utoipa::Path` items); recorded FAIL and closed in the same task with a third 12.2 N row, as the plan's empty-case rule requires"
  - "12.6 left unchanged: 64-02 recorded 0 of 9 wire-visible hunks, so no consumer note is written for the reorder-only spec change (D-03, D-04)"
  - "crates/paladin-storage/CHANGELOG.md not touched: 64-05 took the D-11 fallback, not the spike"

patterns-established:
  - "Throwaway sweep script kept in the session scratchpad, proven on a planted fixture before it is trusted, recorded in the close-out by command and sha256"

requirements-completed: [SEC-19]

coverage:
  - id: D1
    description: "MIGRATION.md 12.2 carries manual N rows for the utoipa majors in paladin-web public signatures and trait impls; the allowlist gate stays green with the allowlist unchanged"
    requirement: "SEC-19"
    verification:
      - kind: integration
        ref: "make check-migration-allowlist (exit 0 after each commit); git diff 950b069^ HEAD -- .cargo/semver-checks-allowlist.toml is empty"
        status: pass
    human_judgment: false
  - id: D2
    description: "D-17 completeness table and multi-line sweep recorded on the settled lock, with the one further case closed"
    requirement: "SEC-19"
    verification:
      - kind: other
        ref: "64-CLOSEOUT.md section '## D-17 SEC-19 completeness'; each cited MIGRATION.md line (32, 47, 48, 49, 50, 51) read back as a 12.2 row"
        status: pass
    human_judgment: false

duration: about 1h across two sessions (tracer, owner review, then Tasks 2 and 3)
completed: 2026-12-09
status: complete
---

# Phase 64 Plan 06: SEC-19 MIGRATION rows, 12.3 bullets, CHANGELOG and the D-17 table Summary

**MIGRATION.md 12.2 now has three manual paladin-web `N` rows for the utoipa 6 majors (two from the plan, a third found by the D-17 sweep for the `ToSchema` derive impls), 12.3 and the CHANGELOGs record the phase's dependency and advisory outcomes on the settled lock, and 64-CLOSEOUT.md holds the checked table and recorded sweep.**

## Commits

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | Write the two SEC-19 12.2 rows and keep the allowlist gate green | `950b069` |
| 2 | 12.3 bullets, 12.8 item, CHANGELOG entries | `457cb80` |
| 3 | D-17 completeness table and sweep (and the third 12.2 row) | `a33eafb` |

The owner reviewed the Task 1 tracer and replied "approved" before Tasks 2 and 3 ran.

## Lock deltas (by package name and version)

Computed with `python3 -I` and `tomllib` over `git show <rev>:Cargo.lock`.

**D-05 commit (`44193313`) against its parent** (the utoipa trio and zip): added `nix` 0.31.4 and `typed-path` 0.13.0; removed `arbitrary` 1.4.2, `derive_arbitrary` 1.4.2, `rust-embed` 8.11.0, `rust-embed-impl` 8.11.0 and `rust-embed-utils` 8.11.0; moved `utoipa` 5.5.0 to 6.0.0, `utoipa-gen` 5.5.0 to 6.0.1, `utoipa-axum` 0.2.0 to 0.3.0, `utoipa-swagger-ui` 9.0.2 to 10.0.2, `utoipa-swagger-ui-vendored` 0.1.2 to 0.2.0 and `zip` 3.0.0 to 9.4.1. This matches 64-02-SUMMARY.md.

**BUMP_SHA (`bae2cdb`) against its parent** (unsound bumps): `event-listener` 5.4.1 to 5.4.2, `rustix` 1.1.4 to 1.1.6, `serial_test` and `serial_test_derive` 3.4.0 to 3.5.0; removed `scc` 2.4.0, `sdd` 3.0.10 and `concurrent-queue` 2.5.0. This matches 64-04-SUMMARY.md.

**`65d8252`** (OSV alert 23): `serde_with` and `serde_with_macros` 3.20.0 to 3.21.0.

## What was written

- **MIGRATION.md 12.2** (lines 49 to 51): the two plan rows (`agent_openapi_router`, `run_openapi_router`, `thread_openapi_router` returning utoipa-axum 0.3's `OpenApiRouter`; `build_openapi`, `openapi_spec`, `docs_router` carrying utoipa 6's `OpenApi`) plus the third row for the `ToSchema` derive impls. All `N`, req `SEC-13, SEC-19`, no allowlist entry. The `from_pool` rows (SEC-11) and the `server_capabilities` row (SEC-07) are untouched (`git show 950b069 -- MIGRATION.md | grep -c '^-|'` is 0).
- **MIGRATION.md 12.3**: four bullets after the redirect bullet: the utoipa trio and zip (six advisory ids, lock delta, 13 register rows remain, openapi.json reorder-only), the three unsound bumps and the D-13 gate, chrono-tz carried (0.10.4, tzdata 2025b, review 2027-06-30, croner stays 2.2.0), and OSV alert 23.
- **MIGRATION.md 12.8**: item 14 (the `OpenApiRouter`, `OpenApi` and now `ToSchema` consumers). 12.6 still reads `No HTTP API change is recorded yet since v0.11.1.`
- **CHANGELOG.md [Unreleased]**: one Changed entry for the trio and four Security entries (six zip ids; the three unsound ids and gate; alerts 23 to 25; chrono-tz). **crates/paladin-web/CHANGELOG.md [Unreleased]**: a Changed entry and a Security entry for zip.

## D-17 result

`64-CLOSEOUT.md`, section `## D-17 SEC-19 completeness`, settled lock SHA `457cb805757ad1c817970c07a05477005c6fc264`.

- Moved majors against `251303bcd` among direct dependencies: sqlx, rmcp, utoipa, utoipa-axum, utoipa-swagger-ui, libsqlite3-sys (floor only); hmac, sha2 and base64 gained extra majors transitively with their workspace requirements unchanged; fastembed and ort are new, not moved.
- Known cases PASS: `SqliteStore::from_pool` (line 47), `MySqlContentRepository::from_pool` (48), `OpenApiRouter` (49), `utoipa::openapi::OpenApi` (50), the rmcp type on `MCPClient::server_capabilities` (32).
- The multi-line sweep (646 files, 57 hits) found **one further case**, recorded FAIL and closed in the same task: 47 public `paladin-web` types derive `utoipa::ToSchema`, and `#[utoipa::path]` generates `#[doc(hidden)] pub struct __path_<handler>` implementing `utoipa::Path` (42 handlers). A consumer on utoipa 5 that lists one under `components(schemas(...))` or passes a handler to utoipa-axum 0.2's `routes!` no longer compiles; cargo-semver-checks and the API-surface snapshot do not report it. The row is MIGRATION.md line 51. The closing line is `SEC-19 sweep: one further case found ... and closed ...; no other case.`
- One further hit was a false positive (`HashAlgorithm::Sha256` is a variant of Paladin's own enum, not the `sha2` type).

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing critical functionality] Third 12.2 row for `ToSchema` derive impls and generated path items**
- **Found during:** Task 3 (the D-17 sweep)
- **Issue:** the plan's two rows cover function signatures only. The multi-line sweep, extended to derive attributes and `impl ... for` headers, found 47 `#[derive(ToSchema)]` impls on public paladin-web types, a public trait implementation whose trait moved from utoipa 5 to 6. The research grep read signatures only and could not see it.
- **Fix:** the plan's own SEC-19 empty-case rule applies (a case with no row is a FAIL row, closed in the same task by adding its 12.2 N row). Added the row at MIGRATION.md line 51, extended 12.8 item 14, the 12.3 utoipa bullet's pointer ("three rows") and the two CHANGELOG entries with one clause each.
- **Files modified:** `MIGRATION.md`, `CHANGELOG.md`, `crates/paladin-web/CHANGELOG.md`, `64-CLOSEOUT.md`
- **Commit:** `a33eafb`

**2. [Note] Task 1 acceptance command `git diff HEAD~1 -- .cargo/semver-checks-allowlist.toml`**
- Verified as `git diff 950b069^ HEAD -- .cargo/semver-checks-allowlist.toml` (empty) at close, because Tasks 2 and 3 added commits after Task 1.

### Not done, by the plan's own rule

- `crates/paladin-storage/CHANGELOG.md` was not changed: 64-SPIKE.md records the D-11 fallback (`Outcome: FALLBACK`), not SPIKE TAKEN.

## Items for the owner

1. **The third 12.2 row** (line 51) was not in the plan. It rests on a judgement that a derive-generated public trait impl is a "dependency major in a public signature" in the sense of D-17. If you read D-17 as covering function signatures only, delete line 51, the 12.8 clause and the CHANGELOG clauses; nothing else depends on them (the allowlist gate ignores `N` rows).
2. **Wording of the chrono-tz bullet** says the replacement "could not be shown to hold (64-SPIKE.md)" because the croner-rust tracker was unreachable (D-09 FAIL); 64-05 flagged the same point for you.
3. **The sqlx 12.3 bullet's "19 register rows remain"** is a Phase 63 figure now stale (the register has 13 rows); I left that earlier-phase text alone and stated "13 register rows remain" in the new utoipa bullet.

## Verification

- `make check-migration-allowlist` exit 0 after each of the three commits; allowlist unchanged.
- Task 2 acceptance greps: 12.3 `zip` count 1 and `utoipa|event-listener|chrono-tz` count 4; 12.8 `OpenApiRouter` count 1; `No HTTP API change is recorded yet since` count 1; CHANGELOG [Unreleased] advisory/zip/chrono-tz count 4 and paladin-web CHANGELOG `utoipa` count 2.
- Task 3 acceptance: `## D-17 SEC-19 completeness` present once; `ls scripts/ | grep -ci 'public-signature\|sec-19\|migration-sweep'` returns 0; cited lines 32, 47 to 51 read back as 12.2 rows.
- No code, lockfile or script changed in this plan, so no cargo gate was needed; the docs-only diff is `MIGRATION.md`, two CHANGELOGs and the phase directory.

## Known Stubs

None.

## Threat Flags

None. Documentation only; T-64-20 and T-64-21 are mitigated (the three rows cover every paladin-web item the sweep found; the allowlist is unchanged).

## Self-Check: PASSED

- `64-CLOSEOUT.md`, `64-06-SUMMARY.md`, `MIGRATION.md`, `CHANGELOG.md` and `crates/paladin-web/CHANGELOG.md` exist.
- Commits `950b069`, `457cb80` and `a33eafb` are on `claude/inspiring-rubin-pf3kvg` (`git log` lists each).
