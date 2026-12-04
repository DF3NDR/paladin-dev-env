---
phase: 60-rmcp-3-migration
plan: 03
subsystem: arsenal-mcp-client
tags: [rmcp, mcp, redaction, zeroize, sec-09, credential-handling]

requires:
  - phase: 60-rmcp-3-migration
    provides: no-redirect Paladin-built MCP HTTP client, pinned response limits, RequestLog/serve_scripted_origin test helpers (60-02)
provides:
  - RemoteSecrets, a private zeroized holder for the bearer token and custom-header values (no Debug/Display/Clone/Serialize)
  - sanitize_remote_text, which redacts carried secrets by exact match, then by pattern, then bounds to 512 characters
  - MCPClient.secrets, so every post-handshake error mapping sanitises server text
  - SEC-09 proof on the handshake path and on the post-handshake paths (tool-reported error, JSON-RPC error), plus a straddle test that a bound-first order fails
  - linear-time JWT-triple redaction in paladin-llm (it was quadratic on one long base64url run)
affects: [60-04]

tech-stack:
  added: []
  patterns:
    - "redact (exact secrets longest first, then patterns), then bound by characters, at the single MCPClient mapping boundary"
    - "secret holder derives Zeroize/ZeroizeOnDrop only and implements no formatting or cloning trait"
    - "echoing scripted servers that plant the client's own credentials in error bodies"

key-files:
  created: []
  modified:
    - src/infrastructure/adapters/arsenal/mcp_protocol.rs
    - tests/integration/mcp_streamable_http_test.rs
    - crates/paladin-llm/src/redaction.rs

key-decisions:
  - "D-07 honoured: the secrets are carried (not pattern-only redaction), because an opaque echoed token or header value has no shape the pattern pass recognises"
  - "Auth classification (looks_like_auth_failure) runs on the raw rmcp text before sanitising, so 401/403 still map to AuthFailed"
  - "Exact secrets are applied through paladin_llm::redaction::redact_credentials, one call per secret, longest first, so a secret containing another is replaced whole"

requirements-completed: [SEC-09]

coverage:
  - id: D1
    description: "A secret starting at character 505 leaves no 7-character prefix in the sanitised output (redact before bound)"
    requirement: "SEC-09"
    verification:
      - kind: unit
        ref: "src/infrastructure/adapters/arsenal/mcp_protocol.rs#sanitize_remote_text_redacts_secret_straddling_the_bound_before_bounding"
        status: pass
    human_judgment: false
  - id: D2
    description: "Exact opaque header values, pattern-shaped values, the 512-character bound, empty input, character (not byte) counting and overlapping secrets are all handled"
    requirement: "SEC-09"
    verification:
      - kind: unit
        ref: "src/infrastructure/adapters/arsenal/mcp_protocol.rs#sanitize_remote_text_redacts_exact_opaque_header_value"
        status: pass
      - kind: unit
        ref: "src/infrastructure/adapters/arsenal/mcp_protocol.rs#sanitize_remote_text_redacts_patterns_without_configured_secrets"
        status: pass
      - kind: unit
        ref: "src/infrastructure/adapters/arsenal/mcp_protocol.rs#sanitize_remote_text_bounds_to_512_chars"
        status: pass
      - kind: unit
        ref: "src/infrastructure/adapters/arsenal/mcp_protocol.rs#remote_secrets_and_sanitize_handle_empty_input"
        status: pass
      - kind: unit
        ref: "src/infrastructure/adapters/arsenal/mcp_protocol.rs#sanitize_remote_text_counts_chars_not_bytes"
        status: pass
      - kind: unit
        ref: "src/infrastructure/adapters/arsenal/mcp_protocol.rs#sanitize_remote_text_redacts_longer_overlapping_secret_first"
        status: pass
    human_judgment: false
  - id: D3
    description: "A 400 text/plain handshake answer echoing the token, the header value and an sk- value plus 100 KiB yields an error with none of them and at most 640 characters"
    requirement: "SEC-09"
    verification:
      - kind: integration
        ref: "tests/integration/mcp_streamable_http_test.rs#streamable_http_error_text_is_redacted_then_bounded"
        status: pass
    human_judgment: false
  - id: D4
    description: "A tool result flagged isError and a JSON-RPC error that echo the carried secrets plus 100 KiB surface as ProtocolError with neither secret and at most 640 characters"
    requirement: "SEC-09"
    verification:
      - kind: integration
        ref: "tests/integration/mcp_streamable_http_test.rs#streamable_http_post_handshake_error_text_is_redacted_then_bounded"
        status: pass
    human_judgment: false
  - id: D5
    description: "Redacting a 256 KiB run of base64url characters takes milliseconds, not minutes, and a JWT after a long run is still redacted"
    requirement: "SEC-09"
    verification:
      - kind: unit
        ref: "crates/paladin-llm/src/redaction.rs#redact_secret_patterns_is_linear_on_one_long_base64url_run"
        status: pass
      - kind: unit
        ref: "crates/paladin-llm/src/redaction.rs#redact_secret_patterns_still_redacts_a_jwt_after_a_long_non_matching_run"
        status: pass
    human_judgment: false

