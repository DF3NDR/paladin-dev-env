---
phase: 60
slug: rmcp-3-migration
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-12-03
---

# Phase 60 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.
> Seeded from `60-RESEARCH.md` § Validation Architecture. Task IDs are filled in once plans exist.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in test harness (`cargo test`) with `tokio::test`; axum scripted servers; bash regression harness for the guard script |
| **Config file** | `Cargo.toml` `[[test]]` entries (`unit` → `tests/unit/mod.rs`; `tests/lib.rs` as `lib`); `tests/scripts/check-advisory-register_test.sh` |
| **Quick run command** | `cargo test -p paladin-ai --lib arsenal:: && cargo test -p paladin-ai --test lib -- integration::mcp_ --test-threads=1 && cargo test -p paladin-ai --test unit mcp_protocol` |
| **Full suite command** | `cargo check --workspace --all-features --all-targets && cargo clippy --workspace --all-targets --all-features -- -D warnings && make check-gates && make test-shell-guards && make security` |
| **Estimated runtime** | Quick: under 5 seconds once built (research measured each of the three under 1 s); first build is minutes |

---

## Sampling Rate

- **After every task commit:** Run the quick run command
- **After every plan wave:** Run the full suite command
- **Before `/gsd-verify-work`:** `make clean-code`, `make security`, `cargo test` (workspace), `make api-surface` and the two SC2 verification commands must be green
- **Max feedback latency:** 60 seconds for the quick command on a warm build

---

## Per-Task Verification Map

