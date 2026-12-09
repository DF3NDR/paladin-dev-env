---
phase: 64-utoipa-trio-advisory-register-close-out
verified: 2026-12-09T02:00:00Z
status: human_needed
score: 5/5 roadmap success criteria verified (SC4 carries one post-merge human item)
behavior_unverified: 0
overrides_applied: 0
re_verification: false
gaps: []
human_verification:
  - test: "After branch claude/inspiring-rubin-pf3kvg merges to main and an OSV-Scanner CI run completes, open GitHub code-scanning alerts 23, 24 and 25 and confirm each is closed (or dismiss as fixed, citing 65d8252 for 23 and bae2cdb for 24 and 25)"
    expected: "Alerts 23 (GHSA-7gcf-g7xr-8hxj, serde_with), 24 (RUSTSEC-2026-0205, scc) and 25 (RUSTSEC-2026-0221, event-listener) read closed or dismissed-as-fixed; no new OSV alert for these crates"
    why_human: "Owner answered 'pending-merge' for all three on 2026-12-09. Closure happens only after the fixing commits reach main and a later OSV-Scanner run. The agent token gets HTTP 403 on code-scanning alerts and osv-scanner is not installed here, so GitHub alert state cannot be read from this session. The repo-side fix is verified (below)."
  - test: "Owner acknowledges that the chrono-tz disposition (SEC-16) is the D-11 fallback taken because the D-09 gate check could not be measured (croner-rust tracker HTTP 403), not because a croner 5 + jiff spike failed to compile"
    expected: "Owner confirms the governed exception (review_date 2027-06-30) stands, or asks for the croner 5 + jiff spike to be run with tracker access"
    why_human: "Roadmap SC3 words the fallback as 'if the timeboxed spike does not compile cleanly'. The spike was never run; plan 64-05 took the fallback on an unmeasurable gate (D-09 treats unreachable as FAIL). 64-SPIKE.md records the owner replied 'proceed' on that verdict, but that reply is the only evidence and is not independently checkable."
---

# Phase 64: utoipa Trio & Advisory Register Close-Out Verification Report

**Phase Goal:** The last dependency majors land and the advisory register closes: the OpenAPI stack is on `utoipa` 6 with its measured spec diff reviewed, `zip` leaves the exception list, `chrono` and `chrono-tz` have recorded dispositions, and `make security` passes with none of the interim exceptions.
**Verified:** 2026-12-09
**Status:** human_needed (no failed truth, no blocker; two human items)
**Re-verification:** No, initial verification

## Goal Achievement