duration: 75min
completed: 2026-12-04
status: complete
---

# Phase 60 Plan 03: Redact-then-bound sanitising of rmcp error text Summary

**`MCPClient` now carries the bearer token and custom-header values in a zeroized, unprintable `RemoteSecrets` holder, and every rmcp error text that reaches an `ArsenalError` (stdio handshake, Streamable HTTP handshake, service errors, tool-reported errors) is redacted by exact match, then by pattern, and only then bounded to 512 characters.**

Task commits:

1. Task 1: `d444c001bc2f98abb519001c1241096d04558cfe` (feat) - `RemoteSecrets`, `sanitize_remote_text`, handshake wiring, seven unit tests, handshake echo test
2. Deviation: `e6017047f0cb7838bacb5af5f2c1ccfb10e20d7c` (fix) - linear-time JWT-triple redaction in `paladin-llm`
3. Task 2: `f95c63cde6a3ebe7e471ba92cfaaf3b906176eb3` (feat) - `MCPClient.secrets`, post-handshake mapping, post-handshake echo test

## Accomplishments

- `RemoteSecrets(Vec<String>)` derives `Default, Zeroize, ZeroizeOnDrop` only. `from_connect_args` keeps a non-empty bearer token and every non-empty UTF-8 header value, deduplicated and sorted longest first.
- `sanitize_remote_text(text, secrets)`: `redact_credentials` per secret, then `redact_secret_patterns`, then `bounded_excerpt(.., RESPONSE_EXCERPT_CHAR_BUDGET)`. Rustdoc states the order is load-bearing, the bound counts characters, and exact matching is byte-exact and case-sensitive.
- Wired into `connect_stdio` (empty secret set), `map_streamable_http_connect_error` (classify on raw text first, embed sanitised text), `map_service_error` (`TransportSend` and catch-all arms) and `map_tool_result_error`. `MCPClient` gained a private `secrets` field; its public methods keep their signatures. `# Errors` rustdoc updated on both connect methods, `connect_stdio`, `discover_tools` and `invoke_tool`.
- Seven unit tests and two integration tests as planned. The SEC-08 tests still find "exceeded the maximum size of 16777216 bytes" in the sanitised text (full `integration::mcp_` suite: 26 passed, 1 ignored).

## Evidence: red runs

Unit tests, before any implementation (the items did not exist):

```
error[E0425]: cannot find type `RemoteSecrets` in this scope
error[E0425]: cannot find function `sanitize_remote_text` in this scope
```

Handshake integration test, against the 60-02 tree (the server really received `Bearer echo-probe-bearer-5813`):

```
token leaked: MCP handshake failed: Send message error Transport [rmcp::transport::worker::WorkerTransport<...>] error: unexpected server response: HTTP 400 Bad Request: upstream rejected credential echo-probe-bearer-5813 and header echo-probe-header-2290; also saw sk-live-ZZZZ; ppppppp...
```

Post-handshake integration test, run against Task 1's tree (before `MCPClient.secrets` existed):

```
[tools/call isError] token leaked: echo-probe-bearer-5813pppppppppppp...
```

## Evidence: bound-first mutation (the straddle test can fail)

`sanitize_remote_text` was temporarily changed to bound first, then redact, then run the pattern pass (restored afterwards; `grep -c MUTATION` prints 0):

```
test ...sanitize_remote_text_redacts_secret_straddling_the_bound_before_bounding ... FAILED
a 7-character prefix of the secret survived the bound: xxxxxxxx...xxxx[opaqueM...
test result: FAILED. 5 passed; 1 failed
```

The other five `sanitize_remote_text` tests passed under the mutation, so the straddle test alone carries the ordering guarantee. With the correct order all seven pass.

## Credential-handling review

Walked against the combined diff of plans 60-02 and 60-03 (`git diff 311de5b..HEAD -- src crates`, 311de5b being the `fix(60-01): move rmcp to caret 3.12` commit):

