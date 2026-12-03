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

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| TBD | TBD | TBD | SEC-07 | — | `rmcp` resolves at 3.12.x; `auth` feature and `oauth2` absent | shell check | `cargo tree -i rmcp --depth 0`; `cargo tree -e features -i rmcp --all-features \| grep -c 'feature "auth'` prints `0`; `grep -c 'name = "oauth2"' Cargo.lock` prints `0` | ✅ | ⬜ pending |
| TBD | TBD | TBD | SEC-07 | — | Workspace compiles and lints on 3.12.x | build | `cargo check --workspace --all-features --all-targets`; `cargo clippy --workspace --all-targets --all-features -- -D warnings` | ✅ | ⬜ pending |
| TBD | TBD | TBD | SEC-07 | — | Both exception rows gone from all three mirrors; lock outside patched range | guard | `make check-advisory-register`; `make test-shell-guards`; `make security` | ❌ W0 (harness needs retarget) | ⬜ pending |
| TBD | TBD | TBD | SEC-07 | — | Existing MCP behaviour intact | integration | `cargo test -p paladin-ai --test lib -- integration::mcp_ --test-threads=1` | ✅ | ⬜ pending |
| TBD | TBD | TBD | SEC-08 | TBD | Endless JSON body on `initialize` and after the handshake is cut at a bounded size; oversize `Content-Length` rejected unread | integration | `cargo test -p paladin-ai --test lib -- integration::mcp_streamable_http_test::streamable_http_endless` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | SEC-08 | TBD | No custom Streamable HTTP client and no `auth` feature in the tree | verification commands | grep plus the `cargo tree` commands above (no new guard, D-04) | ✅ | ⬜ pending |
| TBD | TBD | TBD | SEC-09 | TBD | Credential header never reaches a second origin across a redirect | integration | `cargo test -p paladin-ai --test lib -- integration::mcp_streamable_http_test::streamable_http_cross_origin_redirect` | ❌ W0 | ⬜ pending |
| TBD | TBD | TBD | SEC-09 | TBD | `rmcp` error text is redacted, then bounded | unit + integration | `cargo test -p paladin-ai --lib arsenal::mcp_protocol`; `cargo test -p paladin-ai --test lib -- streamable_http_error_text_is_redacted` | ❌ W0 | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `tests/scripts/check-advisory-register_test.sh` — retargeted off RUSTSEC-2026-0457/-0462 and `rmcp`, so the lock-move commit can be green
- [ ] `tests/integration/mcp_streamable_http_test.rs` — SEC-08 scripted-server tests, shown red on 2.1.0 before the lock moves
- [ ] `tests/integration/mcp_streamable_http_test.rs` — SEC-09 two-origin redirect tests
- [ ] `src/infrastructure/adapters/arsenal/mcp_protocol.rs` `mod tests` — SEC-09 sanitiser unit tests (straddle, exact secret, pattern, bound)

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
