# Phase 60: rmcp 3 Migration - Pattern Map

**Mapped:** 2026-12-03
**Files analyzed:** 17 (modified) plus new tests inside existing files
**Analogs found:** 17 / 17 (no new source files are created; every change has an in-repo analog)

D-06 (Option B: Paladin-built `reqwest_mcp::Client`, `Policy::none()`) and D-07 (`MCPClient` carries
zeroized secrets, exact-match redaction first) are treated as settled. Line numbers are from the
tree as read on 2026-12-03 (pre-change). The edit list itself (9 compile sites) is in
60-RESEARCH.md "Edit list"; it is not repeated here except where a pattern is needed.

## File Classification

| Modified File | Role | Data Flow | Closest Analog | Match Quality |
|---|---|---|---|---|
| `Cargo.toml` (both rmcp entries, stale comments) | config | n/a | itself (lines 104-128, 247) | exact |
| `Cargo.lock` | config | n/a | `cargo update -p rmcp` | n/a |
| `src/infrastructure/adapters/arsenal/mcp_protocol.rs` (rename, `server_capabilities`, client build, secrets, sanitise helper) | adapter/service | request-response | `crates/paladin-llm/src/anthropic/adapter.rs` (client + redaction), `mcp_streamable_http_adapter.rs` (`BearerToken`) | role-match, composite |
| `tests/integration/mcp_streamable_http_test.rs` (compile edits + SEC-08/SEC-09 scripted servers) | test | request-response / streaming | `spawn_malformed_fixture_server` + `spawn_silent_fixture_server` in the same file (215-336) | exact |
| `tests/integration/mcp_stdio_test.rs`, `tests/unit/mcp_protocol_test.rs`, `examples/arsenal_streamable_http_tools.rs` | test/example | request-response | edit list items 7-9 (`server_info.as_ref()`) | exact |
| `SECURITY-EXCEPTIONS.md`, `deny.toml`, `.cargo/audit.toml` | config (register) | n/a | their own rows (delete) | exact |
| `tests/scripts/check-advisory-register_test.sh` | test (shell guard) | transform | itself (retarget rows) | exact |
| `MIGRATION.md` 12.1 / 12.2 / 12.3 / 12.8 | docs | n/a | 12.2 register header (lines 15-23) | role-match (no filled rows exist) |
| `CHANGELOG.md` `[Unreleased]` | docs | n/a | v0.11.1 `### Security` section | role-match |

## Pattern Assignments

### `src/infrastructure/adapters/arsenal/mcp_protocol.rs`

**1. No-redirect client (D-06). Analog:** `crates/paladin-llm/src/anthropic/adapter.rs` lines 397-412.
The same `Policy::none()` call is in `grok`, `qwen`, `zai`, `gemini`, `kimi`, `ollama`,
`openai_compatible` adapters and `compat/engine.rs`; Anthropic carries the clearest rationale comment.

```rust
let client = Client::builder()
    .timeout(Duration::from_secs(config.timeout_seconds))
    // CR-02 ... Refusing redirects means a `3xx` from whatever host `base_url`
    // resolves to can never replay the key to a different, attacker-influenced host ...
    .redirect(reqwest::redirect::Policy::none())
    .build()
    .map_err(|e| LlmError::NetworkError(format!("Failed to create HTTP client: {}", e)))?;
```

