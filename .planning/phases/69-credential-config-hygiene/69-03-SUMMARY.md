---
phase: 69-credential-config-hygiene
plan: 03
subsystem: credential-handling
tags: [news-api, x-api-key, redirect-policy, s3-error-code, redaction, mockito]

requires: []
provides:
  - "NewsApiFetcher: key in a sensitive X-Api-Key header, no-redirect 10 s client, URL-free errors, redacting manual Debug"
  - "s3_error_code: whole-token shape check, `unknown` on any miss (no truncation)"
affects: [69-17]

tech-stack:
  added: []
  patterns:
    - "Client held as Result<Client, String> so a constructor stays infallible and each call reports the build error"
    - "Whole-token shape check before any length decision (redact-before-bound by construction)"

key-files:
  created: []
  modified:
    - crates/paladin-content/src/adapters/input/news_api_fetcher.rs
    - crates/paladin-content/CHANGELOG.md
    - CODEQL-DISMISSALS.md
    - crates/paladin-storage/src/minio.rs
    - crates/paladin-storage/CHANGELOG.md

key-decisions:
  - "Client build failure is kept as data (Result<Client, String>) and reported by each fetch, so NewsApiFetcher::new stays infallible and panic-free; paladin-content gains no paladin-llm dependency"
  - "An over-long S3 code is dropped whole (`unknown`), never cut to a prefix"
  - "A key-id-shaped S3 code (the access-key prefix plus 16 upper-case alphanumerics, 20 bytes) reads `unknown` even though it passes the generic shape"
  - "Tracer gate pre-approved by user (2026-12-16)"

patterns-established:
  - "Header-bearing HTTP clients: Policy::none() plus a sensitive HeaderValue, errors through Error::without_url()"

requirements-completed: []  # HYG-01 and HYG-05 contribution recorded below; plan 69-17 (phase gate) ticks every HYG requirement

duration: n/a
completed: 2026-12-16
status: complete
---

# Phase 69 Plan 03: News API key in a header, S3 error code shape check Summary

**The News API key now travels only in a sensitive `X-Api-Key` header on a no-redirect client, no error or `Debug` text carries the key or URL, and `s3_error_code` drops any server text that is not a whole, well-formed S3 code.**

## Accomplishments

- Task 1 (tracer, HYG-01): `NewsApiFetcher` builds its client with a 10 s timeout and `redirect::Policy::none()`; `authenticated_request` refuses an empty key and a key that is not a valid header value before any request exists, then sends the key as a `set_sensitive(true)` header. A 3xx is an error that names only the status code. Transport and parse errors go through `reqwest::Error::without_url()`. The server `status` is embedded only when it is ASCII alphanumeric and at most 32 bytes, else `unexpected status`. `Debug` is manual and prints `api_key: "<redacted>"`. A private `base_url` field plus a `#[cfg(test)]` constructor let mockito stand in for the server; the public constructor `new(String) -> Self` is unchanged and no baseline moves (the type is `#[doc(hidden)]`).
- Task 2 (HYG-05): `s3_error_code` returns the `<Code>` token only when the whole token matches `[A-Za-z][A-Za-z0-9_.-]*`, is at most 64 bytes, and is not access-key-id shaped; otherwise `unknown`. `take(64)` is gone.
- `CODEQL-DISMISSALS.md` alert 54 text rewritten (path now `:213`): the key is no longer in the URL, `revisit_condition` records that HYG-01 closed the earlier condition; `make check-codeql-dismissals` passes (45 entries).
- Unreleased "Security" entries in `crates/paladin-content/CHANGELOG.md` and `crates/paladin-storage/CHANGELOG.md`.

## Requirement contribution

- **HYG-01:** delivered (key in header, no redirect, URL-free errors, redacting `Debug`). Not ticked; plan 69-17 ticks it.
- **HYG-05:** delivered (`s3_error_code` shape check). Not ticked; plan 69-17 ticks it.

## Task Commits

1. Task 1 (tracer): `62dac6fa` fix(69-03): News API key in a header on a no-redirect client (HYG-01)
2. Task 2: `130bf7f1` fix(69-03): s3_error_code drops non-conforming server text (HYG-05)

