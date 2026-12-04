---
phase: 60-rmcp-3-migration
verified: 2026-12-04T00:00:00Z
status: human_needed
score: 3/3 roadmap success criteria verified (plan-level truths all verified; 1 CI-only item outstanding)
behavior_unverified: 0
overrides_applied: 0
gaps: []
human_verification:
  - test: "Confirm the CI `MSRV (Rust 1.88)` job is green on the Phase 60 tree"
    expected: "`cargo check --workspace --all-features --all-targets` passes on the 1.88 toolchain with rmcp 3.12.1, process-wrap 11 and sha2 0.11 in the lock"
    why_human: "The 1.88 toolchain is not installed in this environment (local toolchain is 1.97.1). The CI msrv job is the proof. This is a CI item, not a code gap."
---

# Phase 60: rmcp 3 Migration Verification Report

**Phase Goal:** The one advisory with a live exposure is closed: the Arsenal MCP client runs on `rmcp` 3.12.x, a runaway or hostile MCP server cannot exhaust memory, and a credential header cannot follow a redirect to another host.
**Verified:** 2026-12-04
**Status:** human_needed (one CI-only item; no gaps)
**Re-verification:** No, initial verification

Every result below comes from commands run against the working tree, not from the SUMMARYs.

## Goal Achievement

### Observable Truths (ROADMAP success criteria)

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | rmcp resolves at 3.12.x with a 3.12.0 floor; clippy `-D warnings` and `check --all-features --all-targets` are green; the RUSTSEC-2026-0457 and -0462 rows are deleted from all three mirrored files in one change; `make security` and the register guard pass | VERIFIED | `Cargo.toml` has `rmcp = { version = "3.12", default-features = false, ... }` in both `[dependencies]` (line 111) and `[dev-dependencies]` (line 249). `Cargo.lock` holds one `rmcp` package, `3.12.1`. `cargo clippy --workspace --all-targets --all-features -- -D warnings` exits 0, which also compiles every target. `grep` of `SECURITY-EXCEPTIONS.md`, `deny.toml` and `.cargo/audit.toml` finds the two IDs only in the dated "rows retired" prose in SECURITY-EXCEPTIONS.md (lines 78-107). No rmcp ignore entry or `[[exception]]` row exists. `make check-advisory-register` reports "21 register row(s) ... 21 deny.toml and 12 .cargo/audit.toml ... all clauses satisfied". `make security` exits 0 (advisories, bans, licenses and sources ok; cargo-audit finds no vulnerabilities). The harness `tests/scripts/check-advisory-register_test.sh` passes 27 assertions. The delete-and-bump change is one atomic commit, `311de5b`. It touches `Cargo.lock`, `Cargo.toml`, `SECURITY-EXCEPTIONS.md`, `deny.toml`, `.cargo/audit.toml` and the harness together, and its parent `867475d` still has rmcp 2.1.0. |
| 2 | An endless response body is cut off at a bounded size, shown by a scripted-server test; no custom Streamable HTTP client and no `auth` feature exists in the tree | VERIFIED | `build_streamable_http_config` (mcp_protocol.rs:514-516) pins `max_json_response_size` to 16 MiB, `max_error_response_size` to 64 KiB and `max_sse_event_size` to 16 MiB, and a unit test asserts the literals (lines 826-828). The scripted-server tests `streamable_http_endless_initialize_body_is_cut_at_bound` and `..._endless_tools_list_body_is_cut_at_bound` assert the error text names "exceeded the maximum size of 16777216 bytes" and that the server wrote less than 64 MiB. The boundary tests `..._response_exactly_at_cap_is_accepted` and `..._oversize_content_length_is_rejected_unread` also pass. I ran `cargo test --test lib integration::mcp_streamable_http_test` and got 16 passed, 0 failed. `grep -rn 'StreamableHttpClient for' src crates tests examples` prints nothing and exits 1. The `cargo tree -e features -i rmcp --all-features` output is rooted at `rmcp v3.12.1`, and the feature list holds no `auth` feature. `Cargo.lock` has 0 `oauth2` packages. The Paladin-built `reqwest_mcp::Client` is a stock reqwest client passed to rmcp, so rmcp's own readers still apply the cap. |
| 3 | A credential header is not forwarded across a redirect to another origin, shown by a test; rmcp error text is redacted before it is bounded, shown by a test that plants a credential in the error body | VERIFIED | `build_mcp_http_client` (mcp_protocol.rs:461-466) uses `redirect::Policy::none()` and is passed to `StreamableHttpClientTransport::with_client` (line 320). `streamable_http_cross_origin_redirect_never_reaches_second_origin` loops over 301, 302, 303, 307 and 308. In each case it asserts origin A received the bearer and the custom header, origin B received zero requests, and the connect fails without a timeout and without either value in the error text. `streamable_http_same_origin_redirect_is_not_followed` covers 307 and 308 to `/v2/mcp`. Redact-then-bound is implemented in `sanitize_remote_text` (lines 113-121): exact-match secrets, then `redact_secret_patterns`, then `bounded_excerpt` at 512 characters. It is applied in `map_streamable_http_connect_error`, `map_service_error`, `map_tool_result_error` and the stdio handshake. `streamable_http_error_text_is_redacted_then_bounded` (handshake) and `..._post_handshake_error_text_is_redacted_then_bounded` plant the bearer, a header value and an `sk-` value in a body with 100 KiB of padding. They assert none survive and the text is at most 640 characters. Unit test `sanitize_remote_text_redacts_secret_straddling_the_bound_before_bounding` covers the ordering. `RemoteSecrets` derives only `Default`, `Zeroize` and `ZeroizeOnDrop`. All 20 `mcp_protocol` lib tests pass. |

