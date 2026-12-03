---
phase: 59-owner-decisions-gate-repair
verified: 2026-12-03T00:00:00Z
status: passed
score: 5/5 roadmap success criteria verified (11/11 requirements satisfied)
behavior_unverified: 0
overrides_applied: 0
re_verification: false
gaps: []
warnings:
  - id: WR-01
    severity: warning
    summary: "check-first-log-line.sh probes src/config/setup.rs, which does not exist; src/config/setup/ is a directory, so the startup wiring files are not probed by Rule 1"
  - id: WR-02
    severity: warning
    summary: "Rule 1 matches only the bare identifiers config/settings/cfg/opt/args and the macros info/debug/warn/error/trace/println/eprintln"
  - id: WR-03
    severity: warning
    summary: "Rule 2 is scoped by filename; crates/paladin-llm/src/openai/embedding.rs OpenAIEmbeddingConfig (pub api_key, derived Debug) is a real in-tree instance the gate reports as 0"
  - id: WR-04
    severity: warning
    summary: "MSRV prose phrase classes skip patch-form claims (Rust 1.70.0 or later) and unlisted phrasings"
maintainer_followups:
  - "Merge PR 2 (59-12, branch claude/inspiring-rubin-pf3kvg): deletes the old 'Semver Checks (vs v0.11.0)' job and brings .github/rulesets/protect-main-branch.json (still names the old context on main) back in line with the live ruleset"
  - "PR #68 is unaffected by the swap but must update from main to receive a 'Semver Checks' run"
---

# Phase 59: Owner Decisions & Gate Repair Verification Report

**Phase Goal:** The decisions this milestone's migrations depend on are on record, and the project's own gates can see, and can fail on, the deliberate breaks and dependency changes that follow, so no later phase lands against a check that passes silently.
**Verified:** 2026-12-03
**Status:** passed (with four WARNING-level false-negative gaps in the new GATE-08 / GATE-09 gates, none of which makes a success criterion unmet)
**Re-verification:** No, initial verification

SUMMARY.md claims were not used as evidence. Every gate below was run in this session and, where the criterion says
"shown red on a planted defect", a defect was planted by the verifier (fixtures under the session scratchpad, never in the
tree) and the gate was observed to fail.

## Goal Achievement: ROADMAP Success Criteria

