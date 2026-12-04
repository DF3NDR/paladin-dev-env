---
phase: 60-rmcp-3-migration
reviewed: 2026-12-04T00:00:00Z
depth: standard
files_reviewed: 10
files_reviewed_list:
  - .cargo/audit.toml
  - .github/workflows/ci.yml
  - crates/paladin-llm/src/redaction.rs
  - examples/arsenal_streamable_http_tools.rs
  - src/infrastructure/adapters/arsenal/mcp_protocol.rs
  - tests/integration/mcp_stdio_test.rs
  - tests/integration/mcp_streamable_http_test.rs
  - tests/scripts/check-advisory-register_test.sh
  - tests/scripts/check-migration-allowlist_test.sh
  - tests/unit/mcp_protocol_test.rs
findings:
  critical: 0
  warning: 3
  info: 4
  total: 7
status: issues_found
---

# Phase 60: Code Review Report

**Reviewed:** 2026-12-04
**Depth:** standard
**Files Reviewed:** 10
**Status:** issues_found

## Summary

The phase moves rmcp from `=2.1.0` to `"3.12"`, pins the three response-size limits, replaces rmcp's default HTTP client with a no-redirect one, and adds redact-then-bound sanitising of server-controlled error text.

I checked the changes against the rmcp 3.12.1 source in the cargo registry. The changes are mostly sound:

- `build_mcp_http_client` makes the same builder calls as rmcp's `default_http_client`, with only the redirect policy swapped for `Policy::none()`.
- The three limit setters exist and carry the defaults the constants claim.
- The linear-time JWT scan in `redaction.rs` is correct. Every later start inside the same base64url run reaches the same `seg1_end` with a shorter first segment, so skipping the run cannot miss a match the old code found.
- `audit.toml` matches `Cargo.lock` (rmcp 3.12.1). The register and migration-allowlist shell tests both pass locally (27 and 51 assertions).
- No critical issues were found.

The warnings below concern over-redaction, transience misclassification, and test coupling to rmcp's error wording.

## Warnings

### WR-01: Every custom-header value is treated as a secret, so short or non-secret values mangle error text

**File:** `src/infrastructure/adapters/arsenal/mcp_protocol.rs:157-171`
**Issue:** `RemoteSecrets::from_connect_args` keeps every non-empty custom-header value. These values are not limited to credential headers, and there is no minimum length. `sanitize_remote_text` then does a global `String::replace` of each value by exact match.

Suppose an operator configures an ordinary header such as `X-Tenant: 1`, `Accept: json` or `X-Env: on`. Every occurrence of that substring in server error text becomes `[REDACTED]`. For example `HTTP 401 Unauthorized` becomes `HTTP 4[REDACTED]0[REDACTED] ...`, and `content` becomes `cont[REDACTED]t`. The error text also loses the status codes and diagnostics that the redirect tests assert on (`text.contains(status.as_str())`).

Short values also interact badly with the pattern pass that runs between secrets. A value such as `RED` or `ACT` matches inside the freshly inserted `[REDACTED]` placeholder and produces nested garbage like `[[REDACTED]ACTED]`.

Nothing is leaked. The cost is that diagnostics are degraded for any deployment that sends a non-secret header.

**Fix:** Redact only values that could plausibly be credentials. Enforce a minimum length, since a real token is 8 or more characters, and ideally restrict the set to sensitive-named headers (`authorization`, `x-api-key`, `*-token`, `*-secret`, `cookie`). For example:

```rust
const MIN_SECRET_LEN: usize = 8;
// in the chain:
.filter(|v| v.len() >= MIN_SECRET_LEN)
```

Add a unit test with `X-Tenant: 1` and the text `"HTTP 401"`, asserting the text is unchanged.

### WR-02: Auth classification runs on raw, server-controlled text with a bare `"auth"` substring match

**File:** `src/infrastructure/adapters/arsenal/mcp_protocol.rs:479-486` (calling `looks_like_auth_failure`, defined near line 545)
**Issue:** `map_streamable_http_connect_error` classifies the raw rmcp error text. That text now includes up to 64 KiB of the non-success response body, which is attacker-controlled. `looks_like_auth_failure` matches the bare substrings `"auth"`, `"401"` and `"403"`.

`ArsenalError::AuthFailed` maps to `Transience::Permanent` (`crates/paladin-core/src/platform/container/paladin_error.rs:251`). A transient 502/503 whose body or proxy page mentions "author", "authority", a request id containing `403`, and so on is therefore classified as a permanent credential failure and never retried. A hostile server can force the same result. The change keeps classification on raw text deliberately, so the substring behaviour is carried forward rather than fixed.