**Score:** 3/3 roadmap truths verified. Behavior-dependent invariants (cap cut-off, no-redirect, redact-before-bound) each have a passing behavioral test that I re-ran, so none is left as present-but-unverified.

### Plan-level truths spot-checked

| Truth | Status | Evidence |
|-------|--------|----------|
| D-01 caret `3.12` in both tables, one lock package at 3.x >= 3.12.0 | VERIFIED | Cargo.toml lines 111 and 249; Cargo.lock `rmcp 3.12.1` |
| D-02 `auth` off, no `oauth2` | VERIFIED | `cargo tree -e features -i rmcp` lists no `auth` feature; `grep -c 'name = "oauth2"' Cargo.lock` is 0 |
| D-05 `crates/paladin-llm/Cargo.toml` untouched | VERIFIED | `git diff 867475d HEAD -- crates/paladin-llm/Cargo.toml` is empty; `fastembed =7.1.0` and `ort =2.0.0-rc.13` remain |
| D-04 no new guard script; rows deleted, not re-dated | VERIFIED | No rmcp reference in the register, `deny.toml` or `audit.toml`. `check-advisory-register` and the migration allowlist check pass. |
| `server_capabilities()` returns `Option<Arc<ServerPeerInfo>>`; MIGRATION 12.2 row present | VERIFIED | mcp_protocol.rs:279 area; MIGRATION.md has the 12.2 row with crate `paladin-ai` and an `N:` cell. `make check-migration-allowlist` passes. |
| CHANGELOG `[Unreleased]` names both advisories and the caps | VERIFIED | CHANGELOG.md line 26 |
| ROADMAP SC1 and REQUIREMENTS SEC-07 say "3.12.0 floor" | VERIFIED | ROADMAP.md line 380; REQUIREMENTS.md line 41. The one remaining "3.9.0 floor" is in ROADMAP.md line 367, a historical scoping note that records the original recommendation. It is not a success criterion. |
| MCP client types, `MCPClient` has no `Debug`/`Display`/`Clone` | VERIFIED | Struct has no derive (mcp_protocol.rs:~245); `RemoteSecrets` derives only `Default, Zeroize, ZeroizeOnDrop` |
| No `TBD`/`FIXME`/`XXX` markers added in phase-touched src/tests/examples/docs | VERIFIED | `git diff 867475d HEAD` added-lines scan returned nothing |

### Requirements Coverage

| Requirement | Source Plans | Description | Status | Evidence |
|-------------|--------------|-------------|--------|----------|
| SEC-07 | 60-01, 60-04 | rmcp at 3.12.x; clippy; exception rows deleted from the three mirrored files | SATISFIED | See truth 1. REQUIREMENTS.md line 41 `[x]`; traceability row 215 "Complete". |
| SEC-08 | 60-01, 60-02 | Endless body cut off, proven by a test; no custom client and no `auth` feature | SATISFIED | See truth 2. REQUIREMENTS.md line 42 `[x]`. |
| SEC-09 | 60-02, 60-03 | No credential forwarded across a redirect; error text redacted before bounding | SATISFIED | See truth 3. REQUIREMENTS.md line 43 `[x]`. |