| # | Success criterion | Status | Evidence |
|---|-------------------|--------|----------|
| 1 | ADRs record MSRV 1.94, chrono / chrono-tz disposition, rmcp pin policy, each committed before the dependent phase opens | VERIFIED | `.planning/decisions/0064-msrv-1-94.md`, `0065-chrono-chrono-tz-disposition.md`, `0066-rmcp-pin-policy.md` exist as three separate Accepted ADRs (commits b5b4352, ddb0c8a, a29b4f4, all before Phases 60/63/64). `PROMOTION.md` indexes 0064-0066, next free is 0067. ADR-0064 carries the full literal inventory incl. the three `rust:1.93` Dockerfiles. ADR-0066 records caret `"3.12"` (floor 3.12.0), `auth` off, no cap-bypassing client. ADR-0065 records the three event triggers and the one-plan Phase 64 spike terms. |
| 2 | `MIGRATION.md` section 12 / 12.2 register read by `check-migration-allowlist.sh`, which fails when the heading is missing or renamed, red on a planted defect | VERIFIED | `MIGRATION.md` has `# 12.` with 12.1-12.8 and the empty 12.2 table; section 11 body untouched (diff vs phase start shows only the scope note changed). Script run on the real tree exits 0. Planted: renamed `## 12.2` -> `HEADING_MISSING ... register heading`; renamed `## 12.3` -> `HEADING_MISSING ... terminator heading`. Also named failures HEADING_DUPLICATE, HEADING_ORDER, REGISTER_TABLE_MISSING, fence-aware. |
| 3 | findings-log malformed `### DF-` heading + vacuous final disposition fail; crate-wide-allow mirror detects `warn`/workspace-metadata/non-double-quoted; release-body write failure fails the run; MSRV literal disagreement fails version-string check; each red on its own planted defect | VERIFIED | Findings log: planted `### DF-02: bad` -> `BAD_HEADING` rc=1; `TBD` pointer -> `VACUOUS_POINTER`; `out ()` -> `VACUOUS_OUT`; bare `in v0.11.1` -> `NO_POINTER`; real log (36 entries) passes. Allow mirror: planted manifests with `warn`, single-quoted `'allow'`, `{ level = "allow" }` inline table, quoted `"cargo-semver-checks"` key -> all three listed as unmirrored; planted `workspace.metadata...lints` -> `WORKSPACE_LINT_OVERRIDE`. Release body: `release_body_fit_for_create` now checks the original-fits `cp` (scripts/release-body-fit.sh:276-281); `_frb_fit_composed_body_in` / `compose_release_body` check each write/read (finalize-release-body.sh); harness cases (release-body-fit_test, create-or-reuse-release_test case 15, finalize-release-body_test cases 30a-c) use a nonexistent directory; `make test-shell-guards` runs all 24 harnesses and exits 0 (88 assertions in the final harness). MSRV: planted disagreement in a crate manifest, the ci.yml `msrv` job (`RUSTUP_TOOLCHAIN`), a Dockerfile `FROM rust:1.80` (`MSRV_BELOW_FLOOR`) and the README `Rust >= 1.87` each fail with a named `MSRV_MISMATCH`/`MSRV_BELOW_FLOOR` line; simulating the Phase 63 raise (root `rust-version = "1.94"`, nothing else) yields 23 findings across docs, manifest, CI and Dockerfiles, covering the ADR-0064 inventory. |
| 4 | Advisory guard fails on locked-version-inside-patched-range and on a passed `review_date`; each of the twelve 2026-12-31 rows retired or re-dated with reason; green today, not red on 2027-01-01 | VERIFIED | Real run green (23 rows / 23 deny / 14 audit). `git grep 2026-12-31` in SECURITY-EXCEPTIONS.md, deny.toml, .cargo/audit.toml: zero hits (14 before the phase). Earliest review_date is 2027-01-15 (the two rmcp rows, Phase 60 deletes them). `ADVISORY_REGISTER_TODAY=2027-01-01` -> exit 0 with two "review due" warnings. `ADVISORY_REGISTER_TODAY=2027-02-16` -> CLAUSE5_REVIEW_DATE_PASSED on the rsa/libsqlite3-sys rows. Planted `rsa` locked at `0.10.0` in a copied Cargo.lock -> guard exits 1 (CLAUSE4_PATCHED). Rows re-measured with written reasons naming the deleting phase (rsa -> 63, zip x6 -> 64, rmcp -> 60, chrono-tz -> 64, chrono -> ADR-0065). ADR-0024 carries the Amended 2026-12-02 note. |
| 5 | Semver job compares to published 0.11.1 with the required-context rename sequenced with the maintainer; `check-gates` runs the key-shape scan and first-log-line probe, each failing on a planted defect | VERIFIED | `SEMVER_BASELINE_VERSION="0.11.1"` (scripts/check-semver.sh:87, sole source; test reads it through the lib seam). On `origin/main` both `Semver Checks` and legacy `Semver Checks (vs v0.11.0)` jobs exist; `gh api` (GET, paginated) shows `Semver Checks` completed/success on merge commit 6d5d5dc and on current main tip b5e7eb8. Live ruleset 20868126 (GET): enforcement active, 46 required contexts, `Semver Checks` present, old name absent; the committed `.github/rulesets/protect-main-branch.json` on this branch is identical to the live list (diff empty). `make check-gates` exits 0 and includes `check-key-shapes` and `check-first-log-line` (Makefile:293); CI steps present (ci.yml:198, 206). Planted: scratch git repo with an `sk-ant-api03-...` literal -> `KEY_SHAPE ... anthropic-key (sk-ant...)` rc=1 (value truncated to 6 chars); planted `info!("Loaded configuration: {:?}", config)` in a scratch `src/main.rs` -> `CONFIG_IN_LOG` rc=1; planted `#[derive(Debug)] struct Foo { api_key: String }` under `src/config/` -> `CREDENTIAL_FIELD_DERIVED_DEBUG` rc=1. Zero-tracked-file and stale-allowlist cases are named failures. |

**Score:** 5/5 success criteria verified, 0 behavior-unverified.

## Requirements Coverage

