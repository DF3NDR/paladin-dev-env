---
phase: 60-rmcp-3-migration
plan: 04
subsystem: release-docs-and-phase-gate
tags: [migration, changelog, rmcp, sec-07, sec-08, sec-09, phase-gate]

requires:
  - phase: 60-rmcp-3-migration
    provides: rmcp 3.12.1 on caret "3.12" (60-01), response caps and no-redirect client (60-02), redact-then-bound error text and linear JWT redaction (60-03)
provides:
  - MIGRATION.md section 12.1 rows M-B-53, M-B-54, M-B-55, the 12.2 manual row for MCPClient::server_capabilities (N), 12.3 rmcp entry, 12.8 upgrade steps
  - CHANGELOG.md [Unreleased] Security section and Changed entries
  - D-01 wording (3.12.0 floor) in ROADMAP.md Phase 60 criterion 1 and REQUIREMENTS.md SEC-07
  - the last live rmcp 2.1.0 comments rewritten (ci.yml msrv job, mcp_streamable_http_test.rs)
  - a green phase gate on the final tree
affects: [phase-63, phase-64]

tech-stack:
  added: []
  patterns:
    - "a doc(hidden) item invisible to cargo-semver-checks gets a manual N row in the 12.2 register with no allowlist entry"

key-files:
  created: []
  modified:
    - MIGRATION.md
    - CHANGELOG.md
    - .planning/ROADMAP.md
    - .planning/REQUIREMENTS.md
    - .github/workflows/ci.yml
    - tests/integration/mcp_streamable_http_test.rs
    - tests/scripts/check-migration-allowlist_test.sh

key-decisions:
  - "The docs claim only what 60-01..03 tests prove: size caps per response or event, redirects never followed, redact-then-bound at 512 characters; no time limit, no DNS-rebinding protection, no encoded-secret redaction"
  - "The 12.2 row for server_capabilities is N (doc(hidden)); .cargo/semver-checks-allowlist.toml is unchanged"

patterns-established:
  - "Real-tree shape check in the allowlist guard test counts deliberate-breaking (Y) rows, not all data rows"

requirements-completed: [SEC-07, SEC-08, SEC-09]

coverage:
  - id: D1
    description: "MIGRATION 12.1/12.2/12.3/12.8 and CHANGELOG [Unreleased] record the rmcp 3 move and the deliberate-break gate stays green"
    requirement: "SEC-07"
    verification:
      - kind: other
        ref: "make check-migration-allowlist; make check-changelogs; git diff --quiet HEAD -- .cargo/semver-checks-allowlist.toml; positive awk-region greps for 16777216, 2026-07-28, 512, \"3.12\", chrono04, 1.88, as_ref(), RUSTSEC-2026-0457/-0462, ServerPeerInfo"
        status: pass
    human_judgment: false
  - id: D2
    description: "No claim beyond what the tests prove (prohibition T-60-15)"
    requirement: "SEC-09"
    verification:
      - kind: other
        ref: "judgment: the new text states the caps bound one response or event, not time or event count, and states no DNS-rebinding protection is claimed"
        status: pass
    human_judgment: true
  - id: D3
    description: "D-01 floor wording, stale comments, and the phase gate on the final tree"
    requirement: "SEC-07"
    verification:
      - kind: other
        ref: "make clean-code, make security, cargo test (3202 passed, 0 failed), make api-surface, make check-gates, make test-shell-guards (88 assertions), integration::mcp_ (26 passed, 1 ignored)"
        status: pass
      - kind: other
        ref: "D-02/D-03/D-05 checks (see Phase gate results)"
        status: pass
    human_judgment: false

duration: about 50min
completed: 2026-12-04
status: complete
---

# Phase 60 Plan 04: MIGRATION and CHANGELOG record of the rmcp 3 move, and the phase gate Summary

**MIGRATION section 12 and the CHANGELOG now tell a consumer everything the rmcp 3.12 move changes (response caps, protocol 2026-07-28, redacted-then-bounded MCP error text, the `server_capabilities()` return type, the lost `schemars/chrono04` feature), the planning docs state the binding 3.12.0 floor, and the full phase gate is green on the final tree.**

Task commits:

1. Task 1: `327e038` (docs) - MIGRATION 12.1/12.2/12.3/12.8 and CHANGELOG [Unreleased]
2. Task 2: `336c320` (docs) - 3.12.0 floor wording, stale rmcp 2.1.0 comments, one guard-test fix

## Accomplishments

- **MIGRATION 12.1:** M-B-53 (16 MiB JSON body and SSE event cap, 64 KiB error prefix, inclusive cap, error text `exceeded the maximum size of 16777216 bytes`), M-B-54 (initialize advertises `2026-07-28`, client identity `rmcp 3.12.x`, a `2025-11-25` server still works), M-B-55 (MCP error text redacted by exact match then pattern, then bounded to 512 characters; redirects never followed).
- **MIGRATION 12.2:** one data row, crate `paladin-ai`, `MCPClient::server_capabilities`, return type `Option<Arc<InitializeResult>>` to `Option<Arc<ServerPeerInfo>>`, Deliberate-breaking cell `N:` with the `#[doc(hidden)]` reason. No allowlist entry; `.cargo/semver-checks-allowlist.toml` has no diff.
- **MIGRATION 12.3:** rmcp `=2.1.0` to caret `"3.12"` (lock 3.12.1, ADR-0066, D-01), auth off (D-02), RUSTSEC-2026-0457 and -0462 closed, the 15 locked packages as measured from the lock, lost `schemars/chrono04` with the consumer remedy, MSRV unchanged at 1.88, redirects never followed (D-06). **12.8:** two numbered upgrade steps.
- **CHANGELOG [Unreleased]:** `### Security` (RUSTSEC closures with rows deleted, SEC-08 bound, SEC-09 no-redirect, SEC-09 redact-then-bound, plus the linear-time JWT redaction fix from 60-03) and three `### Changed` bullets (rmcp requirement, `server_capabilities()` type, protocol version). 60-01 reported no API-surface diff, so no extra line was added for one.
- **D-01 wording:** ROADMAP Phase 60 criterion 1 reads "3.12.0 floor (caret requirement `"3.12"`, ADR-0066)"; REQUIREMENTS SEC-07 reads "floor 3.12.0, caret `"3.12"` per ADR-0066". The Phase 59 scope note that records the researched 3.9.0 recommendation is history and was left alone.
- **Comments:** `.github/workflows/ci.yml` msrv rationale rewritten (the `time` >= 0.3.47 fix sets the 1.88 floor; rmcp 3.12 declares 1.88 itself; job name, `RUSTUP_TOOLCHAIN` and every 1.88 literal unchanged). `tests/integration/mcp_streamable_http_test.rs`: three `rmcp-2.1.0` citations re-checked against the vendored rmcp 3.12.1 source and reworded; the malformed-fixture comment now records that in 3.12 a 200 `application/json` body that fails to parse is an `UnexpectedServerResponse` error when the POST awaits a reply (and an accepted no-op only for a notification), while the fixture keeps its `text/plain` answer. No test logic changed.

## Phase gate results (final tree, after both task commits)

| Command | Result |
|---|---|
| `make clean-code` (fmt, clippy, check, shellcheck, doc-check, examples headings) | exit 0 |
| `make security` (cargo-audit + cargo-deny) | exit 0; advisories ok, bans ok, licenses ok, sources ok |
| `cargo test` | exit 0; 3202 passed, 0 failed |
| `make api-surface` | exit 0; unchanged (4331 items) |
| `make check-gates` | exit 0; STATUS: OK |
| `make test-shell-guards` | exit 0; 88 assertions passed |
| `cargo test -p paladin-ai --test lib -- integration::mcp_ --test-threads=1` | 26 passed, 0 failed, 1 ignored (live network) |
| `make check-migration-allowlist`, `make check-changelogs` | exit 0 |
| D-02: `cargo tree -e features -i rmcp --all-features` | exit 0, rooted at `rmcp v3.12.1`, 0 `auth` features; `name = "oauth2"` count in Cargo.lock 0 |
| D-03: `grep -rn 'StreamableHttpClient for' src crates tests examples` | exit 1, no output |
| D-05: `git diff --quiet 311de5b^ HEAD -- crates/paladin-llm/Cargo.toml` | exit 0 (unchanged); 311de5b is the 60-01 `Task commit:` |
| MSRV 1.88 compile | not run locally (toolchain 1.88 not installed); CI `msrv` job is the proof |

