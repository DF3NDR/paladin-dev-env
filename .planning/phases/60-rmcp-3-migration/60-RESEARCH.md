# Phase 60: rmcp 3 Migration - Research

**Researched:** 2026-12-03
**Domain:** Rust dependency major migration (`rmcp` 2.1.0 to 3.12.x) of the Arsenal MCP client, plus two security properties (response-size bound, no credential forwarding) and the exception-register retirement
**Confidence:** HIGH (every central claim below was measured in a throwaway worktree or read from the vendored source; the items not measured are listed in the Assumptions Log and Open Questions)

Evidence convention. "Measured" means a command was run in the trial worktree and its output was seen. "Source" means read from the vendored crate at `/root/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rmcp-<ver>/` (abbreviated `rmcp-3.12.0/...` below). Paladin paths are relative to the repository root. The trial worktree was `git worktree add --detach` outside the repository, with its own `CARGO_TARGET_DIR`; it was removed after the work and the repository tree was never modified (see "Trial method" at the end).

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

The IDs below are Phase 60's own. ADR-0066 cites Phase 59's D-07, D-08 and D-09; those are always
written here with their phase ("Phase 59 D-07") so they are not confused with this phase's IDs.

#### Version requirement (ADR-0066 decision 1)
- **D-01:** Both `rmcp` entries in the root `Cargo.toml`, the `[dependencies]` entry and the
  `[dev-dependencies]` entry, change together from `=2.1.0` to the caret requirement `"3.12"`. The
  floor is 3.12.0 and `Cargo.lock` holds the exact resolved version. The exact-pin habit ends for
  `rmcp`, so a future 3.x advisory fix is a lockfile bump, not a Paladin release. (Phase 59 D-07.)
  — **Reversibility:** costly — returning to an exact pin later means a manifest edit and a release
  for every `rmcp` patch consumers need.

#### Feature set (ADR-0066 decision 2)
- **D-02:** The `rmcp` `auth` feature stays off. The OAuth client is the surface RUSTSEC-2026-0457
  concerns and no Paladin code path needs it; the caret requirement must not become a route to
  enabling it.

#### Response-size caps (ADR-0066 decision 3)
- **D-03:** No custom Streamable HTTP client may bypass rmcp's size caps. Any code that supplies
  its own HTTP client to `rmcp`'s Streamable HTTP transport keeps rmcp's response-size limits in
  force; a hand-rolled client that reads bodies without a size cap is not allowed.

#### Enforcement (ADR-0066 decision 4)
- **D-04:** Enforcement is GATE-06 plus this phase's SEC-08 and SEC-09 tests, with no new guard
  script. GATE-06 (`scripts/check-advisory-register.sh`, built in plan 59-08) checks the locked
  version against each register row's patched range, so a lock inside a patched range is what the
  gate accepts. This phase's SEC-08 and SEC-09 tests cover the rules above. No dedicated `rmcp`
  guard is added. (Phase 59 D-09.)

#### Scope of the pin rule (ADR-0066 decision 5)
- **D-05:** The pin-policy change covers `rmcp` only; it is not a workspace-wide pin rule.
  `fastembed =7.1.0` and `ort =2.0.0-rc.13` stay exact pins and are not touched here. Their
  disposition is settled in Phase 68. (Phase 59 D-08.)

### Claude's Discretion

ADR-0066 does not decide the following. They are open to research and planning, inside the locked
decisions above and the project's security instructions:

- The complete compile-fix edit list. The milestone research compile trial found three edits
  (`ClientInfo` renamed to `ClientConfig`; `MCPClient::server_capabilities()` returning
  `Option<Arc<ServerPeerInfo>>`; the test fixture's `call_tool` returning `CallToolResponse`), and
  the roadmap says that list may be incomplete for tests and examples.
- The exact 3.12.x patch version the lock resolves to.
- The design of the SEC-08 test: the scripted server, and where and how the bound is asserted.
- The design of the SEC-09 tests, and how the client's redirect behaviour is established. The
  roadmap notes that same-origin redirect following in `rmcp` 3.6.0 is known from changelog lines
  only, which is why SEC-09 demands a test.
- Where `rmcp` error text is redacted before it is bounded.
- The wording and placement of the `MIGRATION.md` row for `server_capabilities()`.
- Whether this phase also corrects the "3.9.0 floor" wording that ROADMAP.md and REQUIREMENTS.md
  still carry (see Specific Ideas).
- Plan and wave decomposition.

### Deferred Ideas (OUT OF SCOPE)

- A dedicated `rmcp` guard. ADR-0066 adds none, and says that if one is wanted later it is a new
  gate and belongs with Phase 60.
- The disposition of the `fastembed` and `ort` exact pins: Phase 68.
- `rmcp` 4.x: a future decision of its own.

### Scope fence (from CONTEXT.md, binding)

Out of scope: enabling `auth` (D-02); a custom Streamable HTTP client or any client that reads bodies without rmcp's size caps (D-03); a new `rmcp` guard script (D-04); any change to `fastembed` / `ort` pins (D-05); a move to `rmcp` 4.x; checking that every dependency-major `MIGRATION.md` row exists (Phase 64, SEC-19; this phase writes only its own row).
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| SEC-07 | `rmcp` at 3.12.x (floor per D-01: 3.12.0; the "3.9.0" in the requirement text is superseded) with the Arsenal MCP client compiling under `clippy -D warnings`; RUSTSEC-2026-0457 and -0462 rows deleted from all three mirrored files | Complete measured edit list (section "Edit list"); lock result and transitive effects; the exact register edit set and the guard-harness fallout (section "Register retirement"); trial proved check, clippy, check-gates, deny and the retargeted harness green |
| SEC-08 | An endless response body is cut off at a bounded size, proven by a test; no custom Streamable HTTP client or `auth` feature bypasses the cap | Where the caps live and that a Paladin-built `reqwest::Client` keeps them (section "Response-size caps"); measured cut-off (16 MiB, ~58 ms); baseline red on 2.1.0 (256 MiB buffered); scripted-server design and thresholds |
| SEC-09 | A credential header is not forwarded across a redirect, proven by a test; rmcp error text is redacted before it is bounded | rmcp redirect policy read from source and measured on both versions (2.1.0 `Policy::none()`, 3.12 follows same-origin 307/308 and re-sends credentials); the decision this forces; measured unredacted and unbounded error text; helper reuse without breaking the inward rule |
</phase_requirements>

## Summary

The migration itself is small and fully enumerated. Moving both manifest entries to `"3.12"` and running `cargo update -p rmcp` resolves **rmcp 3.12.1** (not 3.12.0), because 3.12.1 was published 2026-12-02 and Cargo's MSRV-aware resolver accepts it at the workspace's 1.88. The lock gains 11 packages and updates 4 (details in "Lock effects"); nothing about `reqwest`, `http` or `schemars` moves, so the `reqwest_mcp` alias, `http = "1"` and `schemars = "1.2"` lines all still unify. A real compile trial found **exactly two library edits and seven test/example edits** (the roadmap's three-item list is incomplete; the milestone STACK.md list was essentially complete). With those edits `cargo check --workspace --all-features --all-targets`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `make check-gates`, `cargo deny check` and `cargo audit` are all green, all 18 MCP integration tests, the 4 MCP unit tests, the 60 arsenal unit tests and the 12 MCP doctests pass at 3.12.1.

The two security properties are not a "standard compile-fix plus one redirect test"; three findings from the source change the plan. (1) **The redirect behaviour regressed in rmcp, not improved**: rmcp 2.1.0's default client used `redirect::Policy::none()` (house rule already satisfied), while 3.12's default follows same-origin 307/308 up to 10 hops and **re-sends the bearer token and every custom header** on the followed hop (measured). A cross-origin redirect is stopped in both versions (measured), so SC3's literal wording holds either way, but the house rule ("credential-bearing clients do not follow redirects") only holds if Paladin supplies its own `reqwest::Client` with `Policy::none()`. (2) **The size caps live in rmcp's `impl StreamableHttpClient for reqwest::Client`, not in a transport that only rmcp can build**, and they are configurable on the transport config; so Paladin can hand rmcp its own `reqwest_mcp::Client` and the caps stay in force (measured: 16 MiB cut-off with a Paladin-built client). Only a custom `StreamableHttpClient` implementation bypasses them. This makes the strict-house-rule option compatible with D-03. (3) **Error text is unredacted and effectively unbounded today**: measured 65,843 characters of server body (including an echoed bearer token and an `sk-` key) in `ArsenalError` for a 4xx, 102,509 characters for a JSON-RPC error message. `redact_secret_patterns`, `bounded_excerpt` and `redact_credentials` in `paladin_llm::redaction` are already used from `src/infrastructure/` and `src/application/`, so the Arsenal adapters can use them with no new dependency edge.

The register retirement has one trap the CONTEXT does not mention: `tests/scripts/check-advisory-register_test.sh` builds every case from a copy of the real register and edits the two rmcp rows by id (RUSTSEC-2026-0457, -0462) and the crate by name (`set_lock rmcp ...`). Deleting the rows makes that harness exit with `HARNESS ERROR` on its first case, and `make test-shell-guards` is a step of the required `License & Dependency Policy` CI job. The harness must be retargeted in the same commit; a retargeting that passes 27 of 27 assertions was prototyped in the trial.

**Primary recommendation:** Do the lock move, the nine code edits, the three-file row deletion and the harness retarget as ONE commit (the guard is red between any two of them); then land the SEC-08/SEC-09 hardening in a second change that supplies a Paladin-built `reqwest_mcp::Client` (`Policy::none()`, `pool_max_idle_per_host(0)`) via `StreamableHttpClientTransport::with_client`, sets the three response limits explicitly, and redacts-then-bounds all `rmcp` error text at the `MCPClient` mapping boundary. Prove SEC-08 red on 2.1.0 before the lock moves (the endless body is buffered to the server's 256 MiB stop on 2.1.0).

## Architectural Responsibility Map

This is a single-process Rust library facade; the "tiers" are hexagonal layers and the external boundary.

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| MCP wire protocol, handshake, JSON-RPC framing | External SDK (`rmcp`) | Infrastructure adapter (`MCPClient` facade) | `MCPClient` is a thin facade over `rmcp::service::RunningService` (`src/infrastructure/adapters/arsenal/mcp_protocol.rs:12-16,62-65`); never hand-rolled (D-04 of Phase 12.1) |
| HTTP client policy (redirects, pooling, TLS) | Infrastructure adapter (`mcp_protocol.rs`) | External SDK default | The house rule on credential-bearing clients is Paladin policy; today it is silently delegated to rmcp's `from_config` default (`mcp_protocol.rs:208-209`). Owning it in the adapter removes the dependency on an rmcp-private function |
| Response-size caps | External SDK (`impl StreamableHttpClient for reqwest::Client`) | Infrastructure adapter sets the values | The enforcement code is rmcp's; Paladin only chooses a stock client and (recommended) pins the numbers on `StreamableHttpClientTransportConfig` |
| Error-text redaction and bounding | Infrastructure adapter (`MCPClient` error mapping) | `paladin_llm::redaction` (shared helper) | Every consumer (loader, CLI commands, execution service) embeds `ArsenalError` with `{}`; sanitising once at the mapping boundary covers all of them |
| Operator-supplied MCP URL / bearer / headers | Application config (`loader.rs`, `commands/arsenal.rs`) | Infrastructure adapter | No web route or model output selects an MCP URL (register row compensating control, checked 2026-11-20); must stay true |
| Exception-register governance | Repo governance files + shell guard | CI `License & Dependency Policy` job | `SECURITY-EXCEPTIONS.md` / `deny.toml` / `.cargo/audit.toml` mirrored by `scripts/check-advisory-register.sh` |

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `rmcp` | requirement `"3.12"`; lock resolves **3.12.1** (published 2026-12-02) [VERIFIED: trial `cargo update -p rmcp`; `rmcp-3.12.1/CHANGELOG.md:10`] | Official MCP SDK behind the Arsenal client and the in-process test server | Locked by D-01/ADR-0066; `rust-version = "1.88"` [VERIFIED: `rmcp-3.12.1/Cargo.toml`] |
| `reqwest` (alias `reqwest_mcp`) | `0.13` requirement; lock stays **0.13.4** [VERIFIED: lock diff shows no reqwest change] | The HTTP client type rmcp's transport is written against | rmcp 3.12.0 and 3.12.1 depend on `reqwest ^0.13.2` with `json`, `stream`, default features off [VERIFIED: `rmcp-3.12.0/Cargo.toml` dependency table] |
| `http` | `"1"`; lock stays 1.4.1 | `HeaderName`/`HeaderValue` for `custom_headers` | rmcp requires `http ^1` |
| `schemars` | `"1.2"`; lock stays 1.2.1 | `execute_structured` schema derivation, shared with rmcp's `server` feature | rmcp requires `schemars ^1.0`; no schemars version change in the lock diff [VERIFIED: lock diff] |

Feature set (unchanged, all names exist in 3.12.1): `[dependencies]` `client`, `transport-child-process`, `transport-streamable-http-client`, `transport-streamable-http-client-reqwest`, `reqwest`, with `default-features = false`; `[dev-dependencies]` `server`, `transport-streamable-http-server` [VERIFIED: feature table of `rmcp-3.12.1/Cargo.toml`; names identical to 2.1.0, only the internal wiring of `server`, `client-side-sse`, `server-side-http` and `transport-streamable-http-server-session` differs]. With `default-features = false`, 3.12's `chrono` (new optional default feature) and `macros` are off. `cargo tree -e features -i rmcp --all-features` in the trial lists exactly: `__reqwest, base64, client, client-side-sse, reqwest, schemars, server, server-side-http, tower, transport-async-rw, transport-child-process, transport-streamable-http-client, transport-streamable-http-client-reqwest, transport-streamable-http-server, transport-streamable-http-server-session, transport-worker, uuid` and **no `auth`**; `grep -c 'name = "oauth2"' Cargo.lock` is `0` [VERIFIED: measured in trial].

### Supporting (existing, unchanged use)
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `axum` (dev) | 0.8.4 | Scripted servers for the SEC-08/SEC-09 tests | Already the pattern in `tests/integration/mcp_streamable_http_test.rs` |
| `futures` | 0.3.31 | `stream::unfold` for an endless body | Already a dependency (`Cargo.toml:168`) |
| `paladin-llm` (`paladin_llm::redaction`) | path 0.11.1 | `redact_secret_patterns`, `redact_credentials`, `bounded_excerpt`, `RESPONSE_EXCERPT_CHAR_BUDGET` (512) | Redact-then-bound; not feature-gated (`crates/paladin-llm/src/lib.rs:109-112`) |
| `mockito` / `wiremock` (dev) | 1.7.0 / 0.6 | Existing 401 test uses mockito (`mcp_protocol.rs:526-545`) | Optional; the in-tree axum pattern is preferred because it can observe headers on two origins |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Paladin-built `reqwest_mcp::Client` with `Policy::none()` via `with_client` (recommended) | rmcp's `from_config` default (`same_origin_redirect_policy`) | Default is a one-line diff but changes behaviour: follows same-origin 307/308 and re-sends credentials; policy lives in an rmcp private fn that a future 3.x minor may change under the caret |
| `redact_secret_patterns` only | pattern pass plus exact-secret pass (`redact_credentials(text, secret)` per known secret) | Patterns miss an opaque echoed token or custom-header value (measured: token echoed without a `Bearer ` prefix is only caught by the exact pass) |

**Installation / lock command (planner):**
```bash
# Cargo.toml: both rmcp entries -> version = "3.12" (keep default-features = false and the feature arrays)
cargo update -p rmcp          # resolves 3.12.1; also updates process-wrap 9.1->11.0, nix 0.31->0.32, cfg_aliases 0.2.1->0.2.2
```
`cargo update -p rmcp --precise 3.12.0` is possible (it keeps `process-wrap` 10.x) but there is no reason to prefer it; 3.12.1 is the current patch and `process-wrap` 11 declares MSRV 1.88 [VERIFIED: `process-wrap-11.0.0/Cargo.toml`].

**Version verification:** `cargo info rmcp` reported 3.12.1 as latest (orchestrator brief); resolver output "Locking 15 packages to latest Rust 1.88 compatible versions" and `rmcp v2.1.0 -> v3.12.1` [VERIFIED: trial]. At execution time a newer 3.x may exist; `cargo update -p rmcp` takes the newest 3.x the caret allows, and SC1's "3.12.x" should be read as "at least 3.12.0, below 4".

## Package Legitimacy Audit

No new direct dependency is added; `rmcp` is already a direct dependency (official `modelcontextprotocol/rust-sdk`). The move pulls 11 new transitive crates. All were run through the seam (`gsd-tools query package-legitimacy check --ecosystem crates ...`) and the first-party names were also confirmed against the vendored `Cargo.toml` licence and `rust-version` fields.

| Package | Registry | Age | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----|-----------|-------------|---------|-------------|
| rmcp | crates.io | 20 mo | 2.7M/wk | github.com/modelcontextprotocol/rust-sdk | OK | Approved (already direct) |
| process-wrap | crates.io | 33 mo | 1.5M/wk | github.com/watchexec/process-wrap | OK | Approved (transitive; 9.1.0 to 11.0.0) |
| jiff / jiff-core / jiff-static (1.1.0) | crates.io | 33 mo | 11.5M / 8.0M / 7.3M per wk | github.com/BurntSushi/jiff | OK | Approved (new transitive; jiff 0.2.27 stays) |
| sha2 / digest / block-buffer / crypto-common / const-oid / hybrid-array (0.11 line) | crates.io | 10 yr (RustCrypto) | 14M to 38M/wk | github.com/RustCrypto/* | OK | Approved (new second major beside the 0.10 line) |
| syn 3.0.10 | crates.io | 8 yr | 79M/wk | github.com/dtolnay/syn | OK | Approved (new major beside syn 2.0.117, via `jiff-static` 1.1.0) |
| unicode-general-category | crates.io | long | 3.9M/wk | github.com/yeslogic/unicode-general-category | OK | Approved |
| nix 0.32.0, cfg_aliases 0.2.2 | crates.io | long | 22M / 21M per wk | github.com/nix-rust/nix, katharostech/cfg_aliases | OK | Approved (updates) |

**Packages removed due to SLOP verdict:** none. **Packages flagged SUS:** none. Licences of all 16 changed packages are `MIT`, `Apache-2.0` or an `OR` of them (`jiff*`: `Unlicense OR MIT`), all inside the `deny.toml` allow-list [VERIFIED: read from each vendored `Cargo.toml`]. `npm view`/`postinstall` checks do not apply (Rust). No `[ASSUMED]` package names.

## Architecture Patterns

### System Architecture Diagram

```
 operator config (arsenal.mcp_servers) ──► loader.rs / commands/arsenal.rs
        │ endpoint, bearer env var, custom headers
        ▼
 MCPStreamableHttpAdapter / MCPClient::connect_streamable_http[_with_timeout]   (mcp_protocol.rs:143-219)
        │ build_streamable_http_config  (uri, auth_header, custom_headers, [recommended: explicit size limits])
        │ [recommended] build reqwest_mcp::Client { Policy::none(), pool_max_idle_per_host(0) }
        ▼
 StreamableHttpClientTransport::with_client(client, config)  ── rmcp worker ──►  remote MCP server
        │                                                         ▲   │ 3xx? ──► returned as error; NOT followed
        │ rmcp: impl StreamableHttpClient for reqwest::Client      │   │ JSON body > 16 MiB ──► ResponseBodyTooLarge
        │   (size limits enforced HERE, per response)              │   │ error body: prefix <= 64 KiB into the error text
        ▼                                                         │   ▼
 ClientConfig::default().serve(transport)  (handshake, 30 s bound) ── ServiceError / ClientInitializeError
        │                                                         
        ▼                                                         
 map_streamable_http_connect_error / map_service_error / map_tool_result_error   (mcp_protocol.rs:352-398)
        │  [recommended] sanitize: redact (exact secrets + patterns) THEN bound (512 chars)
        ▼
 ArsenalError { AuthFailed | TransportError | ProtocolError | Timeout }
        ▼
 loader.rs:255-270 / commands/arsenal.rs  (embed with `{}`)   ArsenalExecutionService  ──► PaladinExecutionService
                                                              (already sanitizes via ToolResultFormatter::sanitize_tool_text)
```

### Recommended Project Structure (touch list only)

```
Cargo.toml                                       # both rmcp entries; stale comments
Cargo.lock                                       # cargo update -p rmcp
src/infrastructure/adapters/arsenal/mcp_protocol.rs   # 2 compile edits + (hardening) client build + sanitize helper
tests/integration/mcp_streamable_http_test.rs    # 4 compile edits + new SEC-08/SEC-09 scripted-server tests
tests/integration/mcp_stdio_test.rs              # 1 compile edit
tests/unit/mcp_protocol_test.rs                  # 1 compile edit (2 lines)
examples/arsenal_streamable_http_tools.rs        # 1 compile edit
SECURITY-EXCEPTIONS.md, deny.toml, .cargo/audit.toml          # row deletion + banner counts
tests/scripts/check-advisory-register_test.sh    # retarget off the deleted rows
MIGRATION.md (12.2, 12.1, 12.3), CHANGELOG.md [Unreleased]    # manual rows / entries
ROADMAP.md, REQUIREMENTS.md                      # "3.9.0 floor" wording (optional, discretion)
```

### Pattern 1: Hand rmcp a stock, Paladin-built reqwest client (recommended for SEC-08/SEC-09)
**What:** Build `reqwest_mcp::Client` in `MCPClient` with the policy Paladin wants and pass it to `StreamableHttpClientTransport::with_client`. The size limits are enforced inside `impl StreamableHttpClient for reqwest::Client` (`rmcp-3.12.0/src/transport/common/reqwest/streamable_http_client.rs:95,266-274,386-393,441,481-486`), so they apply to any `reqwest::Client`.
**When to use:** Always for this adapter; it reproduces rmcp 2.1.0's behaviour exactly (`rmcp-2.1.0/src/transport/common/reqwest/streamable_http_client.rs:303-309`: `pool_max_idle_per_host(0)` and `redirect(Policy::none())`) and satisfies `security.instructions.md`.
**Measured:** with exactly this client, an endless body is cut at 16 MiB (`HTTP response body exceeded the maximum size of 16777216 bytes`, server had sent 23 MiB) and a same-origin 307 is not followed (only `/mcp` hit).
```rust
// Source: rmcp-3.12.0 transport/streamable_http_client.rs:2215 (with_client), :2361-2376 (limit builders);
//         rmcp-2.1.0 transport/common/reqwest/streamable_http_client.rs:303-309 (the client rmcp used to build)
let client = reqwest_mcp::Client::builder()
    .pool_max_idle_per_host(0) // rmcp's own reason: avoids ~40 ms Delayed-ACK stalls
    .redirect(reqwest_mcp::redirect::Policy::none()) // house rule; same as every LLM adapter
    .build()
    .map_err(|e| ArsenalError::TransportError(format!("failed to build MCP HTTP client: {e}")))?;
let config = build_streamable_http_config(uri, bearer_token, custom_headers)
    .max_json_response_size(16 * 1024 * 1024)   // pin the numbers Paladin relies on (caret can move defaults)
    .max_error_response_size(64 * 1024)
    .max_sse_event_size(16 * 1024 * 1024);
let transport = StreamableHttpClientTransport::with_client(client, config);
```
Note `StreamableHttpClientTransportConfig` is `#[non_exhaustive]`; use the builder methods, never a struct literal (the existing `build_streamable_http_config` already does).

### Pattern 2: Sanitise once at the `MCPClient` mapping boundary
**What:** Replace the four `to_string()` embeddings (`mcp_protocol.rs:96,353-358,381,385,397`) with a private helper that runs exact-secret redaction, then `redact_secret_patterns`, then `bounded_excerpt(.., RESPONSE_EXCERPT_CHAR_BUDGET)`. Classify (`looks_like_auth_failure`) on the raw text first, then sanitise only what is embedded.
**Why there:** `loader.rs:255-270,313+` and `commands/arsenal.rs:271,294,355,486-494` embed the `ArsenalError` with `{}`; only the model-facing and run-error paths sanitise downstream (`tool_result_formatter.rs:280-286`, `worker.rs:154-157`).

### Pattern 3: Scripted-server tests in the existing file
Hand-rolled axum handlers on `127.0.0.1:0` with a `CancellationToken`, exactly as `spawn_malformed_fixture_server` (`tests/integration/mcp_streamable_http_test.rs:215-299`) and `spawn_silent_fixture_server` (`:307-336`) already do. A second listener on another port is a second origin (origin = scheme + host + port; rmcp's own redirect test does this at `rmcp-3.12.0/src/transport/common/reqwest/streamable_http_client.rs:924-1052`).

### Anti-Patterns to Avoid
- **A custom `StreamableHttpClient` impl, or any code that reads an MCP response body itself.** Bypasses all three limits (D-03; `rmcp-3.12.0/src/transport/streamable_http_client.rs:493-510` says custom implementations must override `post_message_with_response_limits`).
- **`#[allow(deprecated)]` on `ClientInfo`/`ServerInfo`.** The repo removed its crate-wide allows in v0.11.1; rename instead.
- **Enabling `auth` "because 3.x supports it".** Verified absent now; a future edit that adds it re-opens RUSTSEC-2026-0457 (`oauth2` would appear in `Cargo.lock`).
- **Bounding before redacting.** Slicing a secret at the budget boundary defeats both exact and JWT-shape matching (`security.instructions.md`; `crates/paladin-llm/src/redaction.rs:9-12`).
- **Hard-coding `"protocolVersion": "2025-11-25"` and calling it `LATEST`.** In 3.12 `LATEST` is `2026-07-28`; `2025-11-25` is `ProtocolVersion::LATEST_WITH_INITIALIZE` (`rmcp-3.12.0/src/model.rs:176,192-201`). A server must answer `initialize` with a version that still has an initialize handshake (`rmcp-3.12.0/src/service/client.rs:1048`), which is why the existing malformed fixture still works.

## Edit list (question 1): measured, not recalled

Trial method: apply the lock move, compile, fix, repeat, with `cargo check -p paladin-ai --all-features --all-targets --keep-going` (the first run stops at the library, so tests cannot be seen until the library compiles). Final state: `cargo check --workspace --all-features --all-targets` exit 0 (50 s warm); `cargo clippy --workspace --all-targets --all-features -- -D warnings` exit 0 (77 s warm).

| # | Site (repo path:line) | Change at 3.12.x | Class |
|---|---|---|---|
| 1 | `src/infrastructure/adapters/arsenal/mcp_protocol.rs:33` | `ClientInfo` is `#[deprecated(note = "use \`ClientConfig\` instead")]` (`rmcp-3.12.0/src/model.rs:1378-1379`); rename to `ClientConfig`; replace import `InitializeResult` with `ServerPeerInfo` | warning, fails `-D warnings` |
| 2 | `mcp_protocol.rs:64` (`RunningService<RoleClient, ClientInfo>`), `:93`, `:210` (`ClientInfo::default().serve(..)`) | same rename (4 deprecation sites in total: 33, 64, 93, 210) | warning |
| 3 | `mcp_protocol.rs:225-227` `server_capabilities()` | `RoleClient::PeerInfo = ServerPeerInfo` (`rmcp-3.12.0/src/service/client.rs:344`; was `ServerInfo` at `rmcp-2.1.0/src/service/client.rs:156`), so `peer_info()` yields `Option<Arc<ServerPeerInfo>>` (`rmcp-3.12.0/src/service.rs:1087`); return type must change | **error E0308** (public, `#[doc(hidden)]`) |
| 4 | `tests/integration/mcp_streamable_http_test.rs:29,60-61` | `ServerInfo` deprecated alias (`model.rs:1370`); use `ServerConfig` (`model.rs:1343`) in the import and in `get_info` | warning |
| 5 | `mcp_streamable_http_test.rs:85` (`call_tool` return type) and `:93-95` | `ServerHandler::call_tool` now returns `Result<CallToolResponse, McpError>` (`rmcp-3.12.0/src/handler/server.rs:617`); change the signature, add `CallToolResponse` to the import, `Ok(CallToolResult::success(..).into())` | **error E0271** |
| 6 | `mcp_streamable_http_test.rs:353` (`capabilities.server_info.name`) | `ServerPeerInfo.server_info` is `Option<Implementation>` (`model.rs:1388-1399`) | **error E0609** |
| 7 | `tests/integration/mcp_stdio_test.rs:45` | same `server_info` Option | error E0609 |
| 8 | `tests/unit/mcp_protocol_test.rs:40-41` (`name`, `version`) | same | error E0609 x2 |
| 9 | `examples/arsenal_streamable_http_tools.rs:84-89` | same; the example has no `required-features` so `--all-targets` builds it | error E0609 x2 |

Corrections to the roadmap and to PITFALLS.md: the roadmap's "three edits" (rename, `server_capabilities`, `call_tool`) misses sites 4 and 6-9, but the milestone **STACK.md table lists them correctly**; the trial found nothing beyond that table. No other file changes: `benches/` has no `rmcp` use (grep), `src/application/**`, `crates/paladin-ports/**`, `tests/integration/arsenal_execution_integration_test.rs` and `examples/arsenal_stdio_tools.rs` name `rmcp` only in comments (grep of every hit). `tests/integration/mcp_streamable_http_live_test.rs` uses only `MCPClient`.

Compiled unchanged (verified by the green check): `TokioChildProcess::new`, `ConfigureCommandExt::configure`, `StreamableHttpClientTransport::<reqwest_mcp::Client>::from_config`, `StreamableHttpClientTransportConfig::{with_uri, auth_header, custom_headers}` and the public fields `auth_header`/`custom_headers` read by the unit tests, `list_all_tools`, `call_tool` (client side still returns `CallToolResult`, `rmcp-3.12.0/src/service/client.rs:2356-2362`), `CallToolRequestParams::new(..).with_arguments(..)`, `Tool::new` / `Tool::new_with_raw`, `CallToolResult::{success, error, structured}`, `ContentBlock::{text, as_text}`, `ClientInitializeError`, `ServiceError` (still `#[non_exhaustive]`, the `other =>` arm covers new variants), the fixture's server API (`StreamableHttpServerConfig::default().with_sse_keep_alive(None).with_cancellation_token(..)`, `StreamableHttpService::new(|| Ok(..), Default::default(), config)`, `LocalSessionManager`, `ListToolsResult::with_all_items`, `PaginatedRequestParams`, `RequestContext<RoleServer>`, `ErrorData`). `legacy_session_mode` is not referenced.

Formatting: the edited test file needs `cargo fmt` (the import list and the `Ok(..).into()` line reflow); run `cargo fmt --all` before the commit.

Stale text to update in the same change (comments only, no compile effect): `Cargo.toml:14-17` (MSRV rationale blames `rmcp =2.1.0`'s `process-wrap ^9.0`; the floor is unchanged at 1.88 because rmcp 3.12 declares 1.88, `process-wrap` 11 and `sha2` 0.11 require 1.88, and `time` still needs 1.88), `Cargo.toml:104-108,117-127,133,240-246` (exact-pin and "rmcp 2.1.0" wording), `.github/workflows/ci.yml:367-372` (same MSRV rationale), `tests/integration/mcp_streamable_http_test.rs:105-108,231-236,259,486` (cite `rmcp-2.1.0` source; the `:233-235` claim that `2025-11-25` "is the same literal as `ProtocolVersion::LATEST`" is now false, it is `LATEST_WITH_INITIALIZE`). SEC-10 (a later phase) rewrites the MSRV comments again for 1.94; keep this phase's edit minimal and accurate.

## Lock effects (question 2)

`cargo update -p rmcp` in the trial: "Locking 15 packages to latest Rust 1.88 compatible versions".

| Change | Package | Note |
|---|---|---|
| updated | `rmcp` 2.1.0 to 3.12.1 | |
| updated | `process-wrap` 9.1.0 to 11.0.0 | rmcp 3.12.1 requires `process-wrap ^11` (3.12.0 required `^10`: `rmcp-3.12.1/CHANGELOG.md:30`); MSRV 1.88 |
| updated | `nix` 0.31.3 to 0.32.0, `cfg_aliases` 0.2.1 to 0.2.2 | via `process-wrap` 11 |
| added (11) | `sha2` 0.11.3, `digest` 0.11.3, `block-buffer` 0.12.1, `crypto-common` 0.2.2, `const-oid` 0.10.3, `hybrid-array` 0.4.15, `jiff` 1.1.0, `jiff-core` 1.1.0, `jiff-static` 1.1.0, `syn` 3.0.10, `unicode-general-category` 1.1.0 | second major of sha2/digest/syn/jiff beside the existing ones |
| edge removed | `rmcp` no longer depends on `chrono`; `schemars` 1.2.1 loses its `chrono` edge | see Pitfall 6 |
| unchanged | `reqwest` 0.13.4, `http` 1.4.1, `hyper`, `tokio`, `schemars` 1.2.1 (still exactly two schemars versions: 0.9.0 and 1.2.1), `base64` 0.23.1 (already present) | |

The textual `Cargo.lock` diff is ~300 lines because every dependent of a now-duplicated crate (`syn`, `digest`, `sha2`, `const-oid`, `crypto-common`, `block-buffer`, `jiff`) changes from the bare name to `name version`; review the 15-package list, not the line count.

- **Unification:** `reqwest_mcp = { package = "reqwest", version = "0.13", default-features = false }` (`Cargo.toml:128`) still unifies with rmcp's `reqwest ^0.13.2`; `http = "1"` (`:117`) with rmcp's `http ^1`; `schemars = "1.2"` (`:137`) with `^1.0` [VERIFIED: manifest tables and lock diff]. `src/infrastructure/telemetry/otel_sink.rs:445` (OTLP client reusing the alias) is unaffected (no reqwest change).
- **`deny.toml`:** `cargo deny --locked check` (cargo-deny 0.22.3, advisory DB cloned 2026-12-03 18:26 +0100, trial tree with the two rows deleted) printed `advisories ok, bans ok, licenses ok, sources ok`, exit 0. New `warning[duplicate]` entries appear for `sha2`, `digest`, `block-buffer`, `crypto-common`, `const-oid`, `jiff` (and `syn`); `multiple-versions = "warn"` (`deny.toml`, `[bans]`) so they do not fail. Six `advisory-not-detected` warnings for unmaintained rows and one yanked-crate warning (`pin-project-lite`) are unrelated to this change [VERIFIED: measured; the cause of the not-detected warnings was not investigated].
- **Advisories:** the 2026-12-03 RustSec clone lists exactly four `rmcp` advisories, with patched/unaffected ranges identical to ADR-0066 and the register (`crates/rmcp/RUSTSEC-2026-{0189,0457,0461,0462}.md`: `>= 1.4.0`; `>= 3.7.0 / < 2.0.0`; `>= 3.6.0 / < 3.0.0`; `>= 3.9.0 / < 0.2.0`). The DB has no advisory file for `process-wrap`, `jiff*`, `syn`, `digest`, `block-buffer`, `crypto-common`, `const-oid`, `hybrid-array`, `unicode-general-category`, `cfg_aliases`; the only `sha2`, `nix`, `base64` advisories are old and patched below the locked versions [VERIFIED: grep of the clone]. `cargo audit --db <clone> --no-fetch` (cargo-audit 0.23.0, trial tree with the two entries deleted from `.cargo/audit.toml`) exited 0 with 12 allowed warnings (unmaintained/unsound/yanked notices that pre-date this change, for example `scc` 2.4.0 RUSTSEC-2026-0205). So the `make security` pair (audit + deny) is green in the trial.
- **MSRV:** every changed package declares `rust-version` of 1.88 or lower (rmcp 1.88, process-wrap 11 1.88, sha2 0.11 1.88, jiff 1.85, digest/block-buffer/crypto-common/const-oid/hybrid-array 1.85, nix 1.69, syn 1.71) and the resolver selected them under the manifest's 1.88 [VERIFIED: vendored manifests; resolver message]. A real compile at 1.88 was **not** run (toolchain 1.88 not installed): the `msrv` CI job is the proof. It runs `cargo check --workspace --all-features --all-targets` (`.github/workflows/ci.yml:390`).
- **3.12.0 vs 3.12.1:** `diff -r` of the two vendored trees: the client transport files Paladin exercises are byte-identical (`transport/common/reqwest/streamable_http_client.rs`, `transport/streamable_http_client.rs`, `common/client_side_http.rs`); differences are in `async_rw.rs` (stdio oversize replies), `auth/enterprise.rs`, `client_side_sse.rs` (server retry interval kept across reconnects), `service.rs`/`service/client.rs` (stale-cache handling on auth errors, peer messaging during drain), server `Router` validation, and the `process-wrap` 10 to 11 manifest bump (`rmcp-3.12.1/CHANGELOG.md:10-30`). Nothing changes the caps or redirect policy; behavioural measurements below were taken at 3.12.1.

## Response-size caps (question 3, SEC-08, D-03)

**Where they live** [VERIFIED: source]:

| Limit | Default | Defined | Enforced in | Error |
|---|---|---|---|---|
| Complete JSON response body (success `application/json`, and JSON-RPC errors on non-2xx) | 16 MiB | `StreamableHttpResponseLimits::default` `rmcp-3.12.0/src/transport/streamable_http_client.rs:482-488`; config field `:2257`, builder `:2367`, default `:2413` | `read_bounded_body` (`common/client_side_http.rs:27-52`), called from `common/reqwest/streamable_http_client.rs:387-393` (error JSON) and `:481-486` (success JSON). Rejects early on an oversize `Content-Length`; otherwise counts streamed chunks | `StreamableHttpError::ResponseBodyTooLarge { max_size }`, Display "HTTP response body exceeded the maximum size of {max_size} bytes" (`streamable_http_client.rs:232-233`) |
| Non-JSON and unchallenged 401/403 error bodies | 64 KiB (prefix kept, rest dropped, body not drained) | `:2268`, builder `:2373` | `read_truncated_body` (`client_side_http.rs:61-78`), `reqwest/...:441` | no error; the prefix is embedded in `UnexpectedServerResponse("HTTP {status}: {body}")` (`reqwest/...:466-468`) |
| One SSE event | 16 MiB | `common/client_side_sse.rs:18`; config `:2250`, builder `:2361` | `bounded_sse_stream` (`client_side_sse.rs:144`), used at `reqwest/...:196,473` | SSE body error `EventTooLarge` |

Facts that correct the milestone research:
- **They are configurable** (three builder methods on `StreamableHttpClientTransportConfig`, `streamable_http_client.rs:2361-2376`); PITFALLS.md says "not configurable". Paladin sets none today.
- **They are enforced in `impl StreamableHttpClient for reqwest::Client`** (`reqwest/streamable_http_client.rs:95`), selected by the transport's client type parameter, not by who builds the client. `from_config` (`:573-575`) only chooses the default client; `with_client` (`streamable_http_client.rs:2215`) accepts any `reqwest::Client`. The transport docs state the built-in reqwest and Unix-socket clients enforce the limits and a custom `StreamableHttpClient` must override `post_message_with_response_limits` (`:493-510`, `:553-572`). So the brief's premise "Paladin hands rmcp its own `reqwest_mcp::Client`" is not true today (`mcp_protocol.rs:208-209` only names the type; rmcp builds the client), but it can be made true safely: **measured** with a Paladin-built `reqwest_mcp::Client`, the cap fired identically.
- **Compressed responses:** limits count decompressed bytes yielded by reqwest (doc comment `:465-466`); `cargo tree -e features -i reqwest@0.13.4 --all-features` in the trial shows the unified feature set is exactly `json`, `rustls` (aws-lc-rs) and `stream`, with no `gzip`, `brotli` or `deflate`, so Paladin's client does not negotiate compression and the decompression subtlety does not arise today [VERIFIED: measured].
- **They are size limits, not time limits** (`:507`). A trickling server is bounded only by `STREAMABLE_HTTP_HANDSHAKE_TIMEOUT` (30 s, `mcp_protocol.rs:52`) during connect and by the execution-layer timeouts afterwards. Residual, not in this phase.
- **They do not bound an endless stream of small SSE events** (each event is bounded; the stream is not). Out of scope; noted.
- **The cap was absent in 2.1.0**: no `max_json_response_size`, `ResponseBodyTooLarge` or `read_bounded` anywhere in `rmcp-2.1.0/src/transport` [VERIFIED: grep, empty].

**Measured** (trial, rmcp 3.12.1, scripted axum server, `Content-Type: application/json`, chunked, 64 KiB chunks of spaces, server hard stop at 256 MiB):

| Scenario | Result |
|---|---|
| 3.12.1, `from_config` client, endless `initialize` response | `ArsenalError::ProtocolError("MCP handshake failed: Send message error Transport [...] error: HTTP response body exceeded the maximum size of 16777216 bytes, when send initialize request")` in 58 ms; server had written 21 MiB |
| 3.12.1, endless response to `tools/list` after a valid handshake | `ArsenalError::TransportError("Transport [...] error: HTTP response body exceeded the maximum size of 16777216 bytes")` in 32 ms; server had written 29 MiB |
| 3.12.1, Paladin-built `reqwest_mcp::Client` via `with_client` | same 16777216-byte error; server had written 23 MiB |
| **2.1.0 baseline** (same server, `MCPClient` unchanged) | no cap: server wrote the full 268,435,456 bytes (256 MiB) in 2.4 s, then `ProtocolError("MCP handshake failed: connection closed: initialize response")` |

So the size of what a hostile server manages to write before the cut is 21 to 29 MiB (16 MiB cap plus kernel/socket buffering). A test should assert `bytes_sent < 64 MiB` (4 x the cap) with a server hard stop of 256 MiB: that is 2x headroom over the worst observation and, on 2.1.0, fails by 4x. The handshake path maps to `ProtocolError`, the post-handshake path to `TransportError` (both measured), and the text always contains the substring `exceeded the maximum size of 16777216 bytes`. A typed match is not available through `ArsenalError`; asserting on that substring is the practical option and the Display string is an rmcp `#[error]` attribute.

**Test design for SEC-08** (planner): (1) endless body on `initialize` (handshake path), (2) valid `initialize` + `notifications/initialized` then endless on `tools/list` or `tools/call` (copy `handle_malformed_request`, `:215-274`, answering `initialize` with `"protocolVersion": "2025-11-25"`), (3) oversize `Content-Length` rejected without reading (`content-length: 1073741824` with a body that never arrives; proves the early-reject path), and optionally (4) a non-2xx JSON error with an endless body. Each runs in under 100 ms. Wrap the connect in `tokio::time::timeout(Duration::from_secs(30), ..)` and give the server stream a 256 MiB stop so a regression fails quickly instead of exhausting memory. This test **is** the D-03/SC2 guard: any future custom client that lacks the cap makes it fail. Per D-04 no source-scan guard is added.

**Verification commands for SC2's "no custom client, no `auth`"** (run at verification time, not a new gate): `cargo tree -e features -i rmcp --all-features | grep -c 'feature "auth'` must print `0`; `grep -c 'name = "oauth2"' Cargo.lock` must print `0`; `grep -rn "impl.*StreamableHttpClient\b" src crates tests examples` must print nothing. Measured today in the trial: 0 and 0 (the third is a plain grep to run at the end).

## Redirect behaviour (question 4, SEC-09)

**Who decides:** the `reqwest::Client` that rmcp is given. rmcp contains no redirect logic of its own beyond building a default client with a policy; the transport simply calls `.send()` and treats a 3xx as a non-success response.
- 2.1.0 `default_http_client()` (`rmcp-2.1.0/.../reqwest/streamable_http_client.rs:303-309`): `pool_max_idle_per_host(0)` and **`redirect(Policy::none())`**, documented "so caller-supplied custom headers cannot be replayed to a redirect target".
- 3.12.x `default_http_client()` (`rmcp-3.12.0/.../reqwest/streamable_http_client.rs:584-590`) with `same_origin_redirect_policy()` (`:607-633`): follows only 307/308 whose origin equals the **first** request's origin, up to 10 hops (`MAX_REDIRECTS = 10`, `:594`), `attempt.stop()` for everything else (301/302/303 and any cross-origin), logging followed hops at `debug` with paths only. reqwest then re-sends the request headers on a followed hop; the policy does not strip any (measured below).
- Does anything in rmcp re-issue a redirected request itself? No. A stopped 3xx surfaces as `UnexpectedServerResponse("HTTP 307 Temporary Redirect: <body prefix>")` (`reqwest/...:466-468`), which `connect_streamable_http` reports as `ProtocolError("MCP handshake failed: ... unexpected server response: HTTP 307 Temporary Redirect: , when send initialize request")` (measured).
- **What Paladin sets today:** nothing. `build_streamable_http_config` (`mcp_protocol.rs:330-346`) sets uri, bearer and custom headers; `from_config` (`:209`) supplies rmcp's default. So at 2.1.0 Paladin complied with the house rule by inheritance; at 3.12 it silently stops complying. The house rule ("HTTP clients sending a credential header do not follow redirects", `security.instructions.md`, repeated by every LLM adapter's `Policy::none()`) is therefore a decision, not a given.

**Measured** (trial; origin A returns `307 Location: <origin B>/capture` or `307 Location: /v2/mcp`; client carries `Authorization: Bearer ...` and `X-Api-Key: ...`):

| Case | 2.1.0 | 3.12.1 `from_config` default | 3.12.1 Paladin `Policy::none()` client |
|---|---|---|---|
| cross-origin 307 | A sees both headers; B sees 0 requests; handshake error | identical | not run (policy is `none`; same outcome by construction) |
| same-origin 307 | not followed (only `/mcp` hit) | **followed**: `/v2/mcp` receives `Authorization: Bearer ...` **and** `X-Api-Key: ...` | not followed (only `/mcp` hit) |

**The decision the planner must take** (flagged as Open Question 1 for owner confirmation):
- **Option B (recommended): Paladin builds the client with `Policy::none()`** (Pattern 1). Zero behaviour change from 2.1.0, literal house-rule compliance, independent of rmcp's private policy under a caret that can move, caps unaffected (measured). Cost: ~10 lines and one new failure mode in `build()` (mapped to `ArsenalError`, no `expect`). Compatible with D-03 ("any code that supplies its own HTTP client ... keeps rmcp's response-size limits") and with SC2 read as "no custom `StreamableHttpClient` implementation"; it is **not** compatible with a reading of SC2 that forbids Paladin from constructing any HTTP client, so the owner should confirm that reading.
- **Option A: keep `from_config`.** One-line diff; SC3's literal text (cross-origin) is met, and rmcp itself tests the cross-origin case. Costs: a deliberate deviation from `security.instructions.md` (same-origin 307/308 followed, credentials re-sent, session id re-sent) that needs an explicit review entry, and Paladin's tests then pin rmcp's private policy.

**What a test must observe** (works under both options for the cross-origin leg): two `127.0.0.1:0` listeners (different ports are different origins). Origin A answers every POST with `307` (also loop 301/302/303/308) and records the request headers; origin B records every request. Drive `MCPClient::connect_streamable_http(&A, Some(token), Some(custom_headers))`. Assert, in this order: (i) A **did** receive `Authorization: Bearer <token>` and the custom header (otherwise the negative is vacuous); (ii) B received **zero** requests (stronger than "no header": covers a future change that forwards something else); (iii) `connect` returned `Err` and its text contains `307`; (iv) the token and header value do not appear in the error text (couples to the redaction test). Add the same-origin case with the expected outcome of the chosen option (B: `/v2/mcp` never hit; A: hit, and the test documents that credentials are re-sent). rmcp's own equivalent is `default_http_client_does_not_leak_custom_headers_to_redirect_target` (`rmcp-3.12.0/.../reqwest/streamable_http_client.rs:924-1052`).

## Error text path and redaction (question 5, SEC-09 second half)

**Path today** [VERIFIED: read + measured]:
- Handshake: `ClientConfig::default().serve(transport)` error to `map_streamable_http_connect_error` (`mcp_protocol.rs:352-359`): `msg = e.to_string()`, then `AuthFailed(msg)` if `looks_like_auth_failure(&msg)` else `ProtocolError("MCP handshake failed: {msg}")`. Stdio: `ProtocolError(format!("MCP handshake failed: {e}"))` at `:96`; spawn error `:91`.
- Post-handshake: `map_service_error` (`:378-387`): `TransportSend(err) => TransportError(err.to_string())`, `other => ProtocolError(other.to_string())`; tool-reported errors surface the server text via `map_tool_result_error` (`:391-398`, `t.text.clone()`, no bound).
- Consumers: `loader.rs:255-270` and `:313+`, `commands/arsenal.rs:271,294,355,486-494` embed the error with `{}` and neither bound nor redact. Only downstream paths sanitise: `ToolResultFormatter::sanitize_tool_text` (`tool_result_formatter.rs:280-286`, `pub(crate)`, redact then `bounded_excerpt` at 512 chars) and `bounded_run_error` (`worker.rs:154-157`).
- rmcp's own bound: error-body prefix of at most 64 KiB (above); JSON-RPC error text up to the 16 MiB JSON cap; the unparseable-JSON preview is short (`json_rpc_body_preview`, measured 637-char message). Redaction: none.

**Measured** (trial, 3.12.1, bearer `bearer-secret-456` configured; body `upstream rejected Bearer bearer-secret-456 key=abcd1234 sk-live-ZZZZ` plus 100 KiB of padding):

| Server reply | `ArsenalError` variant | Length | Token echoed? `sk-` echoed? |
|---|---|---|---|
| 400 / 404 `text/plain` | `ProtocolError` | 65,843 / 65,841 | yes / yes |
| 401 / 403 without `WWW-Authenticate` | `AuthFailed` | 65,829 / 65,826 | yes / yes |
| 500 `text/plain` | `ProtocolError` | 265 | no (5xx is body-free since 3.8.0: `HTTP 500`) |
| 200 `application/json` unparseable | `ProtocolError` | 637 | yes / yes (preview) |
| 200 / 400 JSON-RPC error whose `message` carries the token | `ProtocolError` | 102,509 | yes / no (the `sk-` string was not in that message) |
| 2.1.0, 500 with a 100 KiB body | `ProtocolError` | 102,790 | yes / yes |

The existing tests pass at 3.12.1: `connect_streamable_http_maps_401_to_auth_failed` (mockito, empty 401 body, text contains `401`) and the fixture 401-with-challenge tests (`AuthFailed`). Also note `looks_like_auth_failure` runs on raw server text, so any 4xx body containing the substring `auth` is classified `AuthFailed` regardless of status; this is pre-existing, out of scope, and the reason to classify on the raw text and sanitise afterwards (the typed alternative `ServiceError::is_authorization_required()` / `auth_challenge()` exists, `rmcp-3.12.0/src/service.rs:110-139`).

**The helper is reachable without breaking the inward rule.** `paladin-llm` is a normal, non-optional dependency of the root crate (`Cargo.toml:38`); `crates/paladin-llm/src/redaction.rs` is crate-level and not feature-gated (`lib.rs:109-112`). The root crate already calls it from `src/infrastructure/adapters/arsenal/tool_result_formatter.rs:281-285`, from `src/application/services/run/worker.rs:155-156` and `src/application/services/run/webhook/service.rs:480-481`. Exposed API: `redact_secret_patterns(&str) -> String` (Bearer / `sk-` / `AKIA` / `key=` / `token=` / JWT triples), `redact_credentials(&str, api_key: &str) -> String` (exact replace of one known secret, then the patterns; an empty key means patterns only), `bounded_excerpt(&str, budget_chars) -> String` (char-boundary safe), `diagnostic_excerpt(body, api_key)`, `RESPONSE_EXCERPT_CHAR_BUDGET = 512` (`redaction.rs:21,56,139,173,247`). `CREDENTIAL_PLACEHOLDER` is `pub(crate)` there; tests must assert on `[REDACTED]` as a literal or, better, on the secret's absence. No option beyond "call it from `mcp_protocol.rs`" is needed; the alternative of reusing `ToolResultFormatter::sanitize_tool_text` (same directory, `pub(crate)`) is workable for pattern-only redaction but cannot do exact-secret redaction.

**Design recommendation:** one private `fn sanitize_remote_text(text: &str, secrets: &[&str]) -> String` in `mcp_protocol.rs`: for each non-empty secret `redact_credentials(&acc, secret)` (exact then patterns), then `bounded_excerpt(&redacted, RESPONSE_EXCERPT_CHAR_BUDGET)`. Apply at lines 96, 353-358, 381, 385, 397. The secrets are the bearer token and each custom-header value known at connect time; for post-handshake errors `MCPClient` needs to carry them (e.g. `Vec<Zeroizing<String>>`, no `Debug` derive; `zeroize` is already a dependency, `mcp_streamable_http_adapter.rs:39`). If carrying secrets in `MCPClient` is judged too invasive, the fallback is patterns-only plus the downstream sanitisers; document the gap that an opaque echoed header value is then not caught. Redact-before-bound test: plant the configured token so it **straddles character 512** (e.g. 505 filler characters then the token) and assert that no 8-character prefix of the token survives; a bound-then-redact implementation leaks the 7-character prefix because the exact match no longer fits.

## Test harness (question 6)

- **Existing fixture** (`tests/integration/mcp_streamable_http_test.rs`): `spawn_fixture_server` (bearer-gated `StreamableHttpService`, `:178-206`), `spawn_malformed_fixture_server` (`:215-299`; valid `initialize`, 202 for `notifications/initialized`, truncated `text/plain` otherwise), `spawn_silent_fixture_server` (`:307-336`). Each returns `(uri, CancellationToken)`; tests call `ct.cancel()` last. The rmcp-built service cannot emit an endless or redirecting reply by construction (file comment `:301-306`), so SEC-08/SEC-09 use hand-rolled axum handlers, as the two failure fixtures do. `axum` 0.8.4, `tokio_util::sync::CancellationToken`, `futures` and `bytes` are available (`Cargo.toml:168,169,256`).
- **Server-side API at 3.12:** unchanged except `call_tool`'s return type and the `ServerInfo` rename (edit list items 4-5). `StreamableHttpServerConfig::default().with_sse_keep_alive(None).with_cancellation_token(..)` and `LocalSessionManager` compile and behave: all 8 `streamable_http_*` tests (round trip, three rejected-token shapes, unknown tool, bad arguments, malformed `tools/list`, 200 ms handshake timeout) pass at 3.12.1 [VERIFIED: measured, `18 passed; 0 failed; 1 ignored` for `integration::mcp_`].
- **Gating and how they run:** `tests/lib.rs:61` `pub mod integration;`; `tests/integration/mod.rs:58-60` declares `mcp_stdio_test`, `mcp_streamable_http_live_test` (`#[ignore]`, needs `ETHERSCAN_API_KEY`) and `mcp_streamable_http_test` with **no cfg gate**, so no feature is needed: `cargo test -p paladin-ai --test lib -- integration::mcp_ --test-threads=1`. Unit-level: `cargo test -p paladin-ai --test unit mcp_protocol` (`tests/unit/mod.rs:18`, `[[test]] name = "unit"`) and `cargo test -p paladin-ai --lib arsenal::` (the `#[cfg(test)]` module in `mcp_protocol.rs`). The stdio tests need `python3` (`tests/mcp_test_server.py`). In CI the suite runs in the `integration-tests` job (`.github/workflows/ci.yml:648`, step at `:793`: `cargo test --workspace --features integration-tests --verbose -- --test-threads=1`) and is counted by the `coverage` job (`ci.yml:1472`); `make test` is `--lib --bins` only, `make test-all` goes through `scripts/run_integration_tests.sh`. Keep new tests inside `mcp_streamable_http_test.rs` and in `mcp_protocol.rs`'s `mod tests`: a new file under `tests/integration/` also needs a row in `docs/src/appendix/integration-tests.md` (table at line 52-54; no guard enforces it).
- **Runtime behaviour changes seen in the existing tests at 3.12.1:** the python mock server logs `initialize` with `clientInfo {name: rmcp, version: 3.12.1}` and `protocolVersion 2026-07-28`; it answers `2025-11-25` and the client accepts it. These are wire-visible changes for operators (see MIGRATION 12.1). The 3.11.0 changelog line "reject unadvertised capability methods by default" did not break either fixture (both advertise `tools`).

## Register retirement and the guard (question 7)

Edit set, measured in the trial (guard output `✅ 21 register row(s) checked against 21 deny.toml and 12 .cargo/audit.toml ignore entries; all clauses satisfied.`):

| File | Delete / change |
|---|---|
| `SECURITY-EXCEPTIONS.md` | the two `[[exception]]` blocks at lines 242-256 (RUSTSEC-2026-0457) and 257-271 (RUSTSEC-2026-0462); banner counts: line 16 "exactly the fourteen" to "twelve", line 48 heading "twenty-three" to "twenty-one", line 50 "Fourteen vulnerability-class" to "Twelve" (nine unmaintained unchanged); append a dated count note in the file's existing style before `<!-- BEGIN MACHINE-READABLE REGISTER -->` (line 105): "21 rows, 21 `deny.toml` entries, 12 `.cargo/audit.toml` entries". Historic prose at lines 78 and 88 mentions the rows and should stay as history |
| `deny.toml` | lines 127-128 (the two ignore entries with their trailing comments) |
| `.cargo/audit.toml` | comment blocks at lines 52-58 (both rmcp paragraphs and the trailing `#`) and entries at lines 77-78 |
| `tests/scripts/check-advisory-register_test.sh` | **mandatory** retarget (below) |

- **What the guard does when the lock is inside a row's patched range** [VERIFIED: measured]: with the lock moved and the rows present it fails `CLAUSE4_PATCHED: row RUSTSEC-2026-0457 crate rmcp locked ['3.12.1'] is inside patched/unaffected ['>= 3.7.0', '< 2.0.0']; delete the row in the commit that moves the lock.` and the same for -0462. With the rows deleted from the register but a stale suppression left in a TOML file it would fail `CLAUSE2_UNCOVERED`; a row without a suppression fails `CLAUSE2_STALE_ROW`. Hence one atomic change. Conversely, deleting the rows while the lock stays 2.1.0 turns `cargo audit`/`cargo deny` red.
- **Harness fallout** (`tests/scripts/check-advisory-register_test.sh`, run by `make test-shell-guards`, which is a step of the required `License & Dependency Policy` job, `ci.yml:255`): it copies the real register (`make_tree`, `:60-66`) and edits rows by id and the lock by crate name: `set_field RUSTSEC-2026-0457 ...` (lines 206-228, 257-282, 295-299, 334), `RUSTSEC-2026-0462` (283), `set_lock rmcp 3.12.0 / 1.9.0 / 3.x.0` (237, 252, 267). After deletion the first case exits `HARNESS ERROR: set_field RUSTSEC-2026-0457 review_date failed` (measured). Prototype that passes **27/27** (measured): RUSTSEC-2026-0457 to RUSTSEC-2026-0187 (`lopdf`, review 2027-07-15, patched `>= 0.42.0`), RUSTSEC-2026-0462 to RUSTSEC-2026-0194 (`quick-xml`, 2027-06-30), `set_lock rmcp 3.12.0` to `set_lock lopdf 0.42.0` (case renamed `patched-lopdf`), `set_lock rmcp 3.x.0` to `set_lock lopdf 3.x.0`, and the "locked inside unaffected" case rewritten to inject the range (`set_field RUSTSEC-2026-0187 unaffected '["< 0.30.0"]'` then `set_lock lopdf 0.29.0`) because no surviving long-lived row has a non-empty `unaffected` (the rows that do, `libsqlite3-sys` 0459 and `zip` 0545, are retired by Phases 63 and 64 and would break this harness again). Choose rows retired last (lopdf 0187, quick-xml 0194/0195, the unmaintained class) so later phases do not repeat this.
- **Other places that list or count the rows:** nothing else in the repo names RUSTSEC-2026-0457/-0462 outside the three files, the harness and `.planning/` (grep of `.github`, `docs`, `README.md`, `Makefile`, `scripts`, `tests/scripts`, `crates`, `src`). `make check-gates` (14 offline guards) is green in the trial with the edits applied (25 s). No CHANGELOG or Rust test reads the counts.
- **RUSTSEC-2026-0189 and -0461** are not in any register file or manifest; they are referenced only by ADR-0066 and `.planning/`. Nothing to touch; the 2026-12-03 DB confirms 3.12.x is outside both (`>= 1.4.0`, and `>= 3.6.0`).
- **Dates:** rows are dated 2027-01-15 and warn from 2026-12-16; deleting them removes the calendar risk.

## MIGRATION.md, CHANGELOG and the other release gates (question 8)

- **MIGRATION.md structure** (open part, section 12): 12.1 Behavioral changes (line 11-13), 12.2 Rust API changes (register table with header `| Crate | Type / Trait | Change | Mitigation | Deliberate-breaking? | Req |`, lines 15-23, currently no rows), 12.3 Toolchain & dependencies (line 24), 12.7 Deprecations, 12.8 Upgrade checklist. The `server_capabilities()` row goes in **12.2**, the dependency major in **12.3**, the wire-visible changes in **12.1**, and a one-line step in **12.8**.
- **Row format and the gate:** prior 12.2-style rows are prose-heavy (see section 10.2). `scripts/check-migration-allowlist.sh` reads only `Y` rows of 12.2 and requires each `crate | type` pair to have a matching `[[entry]]` in `.cargo/semver-checks-allowlist.toml` (currently empty), in both directions. Because `MCPClient` is `#[doc(hidden)]` and the public-API baseline `.project/current-exports.txt` contains no `MCPClient` method and zero occurrences of `rmcp` (grep: 0; only `register_client(.., Arc<MCPClient>)` at line 116, `mcp_protocol` module at 7714 and `connect(&self) -> Result<MCPClient, ..>` at 7735), `cargo-semver-checks` cannot see this break, so a `Y` row would have no allowlist counterpart and fail the set-equality gate. **Write the row with `Deliberate-breaking? = N`** and put the reason in the cell ("`#[doc(hidden)]`, invisible to `cargo-semver-checks` and the API-surface snapshot; manual row, SEC-07"). Do not add an allowlist entry.
- **Suggested row content:** Crate `paladin-ai`; Type `MCPClient::server_capabilities()` (`infrastructure::adapters::arsenal::mcp_protocol`, `#[doc(hidden)]`); Change: return type `Option<Arc<rmcp::model::InitializeResult>>` becomes `Option<Arc<rmcp::model::ServerPeerInfo>>` because `rmcp` 3 types `RoleClient::PeerInfo` as `ServerPeerInfo`, whose `server_info` is `Option<Implementation>` (was a required `Implementation`); Mitigation: callers read `caps.server_info.as_ref()` (`ServerPeerInfo` implements `From<InitializeResult>`, `rmcp-3.12.0/src/model.rs:1429`); Req SEC-07. Mention that `ClientInfo` is no longer used in the signature of any public item (it is the type of a private field).
- **12.3 text:** `rmcp` `=2.1.0` to `"3.12"` (lock 3.12.1), consumers may resolve any 3.x at or above 3.12.0 (ADR-0066); `auth` stays off; new transitive packages (list above); `schemars` no longer receives `chrono04` via rmcp (Pitfall 6); the MSRV floor stays 1.88 (rmcp 3.12 declares 1.88). Do not claim anything about SEC-10's 1.94.
- **12.1 text (behavioural):** responses over 16 MiB are now errors (default `max_json_response_size`; pinned if Pattern 1 is adopted); the client's `initialize` now advertises protocol `2026-07-28` and client identity `rmcp 3.12.x` (measured against the python mock); with Option B redirect handling is unchanged from v0.11.1, with Option A same-origin 307/308 are followed and credentials re-sent; MCP error text in `ArsenalError` is now redacted and truncated to 512 characters.
- **`make api-surface` / semver:** `scripts/check-api-surface.sh` diffs `cargo public-api` output against `.project/current-exports.txt`; with no `rmcp` text and no `MCPClient` members in the baseline, no diff is expected. **Not run**: it needs the pinned `nightly-2026-09-20` (installed) but a from-scratch rustdoc build was outside the time box. Run `make api-surface` once during execution; if it shows a diff, refresh with `make api-surface-update` plus a CHANGELOG line (project rule).
- **CHANGELOG:** `[Unreleased]` has `### Added / ### Changed` and a `### Security` convention (see v0.11.1 `### Security`). Add under **Security** the closure of RUSTSEC-2026-0457 and -0462 (rows deleted, `rmcp` 3.12), the bounded response (SEC-08) and credential-redirect/redaction guarantees (SEC-09); under **Changed** the `rmcp` major, the `server_capabilities()` type and any behaviour listed under 12.1. Only the root `CHANGELOG.md` is touched (only `paladin-ai` changes; `check-changelogs` needs no new file).
- **Docs wording:** `.planning/ROADMAP.md:381` ("a 3.9.0 floor") and `.planning/REQUIREMENTS.md:41` ("floor 3.9.0") disagree with D-01/ADR-0066 (3.12.0); `59-VERIFICATION.md:108` already flags it. Correcting both in this phase is a documentation edit inside the discretion list; recommended.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Bounding an MCP HTTP response | A body reader or a custom `StreamableHttpClient` | rmcp's `impl StreamableHttpClient for reqwest::Client` limits, set on `StreamableHttpClientTransportConfig` | The three limits, early `Content-Length` reject, decompressed counting and SSE-event bounding are already implemented and tested upstream |
| Redirect policy | A manual redirect loop or header stripping | `reqwest_mcp::redirect::Policy::none()` on a stock `reqwest_mcp::Client` | House pattern in every LLM adapter; rmcp's stopped 3xx surfaces as a clean error |
| Credential redaction | A new regex or substring scrubber | `paladin_llm::redaction::{redact_credentials, redact_secret_patterns, bounded_excerpt}` | Char-boundary-safe, tested, word-boundary guarded; the ordering rule is documented there |
| MCP server for tests | A real MCP server process for the cap/redirect cases | hand-rolled axum handlers beside `spawn_malformed_fixture_server` | rmcp's own server cannot emit an endless or redirecting reply; the pattern exists |
| Register/guard maintenance | A new `rmcp` guard script | GATE-06 + the SEC-08/SEC-09 tests (D-04) | Locked |

**Key insight:** every property this phase must prove is enforced by code that already exists (rmcp's limits, reqwest's redirect policy, `paladin_llm::redaction`). The work is choosing which client Paladin hands to rmcp, wiring the existing sanitiser, and proving each property with a hostile scripted server.

## Common Pitfalls

### Pitfall 1: The register guard goes red between half-finished steps
**What goes wrong:** moving the lock first, or deleting rows first, fails `check-advisory-register` (CLAUSE4/CLAUSE2) or `make security`.
**How to avoid:** a single commit containing manifest, lock, nine code edits, three-file deletion, harness retarget and banner counts; run `make check-gates`, `make test-shell-guards`, `cargo deny check`, `cargo audit` before committing.
**Warning signs:** `CLAUSE4_PATCHED`, `CLAUSE2_UNCOVERED`, `CLAUSE2_STALE_ROW`, or `HARNESS ERROR: set_field RUSTSEC-2026-0457`.

### Pitfall 2: The regression harness is silently coupled to the rows being deleted
**What goes wrong:** `tests/scripts/check-advisory-register_test.sh` exits 2 on its first case once the rows are gone, in a required CI job.
**How to avoid:** retarget as in "Register retirement" (27/27 prototype), choose long-lived rows, inject `unaffected` rather than depending on a real one.

### Pitfall 3: Same-origin redirects now carry credentials if the rmcp default is kept
**What goes wrong:** `from_config` at 3.12 follows same-origin 307/308 and re-sends `Authorization`, custom headers and the session id (measured), a silent change from 2.1.0.
**How to avoid:** decide Option A vs B explicitly (Open Question 1) and pin the choice with the same-origin test.

### Pitfall 4: A thin cap assertion that cannot fail
**What goes wrong:** asserting only `result.is_err()` passes on 2.1.0 too (it fails with "connection closed" after buffering 256 MiB).
**How to avoid:** assert the error text contains `exceeded the maximum size of 16777216 bytes` AND the server's written-bytes counter is below 64 MiB, with a 256 MiB server stop; prove red on 2.1.0 first.

### Pitfall 5: A redirect negative test that is vacuous
**What goes wrong:** "B received no credential" passes if A never got one either.
**How to avoid:** assert A received both credentials first, then assert B received zero requests.

### Pitfall 6: Consumers lose `schemars/chrono04`
**What goes wrong:** rmcp 2.1.0 enabled schemars' `chrono04` feature, so `schemars::JsonSchema` was implemented for `chrono` types in every build that included rmcp; 3.12 with `default-features = false` does not (lock diff: `schemars 1.2.1` lost its `chrono` edge; rmcp's `chrono = ["dep:chrono", "schemars?/chrono04"]` feature is off). Paladin's own build is unaffected (the workspace compiles and clippy passes, so no first-party schema type depends on it), but `execute_structured::<T>` consumers whose `T` embeds `chrono` types would stop compiling.
**How to avoid:** record it under MIGRATION 12.3 with the remedy (`schemars = { version = "1.2", features = ["chrono04"] }` in the consumer). No code change here.

### Pitfall 7: Hard-coded protocol version in the scripted servers
**What goes wrong:** a new scripted server that answers `initialize` with the client's `2026-07-28`, or with a made-up version, is rejected (`service/client.rs:1048`).
**How to avoid:** answer `"protocolVersion": "2025-11-25"` (`LATEST_WITH_INITIALIZE`) and fix the stale "same literal as `LATEST`" comment (`mcp_streamable_http_test.rs:231-236`).

### Pitfall 8: Redacting after bounding, or only by pattern
**What goes wrong:** a secret straddling the 512-character budget leaks its prefix; an opaque echoed header value passes the pattern pass untouched.
**How to avoid:** exact-secret pass then patterns then bound; the straddle test in "Error text path".

### Pitfall 9: Caret drift
**What goes wrong:** `cargo update -p rmcp` can move to a 3.x that changes a default (limit, redirect policy) or deprecates another alias, and `-D warnings` fails CI at update time.
**How to avoid:** set the three limits explicitly and own the client (Pattern 1); keep the SEC-08/SEC-09 tests as the tripwire; run clippy after every `cargo update -p rmcp`.

## Code Examples

### Scripted endless-body server (SEC-08)
```rust
// Pattern: tests/integration/mcp_streamable_http_test.rs:215-299 (hand-rolled axum handler, ephemeral port,
// CancellationToken). Measured in the trial; the hard stop makes a regression fail fast instead of OOM.
const CHUNK: usize = 64 * 1024;
const SERVER_HARD_STOP: usize = 256 * 1024 * 1024;
fn endless_json_body(sent: Arc<AtomicUsize>) -> Body {
    Body::from_stream(futures::stream::unfold(sent, |sent| async move {
        if sent.load(Ordering::SeqCst) >= SERVER_HARD_STOP { return None; }
        sent.fetch_add(CHUNK, Ordering::SeqCst);
        Some((Ok::<_, std::io::Error>(Bytes::from(vec![b' '; CHUNK])), sent))
    }))
}
// handler: Response::builder().status(200).header(CONTENT_TYPE, "application/json").body(endless_json_body(sent))
// assert: Err(..) with text containing "exceeded the maximum size of 16777216 bytes"; sent < 64 MiB
```

### Two-origin credential test (SEC-09)
```rust
// Origin A: every POST -> 307 Location: http://<B>/capture, recording headers.  Origin B: records every request.
// Measured result under 2.1.0, 3.12.1 default and a Policy::none() client: A saw
//   authorization = "Bearer <token>", x-api-key = "<value>"; B saw 0 requests.
let r = MCPClient::connect_streamable_http(&format!("http://{a}/mcp"), Some(TOKEN), Some(custom_headers)).await;
assert!(a_seen.lock().await.iter().any(|h| h.get("authorization").is_some() && h.get("x-api-key").is_some()));
assert_eq!(b_seen.lock().await.len(), 0);
let text = r.err().expect("redirect must fail the handshake").to_string();
assert!(text.contains("307") && !text.contains(TOKEN) && !text.contains(CUSTOM_VALUE));
```

### Compile edits (all measured green)
```rust
// mcp_protocol.rs
use rmcp::model::{CallToolRequestParams, CallToolResult, ClientConfig, ServerPeerInfo, Tool};
running: RunningService<RoleClient, ClientConfig>,
let running = ClientConfig::default().serve(transport).await ...
pub fn server_capabilities(&self) -> Option<Arc<ServerPeerInfo>> { self.running.peer_info() }
// tests / example
let server_info = capabilities.server_info.as_ref().expect("server identity populated after handshake");
// fixture
fn get_info(&self) -> ServerConfig { ServerConfig::new(ServerCapabilities::builder().enable_tools().build()) ... }
async fn call_tool(..) -> Result<CallToolResponse, McpError> { .. Ok(CallToolResult::success(vec![..]).into()) }
```

## State of the Art

| Old Approach (2.1.0) | Current (3.12.x) | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Default client `Policy::none()` | Default client follows same-origin 307/308 (<= 10 hops), stops everything else | 3.6.0 (`CHANGELOG.md:143`), logging 3.9.0 | Behaviour change for credential-bearing clients; decision required |
| No response bound | 16 MiB JSON / 16 MiB SSE event / 64 KiB error prefix, configurable on the transport config | advisory says patched `>= 3.9.0`; the changelog lists "bound buffered Streamable HTTP responses (#1246)" under 3.11.0 (the two dates were not reconciled; the 3.12.x source is what was measured) | Closes RUSTSEC-2026-0462 |
| `ClientInfo` / `ServerInfo` aliases | `ClientConfig` / `ServerConfig` added and the old names `#[deprecated]` | 3.4.0 (`CHANGELOG.md` #1266, #1156) | `-D warnings` failures |
| `PeerInfo = ServerInfo` (= `InitializeResult`) | `ServerPeerInfo` with optional `server_info` (doc: discovery responses need not provide it, `model.rs:1381-1384`) | 3.x; the release was not located in the changelog | `server_capabilities()` type |
| `ServerHandler::call_tool -> CallToolResult` | `-> CallToolResponse` (`From<CallToolResult>`; the client side keeps `call_tool -> CallToolResult` and adds `call_tool_once -> CallToolResponse`, `service/client.rs:1526,1775`) | 3.x; the release was not located in the changelog | fixture signature |
| `chrono` mandatory | `chrono` optional default feature; `jiff` mandatory | 3.12.0 (`#1474`) | `schemars/chrono04` no longer enabled (Pitfall 6) |
| client protocol `2025-11-25` | `2026-07-28` advertised in `initialize` (`LATEST`); legacy initialize handshake still used by `ClientConfig::default()` (`ClientLifecycleMode::Initialize`, `service/client.rs:749-762`) | 3.x | wire-visible; MIGRATION 12.1 |

**Deprecated/outdated:** `ClientInfo`, `ServerInfo` aliases. The SEP-2577 `Logging`/`Sampling`/`Roots` types are deprecated (`model.rs:2779+,3865+`) but Paladin uses none and the trial clippy run is clean.

## Runtime State Inventory

Not a rename/refactor/data-migration phase; the only persisted artefacts are governance files edited in the same commit. Stored data: none (no database keys include `rmcp`). Live service config: none. OS-registered state: none. Secrets/env vars: none renamed (bearer comes from the operator-named env var, `loader.rs`). Build artefacts: none beyond the normal `Cargo.lock`; nothing installed globally. Verified by grep of `rmcp` across `src`, `crates`, `tests`, `examples`, `benches`, `docs`, `.github`, `scripts`.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | The owner accepts Paladin constructing the `reqwest_mcp::Client` (Option B) as compatible with SC2's "no custom Streamable HTTP client" and D-03 | Redirect behaviour | If the owner reads SC2 strictly, fall back to Option A and record the same-origin deviation; the test set is designed to cover both |
| A2 | `cargo-semver-checks` ignores `#[doc(hidden)]` items so a `Y` row would have no allowlist match | MIGRATION | If it does flag the break, the row must be `Y` with an allowlist `[[entry]]` in the same commit; the gate fails loudly either way. Inferred from the API-surface baseline containing no `MCPClient` members, not from running semver-checks |
| A3 | The MSRV 1.88 compile passes with the new lock | Lock effects | Declared `rust-version`s are all <= 1.88 and the resolver chose them under 1.88, but 1.88 was not installed; the `msrv` CI job is the proof |
| A4 | `make api-surface` shows no diff | MIGRATION | If it shows one, refresh with `make api-surface-update` plus a CHANGELOG line |
| A5 | New resolver result at execution time equals 3.12.1 | Standard Stack | A newer 3.x may exist; re-run clippy and the SEC tests after `cargo update -p rmcp` |
| A6 | 21 to 29 MiB written before the cut is stable across machines | Test design | Socket-buffer sizes vary; the 64 MiB threshold has 2x headroom over the worst case observed |

## Open Questions

1. **Option B (own `Policy::none()` client) or Option A (rmcp default)?**
   - Known: 2.1.0 was `Policy::none()`; 3.12 default follows same-origin 307/308 and re-sends all credentials (measured); caps survive a Paladin-built client (measured); D-03 contemplates Paladin supplying a client.
   - Unclear: whether the owner reads SC2's "no custom Streamable HTTP client" to include a stock `reqwest::Client` built by Paladin.
   - Recommendation: Option B, confirm with the owner when the plan is presented; if rejected, Option A with an explicit review entry and a same-origin test that documents forwarding.
2. **Secrets in `MCPClient` for exact redaction.** Carrying the bearer and header values (zeroized, no `Debug`) lets post-handshake errors be redacted exactly; the alternative is pattern-only. Recommendation: carry them; the straddle test needs it.
3. **Should the `looks_like_auth_failure` heuristic move to typed matching?** Out of scope for SEC-07/08/09 (pre-existing), noted so it is not mistaken for an omission.
4. **`make security` on the final tree.** Both halves were green on the trial tree (deny exit 0, audit exit 0 against the 2026-12-03 DB). Re-run `make security` after the real commit; the repository's own `make audit` self-heals the advisory-db clone, which the trial bypassed with `--db`.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| cargo / rustc | everything | yes | 1.97.1 (`rust-toolchain.toml`) | n/a |
| rustc 1.88 | `msrv` CI job parity | no | not installed | rely on CI `msrv` job; declared-MSRV audit done |
| python3 | stdio tests, guard harness | yes | system | n/a |
| nightly-2026-09-20 + `cargo-public-api` | `make api-surface` | yes | installed | run once in execution |
| `cargo-deny` | `make deny` | not in repo env; installed to scratch for the trial | 0.22.3 | CI installs latest with `--locked` |
| `cargo-audit` | `make audit` | not in repo env; installed to scratch for the trial | 0.23.0 (exit 0 on the trial tree) | CI installs it |
| crates.io / GitHub via proxy | resolver, advisory DB | yes | n/a | n/a |
| Docker, Redis, MinIO | none for this phase | not needed | n/a | n/a |

**Missing with fallback:** `rustc 1.88`, `cargo-audit`/`cargo-deny` in the repo environment (CI provides them). **Blocking:** none.

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust built-in test harness (`cargo test`) with `tokio::test`; axum scripted servers; bash regression harness for the guard script |
| Config file | `Cargo.toml` `[[test]]` entries (`unit` -> `tests/unit/mod.rs`; `tests/lib.rs` auto-discovered as `lib`); guard harness `tests/scripts/check-advisory-register_test.sh` |
| Quick run command | `cargo test -p paladin-ai --lib arsenal::` and `cargo test -p paladin-ai --test lib -- integration::mcp_ --test-threads=1` and `cargo test -p paladin-ai --test unit mcp_protocol` (measured: 60 / 18 / 4 tests, each under 1 s once built; first build is minutes) |
| Full suite command | `cargo test --workspace --features integration-tests -- --test-threads=1` (CI `integration-tests` job, needs Redis/MinIO) plus `make check-gates && make test-shell-guards && make security` |

### Phase Requirements to Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| SEC-07 | rmcp resolves >= 3.12.0, `auth` absent | shell check | `cargo tree -e features -i rmcp --all-features \| grep -c 'feature "auth'` prints `0`; `grep -c 'name = "oauth2"' Cargo.lock` prints `0`; `cargo tree -i rmcp --depth 0` shows 3.12.x | commands |
| SEC-07 | compiles, lints, MSRV | build | `cargo check --workspace --all-features --all-targets`; `cargo clippy --workspace --all-targets --all-features -- -D warnings`; CI `msrv` | green in trial |
| SEC-07 | rows deleted, mirrors agree, lock outside patched range | guard | `make check-advisory-register`; `make test-shell-guards`; `make security` | guard yes; harness needs retarget (Wave 0) |
| SEC-07 | existing MCP behaviour intact | integration | `cargo test -p paladin-ai --test lib -- integration::mcp_ --test-threads=1` | yes (18 pass at 3.12.1 with edits) |
| SEC-08 | endless JSON body on `initialize` cut at 16 MiB | integration | `cargo test -p paladin-ai --test lib -- integration::mcp_streamable_http_test::streamable_http_endless` | no, Wave 0 |
| SEC-08 | endless body after handshake (`tools/list`) cut | integration | same file | no, Wave 0 |
| SEC-08 | oversize `Content-Length` rejected unread | integration | same file | no, Wave 0 |
| SEC-08 | no custom client / `auth` | verification commands | grep + cargo tree (above), no new guard (D-04) | commands |
| SEC-09 | cross-origin 307 (and 301/302/303/308) not followed, credentials never reach origin B | integration | `... streamable_http_cross_origin_redirect` | no, Wave 0 |
| SEC-09 | same-origin 307 outcome of the chosen option pinned | integration | `... streamable_http_same_origin_redirect` | no, Wave 0 |
| SEC-09 | error text redacted before bounded (token straddling char 512; echoed `Bearer`, `sk-`, `key=`; header value) | unit + integration | `cargo test -p paladin-ai --lib arsenal::mcp_protocol` and `... streamable_http_error_text_is_redacted` | no, Wave 0 |
| SEC-09 | bounded to 512 chars regardless of a 64 KiB / 100 KiB server body | unit + integration | same | no, Wave 0 |

### Sampling Rate
- **Per task commit:** `cargo test -p paladin-ai --lib arsenal::` + `cargo test -p paladin-ai --test lib -- integration::mcp_ --test-threads=1`
- **Per wave merge:** add `cargo check --workspace --all-features --all-targets`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `make check-gates`, `make test-shell-guards`
- **Phase gate:** `make clean-code`, `make security`, `cargo test` (workspace), `make api-surface`, the two SC2 verification commands, then `/gsd-verify-work`

### Wave 0 Gaps
- [ ] Retarget `tests/scripts/check-advisory-register_test.sh` off RUSTSEC-2026-0457/-0462 and `rmcp` (prototype 27/27 in the trial) so the lock-move commit can be green
- [ ] SEC-08 scripted-server tests in `tests/integration/mcp_streamable_http_test.rs` (written and shown red on 2.1.0 before the lock moves; the 2.1.0 baseline buffers 256 MiB)
- [ ] SEC-09 two-origin redirect tests in the same file
- [ ] SEC-09 sanitiser unit tests in `mcp_protocol.rs` `mod tests` (straddle, exact secret, pattern, bound)
- [ ] No framework install needed.

## Security Domain

`security_enforcement` is not set to false in `.planning/config.json` (absent = enabled); this phase is itself a security phase.

### Applicable ASVS Categories
| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | yes (client side) | bearer / custom header sent only to the operator-configured origin; `auth` (OAuth) off |
| V3 Session Management | no | rmcp session id is protocol-level |
| V4 Access Control | no | MCP URL is operator-supplied only; no web DTO carries an MCP URL (keep true) |
| V5 Input Validation | yes | remote response bodies bounded (16 MiB JSON/SSE event, 64 KiB error prefix), `Content-Length` early reject |
| V7 Error Handling and Logging | yes | redact then bound all remote text before embedding (`paladin_llm::redaction`) |
| V9 Communications | yes | redirects not followed for credential-bearing client; TLS via rmcp's `reqwest` feature (rustls) unchanged |
| V6 Cryptography | no | none added (`sha2` 0.11 etc. are transitive of rmcp) |

### Known Threat Patterns for this stack
| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Hostile or compromised MCP server streams an unbounded body (RUSTSEC-2026-0462) | Denial of service | rmcp size limits on the stock `reqwest::Client` impl; set explicitly; SEC-08 test |
| Redirect carries `Authorization` or custom credential headers to another host | Information disclosure | `Policy::none()` client (Option B) or rmcp's cross-origin stop (Option A); SEC-09 test with a vacuity check |
| Server echoes the client's token in an error body that reaches a log or run record | Information disclosure | exact-secret and pattern redaction before 512-char bound; straddle test |
| OAuth metadata SSRF (RUSTSEC-2026-0457) via the `auth` feature | Spoofing / SSRF | feature absent; verification commands; never use `new_allowing_private_addresses` |
| Slow-drip server holds a connection | Denial of service | handshake 30 s bound; execution-layer timeouts (residual, out of scope) |
| Dependency drift under the caret opens a new advisory | Tampering | `cargo audit`/`cargo deny`/GATE-06 on every `cargo update -p rmcp` |

## Sources

### Primary (HIGH confidence)
- Vendored `rmcp-3.12.0`, `rmcp-3.12.1`, `rmcp-2.1.0` source and manifests under `/root/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/` (transport, model, service, handler, CHANGELOG, Cargo.toml feature and dependency tables)
- Vendored manifests of `process-wrap` 10.0.2/11.0.0, `sha2` 0.11.3, `jiff` 1.1.0, `syn` 3.0.10 and the other changed packages (licences, `rust-version`)
- RustSec advisory-db shallow clone, commit `7a3b44c`, 2026-12-03 18:26 +0100 (`crates/rmcp/*.md`, sha2/nix/base64 advisories)
- Trial runs (commands under "Trial method"): lock diff, check, clippy, tests, `make check-gates`, `cargo deny`, probes
- Repository files cited inline (`file:line`)

### Secondary (MEDIUM confidence)
- `.planning/research/{SUMMARY,STACK,PITFALLS,ARCHITECTURE}.md` (milestone research; checked against the source, three corrections recorded above)
- `.planning/decisions/0066-rmcp-pin-policy.md`, `59-08-SUMMARY.md`

### Tertiary (LOW confidence)
- None used for claims; everything uncheckable is in the Assumptions Log.

## Trial method (reproducibility)

Worktree `git worktree add --detach <scratch>/phase60-trial HEAD`, target dir copied from the repository's (6 min), both outside the repository. Steps: edit both `rmcp` entries to `"3.12"`; `cargo update -p rmcp`; `cargo check -p paladin-ai --all-features --all-targets --keep-going --message-format short` (first run: 1 library error plus 4 deprecation warnings; second: the 7 test/example errors plus 3 warnings); apply the nine edits; `cargo check --workspace --all-features --all-targets` (exit 0); `cargo clippy --workspace --all-targets --all-features -- -D warnings` (exit 0); `cargo test -p paladin-ai --lib arsenal::` (60 passed), `--test unit mcp_protocol` (4), `--test lib -- integration::mcp_` (18 passed, 1 ignored), `--doc arsenal::mcp_` (12); five probe tests (endless body, cross-origin 307, same-origin 307, error-echo statuses, post-handshake endless) at 3.12.1 and the first four again at 2.1.0 via `git stash`; delete the two rows from the three files and run the guard (green, 21/21/12), the unmodified harness (`HARNESS ERROR`), the retargeted harness (27/27) and `make check-gates` (green); `cargo deny --locked check` (exit 0). The probe sources were throwaway and are not in the repository. The worktree, its target directory and the tool installs were removed afterwards.

## Metadata

**Confidence breakdown:**
- Standard stack and edit list: HIGH, compile trial plus green workspace check and clippy
- Lock effects, deny, audit, advisories: HIGH (deny and audit both exit 0 on the trial tree); MEDIUM for MSRV (declared, not compiled at 1.88)
- Size caps and redirect behaviour: HIGH, source plus measured on both versions
- Error text and redaction: HIGH for the current behaviour (measured), MEDIUM for the recommended design (not implemented)
- Register, guard, harness: HIGH, deletion and retarget run end to end in the trial
- MIGRATION/semver row choice: MEDIUM (A2)

**Research date:** 2026-12-03
**Valid until:** about 2026-12-17 (rmcp shipped 3.9.0 to 3.12.1 in 27 days; re-run `cargo info rmcp` and the clippy check if planning slips past that)
