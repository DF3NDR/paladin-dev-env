---
phase: 60-rmcp-3-migration
plan: 02
subsystem: arsenal-mcp-client
tags: [rmcp, mcp, streamable-http, redirect, response-cap, sec-08, sec-09]

requires:
  - phase: 60-rmcp-3-migration
    provides: rmcp 3.12.1 on the caret requirement, the endless-body fixture and RMCP_RESPONSE_CAP_TEXT (60-01)
provides:
  - three pinned rmcp response limits (16 MiB JSON, 64 KiB error prefix, 16 MiB SSE event) in Paladin's transport config
  - build_mcp_http_client, a Paladin-built reqwest client with Policy::none() handed to rmcp through with_client
  - SEC-08 proof on every edge (handshake, post-handshake, exactly at the cap, one byte over)
  - SEC-09 redirect proof (cross-origin 301/302/303/307/308, same-origin 307/308)
affects: [60-03, 60-04]

tech-stack:
  added: []
  patterns:
    - "response limits pinned as private constants and set through rmcp builder methods, asserted by a literal-value unit test"
    - "credential-bearing HTTP client built by Paladin with Policy::none(); rmcp's own reqwest client implementation still enforces the caps"
    - "scripted per-test origins on 127.0.0.1:0 with their own request logs (parallel-safe)"

key-files:
  created: []
  modified:
    - src/infrastructure/adapters/arsenal/mcp_protocol.rs
    - tests/integration/mcp_streamable_http_test.rs

key-decisions:
  - "D-03 honoured: only a stock reqwest_mcp::Client is handed to rmcp; no StreamableHttpClient trait implementation (grep exits 1, nothing found)"
  - "D-06 honoured: rmcp's default client (same-origin 307/308 followed, credentials replayed) is no longer constructed anywhere in mcp_protocol.rs; from_config count is 0"
  - "The status-digit assertion (v) was kept: every observed error text carries its status code"

requirements-completed: [SEC-08]  # SEC-09 stays Pending: its second clause (rmcp error text redacted before it is bounded) belongs to 60-03

coverage:
  - id: D1
    description: "rmcp's three response limits are pinned to Paladin constants and asserted by literal value"
    requirement: "SEC-08"
    verification:
      - kind: unit
        ref: "src/infrastructure/adapters/arsenal/mcp_protocol.rs#build_streamable_http_config_pins_response_size_limits"
        status: pass
    human_judgment: false
  - id: D2
    description: "An endless body in answer to tools/list after a valid handshake is cut at 16 MiB (TransportError naming the cap; server wrote under 64 MiB)"
    requirement: "SEC-08"
    verification:
      - kind: integration
        ref: "tests/integration/mcp_streamable_http_test.rs#streamable_http_endless_tools_list_body_is_cut_at_bound"
        status: pass
    human_judgment: false
  - id: D3
    description: "The cap is inclusive: exactly 16777216 bytes accepted, a declared Content-Length of 16777217 rejected unread in under 5 s"
    requirement: "SEC-08"
    verification:
      - kind: integration
        ref: "tests/integration/mcp_streamable_http_test.rs#streamable_http_response_exactly_at_cap_is_accepted"
        status: pass
      - kind: integration
        ref: "tests/integration/mcp_streamable_http_test.rs#streamable_http_oversize_content_length_is_rejected_unread"
        status: pass
    human_judgment: false
  - id: D4
    description: "No redirect reaches a second origin: for 301, 302, 303, 307 and 308 origin A gets both credentials, origin B gets zero requests, connect fails without a timeout and without either credential in the error"
    requirement: "SEC-09"
    verification:
      - kind: integration
        ref: "tests/integration/mcp_streamable_http_test.rs#streamable_http_cross_origin_redirect_never_reaches_second_origin"
        status: pass
    human_judgment: false
  - id: D5
    description: "A same-origin 307 or 308 is not followed: /v2/mcp receives zero requests"
    requirement: "SEC-09"
    verification:
      - kind: integration
        ref: "tests/integration/mcp_streamable_http_test.rs#streamable_http_same_origin_redirect_is_not_followed"
        status: pass
    human_judgment: false

duration: 55min
completed: 2026-12-04
status: complete
---

# Phase 60 Plan 02: Pinned response limits, boundary proofs and the no-redirect MCP client Summary