All three IDs declared in the PLAN frontmatter (`[SEC-07, SEC-08]`, `[SEC-08, SEC-09]`, `[SEC-09]`, `[SEC-07, SEC-08, SEC-09]`) are present in REQUIREMENTS.md and mapped to Phase 60. No orphaned requirement is mapped to Phase 60 without a plan claiming it.

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
|----------|---------|--------|--------|
| Streamable HTTP integration suite (cap, boundary, redirects, redaction) | `cargo test --test lib integration::mcp_streamable_http_test` | 16 passed, 0 failed | PASS |
| `mcp_protocol` unit tests (limits literals, sanitiser, straddle) | `cargo test --lib arsenal::mcp_protocol` | 20 passed, 0 failed | PASS |
| Lint | `cargo clippy --workspace --all-targets --all-features -- -D warnings` | exit 0 | PASS |
| Supply-chain gate | `make security` | exit 0 | PASS |
| Register guard and its harness | `make check-advisory-register`; `bash tests/scripts/check-advisory-register_test.sh` | 21/21/12 consistent; 27 assertions passed | PASS |
| Migration allowlist | `make check-migration-allowlist` | set-equal | PASS |
| Full suite | Orchestrator's `make test` | 5616 passed, 0 failed | PASS (reported by orchestrator, not re-run) |

### Probe Execution

Step 7c: SKIPPED. The phase declares no `probe-*.sh` scripts. Its proofs are the cargo tests and shell guard harnesses run above.

### Anti-Patterns Found

No blockers. The review warnings were weighed against the success criteria.

| Item | Severity | Impact on goal |
|------|----------|----------------|
| WR-01: every non-empty custom-header value is treated as a secret, with no minimum length, so a short value such as `X-Tenant: 1` can mangle diagnostic text | Warning (non-blocking) | Over-redaction only; nothing leaks. SC3 asks that credentials be redacted, and they are. It degrades diagnostics for deployments that send short non-secret headers. Recommend a follow-up, such as a minimum length or restricting to sensitive-named headers. |
| WR-02: `looks_like_auth_failure` classifies raw server text with a bare `"auth"` substring, so a 5xx body mentioning "author" can become permanent `AuthFailed` | Warning (non-blocking) | Behavior carried over from before the phase (the heuristic mirrors the audit-mcp one). It affects retry classification, not the memory cap, redirect or redaction guarantees. Recommend a follow-up to classify on the HTTP status. |
| WR-03: cap tests assert rmcp's exact English wording, and use a 200 ms sleep and a 5 s bound | Warning (non-blocking) | Maintenance and flake risk after a future `cargo update -p rmcp`; does not falsify any criterion. The tests passed here. |
| IN-01 to IN-04 (leftover `println!` in redirect tests, `ZeroizeOnDrop` doc overstatement, redaction gaps for URI-embedded secrets, N+1 pattern passes) | Info | Cosmetic or documentation. IN-01 conflicts mildly with the "remove debug prints" completion protocol. |

### Human Verification Required

#### 1. MSRV job on CI

**Test:** Let CI run the `MSRV (Rust 1.88)` job on the Phase 60 tree.
**Expected:** `cargo check --workspace --all-features --all-targets` passes on 1.88 with rmcp 3.12.1 and its `process-wrap` 11 and `sha2` 0.11 dependencies.
**Why human:** The 1.88 toolchain is not installed locally (toolchain is 1.97.1). This is a CI-only proof, not a code gap.

### Gaps Summary

No gaps. All three ROADMAP success criteria and the sampled plan-level must-haves hold in the code, and the behavioral claims (16 MiB cut-off, no redirect on any of five statuses and the same-origin case, redact-then-bound) were each re-proven by tests I ran. The only open item is the CI MSRV job. The three review warnings are worth tracking as follow-ups (WR-01 and WR-02 in particular) but none undermines a success criterion.

---

_Verified: 2026-12-04_
_Verifier: Claude (gsd-verifier)_
