---
phase: 60
slug: rmcp-3-migration
status: verified
# threats_open = count of OPEN threats at or above workflow.security_block_on severity (the blocking gate)
threats_open: 0
asvs_level: 1
created: 2026-12-04
---

# Phase 60 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| remote MCP server -> Arsenal MCP client | Response bodies and error text from an operator-configured MCP server are untrusted, possibly endless or oversized, and may echo credentials | JSON/SSE response bodies, server error text (untrusted) |
| Arsenal MCP client -> remote MCP server (and any redirect target) | Bearer token and custom headers must reach only the configured origin | Bearer token, custom-header values (secret) |
| remote MCP error text -> ArsenalError -> CLI output, logs, run records | Server-controlled text flows into diagnostics | Redacted, bounded error text |
| MCPClient memory | Holds the bearer token and custom-header values for the client's lifetime | Credentials (secret) |
| crates.io -> Cargo.lock | Lock move pulls changed and new transitive packages into every build | Third-party source code |
| RustSec advisories -> exception register -> cargo-audit/cargo-deny suppressions | A suppression must not outlive its fix | Governance state |
| release notes -> operators and embedders | Operators decide exposure from MIGRATION.md and CHANGELOG claims | Documentation |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-60-01 | Denial of service | rmcp Streamable HTTP response reading (RUSTSEC-2026-0462) | high | mitigate | `Cargo.lock` pins rmcp 3.12.1; `streamable_http_endless_initialize_body_is_cut_at_bound` (`tests/integration/mcp_streamable_http_test.rs:482`) | closed |
| T-60-02 | Spoofing | rmcp OAuth client SSRF filter (RUSTSEC-2026-0457) | high | mitigate | `Cargo.toml:111` rmcp features list has no `auth`; `Cargo.lock` has 0 `oauth2` entries | closed |
| T-60-03 | Elevation of privilege | exception register (governance) | high | mitigate | RUSTSEC-2026-0457/0462 absent from `.cargo/audit.toml` and `deny.toml` (only unrelated 0459 remains, scheduled for Phase 63) | closed |
| T-60-04 | Tampering | 11 new transitive crates | medium | mitigate | 60-RESEARCH.md Package Legitimacy Audit (all OK); `make security` (cargo-audit + cargo-deny sources/licenses/bans) | closed |
| T-60-05 | Information disclosure | redirect handling of the MCP HTTP client | high | mitigate | `build_mcp_http_client` with `reqwest_mcp::redirect::Policy::none()` (`src/infrastructure/adapters/arsenal/mcp_protocol.rs:461-464`); two-origin 3xx tests | closed |
| T-60-06 | Denial of service | rmcp default limits moving under the caret requirement | medium | mitigate | Pinned `MCP_MAX_JSON_RESPONSE_BYTES` / `MCP_MAX_ERROR_RESPONSE_BYTES` / `MCP_MAX_SSE_EVENT_BYTES` (`mcp_protocol.rs:474-486`) applied at `:514-516`; literal-value unit test at `:826` | closed |
| T-60-07 | Denial of service | custom Streamable HTTP client bypassing rmcp's caps | high | mitigate | No `impl StreamableHttpClient for` in first-party code (grep 0); stock `reqwest_mcp::Client` only | closed |
| T-60-08 | Denial of service | slow-drip server / endless small SSE events | medium | accept | See Accepted Risks Log AR-60-01 | closed |
| T-60-09 | Information disclosure | rmcp error text echoing bearer token or custom-header value | high | mitigate | `sanitize_remote_text` (exact-match then `redact_secret_patterns`) at 14 call sites in `mcp_protocol.rs`; handshake and post-handshake echo tests | closed |
| T-60-10 | Information disclosure | bounding before redaction leaks a secret prefix | high | mitigate | Fixed redact-then-bound order in `sanitize_remote_text`; straddle unit test at character 505 | closed |
| T-60-11 | Information disclosure | carried secrets reaching a log or `{:?}` | high | mitigate | `RemoteSecrets` derives only `Default, Zeroize, ZeroizeOnDrop` (`mcp_protocol.rs:65-66`); no Debug/Display impl on `RemoteSecrets`/`MCPClient` (60-03 SUMMARY greps) | closed |
| T-60-12 | Information disclosure | encoded or case-altered secret echo not exact-matched | low | accept | See Accepted Risks Log AR-60-02 | closed |
| T-60-13 | Information disclosure | `MCPStreamableHttpAdapter` derived Debug prints custom-header values (pre-existing) | medium | transfer | Recorded as a deferred issue in 60-03-SUMMARY.md (Deferred Issues) for a follow-up redacting `Debug`; no current call site formats the adapter | closed |
| T-60-14 | Denial of service | short non-secret header values over-redacted in diagnostics | low | accept | See Accepted Risks Log AR-60-03 | closed |
| T-60-15 | Repudiation | MIGRATION.md / CHANGELOG.md overclaiming a protection | medium | mitigate | MIGRATION.md M-B-53 / M-B-55 and redirect note state exclusions (not a time limit, no DNS-rebinding protection, byte-exact case-sensitive match only) | closed |
| T-60-16 | Denial of service | merge blocked by a red required check | medium | mitigate | Full local gate in 60-04; CI `MSRV (Rust 1.88)` confirmed green in 60-UAT.md test 1 | closed |
| T-60-17 | Tampering | deliberate-break row without allowlist counterpart | low | mitigate | MIGRATION.md `MCPClient::server_capabilities` row marked `N` (`#[doc(hidden)]`); `make check-migration-allowlist` exit 0 (60-04 SUMMARY) | closed |

*Status: open · closed · open — below high threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on count toward threats_open*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (third-party)*

---

## Accepted Risks Log

| Risk ID | Threat Ref | Rationale | Accepted By | Date |
|---------|------------|-----------|-------------|------|
| AR-60-01 | T-60-08 | rmcp limits are size limits, not time limits. A trickling server is bounded by the 30 s `STREAMABLE_HTTP_HANDSHAKE_TIMEOUT` during connect and execution-layer timeouts afterwards; recorded as a residual in 60-RESEARCH.md and outside SEC-08's endless-body scope | Plan 60-02 threat model | 2026-12-04 |
| AR-60-02 | T-60-12 | The pattern pass still applies and the 512-character bound limits exposure; limitation documented in the helper's rustdoc and MIGRATION.md M-B-55 | Plan 60-03 threat model | 2026-12-04 |
| AR-60-03 | T-60-14 | Fail-safe: auth classification runs on raw text before redaction, so only diagnostic readability is affected; noted in MIGRATION.md M-B-55 | Plan 60-03 threat model | 2026-12-04 |

*Accepted risks do not resurface in future audit runs.*

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-12-04 | 17 | 17 | 0 | /gsd-secure-phase orchestrator (L1 grep-depth; auditor short-circuited: register authored at plan time, ASVS 1) |

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [x] `threats_open: 0` confirmed
- [x] `status: verified` set in frontmatter

**Approval:** verified 2026-12-04