Tracer gate pre-approved by user. Its `<verify>` was re-run after the Task 1 commit: `cargo test -p paladin-content --features news-api --lib news_api_fetcher --offline` gave `25 passed; 0 failed`.

## RED runs (quoted)

**Task 1**, tests added over the old behaviour (base URL made injectable, key still in the query, derived `Debug`, default client). `10 failed; 15 passed`:

```
a_key_with_invalid_header_bytes_is_refused_before_any_request    (Expected 0 request(s) ... but received 1)
a_long_or_control_character_status_is_not_echoed                 (status text of 300 'A' characters echoed in the error)
a_redirect_is_not_followed_and_the_second_host_receives_nothing  (a 302 must be an error: Ok(ContentList { ... }) - the redirect was followed)
an_empty_key_is_refused_before_any_request                       (request sent; "Failed to parse News API response")
key_travels_in_x_api_key_header_and_not_in_the_query             (fetch failed: "News API error: HTTP 501 Not Implemented")
test_build_news_api_url                                          (assertion failed: !url.contains("test-key"))
test_fetcher_debug_format                                        (assertion failed: debug_str.contains("<redacted>"))
the_api_key_header_is_marked_sensitive                           (header present)
transport_errors_carry_neither_the_key_nor_the_url               (Failed to fetch from News API: error sending request for url (http://127.0.0.1:41669/v2/everything?q=rust&pageSize=20&page=1&apiKey=test-key))
two_clones_fetching_from_two_threads_each_send_one_header        (501 from mockito: header absent)
```

The transport failure shows the leak this plan removes: the old error carried the full URL including the key.

**Task 2**, `cargo test -p paladin-storage --features s3 --lib minio --offline`, `7 failed; 23 passed`:

```
s3_error_code_bound_is_64_bytes_and_never_slices            left: "AAAA...(64)"  right: "unknown"
s3_err_summary_does_not_echo_a_key_shaped_code              left: "HTTP 403 <key-shaped code echoed>"  right: "HTTP 403 unknown"
s3_error_code_empty_missing_or_unterminated_is_unknown      left: ""  right: "unknown"
s3_error_code_must_start_with_an_ascii_letter               left: "1Access"  right: "unknown"
s3_error_code_with_a_line_break_or_tab_is_unknown           left: "Access\nDenied"  right: "unknown"
s3_error_code_with_an_ansi_escape_is_unknown                left: "\u{1b}[31mRed"  right: "unknown"
s3_error_code_with_non_ascii_text_is_unknown                left: "AccéssDenied"  right: "unknown"
```

## Plant-red (redirect)

With `build_client` temporarily returning reqwest's default blocking client (which follows up to 10 redirects), the run gave `24 passed; 1 failed`, the failure being `a_redirect_is_not_followed_and_the_second_host_receives_nothing` (panic at the `expect_err("a 302 must be an error")` line). The file was restored from a saved copy; the committed version builds with `Policy::none()`.

## GREEN runs