> The plans carry guarded forms of the expect-zero checks below (the command must exit 0 and show an
> `rmcp v3.` line before a zero count is trusted; the `StreamableHttpClient for` grep must exit 1, not 2).
> Where this table and a PLAN.md differ, the PLAN.md command is the one to run.

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 60-01-T1 | 60-01 | 1 | SEC-07 | T-60-02 | `rmcp` resolves at 3.12.x; `auth` feature and `oauth2` absent | shell check | `cargo tree -i rmcp --depth 0 --all-features`; `test "$(cargo tree -e features -i rmcp --all-features \| grep -c 'feature "auth')" = 0`; `test "$(grep -c 'name = "oauth2"' Cargo.lock)" = 0` | ✅ | ⬜ pending |
| 60-01-T1 | 60-01 | 1 | SEC-07 | — | Workspace compiles and lints on 3.12.x | build | `cargo check --workspace --all-features --all-targets`; `cargo clippy --workspace --all-targets --all-features -- -D warnings` | ✅ | ⬜ pending |
| 60-01-T1 | 60-01 | 1 | SEC-07 | T-60-03 | Both exception rows gone from all three mirrors in the lock-move commit; lock outside patched range | guard | `make check-advisory-register`; `bash tests/scripts/check-advisory-register_test.sh`; `make test-shell-guards`; `make security` | ✅ (harness retargeted inside 60-01-T1, proven green on the unchanged tree first) | ⬜ pending |
| 60-01-T1 (re-run by every later task) | 60-01..04 | 1-4 | SEC-07 | — | Existing MCP behaviour intact | integration | `cargo test -p paladin-ai --test lib -- integration::mcp_ --test-threads=1` | ✅ | ⬜ pending |
| 60-01-T1 | 60-01 | 1 | SEC-08 | T-60-01 | Endless JSON body on `initialize` cut at 16 MiB (red on 2.1.0 first) | integration | `cargo test -p paladin-ai --test lib -- integration::mcp_streamable_http_test::streamable_http_endless_initialize_body_is_cut_at_bound --test-threads=1` | ❌ created in 60-01-T1 | ⬜ pending |
| 60-02-T1 | 60-02 | 2 | SEC-08 | T-60-01, T-60-06 | Endless body after the handshake cut; exactly-at-cap accepted; `Content-Length` cap+1 rejected unread; limits pinned | integration + unit | `cargo test -p paladin-ai --test lib -- integration::mcp_streamable_http_test::streamable_http_endless integration::mcp_streamable_http_test::streamable_http_response_exactly_at_cap_is_accepted integration::mcp_streamable_http_test::streamable_http_oversize_content_length_is_rejected_unread --test-threads=1`; `cargo test -p paladin-ai --lib arsenal::mcp_protocol::tests::build_streamable_http_config_pins_response_size_limits` | ❌ created in 60-02-T1 | ⬜ pending |
| 60-02-T2, 60-04-T2 | 60-02, 60-04 | 2, 4 | SEC-08 | T-60-07, T-60-02 | No custom Streamable HTTP client and no `auth` feature in the tree | verification commands | `grep -rn 'StreamableHttpClient for' src crates tests examples` prints nothing, plus the `cargo tree` commands above (no new guard, D-04) | ✅ | ⬜ pending |
| 60-02-T2 | 60-02 | 2 | SEC-09 | T-60-05 | Credential header never reaches a second origin across a 301/302/303/307/308 redirect | integration | `cargo test -p paladin-ai --test lib -- integration::mcp_streamable_http_test::streamable_http_cross_origin_redirect_never_reaches_second_origin --test-threads=1` | ❌ created in 60-02-T2 | ⬜ pending |
| 60-02-T2 | 60-02 | 2 | SEC-09 | T-60-05 | Same-origin 307/308 not followed (D-06; red on rmcp's default client first) | integration | `cargo test -p paladin-ai --test lib -- integration::mcp_streamable_http_test::streamable_http_same_origin_redirect_is_not_followed --test-threads=1` | ❌ created in 60-02-T2 | ⬜ pending |
| 60-03-T1 | 60-03 | 3 | SEC-09 | T-60-10, T-60-11 | Sanitiser redacts exact secrets, then patterns, then bounds to 512 chars (straddle, empty, encoding, overlap) | unit | `cargo test -p paladin-ai --lib arsenal::mcp_protocol` | ❌ created in 60-03-T1 | ⬜ pending |
| 60-03-T1 | 60-03 | 3 | SEC-09 | T-60-09 | `rmcp` handshake error text is redacted, then bounded (400 body echoing the token and header value) | integration | `cargo test -p paladin-ai --test lib -- integration::mcp_streamable_http_test::streamable_http_error_text_is_redacted_then_bounded --test-threads=1` | ❌ created in 60-03-T1 | ⬜ pending |
| 60-03-T2 | 60-03 | 3 | SEC-09 | T-60-09, T-60-11 | Post-handshake error text (tool `isError`, JSON-RPC error) is redacted with the carried secrets, then bounded | integration | `cargo test -p paladin-ai --test lib -- integration::mcp_streamable_http_test::streamable_http_post_handshake_error_text_is_redacted_then_bounded --test-threads=1` | ❌ created in 60-03-T2 | ⬜ pending |
| 60-04-T1 | 60-04 | 4 | SEC-07 | T-60-17 | Manual MIGRATION 12.2 row for `server_capabilities()`; deliberate-break gate green | gate | `make check-migration-allowlist`; `make check-changelogs` | ✅ | ⬜ pending |
| 60-04-T2 | 60-04 | 4 | SEC-07..09 | T-60-16 | Phase gate | gate | `make clean-code && make security && cargo test && make api-surface && make check-gates && make test-shell-guards` | ✅ | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

There is no separate Wave 0 plan: each item below is written test-first inside the task that needs it,
and its red run is recorded in that plan's SUMMARY.

- [ ] `tests/scripts/check-advisory-register_test.sh` — retargeted off RUSTSEC-2026-0457/-0462 and `rmcp` (60-01-T1 step 2, run green on the unchanged register before the lock moves), so the lock-move commit can be green
- [ ] `tests/integration/mcp_streamable_http_test.rs` — SEC-08 handshake test shown red on 2.1.0 before the lock moves (60-01-T1 step 1); post-handshake and boundary tests (60-02-T1, teeth shown by mutation)
- [ ] `tests/integration/mcp_streamable_http_test.rs` — SEC-09 two-origin redirect tests (60-02-T2; same-origin red on rmcp's default client)
- [ ] `src/infrastructure/adapters/arsenal/mcp_protocol.rs` `mod tests` — SEC-09 sanitiser unit tests: straddle, exact secret, pattern, bound, empty, encoding, overlap (60-03-T1)

No framework install is needed.

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Compiles at the declared MSRV | SEC-07 | rustc 1.88 is not installed locally | Confirm the CI `msrv` job is green on the phase's PR |
| Credential-handling review of the changed MCP client code | SEC-09 | No merge-gating Rust SAST exists; the manual review is the primary control | Walk the checklist in `.github/instructions/security.instructions.md` against the diff |

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 60s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