### Phase commits (`git log --oneline 311de5b^..HEAD`, before this SUMMARY's own commits)

```
336c320 docs(60-04): state the 3.12.0 floor and drop the last rmcp 2.1.0 comments
327e038 docs(60-04): record the rmcp 3 move in MIGRATION section 12 and CHANGELOG
4fb9efb docs(60-03): complete redact-then-bound rmcp error text plan
c4140e7 docs(60-03): add plan summary
f95c63c feat(60-03): sanitise post-handshake rmcp error text in MCPClient
e601704 fix(60-03): make JWT-triple redaction linear on long base64url runs
d444c00 feat(60-03): redact then bound rmcp handshake error text
57fdf5b docs(60-02): complete rmcp response-limit pinning and no-redirect client plan
9126e33 feat(60-02): hand rmcp a Paladin-built client that follows no redirect
03d79f0 feat(60-02): pin rmcp response-size limits and prove the cap at its boundary
dd1e08d docs(60-01): complete rmcp 3.12 tracer plan
311de5b fix(60-01): move rmcp to caret 3.12 and retire its two advisory exception rows
```

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] `make test-shell-guards` failed because the guard test asserted an empty 12.2 register**
- **Found during:** Task 2 phase gate.
- **Issue:** `tests/scripts/check-migration-allowlist_test.sh` case 12f required zero data rows between `## 12.2 ` and `## 12.3 ` in the real MIGRATION.md. The plan's own mandated manual `N` row (Task 1) makes that assertion false, although the gate itself (which reads only `Y` rows) is green.
- **Fix:** the assertion now counts deliberate-breaking (`Y`) rows with the same marker rule as `scripts/check-migration-allowlist.sh`, so it still enforces "no deliberate break while the allowlist is empty" and tolerates a manual `N` row. Heading-order checks are unchanged. The file is not in the plan's `files_modified`.
- **Files modified:** tests/scripts/check-migration-allowlist_test.sh
- **Commit:** 336c320

**2. [Rule 3 - Blocking] shellcheck missing for `make clean-code`**
- **Issue:** the plan's Task 2 precondition names it; `apt-get install shellcheck` needed an `apt-get update` first. Installed shellcheck 0.9.0; no repository change.

### Notes (not deviations)

- The acceptance check `awk '/^### Phase 60:/,/^### Phase 61:/' .planning/ROADMAP.md | grep -c '3.12.0 floor'` prints 2, not 1: line 8 of the region is the reworded criterion, and line 29 is the pre-existing 60-04 plan-list entry ("the 3.12.0 floor wording"). The old `3.9.0 floor` count in that region is 0, and `floor 3.12.0` in REQUIREMENTS.md prints 1.
- `tests/integration/mcp_streamable_http_test.rs` still names "rmcp 2.1.0" once, in the new comment contrasting the old accepted-no-op behaviour; `grep -c 'rmcp-2.1.0'` prints 0.
- The `ci.yml` edit made `make test-shell-guards` report ".github/workflows/ was mutated" while uncommitted; it passes once committed (the check reads `git status`).
- Known gap carried from 60-03: T-60-13 (`MCPStreamableHttpAdapter` derives `Debug` over `custom_headers`) is a deferred follow-up, outside SEC-07..09.

## Authentication gates

None.

## Known Stubs

None.

## Threat Flags

None. This plan changes docs, comments and one shell test; no endpoint, auth path or trust-boundary schema. T-60-15 (overclaiming) mitigated by stating the exclusions in the text; T-60-16 mitigated by the full local gate above (msrv stays CI-observed); T-60-17 mitigated by the `N` row and `make check-migration-allowlist` exit 0.

## Self-Check: PASSED

- FOUND: MIGRATION.md, CHANGELOG.md, .github/workflows/ci.yml, tests/integration/mcp_streamable_http_test.rs, tests/scripts/check-migration-allowlist_test.sh
- FOUND: commits 327e038 and 336c320 on branch claude/inspiring-rubin-pf3kvg