- `cargo test -p paladin-content --features news-api --lib news_api_fetcher --offline`: `25 passed; 0 failed`.
- `cargo test -p paladin-storage --features s3 --lib minio --offline`: `30 passed; 0 failed`.
- `cargo clippy -p paladin-content --features news-api --all-targets -- -D warnings`: clean.
- `cargo clippy -p paladin-storage --features s3 --all-targets -- -D warnings`: clean.
- `cargo fmt --all --check`: clean.
- `./scripts/check-key-shapes.sh`: `OK: 5481 file(s) scanned, 0 credential key shape(s)`.
- `make check-codeql-dismissals`, `make check-changelogs`: pass.
- `make check-gates`: exit 0. `make test-shell-guards`: exit 0 (red at plan 69-02's HEAD on `check-key-shapes`; green now that the plan text no longer holds the literal).

## Assumption A1 (News API accepts `X-Api-Key`): NOT confirmed

`newsapi.org` is blocked from this session (the agent proxy refused the CONNECT with 403), and no WebFetch tool was available. A1 is unverified from the provider documentation. The manual-only row in `69-VALIDATION.md` ("News API accepts the key in an `X-Api-Key` header") stays open and needs one live or documented check before release. If the provider rejected the header, the fetch would fail loudly (HTTP 401 error), not leak.

## Manual credential-handling review (`.github/instructions/security.instructions.md`)

Line numbers are at commit `130bf7f1`.

1. **Redact before bound.** `crates/paladin-storage/src/minio.rs:180` `s3_error_code` runs the whole-token shape check (`is_s3_code_shaped`, :192, and `is_key_id_shaped`, :160) before any length decision; an over-long token is dropped whole and no `take(n)` remains (`grep -c 'take(64)'` prints 0), so there is no boundary a secret can be sliced across. The single choke point has two production callers: `s3_err_summary` (:213) and the complete-multipart path (:1224). Fetcher: the `status` field is shape-checked whole by `is_safe_status` (`news_api_fetcher.rs:79`) before it is embedded. The fetcher embeds no server body text otherwise.
2. **No key in logs or `Debug`.** `news_api_fetcher.rs:32` manual `impl fmt::Debug` prints `<redacted>`; the derived `Debug` on `NewsApiFetcher` is gone (the remaining `#[derive(Debug` lines, :43, :52, :68, are the response DTOs, which never hold the key). Error text is built from `e.without_url()` (:96, :216, :232), and the key-refusal messages (`authenticated_request`, around :110-:124) name the problem, never the value. The only `eprintln!` in the file prints an article title and an article-fetch error, neither of which touches the key. `make check-gates` (derived-Debug credential probe: 0 credential fields in derived-Debug types) agrees.
3. **No redirects on the header-bearing client.** `news_api_fetcher.rs:94` `redirect::Policy::none()`; reqwest 0.12.28 strips only `Authorization`, `Cookie`, `Cookie2`, `Proxy-Authorization` and `WWW-Authenticate` on a cross-host redirect, so `X-Api-Key` would have been forwarded. Proven by `a_redirect_is_not_followed_and_the_second_host_receives_nothing` (the second server's mock is `expect(0)`) and by the plant-red above. The header value is `set_sensitive(true)` (:123), so reqwest/hyper `Debug` and HTTP/2 HPACK treat it as sensitive.
4. **Webhook path unchanged.** This plan edits only the five files listed in the frontmatter; `src/application/services/run/webhook/` is untouched (`git diff --stat` for that path over this plan's commits is empty), so the SSRF-guard, no-redirect and signature-over-exact-bytes properties documented in the security instructions are unchanged. The `NewsApiFetcher` base URL is a literal `https://` constant; the only override is `#[cfg(test)]`.

DNS rebinding and CodeQL: not applicable to this plan; CodeQL stays advisory-only and this manual review is the primary control for these two paths.

## Deviations from Plan

**1. [Rule 3 - Blocking] Verify command needs `--features s3`.** The plan's Task 2 command `cargo test -p paladin-storage --lib minio --offline` runs zero tests, because `pub mod minio` is `#[cfg(feature = "s3")]` (`crates/paladin-storage/src/lib.rs:70`). I ran the tests and clippy with `--features s3`; the without-feature command still passes vacuously (`0 passed; 322 filtered out`). Plan 69-17 (phase gate) and any validation row for 69-03-T2 should use `--features s3`.

**2. Extra test cases beyond the plan list** (no behaviour change): the `X-Api-Key` header is asserted `is_sensitive()`; a short alphanumeric `status` (`error`) is still reported; a code that only starts with the access-key prefix (`...Denied`) is kept; the key-shaped test covers both access-key prefixes.

**3. Alert 54 `path` line** moved from `:143` to `:213` (the new `authenticated_request` call line); the row stays `dismissed_reason = "false positive"` (the literal-`https://` argument), with its `revisit_condition` rewritten as the plan directs.

## Known Stubs

None.

## Threat Flags

None. No new endpoint, auth path or trust boundary; the existing News API call carries less than before.

## Follow-ups

- A1 live or documented confirmation of `X-Api-Key` (69-VALIDATION.md manual row).
- 69-17: tick HYG-01 and HYG-05; add the root MIGRATION rows for both changes (the plan assigns them to 69-17); use `--features s3` for the storage test.
- `crates/doc-examples/src/content.rs:44` constructs `NewsApiFetcher::new(...)` and was not rebuilt here (its signature is unchanged); a workspace build in 69-17 covers it.

## Self-Check: PASSED

- All five modified files and this SUMMARY: FOUND.
- Commits `62dac6fa` and `130bf7f1`: FOUND in `git log`.