| Requirement | Verdict | Evidence |
|-------------|---------|----------|
| SEC-06 | SATISFIED | ADRs 0064, 0065, 0066 (see SC1). |
| SEC-18 | SATISFIED | All 23 review dates plain ISO and >= 2027-01-15; no 2026-12-31 date remains; ten long-lived rows re-measured with measurement dates, four distinct dates for the long-lived families (2027-06-15, 06-30, 07-15, 07-30); guard green on 2027-01-01. |
| GATE-01 | SATISFIED | MIGRATION.md section 12 + 12.2; script reads 12.2 through one constant `OPEN_REGISTER="12"`; frozen 11.2 `Y` rows are not read (71 `\| Y` matches in the file, set comparison is empty-vs-empty and green). |
| GATE-02 | SATISFIED | Renamed opener / terminator reproduced red (see SC2). |
| GATE-03 | SATISFIED | BAD_HEADING, VACUOUS_POINTER, VACUOUS_OUT, NO_POINTER reproduced red; real log green. |
| GATE-04 | SATISFIED | `warn`, single-quoted, inline-table/level-table, quoted-key and workspace-metadata forms reproduced; tomllib-based, no regex on the value. |
| GATE-05 | SATISFIED | Write failures in `release_body_fit_for_create`, `_frb_fit_composed_body_in`, `compose_release_body` return non-zero with a named ERROR; callers (`create-or-reuse-release.sh:241`) propagate; harness cases red-first per commit e56cb36. |
| GATE-06 | SATISFIED | Clause 4 (every locked version inside patched/unaffected) and clause 5 (ISO, calendar-valid, not earlier than today UTC) reproduced; `patched = []` legal; `ADVISORY_REGISTER_ROOT` / `_TODAY` seams used by the harness. |
| GATE-07 | SATISFIED | Baseline 0.11.1 single source; `Semver Checks` is version-free; maintainer swap done and independently read back (46 contexts, new present, old absent). PR 2 (59-12) pending is a maintainer follow-up, see below; it only deletes the now non-required legacy job and refreshes the committed ruleset JSON, and no PR is blocked in the interim. |
| GATE-08 | SATISFIED | Both gates run in `check-gates` and the `License & Dependency Policy` CI job and fail on a planted defect (SC5). Residual coverage weaknesses are WR-01..03 below. |
| GATE-09 | SATISFIED | Planted disagreement in manifest, CI job, Dockerfile and docs each red (SC3); MSRV classes 5-8 never vacuous (CLASS_UNMATCHED, MSRV_SOURCE_MISSING). Residual weakness is WR-04 below. |

Orphaned requirements: none. REQUIREMENTS.md maps exactly these 11 IDs to Phase 59 and all are claimed by plans.

## Plan must_haves cross-check (59-01 .. 59-12)

All truths in the plans' frontmatter were spot-checked against code: ADR numbering/index (01), 23 dates / ordering / adjacent-date dispersion (02), section-11 freeze note and section-12 shape (03), findings-log adjacency / empty / ordering (04), release-body write checks (05), MSRV classes incl. inheritance and `crates/doc-examples` non-site (06), baseline single source and the two-job bridge (07), `patched`/`unaffected` keys and seams (08), key-shape scan, allowlist STALE_ALLOW / ALLOW_NO_REASON / NO_TRACKED_FILES (09), first-log-line PROBE_TARGET_MISSING and the new `check-doc-models` CI step (10), maintainer checkpoint and read-back (11), old job deleted + ruleset JSON + docs + ADR-0044 Amended note on the branch (12). No must-have is unmet.

## Judgment on code-review warnings WR-01 .. WR-04

I confirmed each warning independently. None makes a success criterion or requirement unmet, because each criterion asks for a gate that runs and fails on a planted defect of the specified class, and each does (reproduced above). They are real false-negative gaps in the breadth of the new gates, and are recorded here so a later phase can close them.

| ID | Confirmed? | Does it make a criterion NOT met? | Why |
|----|-----------|-----------------------------------|-----|
| WR-01 | Yes. `src/config/setup/` is a directory (`mod.rs`, `service_runner.rs`); the optional `src/config/setup.rs` target never exists, so Rule 1 probes 3 startup files only. `service_runner.rs` has `log::info!` calls but no whole-config Debug today. | No | Plan 59-10 truth and SC5 name main.rs, `src/bin/*.rs` and `setup.rs` when present; all are probed and a planted defect in `main.rs` is red. No current defect is hidden. Rule 2 still covers `src/config/**`. |
| WR-02 | Yes (identifier/macro list is closed: `config/settings/cfg/opt/args`; no `dbg!`, `print!`, `panic!`, no suffix match such as `app_config`). | No | Plan 59-10 specified exactly this identifier and macro set; the DF-07 shape (`info!("...{:?}", config)`) is red. Variants slip through. |
| WR-03 | Yes, and it is a live instance: `crates/paladin-llm/src/openai/embedding.rs:19` `#[derive(Debug, Clone)] pub struct OpenAIEmbeddingConfig { pub api_key: String, .. }`, publicly re-exported (`src/lib.rs:188`), with no redacting manual Debug (the sibling `OpenAIConfig` has one at adapter.rs:179). The gate reports `0 credential field(s) in derived-Debug types`. | No, but this is the one with real consequence | The type is not in a `config*.rs`/`settings*.rs` file, so it is outside Rule 2's plan-specified scope, and it is not on the startup log path (nothing in `src/` Debug-prints it), so DF-07 is not reproduced today. It is a latent credential-in-Debug exposure that contradicts `.github/instructions/security.instructions.md`. Recommended: fix `OpenAIEmbeddingConfig` with the redacting Debug pattern and widen Rule 2's file scope; Phase 69 (Credential & Config Hygiene) depends on this probe and is the natural home. |
| WR-04 | Yes for prose phrases (`V` look-ahead drops `1.70.0`; closed phrase list). Patch form inside the table-row class is handled (`| **Rust** | 1.88.0 |`). | No | GATE-09 asks that a manifest, CI, Dockerfile or docs literal that disagrees fails; verified for all four site kinds across the ADR-0064 inventory (23 findings on a simulated raise). A hypothetical future phrasing outside the list is not covered. |

## Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| All shell-guard harnesses | `make test-shell-guards` | exit 0, "88 assertion(s) passed" (final harness), "PASS (no mutation)" | PASS |
| All offline release gates | `make check-gates` | exit 0 incl. migration allowlist, version strings (128 files, 12 MSRV manifest literals), key shapes (5062 files, 0 hits, 9 allowlisted), first-log-line (3 startup + 30 config files, 0 findings) | PASS |
| Findings log | `bash scripts/check-findings-log.sh` | OK, 36 entries | PASS |
| Advisory register today / 2027-01-01 / 2027-02-16 | `ADVISORY_REGISTER_TODAY=... bash scripts/check-advisory-register.sh` | green / green with warnings / red (CLAUSE5 PASSED) | PASS |
| Planted defects (all classes above) | fixtures in session scratchpad | every one red with the named failure | PASS |

Not run (by instruction): cargo-audit, cargo-deny, cargo-semver-checks, actionlint, gitleaks; CI measured them on PR #69 (see 59-CI-EVIDENCE.md and the GET read-back of `Semver Checks` success on 6d5d5dc and b5e7eb8).

## Probe Execution

No `probe-*.sh` scripts are declared by the phase. The `tests/scripts/*_test.sh` harnesses were run through `make test-shell-guards` (exit 0).

## Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
|------|------|---------|----------|--------|
| `scripts/check-semver.sh` | 17-23 | comment still describes manifests at 0.11.0 vs baseline (review IN-01) | Info | cosmetic |
| `.planning/phases/59-.../59-CI-EVIDENCE.md` | 28-32 | a heading is fused into the preceding paragraph ("recorded under `## PR 1"); the file's own header promises a `## Pre-swap read-back` section that is absent (headings present: Local sweep, Maintainer confirmation, Post-swap read-back). The PR 1 and pre-swap tables are therefore under no heading / missing | Info | evidence-record formatting only; the post-swap ruleset read-back was independently confirmed live in this verification |
| `MIGRATION.md` | 9 | says the milestone "opened 2026-11-07"; ROADMAP says opened 2026-12-02 (2026-11-07 is the v0.11.1 close date) | Info | doc date slip |
| `.planning/ROADMAP.md` | 282 | Phase 59 checkbox still `[ ]`; REQUIREMENTS.md already marks all 11 `[x]` | Info | orchestrator bookkeeping at phase close |
| `.planning/ROADMAP.md` | Phase 60 SC1 | still says "3.9.0 floor"; ADR-0066 (owner decision D-07) sets the floor at 3.12.0 | Info | Phase 60 SC wording should follow ADR-0066 when planned |

No TBD/FIXME/XXX debt markers found in the Phase 59 scripts without a reference. No stub or placeholder implementations.

## Maintainer / Human Follow-Ups (not gaps)

1. **Merge PR 2** (plan 59-12, branch `claude/inspiring-rubin-pf3kvg`, not yet merged, as expected): deletes the legacy `Semver Checks (vs v0.11.0)` job and updates `.github/rulesets/protect-main-branch.json`, which on `main` still names the old context and so differs from the live ruleset. `check-workflow-triggers.sh` is green on the branch (every ruleset context resolves to a job), which is the property that keeps the merge from blocking. This should merge before SHIP-14's post-tag re-pin.
2. PR #68 merged to `main` as b5e7eb8 after PR #69; its merge into the phase branch (52848be) is in HEAD. No Phase 59 gate regressed (check-gates and test-shell-guards re-run green at HEAD).
3. Optional hardening before or inside Phase 69: close WR-03 (redact `OpenAIEmbeddingConfig` Debug, widen Rule 2 scope) and WR-01/02 (probe `src/config/setup/**`, suffix-match config identifiers, add `dbg!`/`print!`).

## Gaps Summary

No gaps. All eleven requirements and all five roadmap success criteria are achieved in the codebase, with each "red on a planted defect" clause reproduced by the verifier. Four warning-level false-negative weaknesses in the new GATE-08 / GATE-09 gates (WR-01..WR-04) are real and recorded; the only one with an in-tree consequence is WR-03 (`OpenAIEmbeddingConfig` derives Debug over an `api_key` field), which is latent rather than a current startup leak.

---

_Verified: 2026-12-03_
_Verifier: Claude (gsd-verifier)_