### Observable Truths (ROADMAP success criteria are the contract)

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | utoipa 6, utoipa-axum 0.3, utoipa-swagger-ui 10 land in one change; openapi.json diff measured, classified hunk by hunk, committed reviewed; frozen v0.9 golden untouched | VERIFIED | `Cargo.lock` locks utoipa 6.0.0, utoipa-axum 0.3.0, utoipa-swagger-ui 10.0.2. All three moved together in commit `4419331`. `git diff 137eb65..HEAD -- crates/paladin-web/openapi.json` shows exactly 9 hunks, 27 insertions and 27 deletions, all moving `{"type":"null"}` to the end of a `oneOf` (semantically equal). `64-SPEC-DIFF.md` records the comparison script result "equal ignoring oneOf/anyOf order: True". `git diff --exit-code 137eb65 -- crates/paladin-web/tests/fixtures/openapi-v0.9.0.json` exits 0. No diff under `crates/paladin-web/src`. I ran `cargo test -p paladin-web --lib openapi` (12 passed, includes the committed-baseline test) and `--test openapi_golden_v0_9` (9 passed). |
| 2 | Locked `zip` is >= 9.0.5 and all six zip exception rows are deleted from the three mirrored files | VERIFIED | `Cargo.lock` has `zip` 9.4.1 (single package). `grep` of SECURITY-EXCEPTIONS.md, deny.toml and .cargo/audit.toml finds `RUSTSEC-2026-0545` and `-0548` only in narrative/retirement notes (SECURITY-EXCEPTIONS.md lines 79, 117, 131), not in any `id =`, ignore entry or deny list. The register guard confirms 13 rows against 13 deny.toml and 4 audit.toml entries. Rows were removed in `4419331` with the lock move. |
| 3a | `chrono` carried under a governed unmaintained exception with owner, review trigger and compensating control, mirrored in deny.toml | VERIFIED | SECURITY-EXCEPTIONS.md `RUSTSEC-2026-0543` row: `owner = "DF3NDR"`, `review_date = "2027-06-30"`, `compensating_control` and `revisit_condition` (three ADR-0065 triggers) present. `deny.toml:138` carries the ignore with the unmaintained class comment. Guard exits 0. |
| 3b | `chrono-tz` replaced in `cron.rs` with unchanged behaviour, or (spike fails) carried under a governed exception with stale-tzdata note | VERIFIED with deviation (see human item 2) | Replacement was not done: `Cargo.lock` still has chrono-tz 0.10.4 and croner 2.2.0. The `RUSTSEC-2026-0555` row exists with owner, `review_date`, compensating control, revisit condition and an explicit stale-tzdata note (tzdata 2025b of 2025-03-22). `deny.toml:139` mirrors it. The disposition is recorded and governed, so the goal's "recorded disposition" holds. The deviation: the fallback premise was an unreachable tracker (`64-SPIKE.md`, D-09 verdict FAIL), not a spike compile failure. D-07 DST pin tests exist in `cron.rs`; `cargo test -p paladin-storage --lib cron::` passes 23 of 23. |
| 4a | Unsound warnings (`event-listener`, `rustix`, `scc`) cleared by lockfile bumps or governed | VERIFIED | `Cargo.lock`: `event-listener` 5.4.2 (fixed >= 5.4.2), `scc` absent (removed), `rustix` 1.1.6. `.cargo/audit.toml` has `[output] deny = ["unsound"]`; `deny.toml` has `unsound = "all"`; `make security` passes on the final tree with these gates active. `64-NEGATIVE-RUNS.md` documents the red-then-green proof; the code review independently flipped the audit.toml class and saw exit 2. |
| 4b | Each of OSV-Scanner alerts 23-25 has a fix or a governing exception | VERIFIED in repo; GitHub closure pending | Fixes on the branch: `serde_with` locked 3.21.0 (`65d8252`, alert 23), `scc` removed (`bae2cdb`, alert 24), `event-listener` 5.4.2 (`bae2cdb`, alert 25). No `osv-scanner.toml` exists (D-16 holds). Owner replied `pending-merge` for all three (64-CLOSEOUT.md D-15 table). The SC asks for a fix or governing exception, which exists; alert closure on GitHub is outside the repo and needs a human check after merge (human item 1). |
| 5a | `make security` and `scripts/check-advisory-register.sh` pass with none of the seven interim 2026-11-20 exceptions remaining | VERIFIED | I ran both on HEAD. `make security` exit 0 ("advisories ok, bans ok, licenses ok, sources ok"). The guard prints "13 register row(s) checked against 13 deny.toml and 4 .cargo/audit.toml ignore entries; all clauses satisfied" (exit 0). `tests/scripts/check-advisory-register_test.sh` passes 27 assertions. Five of the seven (-0457, -0462, -0459, -0545, -0548) are gone from register `id =` rows, deny.toml and audit.toml. The other two (-0543 chrono, -0555 chrono-tz) remain only as long-term governed exceptions per SC3, which the roadmap itself requires; the 64-CLOSEOUT.md D-18 table classifies each. |
| 5b | Every dependency major in a public signature (`from_pool` pools, `OpenApiRouter`, `utoipa::openapi::OpenApi`, rmcp types on `MCPClient`) has a manual MIGRATION.md row | VERIFIED | MIGRATION.md 12.2 rows: `MCPClient::server_capabilities` (line 32), `SqliteStore::from_pool` and `MySqlContentRepository::from_pool`, the three `*_openapi_router` fns, `build_openapi`/`openapi_spec`/`docs_router`, and an additional row for the 47 `utoipa::ToSchema` derive types. The extra row came from a sweep that found a case the research grep missed. `make check-migration-allowlist` passes (cited in CLOSEOUT gate 5; allowlist unchanged). |

**Score:** 5/5 success criteria verified (one with a recorded deviation, one with a post-merge item). 0 behavior-unverified.

### Required Artifacts

| Artifact | Expected | Status | Details |
|----------|----------|--------|---------|
| `crates/paladin-web/Cargo.toml`, `Cargo.lock` | utoipa trio and zip 9 | VERIFIED | locked versions read directly |
| `crates/paladin-web/openapi.json` | regenerated, reviewed diff | VERIFIED | 9 order-only hunks; `64-SPEC-DIFF.md` classification matches the actual diff |
| `SECURITY-EXCEPTIONS.md`, `deny.toml`, `.cargo/audit.toml` | mirrored rows and gates | VERIFIED | guard exit 0 |
| `crates/paladin-storage/src/cron.rs` | DST pin tests | VERIFIED | 23/23 pass |
| `MIGRATION.md` 12.2, `CHANGELOG.md` | SEC-19 rows | VERIFIED | rows present; see WR-01 on label |
| `64-CLOSEOUT.md`, `64-SPIKE.md`, `64-OSV-ALERTS.md`, `64-SPEC-DIFF.md` | evidence records | VERIFIED | present and consistent with the tree |

### Key Link Verification