**Fix:** Classify on the HTTP status that rmcp exposes, or at least on the leading status segment of the message, rather than on the whole body. If the text must be used, match word-bounded tokens (`HTTP 401`, `HTTP 403`, `unauthorized`, `forbidden`) and drop the bare `"auth"` and `"403"`.

### WR-03: Integration tests are coupled to rmcp's error wording and to kernel buffering thresholds

**File:** `tests/integration/mcp_streamable_http_test.rs` (`RMCP_RESPONSE_CAP_TEXT` and its uses in the endless-body and oversize-Content-Length tests; `MAX_BYTES_SENT_BEFORE_CUT`, the 5 s bound, and the `sleep(200ms)` settle)
**Issue:** The phase deliberately moves rmcp to a caret requirement (`"3.12"`) so that `cargo update -p rmcp` picks up fixes. The cap tests, however, assert the exact English substring `"exceeded the maximum size of 16777216 bytes"` from rmcp's `Display` output. Any rmcp 3.x rewording breaks CI on a routine `cargo update`, and the failure reads as a security regression rather than a text change.

The tests also rely on timing and OS behaviour:

- `tokio::time::sleep(200ms)` is used to "let the server settle" before reading the byte counter.
- The `< 64 MiB` bound rests on a "measured 21 to 29 MiB" overshoot.
- A fixed 5 s wall-clock bound is applied to rejection.

All three can flake on a loaded CI runner or a different kernel. The comment itself records a 21 to 29 MiB overshoot against a 64 MiB bound, which is a small margin.

**Fix:** Match on a stable property: `ArsenalError` variant plus the numeric `16777216`, or a case-insensitive match on `"maximum size"`. Replace the fixed sleep with a poll-until-stable loop (the counter unchanged across two ticks, with an overall timeout). Loosen or justify the wall-clock bound.

## Info

### IN-01: Leftover diagnostic `println!` in tests

**File:** `tests/integration/mcp_streamable_http_test.rs` (two `println!("observed 3xx error text [{status}]: {text}")` calls in the redirect tests)
**Issue:** These look like debugging output left from measuring rmcp's text, and the project's completion protocol requires removing debug prints. Because the text embeds server-controlled content, it also adds noise to CI logs.
**Fix:** Remove them. The assertions in `assert_connect_failed_without_leaking` already carry the text in their failure messages.

### IN-02: `ZeroizeOnDrop` coverage is weaker than the doc comment implies

**File:** `src/infrastructure/adapters/arsenal/mcp_protocol.rs:157-172`
**Issue:** `from_connect_args` builds intermediate owned copies, and `dedup()` drops duplicate `String`s without wiping them. The originals also remain in the caller's `&str` and in rmcp's `custom_headers` and `auth_header` (moved into the config and never zeroized). The `RemoteSecrets` doc says "the memory is wiped when the client drops", which overstates what is wiped.
**Fix:** Soften the doc to "this copy is wiped". Optionally drop duplicates via a `BTreeSet<Zeroizing<String>>` or zeroize the dedup casualties.

### IN-03: Redaction misses credential material outside the configured set

**File:** `src/infrastructure/adapters/arsenal/mcp_protocol.rs:191-200`
**Issue:** Secrets embedded in the endpoint `uri` (for example a `?api_key=` query value) are not added to `RemoteSecrets`. Only `key=`/`token=` patterns catch them, so a differently named query parameter echoed by a server error survives. The stdio client always carries an empty secret set. The doc comment already states the encoded or case-altered echo limitation but not these two.
**Fix:** Either extract the URI's query-string values into the secret set, or add a sentence to the docs naming both gaps.

### IN-04: The N+1 pattern passes in `sanitize_remote_text` obscure the "exact, then pattern" contract

**File:** `src/infrastructure/adapters/arsenal/mcp_protocol.rs:192-200`
**Issue:** The fold calls `redact_credentials(&acc, secret)` per secret, and each call runs the full `redact_secret_patterns` pass. The text is then run through `redact_secret_patterns` again. The result is that pattern redaction runs `secrets.len() + 1` times, and pattern redaction interleaves with exact matching, contrary to the doc's description of "every carried secret by exact match, then patterns". This is also the path through which WR-01's placeholder-nesting arises.
**Fix:** Do the exact replacements first with a plain `replace`, as in `acc.replace(secret, CREDENTIAL_PLACEHOLDER)`, which needs the placeholder exposed from `paladin_llm::redaction`. Then call `redact_secret_patterns` once and `bounded_excerpt` once.

---

_Reviewed: 2026-12-04_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