**rmcp's three response limits are pinned in Paladin's transport config, the SEC-08 cap is proven after the handshake and at its exact inclusive boundary, and rmcp is now handed a Paladin-built `reqwest_mcp::Client` with `Policy::none()` so no redirect, same-origin or cross-origin, ever replays the bearer token or a custom header.**

Task commits:

1. Task 1: `03d79f0e829c4a57dca9166c0cc6619057240dcf` (feat) - pinned limits and the three SEC-08 tests
2. Task 2: `9126e336ab3802b902d44916eb184f7cde2561ad` (feat) - `build_mcp_http_client`, `with_client` and the two redirect tests

## Accomplishments

- `MCP_MAX_JSON_RESPONSE_BYTES` (16 MiB), `MCP_MAX_ERROR_RESPONSE_BYTES` (64 KiB) and `MCP_MAX_SSE_EVENT_BYTES` (16 MiB) set through rmcp's builder methods in `build_streamable_http_config`; unit test asserts 16777216 / 65536 / 16777216.
- `streamable_http_endless_tools_list_body_is_cut_at_bound`, `streamable_http_response_exactly_at_cap_is_accepted`, `streamable_http_oversize_content_length_is_rejected_unread` added with `InitializeAnswer` and `spawn_initialize_answer_fixture_server`.
- `build_mcp_http_client` (`pool_max_idle_per_host(0)`, `redirect(Policy::none())`, build error mapped to `ArsenalError::TransportError`, no unwrap or expect) and `StreamableHttpClientTransport::with_client(client, config)` in `connect_streamable_http_with_timeout`. Rustdoc of both connect methods states that redirects are never followed and a 3xx answer fails the handshake with a `ProtocolError` naming the status.
- Two redirect tests on scripted origins that each bind `127.0.0.1:0` and own their request log (`RecordedRequest`, `RequestLog`, `spawn_capture_origin`, `spawn_redirecting_origin`), each with a vacuity check that origin A really received both credentials.

## Content-Length fixture form

`DeclaredLengthNeverSent` was implemented on axum with an explicit `Content-Length` header and a never-yielding body stream (`futures::stream::pending` with `take_until(cancelled)`). Hyper sent the declared length and the client rejected it from the header alone; the raw `TcpListener` fallback was not needed.

## Precision check (no Content-Encoding negotiated)

- Version read from the lock: `0.13.4` (exactly one 0.13.x reqwest in `Cargo.lock`)
- `cargo tree -e features --all-features -i reqwest@0.13.4` exited 0, root line `reqwest v0.13.4`
- Count of `feature "(gzip|brotli|deflate|zstd)"` lines: **0**, so counted bytes equal wire bytes.

## Evidence: mutation runs (the tests can fail)

Limit lifted: `MCP_MAX_JSON_RESPONSE_BYTES = usize::MAX` (restored afterwards; `grep -c 'usize::MAX'` prints 0):

```
build_streamable_http_config_pins_response_size_limits ... FAILED
  left: 18446744073709551615   right: 16777216
streamable_http_endless_initialize_body_is_cut_at_bound ... FAILED
  got: MCP handshake failed: ... could not parse JSON response as ServerJsonRpcMessage: EOF while parsing a value at line 1 column 268435456
streamable_http_endless_tools_list_body_is_cut_at_bound ... FAILED
  got: Transport [...] error: unexpected server response: could not parse JSON response ... column 268435456
streamable_http_oversize_content_length_is_rejected_unread ... FAILED
  expected ArsenalError::ProtocolError, got: Tool execution timeout after 30 seconds
```

The server wrote its full 256 MiB (column 268435456) when the cap was lifted.

Following redirect policy: `Policy::none()` swapped for `Policy::limited(10)` (restored; `grep -c 'Policy::limited'` prints 0):

```
cross_origin ...: [301 Moved Permanently] origin B received a request:
  RecordedRequest { method: "GET", path: "/capture", headers: {"accept": ..., "x-api-key": "redirect-probe-header-9902", "referer": "http://127.0.0.1:37379/mcp", ...} }
same_origin ...: [307 Temporary Redirect] the same-origin redirect was followed to /v2/mcp: [... POST /mcp ..., POST /v2/mcp (authorization and x-api-key present) ...]
```

Note: under that following policy the bearer token was dropped on the cross-origin hop by reqwest's own sensitive-header stripping but the custom `x-api-key` header reached origin B, which is exactly the leak D-06 closes.

