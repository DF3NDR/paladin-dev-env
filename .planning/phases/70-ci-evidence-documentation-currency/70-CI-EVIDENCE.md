# Phase 70 CI Evidence and Documentation Currency — Evidence Record

**Phase:** 70-ci-evidence-documentation-currency
**Branch:** `claude/inspiring-rubin-pf3kvg`
**Written:** 2026-12-24 (plan 70-03 onward)

This record follows the `58-CI-EVIDENCE.md` house form (D-18). Every figure and quotation in it comes from
a command run by the plan that records it, or is labelled as coming from somewhere else. A section with no
result yet says which plan fills it.

---

## Provenance

- **HEAD at the start of plan 70-03:** `39046b02a41b29139fd1649dbeb22d66dc59eaea` (`git rev-parse HEAD`).
- **Toolchain:** `rustc 1.97.1 (8bab26f4f 2026-07-14)` (`rustc --version`).
- **Host:** `Linux 6.18.44-fc-v5705 x86_64` (`uname -srm`), a cloud session container with no Docker
  daemon.

## OpenAI 429 response headers (DOCS-15)

### The fetch

- **Requested URL:** `https://platform.openai.com/docs/guides/rate-limits`
- **Final URL:** `https://developers.openai.com/api/docs/guides/rate-limits`
- **HTTP status:** `200`
- **Fetched (UTC):** 2026-12-24T19:34:55Z
- **Command:** `curl -sSL -o <scratch>/page.html -w '%{http_code} %{url_effective}\n' <requested URL>` — an
  unauthenticated GET with no API key, cookie or project detail; no paid call was made (D-16).
- **Text extraction:** `python3 -I` with the standard library's `html.parser` over the UTF-8 body
  (520,653 bytes), script and style content dropped, HTML entities decoded. Punctuation is kept as the page
  has it (including its curly apostrophes) and nothing is reworded; runs of whitespace are the only thing
  collapsed. The page body stays in the session scratch directory and is not committed.

### Verbatim: the table under "Rate limits in headers"

Lead-in sentence: "Responses can include the following header fields:"

| Field | Sample Value | Description |
|-------|--------------|-------------|
| x-should-retry | false | If the value is false, stop retrying even if the response includes a delay. |
| retry-after-ms | 56000 | How long to wait before retrying, in milliseconds. |
| Retry-After | 56 | When to retry, expressed as a delay in seconds or an HTTP date. |
| x-ratelimit-limit-requests | 60 | The maximum number of requests that are permitted before exhausting the rate limit. |
| x-ratelimit-limit-tokens | 150000 | The maximum number of tokens that are permitted before exhausting the rate limit. |
| x-ratelimit-remaining-requests | 59 | The remaining number of requests that are permitted before exhausting the rate limit. |
| x-ratelimit-remaining-tokens | 149984 | The remaining number of tokens that are permitted before exhausting the rate limit. |
| x-ratelimit-reset-requests | 1s | The time until the rate limit (based on requests) resets to its initial state. |
| x-ratelimit-reset-tokens | 6m0s | The time until the rate limit (based on tokens) resets to its initial state. |

The same table also lists `x-ratelimit-limit-project-tokens`, `x-ratelimit-remaining-project-tokens` and
`x-ratelimit-reset-project-tokens`; see *Findings carried forward*.

### Verbatim: when `Retry-After` may be present

> Project-token headers may be present when a project-scoped token limit applies. Retry-After may be present on 429 responses caused by a temporary rate limit and 503 responses caused by temporary model overload. It does not mean that quota, billing, or other errors that require user action can be resolved by retrying.

### Verbatim: which delay to prefer

From the list introduced by "Apply these rules in order for each HTTP 429.":

> Stop on x-should-retry: false, even with a delay. Return the error and request ID. A value of true doesn’t override cancellation, replay safety, or your limits.

> For a temporary failure, prefer a valid retry-after-ms in milliseconds, then Retry-After in seconds or as an HTTP date. If neither is valid, use bounded exponential backoff with jitter. A missing delay alone doesn’t rule out a retry. Don’t use x-ratelimit-reset-* to schedule a retry. These headers describe when limits reset.

### What Paladin does instead

Paladin does not follow the three pieces of advice quoted above. Line numbers are as of the plan 70-03
commit that added this section.

1. **It reads `Retry-After` first.**
   `crates/paladin-llm/src/rate_limit_headers.rs:505-507` (`hints_from_headers`).
2. **It reads `retry-after-ms` second**, only when `Retry-After` is absent or unusable.
   `crates/paladin-llm/src/rate_limit_headers.rs:508-512`.
3. **It never reads `x-should-retry`.** No non-comment line in `crates/` or `src/` names the header.

A third difference, found while quoting: with no explicit delay, the parser's hints fall back to an
`x-ratelimit-reset-*` value (the largest reset of an exhausted dimension, or the smallest reset when no
dimension reports a remaining count), which the guide says not to use for scheduling a retry.
`crates/paladin-ports/src/output/rate_limit_hints.rs:248-269` (`effective_retry_after`).

No parser line changed in this phase (D-24). The differences are recorded in
`.planning/todos/pending/2026-12-24-openai-retry-header-precedence-and-should-retry.md`.

### What this replaces

The 2026-10-09 operator attestation for the OpenAI header names, recorded in
`.planning/milestones/v0.11.0-phases/43-rate-pacing/43-PROVIDER-HEADER-EVIDENCE.md`. Two statements the rustdoc rested on are not borne out by the
page as fetched: that `retry-after-ms` is not an OpenAI-documented header, and the wording "minimum number
of seconds to wait before retrying a temporary rate-limit error, when present", which is not on the page.
The `error-codes` page was not fetched, so evidence resting on it keeps its 2026-10-09 date.

## Codecov upload (CIREL-11)

Recorded by plan 70-10. Nothing is recorded here yet.

## Bare-host coverage walk (CIREL-12)

Recorded by plan 70-11, from the maintainer's walk of `70-BARE-HOST-RUNBOOK.md`. Nothing is recorded here
yet.

## Findings carried forward

- OpenAI retry-header precedence, `x-should-retry` and the reset-header fallback differ from the guide:
  todo `2026-12-24-openai-retry-header-precedence-and-should-retry.md` (D-24).
- The guide's table lists three project-scoped token headers (`x-ratelimit-limit-project-tokens`,
  `x-ratelimit-remaining-project-tokens`, `x-ratelimit-reset-project-tokens`) that the parser does not
  read. Noted in the same todo.
- The fetched page is public documentation and can change; the quotations above are what it said at the
  recorded time.