| From | To | Status | Details |
|------|----|--------|---------|
| register rows | deny.toml / audit.toml ignores | WIRED | guard clause check passes, 13 = 13 |
| unsound class gate | `make security` | WIRED | `[output] deny` and `unsound = "all"` active in the passing run |
| utoipa 6 | committed spec | WIRED | baseline test passes against the regenerated file |

### Requirements Coverage

| Requirement | Source Plan | Status | Evidence |
|-------------|-------------|--------|----------|
| SEC-13 | 64-02 | SATISFIED | SC1 |
| SEC-14 | 64-02 | SATISFIED | SC2 |
| SEC-15 | 64-07 | SATISFIED | SC3a |
| SEC-16 | 64-01, 64-05 | SATISFIED (fallback branch, human item 2) | SC3b |
| SEC-17 | 64-03, 64-04, 64-07 | SATISFIED in repo; alert closure pending merge (human item 1) | SC4 |
| SEC-19 | 64-06 | SATISFIED | SC5b |
| SEC-20 | 64-07 | SATISFIED | SC5a |

All seven phase IDs are claimed by at least one plan's `requirements:` field and match the ROADMAP list. No orphaned requirements. SEC-18 is mapped to Phase 59, not this phase. REQUIREMENTS.md marks all seven `[x]` / Complete.

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Security gates | `make security` | exit 0 | PASS |
| Register guard | `./scripts/check-advisory-register.sh` | exit 0, 13/13/4 | PASS |
| Guard self-test | `bash tests/scripts/check-advisory-register_test.sh` | 27 assertions | PASS |
| OpenAPI baseline | `cargo test -p paladin-web --lib openapi` | 12 passed | PASS |
| v0.9 golden | `cargo test -p paladin-web --test openapi_golden_v0_9` | 9 passed | PASS |
| cron DST pins | `cargo test -p paladin-storage --lib cron::` | 23 passed | PASS |

I did not re-run the full suite; the orchestrator's `make test` count (5684 passed, 0 failed) is taken as given.

### Anti-Patterns Found

| File | Pattern | Severity | Impact |
|------|---------|----------|--------|
| `crates/paladin-web/CHANGELOG.md:10-13` | Breaking change filed under plain "Changed" without a `**BREAKING**` flag (code review WR-01) | Warning | Convention gap only. The break is registered in MIGRATION 12.2/12.3/12.8, which is what the gates read. |
| `crates/paladin-storage/src/cron.rs` (3 `dst_pin_` tests) | Tests pin schedule-correctness defects without a KNOWN DEFECT label; one comment cites an unverified "croner 5.0.1 gives 01:00Z" (WR-02) | Warning | Maintainability risk, not a goal failure. The comments do reference D-08. |
| `.cargo/audit.toml` | Yanked crates stay warning-only (IN-01) | Info | By design (D-13), documented in the file. |
| files modified this phase | `TBD`/`FIXME`/`XXX` markers | none found in `cron.rs` | No debt-marker blocker. |

### Human Verification Required

#### 1. OSV alerts 23, 24 and 25 closed on GitHub

**Test:** After merging to main and a subsequent OSV-Scanner CI run, check the three alerts on the GitHub Security tab; close or dismiss as fixed, citing `65d8252` (alert 23) and `bae2cdb` (alerts 24, 25).
**Expected:** All three show closed; no new alert for `serde_with`, `scc` or `event-listener`.
**Why human:** The owner's `pending-merge` reply makes this expected, not a defect. Closure depends on a merge and a later CI run, and this session cannot read code-scanning state (HTTP 403). I treat it as a human-verification item rather than a gap because the roadmap criterion ("has a fix or a governing exception") is met in the repository.

#### 2. Owner acknowledgement of the SEC-16 fallback basis

**Test:** Confirm the chrono-tz governed exception (`RUSTSEC-2026-0555`, review 2027-06-30) is acceptable even though the croner 5 + jiff spike never ran.
**Expected:** Owner accepts, or schedules the spike with tracker access.
**Why human:** The roadmap wording conditions the fallback on a spike that "does not compile cleanly". The record shows the spike was skipped on an unmeasurable gate (tracker 403). ADR-0065 as amended by D-08 and the owner's `proceed` support the decision, but I could not independently verify that reply.

### Gaps Summary

No gaps. Every roadmap success criterion has direct repository evidence, and the gates I re-ran pass on HEAD (`424c52f`). The status is `human_needed` for two reasons. GitHub alert closure cannot occur until after merge. The chrono-tz fallback rests on an unrun spike, which the owner should acknowledge. Neither blocks the next phase. The two code-review warnings (CHANGELOG BREAKING label, unlabelled DST defect pins) are worth a small follow-up commit but do not affect goal achievement.

---

_Verified: 2026-12-09_
_Verifier: Claude (gsd-verifier)_