1. **Response bodies redacted before truncation.** Satisfied. Paladin embeds rmcp error text (which contains the server's 4xx body prefix) only through `sanitize_remote_text`, whose order is exact secrets, patterns, then the 512-character bound. Proven by the straddle unit test and its bound-first mutation, and by the two echo integration tests with 100 KiB of padding. Residual, accepted (T-60-12): exact matching is byte-exact and case-sensitive, so an encoded or case-altered echo is left to the pattern pass and the bound.
2. **No log statement interpolates a key; no key-carrying type is `Debug`-formatted or serialised.** Satisfied. The diff adds no `tracing`/`log`/`println!`/`{:?}` of any secret (grep over the added lines finds only a rustdoc sentence naming `{:?}`). `RemoteSecrets` implements none of `Debug`, `Display`, `Clone`, `Serialize`; `MCPClient` has no `Debug` or `Display`. `StreamableHttpClientTransportConfig` (which holds `auth_header`) is never formatted by Paladin.
3. **Credential-header HTTP clients do not follow redirects.** Satisfied by 60-02 (`Policy::none()` on the Paladin-built `reqwest_mcp::Client`, five statuses cross-origin and 307/308 same-origin proven). Unchanged by this plan.
4. **Webhook delivery bullets.** Not touched by this plan or by 60-02.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Quadratic JWT-triple redaction made the new tests take minutes**
- **Found during:** Task 2 verification. The post-handshake test ran at 99% CPU for over five minutes, and the `integration::mcp_` suite went from 52 s to 301 s.
- **Issue:** `redact_jwt_triples` in `crates/paladin-llm/src/redaction.rs` rescanned a base64url run from every start position. Any server-controlled text with a long dot-free run (a token plus 100 KiB of padding, or simply 100 KiB of one letter) is quadratic; a 16 MiB tool-result text would effectively hang the client. This is reached through `redact_secret_patterns`, which `sanitize_remote_text` must call. Measured red: 256 KiB of `a` took 264 s.
- **Fix:** after a failed start, emit the whole run and resume at its end. A shorter first segment inside the same run can only fail harder, so the result is identical and the scan is linear.
- **Files modified:** `crates/paladin-llm/src/redaction.rs` (fix plus two tests: linear on one long run, JWT still redacted after a long run). The existing 12 redaction tests still pass.
- **Commit:** `e6017047f0cb7838bacb5af5f2c1ccfb10e20d7c`
- **Effect:** `arsenal::` lib tests 41 s to 0.13 s; `integration::mcp_` suite 301 s to 1.7 s. The same fix removes the existing exposure in `ToolResultFormatter::format_error`, which already called `redact_secret_patterns` on tool error text.

No other deviations. Notes, not deviations: `sanitize_remote_text` calls `redact_credentials` once per secret, so the pattern pass also runs between secrets (idempotent, still redacts); the `secrets` value built in Task 1 for the connect-error mapping is moved into the client in Task 2.

## Deferred Issues

- **`MCPStreamableHttpAdapter` derives `Debug` over `custom_headers`** (`src/infrastructure/adapters/arsenal/mcp_streamable_http_adapter.rs`), so a `{:?}` of the adapter prints custom-header values, which can be credentials (for example `x-api-key`). Outside SEC-07..09; this plan did not change that file and no current call site formats the adapter. Threat T-60-13, disposition transfer: follow-up to replace the derive with a redacting `Debug`, as `BearerToken` has.

## Verification run

- `cargo test -p paladin-ai --lib arsenal::`: 68 passed; `arsenal::mcp_protocol`: 20 passed
- `cargo test -p paladin-ai --test lib -- integration::mcp_ --test-threads=1`: 26 passed, 1 ignored (live-network)
- `cargo test -p paladin-ai --test unit mcp_protocol`: 4 passed; `--doc mcp_`: 13 passed
- `cargo test -p paladin-llm --lib redaction`: 14 passed
- `cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`: clean
- `make check-key-shapes`: OK, 0 credential key shapes; `make api-surface`: unchanged (4331 items, every new item private)
- Acceptance greps: `fn sanitize_remote_text(text: &str, secrets: &RemoteSecrets) -> String` 1; derive line above `struct RemoteSecrets(` holds `ZeroizeOnDrop` and none of Debug/Clone/Serialize; `impl ... (Debug|Display) for (RemoteSecrets|MCPClient)` 0; `sanitize_remote_text(` 14 (at least 6); `secrets: RemoteSecrets` 2; `map_service_error(e, &self.secrets)` 2; log-line grep for `secret` 0
- `cargo test --workspace`: exit 0, no failures; `make security`: advisories ok, bans ok, licenses ok, sources ok (exit 0)

## Authentication gates

None.

## Known Stubs

None.

## Threat Flags

None. No new endpoint, auth path or schema ships; the new fixtures bind `127.0.0.1:0` inside the test process only. T-60-09, T-60-10 and T-60-11 are mitigated as planned; T-60-12 and T-60-14 stay accepted; T-60-13 is recorded as a deferred issue.

## Self-Check: PASSED

- FOUND: src/infrastructure/adapters/arsenal/mcp_protocol.rs, tests/integration/mcp_streamable_http_test.rs, crates/paladin-llm/src/redaction.rs
- FOUND: commits d444c001bc2f98abb519001c1241096d04558cfe, e6017047f0cb7838bacb5af5f2c1ccfb10e20d7c and f95c63cde6a3ebe7e471ba92cfaaf3b906176eb3 on branch claude/inspiring-rubin-pf3kvg