Adapt (use the `reqwest_mcp` alias, rmcp's own reasons for the idle setting, map to `ArsenalError`, no `expect`):
```rust
let client = reqwest_mcp::Client::builder()
    .pool_max_idle_per_host(0)
    .redirect(reqwest_mcp::redirect::Policy::none())
    .build()
    .map_err(|e| ArsenalError::TransportError(format!("failed to build MCP HTTP client: {e}")))?;
let config = build_streamable_http_config(uri, bearer_token, custom_headers)
    .max_json_response_size(16 * 1024 * 1024)
    .max_error_response_size(64 * 1024)
    .max_sse_event_size(16 * 1024 * 1024);
let transport = StreamableHttpClientTransport::with_client(client, config);
```
Replaces the current site at `mcp_protocol.rs` ~203-211 (`StreamableHttpClientTransport::<reqwest_mcp::Client>::from_config(config)`).
`build_streamable_http_config` (lines 330-346) already uses builder methods; keep it (config is `#[non_exhaustive]`).
Do not implement `StreamableHttpClient` (D-03).

**Imports to change** (line 33): `use rmcp::model::{CallToolRequestParams, CallToolResult, ClientConfig, ServerPeerInfo, Tool};`
Rename `ClientInfo` -> `ClientConfig` at lines 64, 93, 210. `server_capabilities()` (line 225):
`pub fn server_capabilities(&self) -> Option<Arc<ServerPeerInfo>>`.

**2. Zeroized secrets with no `Debug` (D-07). Analog:** `src/infrastructure/adapters/arsenal/mcp_streamable_http_adapter.rs` lines 39-70.

```rust
use zeroize::{Zeroize, ZeroizeOnDrop};

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct BearerToken(String);
impl BearerToken {
    pub fn new(token: impl Into<String>) -> Self { Self(token.into()) }
    fn expose_secret(&self) -> &str { &self.0 }
}
impl std::fmt::Debug for BearerToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BearerToken").field(&"<redacted>").finish()
    }
}
```
`MCPClient` (line 62) currently derives nothing and has a single `running` field. Add a
`secrets: Vec<Zeroizing<String>>` (or `Vec<BearerToken>`-style newtype; `zeroize::Zeroizing` is
already available) built from the bearer token and each custom header value
(`HeaderValue::to_str().ok()`), and do NOT derive `Debug`. `expose_secret` there is private; if
reusing `BearerToken`, the planner must make its accessor `pub(crate)`. Its own tests at
adapter lines ~190-210 show the "Debug never leaks" assertion style to copy for `MCPClient`.

**3. Redact then bound (D-07). Analogs:**
- `crates/paladin-llm/src/redaction.rs`: `redact_credentials(body, api_key)` line 139 (exact then patterns; empty key means patterns only), `redact_secret_patterns` line 173, `bounded_excerpt`, `RESPONSE_EXCERPT_CHAR_BUDGET` (512), `diagnostic_excerpt(body, api_key)`.
- Call-site example in the same crate: `anthropic/adapter.rs:740` `crate::redaction::diagnostic_excerpt(body, &self.config.api_key)`.
- In-repo root-crate call, `src/infrastructure/adapters/arsenal/tool_result_formatter.rs` lines 281-285 (pattern-only; cannot do exact secrets, so do not reuse it here):

```rust
pub(crate) fn sanitize_tool_text(text: &str) -> String {
    let redacted = paladin_llm::redaction::redact_secret_patterns(text);
    paladin_llm::redaction::bounded_excerpt(
        &redacted,
        paladin_llm::redaction::RESPONSE_EXCERPT_CHAR_BUDGET,
    )
}
```
New private helper in `mcp_protocol.rs` (design from RESEARCH.md):
```rust
fn sanitize_remote_text(text: &str, secrets: &[&str]) -> String {
    let mut acc = text.to_string();
    for s in secrets.iter().filter(|s| !s.is_empty()) {
        acc = paladin_llm::redaction::redact_credentials(&acc, s);
    }
    let acc = paladin_llm::redaction::redact_secret_patterns(&acc);
    paladin_llm::redaction::bounded_excerpt(&acc, paladin_llm::redaction::RESPONSE_EXCERPT_CHAR_BUDGET)
}
```
Call sites (current): `:96` stdio handshake `format!("MCP handshake failed: {e}")`; `:352-359`
`map_streamable_http_connect_error` (classify with `looks_like_auth_failure(&msg)` on RAW text first,
then sanitise what is embedded in `AuthFailed(..)` / `ProtocolError(..)`); `:378-387`
`map_service_error` (`TransportSend(err) => TransportError(err.to_string())`, `other => ProtocolError(..)`);
`:391-398` `map_tool_result_error` (`t.text.clone()`, currently unbounded). `map_streamable_http_connect_error`
and `map_service_error` are free functions today, so they need a `secrets` parameter (or become methods).
Ordering rule is documented at `redaction.rs:9-12` and `.github/instructions/security.instructions.md`: redact before truncation.

**Unit-test location:** the `#[cfg(test)] mod tests` in `mcp_protocol.rs` (also `cargo test -p paladin-ai --lib arsenal::`).

---

### `tests/integration/mcp_streamable_http_test.rs` (SEC-08, SEC-09 scripted servers)

**Analog:** same file, `handle_malformed_request` (lines 215-274) and `spawn_malformed_fixture_server` (280-299); `spawn_silent_fixture_server` (307-336) for the shared-state variant.

Server skeleton to copy for every new scripted server (ephemeral port, graceful shutdown on a
`CancellationToken`, returns `(uri, ct)`; test calls `ct.cancel()` last):
```rust
let ct = CancellationToken::new();
let router = Router::new()
    .route("/mcp", axum::routing::post(handle_silent_request))
    .with_state(ct.clone());
let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind an ephemeral localhost port");
let addr = listener.local_addr().expect("resolve bound local addr");
tokio::spawn({
    let ct = ct.clone();
    async move {
        let _ = axum::serve(listener, router)
            .with_graceful_shutdown(async move { ct.cancelled_owned().await })
            .await;
    }
});
(format!("http://{addr}/mcp"), ct)
```
Valid `initialize` answer to copy (lines 238-250): `"protocolVersion": "2025-11-25"` (this is
`LATEST_WITH_INITIALIZE` at 3.12; do NOT use `2026-07-28`), `"capabilities": {}`, `serverInfo`;
`notifications/initialized` -> `StatusCode::ACCEPTED`. Fix the now-false comment at lines 231-236.
Use `State(..)` extractor with shared `Arc<AtomicUsize>` / `Arc<tokio::sync::Mutex<Vec<HeaderMap>>>`
the way `handle_silent_request` takes `State<CancellationToken>`.

New tests (shapes already specified and measured in 60-RESEARCH.md "Code Examples"):
- SEC-08: endless JSON body (`Body::from_stream(futures::stream::unfold(..))`, 64 KiB chunks, 256 MiB hard stop). Assert the error text contains `exceeded the maximum size of 16777216 bytes` AND bytes sent `< 64 MiB`; wrap connect in `tokio::time::timeout(Duration::from_secs(30), ..)`. Cover handshake path (`ProtocolError`) and post-`initialize` `tools/list` path (`TransportError`), plus oversize `Content-Length`.
- SEC-09 redirect: two listeners (A answers `307 Location: http://<B>/capture`, records headers; B records requests). Assert in order: A received both `authorization` and the custom header; B saw zero requests; connect returned `Err` containing `307`; token and header value absent from the error text. Add the same-origin case (`Location: /v2/mcp` never hit).
- SEC-09 redaction: a handler returning 400 `text/plain` echoing the configured token with the token straddling char 512 (505 filler chars then the token); assert no 8-char prefix of the token survives and an opaque custom-header value is absent.

Existing assertions style to copy for error matching: the `connect_streamable_http_maps_401_to_auth_failed`
and 401-with-challenge tests in the same file (match on `ArsenalError` variant plus `to_string()` substring).

Compile edits in this file (edit list 4-6): import `ServerConfig` and `CallToolResponse` instead of
`ServerInfo` (lines 29, 60-61); `call_tool` returns `Result<CallToolResponse, McpError>` with
`Ok(CallToolResult::success(..).into())` (lines 85, 93-95); line 353 `capabilities.server_info.as_ref().expect("server identity populated after handshake").name`. Run `cargo fmt --all` afterwards.

No new file under `tests/integration/` (would need a row in `docs/src/appendix/integration-tests.md`);
`tests/integration/mod.rs:58-60` already declares this module without a cfg gate.

---

### `tests/scripts/check-advisory-register_test.sh` (guard regression harness)

**Analog:** itself. The harness copies the real register (`make_tree`, lines 60-66), edits rows by id
via `set_field ID FIELD VALUE` and the lock via `set_lock CRATE VERSION`, and asserts with
`assert_fire "${FX}" "${PINNED_TODAY}" "<desc>" "<CLAUSE>" "<ID>" ...`:
```bash
fresh date-past
set_field RUSTSEC-2026-0457 review_date '"2026-12-01"'
assert_fire "${FX}" "${PINNED_TODAY}" "review_date one day before today is red" \
    "CLAUSE5_REVIEW_DATE_PASSED" "RUSTSEC-2026-0457" "2026-12-01"

fresh patched-rmcp
set_lock rmcp 3.12.0
assert_fire "${FX}" "${PINNED_TODAY}" "rmcp locked at 3.12.0 is inside the 0457 patched range" \
    "CLAUSE4_PATCHED" "RUSTSEC-2026-0457" "rmcp" "3.12.0"
```
Once the rows are deleted this exits `HARNESS ERROR: set_field RUSTSEC-2026-0457 ... failed`.
Retarget (prototype measured 27/27 in RESEARCH.md): 0457 -> RUSTSEC-2026-0187 (`lopdf`, patched `>= 0.42.0`),
0462 -> RUSTSEC-2026-0194 (`quick-xml`), `set_lock rmcp 3.12.0` -> `set_lock lopdf 0.42.0` (case renamed
`patched-lopdf`), `set_lock rmcp 3.x.0` -> `set_lock lopdf 3.x.0`; the "inside unaffected" case injects
`set_field RUSTSEC-2026-0187 unaffected '["< 0.30.0"]'` then `set_lock lopdf 0.29.0`. Affected lines per
research: 206-228, 237, 252, 257-282, 283, 295-299, 334. Pinned today is `2026-12-02`; the edit set
must be one atomic commit with the register deletion (guard goes red between steps).

---

### `SECURITY-EXCEPTIONS.md`, `deny.toml`, `.cargo/audit.toml` (register retirement)

**Analog:** the existing mirrored rows, deleted in one commit. Edit set (RESEARCH.md "Register retirement"):
- `SECURITY-EXCEPTIONS.md`: delete the two `[[exception]]` blocks (lines 242-271); banner counts line 16 ("fourteen" -> "twelve"), line 48 heading ("twenty-three" -> "twenty-one"), line 50 ("Fourteen" -> "Twelve"); append a dated count note before `<!-- BEGIN MACHINE-READABLE REGISTER -->` (line 105) in the file's existing note style; keep historic prose at lines 78 and 88.
- `deny.toml`: lines 127-128 (two ignore entries with trailing comments).
- `.cargo/audit.toml`: comment blocks at 52-58 and entries at 77-78.
Verify with `make check-advisory-register` (expected `21 register row(s) checked against 21 deny.toml and 12 .cargo/audit.toml ignore entries`), `make check-gates`, `make test-shell-guards`, `cargo deny --locked check`, `cargo audit`.

---

### `MIGRATION.md` (12.1, 12.2, 12.3, 12.8) and `CHANGELOG.md`

**Analog:** there is no filled 12.2 row yet; the register header at `MIGRATION.md` lines 15-23 is the
template (section 10.2 has the prose-heavy prior rows). Current text:
```markdown
| Crate | Type / Trait | Change | Mitigation | Deliberate-breaking? | Req |
|---|---|---|---|---|---|
```
Row to add under it (use `N`, because a `Y` row would need a matching `.cargo/semver-checks-allowlist.toml`
entry and `scripts/check-migration-allowlist.sh` enforces set equality; `MCPClient` is `#[doc(hidden)]` and
absent from `.project/current-exports.txt`):
`| paladin-ai | MCPClient::server_capabilities() (infrastructure::adapters::arsenal::mcp_protocol, #[doc(hidden)]) | return type Option<Arc<rmcp::model::InitializeResult>> -> Option<Arc<rmcp::model::ServerPeerInfo>>; server_info is now Option<Implementation> | callers read caps.server_info.as_ref() (ServerPeerInfo: From<InitializeResult>) | N (#[doc(hidden)], invisible to cargo-semver-checks and the API-surface snapshot; manual row) | SEC-07 |`
12.3 currently reads "No toolchain or dependency change is recorded yet since `v0.11.1`." (line 24-26); replace with the rmcp `=2.1.0` -> `"3.12"` entry, `auth` off, the new transitive packages, and the lost `schemars/chrono04` (remedy `schemars = { version = "1.2", features = ["chrono04"] }`). 12.1 currently reads "No behavioral change is recorded yet since `v0.11.1`." (line 11-13); replace with 16 MiB response cap, `initialize` protocol `2026-07-28` / client identity `rmcp 3.12.x`, redirects unchanged (Option B), MCP error text redacted and bounded to 512 chars. CHANGELOG `[Unreleased]`: follow the v0.11.1 `### Security` convention (closure of RUSTSEC-2026-0457/-0462, SEC-08, SEC-09) and `### Changed`.

---

### `Cargo.toml`

**Analog:** itself. `[dependencies]` entry at line 109 and `[dev-dependencies]` at line 247 both
`=2.1.0` -> `"3.12"`, keep `default-features = false` and the existing feature lists; no `auth`.
Update stale comments at lines 14-17, 104-108, 117-127, 133, 240-246 (exact-pin and "rmcp 2.1.0" wording;
keep the `reqwest_mcp` alias at line 128, `http = "1"` at 117, `schemars = "1.2"` at 137), and
`.github/workflows/ci.yml:367-372`. `crates/paladin-battalion/Cargo.toml` and `crates/paladin-eval/Cargo.toml`
carry "schemars 1.2.1 resolved through rmcp 2.1.0" comments; check them after the lock move.

---

## Shared Patterns

### Redirects refused wherever a credential header is sent
**Source:** `crates/paladin-llm/src/anthropic/adapter.rs:397-412` (`.redirect(...Policy::none())`) and `.github/instructions/security.instructions.md` ("HTTP clients sending a credential header do not follow redirects"). **Apply to:** the new MCP `reqwest_mcp::Client` only.

### Secret held zeroized with a hand-written redacting `Debug`
**Source:** `src/infrastructure/adapters/arsenal/mcp_streamable_http_adapter.rs:39-70` (`BearerToken`). Also `paladin_llm::redaction::RedactedKey` (`redaction.rs:261-271`, `pub(crate)` to paladin-llm, not reachable from the root crate). **Apply to:** the secrets field on `MCPClient`. Never derive `Debug`/`Display`.

### Redact before bound
**Source:** `crates/paladin-llm/src/redaction.rs` (`redact_credentials` :139, `redact_secret_patterns` :173, `bounded_excerpt`, `RESPONSE_EXCERPT_CHAR_BUDGET` = 512); root-crate precedent `tool_result_formatter.rs:281-285`, `application/services/run/worker.rs:155-156`, `run/webhook/service.rs:480-481`. `paladin-llm` is a normal dependency of the root crate (`Cargo.toml:38`), so no inward-dependency violation. `CREDENTIAL_PLACEHOLDER` is `pub(crate)`; tests assert absence of the secret rather than the literal.

### Error mapping that never panics
**Source:** `map_service_error` in `mcp_protocol.rs:378-387` (`#[non_exhaustive]` `ServiceError`, `other =>` arm). Keep the catch-all; no `unwrap`/`expect` in library code.

### One atomic change for lock + register
**Source:** 59-08-SUMMARY and ADR-0066: manifest, lock, code edits, three register-file deletions, harness retarget and banner counts land in one commit; `CLAUSE4_PATCHED` / `CLAUSE2_UNCOVERED` / `CLAUSE2_STALE_ROW` are the failure signatures if split.

## No Analog Found

| File | Role | Data Flow | Reason |
|---|---|---|---|
| (endless-body and redirecting scripted servers) | test fixture | streaming | No existing endless or redirecting fixture; build from the malformed/silent fixture skeleton above (RESEARCH.md supplies the `Body::from_stream` snippet) |
| `MCPClient` secrets-carrying field | domain state | n/a | `BearerToken` is the only zeroized-secret type in `src/infrastructure/adapters/arsenal/`, and `MCPClient` has no precedent for holding credentials; `src/infrastructure/security/encryption.rs` also uses `zeroize` but is a different role |

## Metadata

**Analog search scope:** `crates/paladin-llm/src/` (redirect + redaction), `src/infrastructure/adapters/arsenal/`, `tests/integration/`, `tests/scripts/`, `MIGRATION.md`, `crates/paladin-llm/src/redaction.rs`.
**Files read:** CONTEXT.md, RESEARCH.md (lines 192-491 and structure), `mcp_protocol.rs` (55-110, 195-235, 325-400), `mcp_streamable_http_adapter.rs` (36-75), `tool_result_formatter.rs` (275-290), `redaction.rs` (excerpts), `anthropic/adapter.rs` (395-412), `mcp_streamable_http_test.rs` (18-50, 205-340), `MIGRATION.md` (10-30), `check-advisory-register_test.sh` (1-80, 200-240).
**Pattern extraction date:** 2026-12-03