## Evidence: same-origin RED on rmcp 3.12's default client

Run before the implementation (Task 1 code, rmcp still building its default client): the cross-origin test passed (rmcp stops cross-origin hops) and the same-origin test failed:

```
[307 Temporary Redirect] the same-origin redirect was followed to /v2/mcp: [
  RecordedRequest { method: "POST", path: "/mcp",    headers: {"authorization": "Bearer redirect-probe-bearer-4471", "x-api-key": "redirect-probe-header-9902", ...} },
  RecordedRequest { method: "POST", path: "/v2/mcp", headers: {"authorization": "Bearer redirect-probe-bearer-4471", "x-api-key": "redirect-probe-header-9902", "referer": "http://127.0.0.1:41131/mcp", ...} } ]
test result: FAILED. 1 passed; 1 failed
```

After the change both tests pass.

## Observed 3xx error text

Assertion (v), the status digits in the error text, was **kept**: every status carried its code. The text is the same shape for all five cross-origin statuses and for same-origin 307 and 308 (the variant is `ArsenalError::ProtocolError`):

```
MCP protocol error: MCP handshake failed: Send message error Transport [rmcp::transport::worker::WorkerTransport<rmcp::transport::streamable_http_client::StreamableHttpClientWorker<reqwest::async_impl::client::Client>>] error: unexpected server response: HTTP <status line>: , when send initialize request
```

with `<status line>` one of `301 Moved Permanently`, `302 Found`, `303 See Other`, `307 Temporary Redirect`, `308 Permanent Redirect`. Neither credential value appears in any of them.

## Verification run

- `cargo test -p paladin-ai --lib arsenal::mcp_protocol`: 13 passed; `--lib arsenal::`: 61 passed; `--test unit mcp_protocol`: 4 passed
- `cargo test -p paladin-ai --test lib -- integration::mcp_`: 24 passed, 1 ignored (live-network), both with `--test-threads=1` and under the default parallel run
- `cargo test --workspace`: exit 0
- `cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`: clean
- `make api-surface`: unchanged (4331 items; every new item is private)
- `make check-key-shapes`: OK, 0 credential key shapes
- Grep checks: `from_config` 0, `with_client(client, config)` 1, `redirect::Policy::none()` 1, `Policy::limited` 0, `StreamableHttpClient for` over src/crates/tests/examples exits 1 with no output (D-03)

## Manual credential-handling review (security.instructions.md)

- Response bodies redacted before truncation: this plan embeds no response body in an error or log; Paladin reads no body (rmcp's bounded readers do). rmcp error text still reaches `ArsenalError` unredacted by Paladin; the redaction-before-bound clause of SEC-09 is plan 60-03's work, which is why SEC-09 stays Pending.
- No log statement interpolates a key and no credential-carrying config is Debug-formatted: none added; `StreamableHttpClientTransportConfig` (which holds `auth_header`) is never formatted by Paladin. The redirect tests assert the bearer and header values never appear in the connect error text.
- Credential-header HTTP clients do not follow redirects: now true for the Arsenal MCP client (`Policy::none()`), proven for five statuses cross-origin and for same-origin 307/308.
- Webhook delivery bullets: not touched by this plan.

## Deviations from Plan

None - plan executed as written. Minor implementation notes, not deviations: the axum `Request` body is not `Sync`, so `record_request` snapshots method, path and headers synchronously before awaiting the log lock; the redirecting origin has its own 404 fallback handler (`handle_capture_request_for_redirector`) because it needs the redirect state, while `spawn_capture_origin` uses `handle_capture_request`. A shared `serve_scripted_origin` helper binds `127.0.0.1:0` for both.

## Authentication gates

None.

## Known Stubs

None.

## Threat Flags

None. The new fixtures bind `127.0.0.1:0` inside the test process only; no endpoint, auth path or trust-boundary schema ships. T-60-05, T-60-06 and T-60-07 are mitigated as planned; T-60-08 (slow-drip server) stays accepted.

## Self-Check: PASSED

- FOUND: src/infrastructure/adapters/arsenal/mcp_protocol.rs, tests/integration/mcp_streamable_http_test.rs
- FOUND: commits 03d79f0e829c4a57dca9166c0cc6619057240dcf and 9126e336ab3802b902d44916eb184f7cde2561ad on branch claude/inspiring-rubin-pf3kvg
