# Phase 66: OpenAI Responses Wire - Research

**Researched:** 2026-12-10
**Domain:** A second wire (`POST /v1/responses`) inside the existing Rust `OpenAIAdapter` (`crates/paladin-llm`), with money-safety (no duplicate invoices, usage settled once), a human-gated live probe (ADR-0061) and public-surface discipline.
**Confidence:** MEDIUM overall. Request/response/stream *shapes* are HIGH-to-MEDIUM (read from the vendor's own current OpenAPI spec, 2026-12-10). Everything about *runtime behaviour* of pro models (latency, usage on `incomplete`/`failed`, keepalives, summary gating, billing on disconnect, sampling refusals) is LOW and is deferred to the probe list below. No Responses behaviour claim is promoted to an assumption.

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

The IDs below are Phase 66's own.

#### Carried forward (locked earlier, not re-decided)
- The Responses wire is a second wire inside `OpenAIAdapter`, not a second adapter. The first commit extracts the shared HTTP and error plumbing out of `openai/adapter.rs` with no behaviour change (ROADMAP Phase 66 scope notes, research synthesis).
- The selector is an operator override on the `#[non_exhaustive]` `ModelOverride` plus a crate-private list of Responses-only ids. It is not a new `ModelProfile` field (no `paladin-ports` change for the selector).
- Requests send `store:false` by default and never use `previous_response_id` (RESP-03).
- Usage settles once on `completed`, `incomplete` and `failed`; reasoning tokens are already inside `output_tokens` and are not added again; a stream that ends without a terminal event is an error, never a truncated success (RESP-02, RESP-04).
- Vision inputs and a structured `response_format` are mapped on the Responses wire, not refused (RESP-07).
- Probe first (ADR-0061): the dated live probe is the first plan, the wire code and scripted-vendor tests proceed without it, and the seeded rows are a separate human-gated tail plan. No [M] or [L] research item becomes an assumption before the probe runs.
- Operator gate shape follows Phase 65 (plan 65-09): offline probe plan with dry-run call counts first, owner `checkpoint:decision` on candidates and spend ceiling second, owner-run live probe third; the raw transcript never enters the tree. The spend ceiling is ruled at that checkpoint, not here.
- Explicit effort stays exact-or-refuse (ADR-0062); nothing is widened from memory.

#### Pro timeout
- **D-01:** Every call on the Responses wire gets a built-in default timeout longer than the adapter-wide `timeout_seconds` (300 s), and an operator can set a per-model timeout under `llm.openai.models.<id>` as an additive field on `ModelOverride`. The built-in default applies to unprofiled pro ids with no configuration.
- **D-02:** The built-in default ships as a conservative placeholder (900 s was the example discussed), recorded as unmeasured. The number is re-ruled at the post-probe owner checkpoint from the latencies the probe measures, the way Phase 65 ruled its post-probe values.

#### No-retry rule
- **D-03:** On the Responses wire the adapter's own retry loop never re-sends once the request bytes may have reached OpenAI. A timeout, a connection drop mid-response, a 5xx and a stream that dies all return on the first attempt. Only a failure that provably happened before sending (connect, DNS, TLS) is retried under `max_retries`. This is deliberately wider than RESP-05's "after a timeout". The chat wire's retry behaviour does not change.
- **D-04:** A post-send failure of a Responses-wire call surfaces as a distinct typed error that the Aegis `RetryPolicy` treats as permanent and that `FallbackLlmAdapter` does not hop on (the existing precedent is `UsageLimitExceeded`, which returns without a hop). The caller decides whether to spend again. The possibly-billed first attempt is flagged as unreconciled usage. — **Reversibility:** costly — the typed error is consumed by the fallback chain, the Aegis retry taxonomy and callers. `LlmError` is already `#[non_exhaustive]`, so a new variant is additive, but it is still a `paladin-ports` public-surface addition (`make api-surface-update`, CHANGELOG).

#### Fail-closed pricing
- **D-05:** An unpriced Responses-wire call is refused only when the Treasurer (spend governance) is active. A library user who calls the adapter directly with no price table still gets a response with `cost: None` and today's warn-once line. The refusal therefore lives in the application layer at admission, not inside the adapter. (The user chose this over the recommended adapter-level refusal before HTTP.)
- **D-06:** The rule is keyed on the wire: with the Treasurer active it covers every model on the Responses wire, both the built-in Responses-only ids and any model an operator overrides onto the wire. Chat-wire models keep today's warn-only behaviour; the wider pricing-coverage check is Phase 67's.
- **D-07:** The seeded pro price rows live as dated, copy-paste rows in `config.example.yml` and the pricing docs, with the probe evidence file recording the prices, their date and their source. Nothing is compiled in. Fail-closed stays the permanent behaviour for an operator who has not added the rows; "seeded" does not mean bundled.
- **D-08:** The price numbers are supplied by the owner at the post-probe checkpoint (the same checkpoint that rules on the seeded model rows), with source and date, and recorded as owner-attested. No agent fetches or recalls prices.

#### Wire override and id list
- **D-09:** The operator override is `llm.openai.models.<id>.wire` and works in either direction on any model. `wire: responses` moves any model onto the Responses wire (this is how a new pro id works before a release lists it). `wire: chat` forces a listed id back to chat as the escape hatch if the built-in list is wrong. With no override every existing model's request is unchanged.
- **D-10:** The built-in Responses-only list starts with the four ids the 50.1 probe measured returning a chat-endpoint 404 on 2026-10-20: `gpt-5.5-pro`, `gpt-5.4-pro`, `gpt-5.2-pro` and `gpt-5-pro`. The Phase 66 probe may add ids it measures the same way; its candidate set stays the four pro ids (no codex or o-series widening). Nothing is listed from documentation or memory.
- **D-11:** The typed "this model needs the Responses wire" error (RESP-06) fires in both places: before HTTP when a listed id is forced to chat by override, and by mapping OpenAI's "not a chat model / only supported in v1/responses" 404 for an unlisted id. In both cases the message names the fix: set `llm.openai.models.<id>.wire: responses`.
- **D-12:** A request that carries tools (Arsenal armaments) to a Responses-wire model is refused before HTTP with a typed error saying tool calling is not supported on the Responses wire yet. The model's capability flags report no tool support, so a Paladin with an Arsenal is caught at validation. Tools are never silently dropped.

#### Reasoning summaries (RESP-08)
- **D-13:** The opt-in is per model in operator config: `llm.openai.models.<id>.reasoning_summary` on `ModelOverride`, off unless set. No `LlmRequest` field and no `paladin-ports` change.
- **D-14:** The value is a vendor summary level passed through exactly (for example `auto`, `concise`, `detailed`). Only levels the Phase 66 probe saw accepted are valid config values; any other value is refused at config load. The probe plan must therefore exercise the summary levels.
- **D-15:** If summaries are opted in and OpenAI refuses them (for example an unverified organisation), the call fails loud with a typed error naming the setting to turn off. Nothing is re-sent without summaries.
- **D-16:** Summary text lands in the existing typed fields: `LlmResponse.reasoning` for `generate` and `StreamingResponse.reasoning` fragments in wire order for `generate_stream`, streamed as they arrive. No new field and never `metadata`. With summaries off the field stays `None`, so serialized responses are unchanged.

### Claude's Discretion
- The exact placeholder number in D-02, provided it is recorded as unmeasured and re-ruled after the probe.
- Names of the new typed errors and of the `ModelOverride` fields beyond the YAML keys fixed above (`wire`, `reasoning_summary`); the timeout key name.
- How `incomplete` and `failed` responses surface to the caller (finish reason versus error) within the locked "usage settles once on all three" rule, and how an error carries usage to settlement.
- Stream timeout mechanics (idle versus total) under D-01.
- How the application layer learns which wire a model resolves to for D-05/D-06.
- Module split of `openai/adapter.rs` in the no-behaviour extraction commit.

### Deferred Ideas (OUT OF SCOPE)
- Background mode for pro calls (RESP-11, v2): reconsidered only if the probe shows streaming cannot hold a pro call.
- Wire-level tool calling on the Responses wire (RESP-12, v2); until then D-12 refuses.
- Probing codex and o-series ids as Responses-only candidates: not in this phase's probe; reachable by `wire: responses` override.
- Per-request reasoning-summary opt-in on `LlmRequest`: a `paladin-ports` change, not taken.
- Compiled-in default price rows: not taken (D-07).
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| PROV-05 | A developer can call an OpenAI pro-tier model through the existing OpenAI adapter with `generate`, over the Responses wire | Wire dispatch seam in `generate`/`generate_stream`; request/response shapes from the vendor OpenAPI (ledger R-01..R-12); module split recommendation |
| RESP-01 | Wire chosen per model by operator override + built-in Responses-only list; every existing chat model's request byte-identical | `wire_for` selector (Pattern 1); golden-first pin over all 19 seeded ids x stream/non-stream (Pitfall 18); `ModelOverride.wire` |
| RESP-02 | `generate_stream` works; a stream ending without a terminal event is an error | Stream state machine (Pattern 4); SSE framing R-09..R-11; `SseLines` reuse + line-bound risk (Pitfall 7) |
| RESP-03 | `store:false` by default, never `previous_response_id` | Spec: `store` default true, 30-day retention (R-03); request builder always sends `store:false` incl. vision |
| RESP-04 | Usage settled once on `completed`/`incomplete`/`failed`; reasoning tokens not double counted | Terminal events carry full `Response` (R-10); `PostSendFailure` carries `billed`; `usage_reconcile` total check; probe P-04/P-05 settle usage-on-incomplete |
| RESP-05 | Longer per-model timeout; never auto-retried after a timeout | `RequestBuilder::timeout` per request (verified in reqwest 0.12.28 source); D-03 classification at `reqwest::Error`; recommendations (i), (iv) |
| RESP-06 | Responses-only model on chat returns a typed error naming the fix | Reuse `UnsupportedParameter{param:"wire"}`; 404 body mapping beside `signals_insufficient_quota`; D-09/D-11 conflict flagged |
| RESP-07 | Vision inputs and structured `response_format` over the Responses wire | `generate_with_vision` is a separate, chat-hard-coded path (finding F-5); flat `text.format` json_schema; `input_image.detail` required (R-06) |
| RESP-08 | Opt-in reasoning summaries | `reasoning.summary` enum auto/concise/detailed (R-04); `ReasoningSummary` enum on `ModelOverride`; D-15 mapping; probe P-09 |
| RESP-09 | Dated live probe with spend ceiling first; rows seeded from it; fail closed on pricing until then | Phase 65 gate template; probe item list; D-05 reading; tail plan |
| RESP-10 | switching-providers and reasoning-effort docs cover the wire, `store` default, timeout behaviour | Docs edit list incl. stale sentences and a heading collision (Pitfall 13) |
</phase_requirements>

## Project Constraints (from CLAUDE.md)

- TDD (red-green-refactor); **82 % workspace line coverage** floor (ADR-0006), CI `coverage` job (cargo-llvm-cov is not installed locally). All public APIs need rustdoc/`# Examples` (paladin-llm has `doctest = false`, so the `# Examples` gate in `make clean-code` / `make check-api-examples` is the check).
- Dependencies flow inward only: core -> nothing; application/ports -> core; adapters -> core + ports. The application layer must not import `paladin-llm`.
- Medieval-military ubiquitous language in code/docs/comments (Paladin, Battalion, Garrison, Arsenal, Citadel, Herald, Quest, Treasurer, Cadence, Commissary).
- No `unwrap()`/`expect()`/`panic!` in library code; prefer borrowing; keep iterators lazy.
- Before committing a parent task: `cargo test` -> `cargo fmt --check` -> `cargo clippy -- -D warnings` -> `make api-surface` (intentional change: `make api-surface-update` + CHANGELOG), conventional commits; stop after each major task.
- Security: `make security`, `cargo clippy -- -D warnings`, and the manual credential-handling review in `.github/instructions/security.instructions.md` (redact before truncate; no key in logs/Debug; credentialed clients never follow redirects). Do not reintroduce Snyk; CodeQL is advisory only.
- Git attribution on commits: `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>` and the `Claude-Session` trailer from the session reminder.

## Summary

The Responses wire is a contained addition: one new private module (`openai/responses.rs`), a selector, a handful of additive types, and **one** new `paladin-ports` variant. Nearly all of the money-safety machinery already exists and is generic over `LlmError::billed_usage()` / `with_billed_usage()` (pricing decorator, spend scope, fallback hop bills) and over `LlmError::transience()` (Aegis `RetryPredicate::admits`, `FallbackLlmAdapter::after_failure`). A new variant with `transience() == Permanent` and a `billed` field therefore reaches the ledger and is excluded from every retry/hop layer with **no change to `aegis.rs` or `fallback.rs`**. The real work is (a) classifying failures at the `reqwest::Error` site before they are string-erased, (b) a strict stream state machine, (c) a golden-first byte-identity pin for chat, and (d) the human-gated probe.

The previous project research used a stale OpenAPI snapshot (`manual_spec` branch, no `gpt-5` ids). The vendor's `master` spec (fetched 2026-12-10, mentions `gpt-6.2-astra`, `gpt-5.6`, 2026-12-11 shutdown dates) settles many items the research tagged [L]: `incomplete_details.reason` values, the `status` enum, usage field names, that terminal stream events carry the full `Response`, the flat `text.format` shape, `reasoning.summary` levels, absence of `stop`/penalties/`n`, `max_output_tokens` minimum 16, and that `POST /responses` declares no `Idempotency-Key`. Behaviour (what pro models actually do) stays unmeasured and is itemised for the probe.

Five findings change planning and are flagged for the planner/owner (details in "Premise corrections and conflicts"): (1) **D-09 and D-11 contradict each other** for a listed id with `wire: chat`; (2) **D-12's premise does not exist** in the tree (`LlmRequest` has no tools field; Arsenal tools are a prompt-text envelope, ADR-0042); (3) **the Treasurer already refuses any unpriced model at admission for agent-kind runs, wire-agnostically**, so D-05/D-06 need almost no new application code for that surface and the real gap is workflow-graph nodes (Phase 67's listing method); (4) **vision is a separate trait path** (`VisionCapableLlm`) hard-coded to `/chat/completions` with an allowlist that excludes pro ids and its own 429/5xx retry loop; (5) **the 4096 default `max_tokens` is a billed-and-useless trap on this wire** and the unprofiled fallback profile would send the framework's fabricated `temperature 0.7` to a model that likely rejects it.

**Primary recommendation:** Pin chat bytes with a golden table first, extract plumbing into `openai/http.rs` with no behaviour change, add `LlmError::PostSendFailure { provider, model, detail, billed }` (Permanent), build `openai/responses.rs` classifying pre-send vs post-send at `reqwest::Error` (`is_connect() && !is_timeout()` is the only retryable class), time-bound each call with `RequestBuilder::timeout`, and run the probe from the item list below before any row, price or timeout is ruled.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Wire selection (override + built-in ids) | Adapter (`paladin-llm`, `openai/wire.rs`) | Config layer (`config/layers.rs` validates) | Vendor protocol detail; must not touch `paladin-ports::ModelProfile` |
| Request/response/stream mapping | Adapter (`openai/responses.rs`) | Shared guards (`response_guards`, `usage_reconcile`, `sampling`, `reasoning`) | Same plumbing as chat, new envelope only |
| Retry / no-retry classification | Adapter (`reqwest::Error` site) | Port taxonomy (`LlmError::transience`) | Only the adapter can see connect vs post-send before string erasure |
| Typed error + billed-usage carriage | Ports (`LlmError`) | Decorators (`PricingLlmAdapter`, spend scope) price and settle | Existing generic plumbing consumes `billed_usage()` |
| Fallback/Aegis non-retry | Core (`RetryPredicate::admits`) and `FallbackLlmAdapter` | - | Both key on `Transience::Permanent`; no code change |
| Spend admission refusal for unpriced models | Application (`Treasurer::admit_for_model`) | Composition root (facade) | Already model-keyed; ADR-0052 rejected refusing inside the pricing decorator |
| Per-model timeout | Adapter (per-request `RequestBuilder::timeout`) | Config (`ModelOverride.timeout_seconds`) | Client is built once with a client-wide timeout |
| Pricing rows | Operator config (`treasurer.pricing`) | Docs/`config.example.yml` (dated, owner-attested) | D-07/D-08: never compiled in |
| Live probe | Harness (`examples/live_vendor_smoke.rs`) + planning docs | Owner (key, spend) | ADR-0061 evidence rule |

## Source Access and Confidence Ledger

What could and could not be fetched this session (2026-12-10):

| Source | Result | Use |
|--------|--------|-----|
| `https://raw.githubusercontent.com/openai/openai-openapi/master/openapi.yaml` (OpenAPI 3.1.0, `info.version` 2.3.0, 4,454,980 bytes) | **Fetched and parsed** | Primary source for shapes. Tag `[CITED: openai-openapi master, fetched 2026-12-10]` |
| `.../manual_spec/openapi.yaml` (3.0.0, 1.37 MB) | Fetched; **stale** (no gpt-5 ids). Do not use | The earlier research's source |
| `platform.openai.com`, `developers.openai.com` (docs, model pages, guides) | **Blocked** (proxy 403; WebFetch DNS refusal). Not circumvented | Only via web-search digests |
| `github.com`, `api.github.com` | Blocked (403) | - |
| Web search digests (OpenAI docs titles, community forum, third-party gateways) | Available; seam tier `websearch` = LOW, MEDIUM only when corroborated by the spec | Tag `[CITED: search digest, not fetched]` LOW |
| reqwest 0.12.28 and mockito 1.7.2 source in `~/.cargo/registry` | Read | `[VERIFIED: crate source]` |
| Training knowledge | Not relied on for any Responses claim | - |

The spec's `x-oaiMeta` examples are documentation samples, **not measurements**. No price figure appears anywhere in this document (D-08).

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `reqwest` | 0.12.28 (locked) with `json`, `stream` | HTTP; per-request `RequestBuilder::timeout`; `Error::is_connect/is_timeout` | Already the adapter's client; `[VERIFIED: ~/.cargo/registry reqwest-0.12.28/src]` |
| `serde` / `serde_json` | workspace | Lenient Responses structs; `output[]` items as `Value` | Already used |
| `futures` | workspace | `bytes_stream`, stream combinators | Already used |
| `tokio` | workspace (`test-util` in dev) | `start_paused` for backoff tests | Already used |
| `mockito` | 1.7.2 (dev) | Scripted vendor; `with_chunked_body` can sleep between writes and return `Err` to abort the response `[VERIFIED: mockito-1.7.2/src/mock.rs:464-482]` | Already the crate's scripted-vendor tool |

### Supporting (existing crate-internal modules the wire must go through)
`sse::SseLines`, `redaction` (`diagnostic_excerpt`, `redact_credentials`, `bounded_excerpt`), `http_status::map_http_status_with_hints`, `rate_limit_headers`, `response_guards` (`classify_completion`, `bill`, `StreamCompletion`), `usage_reconcile::UsageLog`, `sampling::{apply, apply_response_format, check_max_tokens}`, `reasoning::{in_force, admit, mask_effort}`, `backoff::exponential_backoff`, `registry::ModelRegistry`.

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Hand-rolled wire | `async-openai` | Pins `reqwest ^0.13` (second reqwest), duplicates Chat types, bypasses redaction/no-redirect/Cadence/conformance. Rejected (STACK.md, ANTHROPIC-style SDKs also forbidden by REQUIREMENTS "Out of Scope") |
| Second adapter | `OpenAIResponsesAdapter` | Second `LlmConfig` field (semver break), feature flag, factory row, swap-matrix row, split Cadence 429 budget. Rejected (locked) |
| Per-request `RequestBuilder::timeout` | Second `reqwest::Client` with `read_timeout` | `ClientBuilder::read_timeout` is client-wide only; 0.12.28 has no per-request read timeout. A second client doubles pools for no gain before the probe |

**Installation:** none. No package is added. **Version verification:** `grep -A2 'name = "reqwest"' Cargo.lock` shows 0.12.28 and 0.13.4 (0.13 is another dependent's); `crates/paladin-llm/Cargo.toml` pins workspace `reqwest` with `json`,`stream`.

## Package Legitimacy Audit

No external package is installed, added or upgraded by this phase. The `gsd-tools query package-legitimacy check` gate has nothing to evaluate.

| Package | Registry | Age | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----|-----------|-------------|---------|-------------|
| (none) | - | - | - | - | - | n/a |

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none

## What the Code Looks Like Today (verified; corrections to CONTEXT.md)

`[VERIFIED: codebase]` unless stated. Phase 65 landed; `openai/adapter.rs` is unchanged at 4,443 lines (non-test code is lines 1-1413, tests 1415-4443).

| Item | Real location / signature | CONTEXT.md said | Note |
|------|---------------------------|-----------------|------|
| `make_request_with_retries` | `adapter.rs:998` | ~992 | Retries every error except `AuthenticationError`, `RateLimitExceeded`, `UsageLimitExceeded`; `ProcessingError` (Unknown transience) **is retried** |
| `map_usage` | `adapter.rs:973` (`fn map_usage(OpenAIUsage) -> (TokenUsage, Option<u32>)`) | ~973 | Returns vendor total for `usage_log.record` |
| HTTP client | `OpenAIAdapter::new`, `adapter.rs:637-649`: `.timeout(config.timeout_seconds)` + `.redirect(Policy::none())` | ~638 | No `connect_timeout`/`read_timeout` set |
| `generate` / `generate_stream` | `adapter.rs:1256` / `1320` | - | `generate_stream` has **no retry loop at all** today; `make_streaming_request` `:1086` |
| Auth/org header block | duplicated at `:1051`, `:1094`, `:1343` and `vision.rs:214` | - | Extraction target `authed_post` |
| `ModelOverride` | `registry/mod.rs:374`, `#[serde(default, deny_unknown_fields)]`, `#[non_exhaustive]`, derives `Default, PartialEq, Serialize, Deserialize`; `apply_to` only merges profile fields | line 374 | New fields are **not** profile fields; adapter must read them from `config.model_overrides` |
| `REASONING_DEFAULT_TIMEOUT_SECONDS` | `registry/mod.rs:67` = **300** (`pub(crate)`) | "precedent for a longer built-in default" | It equals OpenAI's 300; precedent is "reasoning default = 300 s", not "longer". OpenAI's `resolve_layers` passes `&|_| false`, so it never applies to OpenAI |
| `sse.rs` | `SseLines` is **generic line reassembly** (4 MiB `MAX_PENDING_BYTES`, discards an over-long unterminated line) | "assumes `data: {choices...}` and `[DONE]`" | **Wrong.** The `data: ` prefix and `[DONE]` assumptions live in `make_streaming_request`'s closure (`:1167-1171`), not in `sse.rs`. `SseLines` is reusable as is |
| `LlmError` | `paladin-ports/src/output/llm_port.rs:383`; `transience()` `:1029` (exhaustive in-crate) | line 383 | `UnsupportedParameter` already exists (Phase 51, Permanent) |
| `billed_usage` / `with_billed_usage` | `:938` / `:893`; carry only on `EmptyCompletion`, `Refusal`, `AllProvidersFailed` | - | New variant must be added to both |
| `RetryPolicy` | `paladin-core/.../aegis.rs:99`; `RetryPredicate::admits` `:~180` keys on `Transience` only | line 99 | No change needed |
| `FallbackLlmAdapter::after_failure` | `fallback.rs:608`: `Permanent && !hops_past` returns the error | `UsageLimitExceeded` precedent | Same path serves the new variant; also routes `err.billed_usage()` into hop bills |
| `LlmResponse.reasoning` / `StreamingResponse.reasoning` | `llm_port.rs:1499` / `:1807`; builders `with_reasoning` `:1605` / `:1929` | ~1499/~1807 | Correct |
| 50.1 seed probe | now `.planning/milestones/v0.11.0-phases/50.1-consumer-surface-readiness/50.1-SEED-PROBE.md` | `.planning/phases/50.1-.../` | **Moved**; the folded todo still cites the old path |
| `PROBE_DATES` | `registry/mod.rs:1405` = `["2026-10-15","2026-10-20","2026-12-09"]`; test `every_entry_carries_a_recorded_probe_date` | - | Phase 66 appends its probe date (re-read at execution; append, never overwrite) |
| Seeded OpenAI table | `registry/seeded.rs:649`, 19 rows; module comment `:620` says the four pro ids "are not seeded" | - | Golden table iterates these 19 + an unprofiled id |
| Conformance | `conformance.rs` is a private `#[cfg(test)]` module (`lib.rs:82`); `pub enum Wire { OpenAiChat, Gemini, Anthropic }` | - | Adding `Wire::OpenAiResponses` has **no public surface** cost |
| Existing byte-identity pins | golden `tests/golden/reasoning_unset/openai.json` (one body, `gpt-4o`, non-stream); in-source `openai_request_without_response_format_is_byte_identical_to_today` | "golden test beside the swap matrix" | Existing golden is far too narrow for RESP-01 |
| `live_vendor_smoke` | 5,666 lines; `enum Wire { OpenAiChat, AnthropicMessages, GeminiGenerate }`; `PROBE_TIMEOUT_SECS = 120`; `--timeout-seconds` only affects `--effort-smoke` | needs the Responses wire | A 120 s client timeout would cut every pro call; Responses mode needs its own configurable timeout and a stream reader |
| Treasurer | `src/application/services/treasurer/{mod,guard,evaluate,derive,policy}.rs`; `admit_for_model` `mod.rs:623`; `AdmissionError::ModelUnpriced` `derive.rs:127` | D-05/06 imply new admission logic | **Already model-keyed and wire-agnostic** (see Premise corrections) |
| Vision | `openai/vision.rs`: `VisionCapableLlm::generate_with_vision` `:370`, `VisionPort::analyze_image` `:455`; hard-coded `{base}/chat/completions` (`:216`); `VISION_MODELS` allowlist (gpt-4o family only, `:100`); own retry loop retrying 429 and 5xx; `Usage` drops reasoning/cache | "existing vision mapping (RESP-07)" | Not a mapping to reuse; a separate non-streaming path (finding F-5) |

## Architecture Patterns

### System Architecture Diagram

```
caller: PaladinExecutionService / direct LlmPort user
  |  Pricing( Cadence( Fallback?( OpenAIAdapter ) ) )   <- decorators unchanged; price terminal chunk / billed error once
  v
OpenAIAdapter::generate | generate_stream | generate_with_vision | analyze_image
  |
  +-- wire_for(model):  config.model_overrides[model].wire ?? (model in RESPONSES_ONLY ? Responses : Chat)
  |
  +-- Chat  ---------> today's code, byte-identical request, today's retry loop (unchanged)
  |
  +-- Responses
        |-- build: sampling::apply(profile masked: stop NotSent) ; reasoning::admit -> reasoning{effort,summary}
        |         check_max_tokens (+ min 16) ; text.format (flat) ; input=[{role,content}] ; store:false ; no previous_response_id
        |-- timeout = override.timeout_seconds ?? max(config.timeout_seconds, RESPONSES_DEFAULT_TIMEOUT)   (RequestBuilder::timeout)
        |-- send ------ error at reqwest::Error ----+-- is_connect && !is_timeout : PRE-SEND -> retry (max_retries, backoff)
        |                                           +-- anything else           : POST-SEND -> LlmError::PostSendFailure (Permanent), return
        |-- HTTP status:  429/401/402/400/404/3xx -> shared mapper (404 "responses-only" body -> UnsupportedParameter{wire})
        |                 408 / 5xx               -> PostSendFailure (no retry, no hop)
        |-- 2xx non-stream: parse lenient Response
        |       status completed  -> classify_completion -> Ok(LlmResponse)  [usage once, reconciled]
        |       status incomplete -> finish Length|ContentFilter|Error(..) ; no text -> EmptyCompletion{billed}
        |       status failed     -> PostSendFailure{billed = usage if any}
        |       cancelled|queued|in_progress|missing -> PostSendFailure
        |-- 2xx stream: SseLines -> per `data:` JSON by `type`
                output_text.delta -> delta ; refusal.delta -> observe_refusal ; reasoning_summary_text.delta -> reasoning fragment
                response.completed|incomplete|failed -> exactly ONE terminal item (usage once) then stop reading
                `error` event / body error / EOF-without-terminal / over-long line -> Err(PostSendFailure), never a truncated Ok
```

### Recommended Project Structure
```
crates/paladin-llm/src/openai/
├── adapter.rs     # config, OpenAIAdapter, LlmPort impl, wire dispatch; shrinks; re-exports keep `paladin_llm::openai::adapter::*` paths
├── http.rs        # NEW (extraction commit): INSUFFICIENT_QUOTA + signals_insufficient_quota, snapshot_rate_limit_hints,
│                  #   map_status_error(api_key, status, body, hints), authed_post(client, base, path, key, org),
│                  #   run_with_retries(max_retries, attempt_fn, may_retry_fn)  (backoff/jitter schedule unchanged)
├── wire.rs        # NEW: OpenAiWire (re-exported from registry), RESPONSES_ONLY_MODELS, wire_for, RESPONSES_DEFAULT_TIMEOUT_SECONDS
├── responses.rs   # NEW: request types, lenient response types, parse, stream state machine, usage map, error classification
├── vision.rs      # dispatch on wire (Responses vision builder)
└── embedding.rs
```
Keep tests in `adapter.rs` initially (`use super::*`); widen moved items to `pub(super)`/`pub(crate)` rather than moving 3,000 lines of tests in the no-behaviour commit.

### Pattern 1: Wire selector (exact match, no sniffing)
```rust
// Source: CONTEXT D-09/D-10; registry lookups are exact-match everywhere in this crate.
pub(crate) const RESPONSES_ONLY_MODELS: &[&str] =
    &["gpt-5.5-pro", "gpt-5.4-pro", "gpt-5.2-pro", "gpt-5-pro"]; // 50.1-SEED-PROBE.md run 1, 2026-10-20

pub(crate) fn wire_for(overrides: &BTreeMap<String, ModelOverride>, model: &str) -> OpenAiWire {
    match overrides.get(model).and_then(|o| o.wire) {
        Some(wire) => wire,
        None if RESPONSES_ONLY_MODELS.contains(&model) => OpenAiWire::Responses,
        None => OpenAiWire::Chat,
    }
}
```
Dated snapshot ids (`gpt-5.5-pro-2026-04-23`, `gpt-5-pro-2025-10-06`, both in the 50.1 listing) are **not** matched; they take the chat path, get the vendor 404 and the typed error naming `wire: responses`. That is the designed behaviour of D-11's second branch.

### Pattern 2: Classify at the `reqwest::Error`, not after string erasure
```rust
// Source: reqwest 0.12.28 src/error.rs:147 (is_connect walks the source chain for hyper_util connect errors)
enum SendFailure { PreSend(String), PostSend(String) }
fn classify_send(err: &reqwest::Error) -> SendFailure {
    let text = err.without_url().to_string(); // never put the URL/credential into a message
    if err.is_connect() && !err.is_timeout() { SendFailure::PreSend(text) } else { SendFailure::PostSend(text) }
}
// PreSend  -> LlmError::NetworkError(..)   (Transient; retried under max_retries by run_with_retries)
// PostSend -> LlmError::post_send_failure(provider, model, "... may have been billed; not re-sent")
```
Anything else (timeout, body read error, pooled-connection "closed before message completed", HTTP/2 reset) is post-send by construction: conservative and safe.

### Pattern 3: `PostSendFailure` (the one `paladin-ports` addition)
```rust
// paladin-ports, additive on #[non_exhaustive] LlmError
#[error("Call to provider '{provider}' (model '{model}') failed after the request was sent and was not re-sent; it may have been billed: {detail}")]
#[non_exhaustive]
PostSendFailure { provider: String, model: String, detail: String, billed: Option<Box<BilledUsage>> },
// transience() => Permanent ; billed_usage()/with_billed_usage() gain an arm ; ctor LlmError::post_send_failure(..)
// label arms: paladin-battalion llm_decision.rs:~312 ("post-send failure"), llm_failure.rs:~118 typed_origin (provider)
```
One variant serves transport failures (`billed: None`) and a `failed` terminal (`billed: Some` when the vendor reported usage). `detail` is redacted-then-bounded text only (`diagnostic_excerpt`).

### Pattern 4: Stream state machine (never Ok without a terminal event)
States: `Reading` -> (`Terminal` | `Failed`). On each complete `data:` line: parse `{"type": ...}` leniently; unknown types ignored; after `Terminal`/`Failed` ignore all further lines. At the end-of-body sentinel (`None` in the existing `.chain(iter([None]))`) in `Reading`: emit `Err(PostSendFailure{"stream ended without a terminal event"})`. `error` events and body-read errors are `PostSendFailure`, **not** `NetworkError`/`ProcessingError` (Transient/Unknown would be retried or hopped). Prefix parse: `strip_prefix("data:")` then `trim_start()` (the chat code requires `"data: "`).

### Pattern 5: Request body (Responses)
```json
{"model":"gpt-5.5-pro","input":[{"role":"user","content":"..."}],"store":false,"stream":false,
 "max_output_tokens":4096,"reasoning":{"effort":"high","summary":"auto"},
 "text":{"format":{"type":"json_schema","name":"x","schema":{},"strict":true}}}
```
`[CITED: openai-openapi master]` `input` accepts `[{role, content}]` (`EasyInputMessage` requires only `role`,`content`), so `convert_to_messages` output is reused verbatim; `function` role is not in `user|assistant|system|developer` and must be refused with `InvalidPrompt`, not remapped. Omit `reasoning` entirely when neither effort nor summary is set. Never send `stream_options.include_usage` (the Responses `stream_options` has only `include_obfuscation`).

### Anti-Patterns to Avoid
- **Reusing chat `make_request_with_retries` unchanged** - it retries `ProcessingError`/`ProviderError 5xx`/`NetworkError` after send.
- **Mapping a post-send failure to `NetworkError`, `Timeout` or `ProcessingError`** - Transient/Unknown; `TransientAndUnknown` Aegis policy and the fallback chain would re-send.
- **Settling on `response.created`/`in_progress`/`output_item.done`** - `usage` is `null` there; only the three terminal events carry the final `Response`.
- **Deserialising the whole `Response` with `deny_unknown_fields` or a closed `output` enum** - hosted-tool/new item types would break parsing.
- **Name-sniffing (`-pro` suffix) wire routing** - out of scope and contradicts the evidence rule.

## Discretion Recommendations (the six areas)

### (i) D-02 placeholder timeout and recording it as unmeasured
Recommend `RESPONSES_DEFAULT_TIMEOUT_SECONDS = 1800` (`pub(crate) const` in `openai/wire.rs`). Rationale: a too-short timeout is the expensive failure (billed call lost, no retry by design), a too-long one only delays; secondary reports put long reasoning at 7-19 minutes and one forum report over an hour (S-06, LOW), which a 900 s placeholder would cut. 900 s (CONTEXT's example) is acceptable if the owner prefers; it is the planner's/owner's call, both satisfy D-02. Recording: doc comment starting `UNMEASURED placeholder (Phase 66 D-02)`, a test that pins the literal (so the post-probe re-ruling is a one-line change plus that test), one `warn!` per (adapter, model) the first time the *built-in* default (not an operator value) is applied, and a sentence in the docs. Effective timeout: `override.timeout_seconds ?? max(config.timeout_seconds, RESPONSES_DEFAULT_TIMEOUT_SECONDS)` so an operator's larger adapter-wide value is never shortened.

### (ii) Names
- `ModelOverride.wire: Option<OpenAiWire>` (YAML `wire`; `chat` | `responses`), `ModelOverride.reasoning_summary: Option<ReasoningSummary>` (YAML `reasoning_summary`; `auto` | `concise` | `detailed`, the spec's enum), `ModelOverride.timeout_seconds: Option<u64>` (YAML `timeout_seconds`, validated >= 1; same key name as the provider-level field; honoured on whichever wire the model uses, unset = unchanged behaviour).
- New public types `paladin_llm::registry::{OpenAiWire, ReasoningSummary}`: `#[non_exhaustive]`, serde `snake_case`, `Display`, `# Examples`. Typed enums make D-14's "refused at config load" fall out of serde (`unknown variant` names the valid ones). Pre-probe the accepted set is the spec's three `[CITED]`; the tail plan prunes any level the probe saw rejected on every candidate (same unreleased milestone, so pruning is not a break).
- Config-layer refusal in `config/layers.rs::resolve` (precedent: the `reasoning_wire` check at `:496-501`): `wire`, `reasoning_summary` and per-model `timeout_seconds` in any provider block other than `openai` are a resolve problem naming provider and key, so a typo under `llm.kimi.models.x` is never silently inert.
- Errors: reuse `LlmError::UnsupportedParameter` (already Permanent, already has `llm_failure`/`llm_decision` label arms and a `reason` field designed to name the fixing key) for the wire refusal (`param:"wire"`, `value:"chat"`, reason ends `set llm.openai.models.<id>.wire: responses`), the summary refusal (`param:"reasoning.summary"`, reason names `llm.openai.models.<id>.reasoning_summary`), and per D-12. One new variant only: `LlmError::PostSendFailure`. (A5/A6 in the Assumptions Log: planner may prefer dedicated variants; each extra variant is another `paladin-ports` change plus two label arms.) Tweak the `UnsupportedParameter` rustdoc: it says "refused before any HTTP call"; the vendor-404 mapping is after HTTP and billed nothing.

### (iii) `incomplete` / `failed` surfacing and usage carriage
- `completed`: `Ok(LlmResponse)` through `classify_completion` (refusal wins; empty text -> `EmptyCompletion`).
- `incomplete`: map `incomplete_details.reason` (`[CITED]` enum `max_output_tokens`, `max_messages`, `content_filter`, `steered`): `max_output_tokens` -> `FinishReason::Length`, `content_filter` -> `ContentFilter`, anything else/absent -> `FinishReason::Error("incomplete: <reason|unspecified>")` (never `Stop`; precedent M-B-62). Text present -> `Ok` with the usage once; no visible text (likely for a pro call that spent its cap thinking) -> `EmptyCompletion` with `billed` via the existing `bill()`.
- `failed`: `Err(PostSendFailure{ detail: redacted error.code+message, billed: usage if present })`.
- `cancelled`, `queued`, `in_progress`, or no status on a non-background response: `PostSendFailure` (billed from usage if present).
- Usage carriage: nothing new in the pricing/spend path; `PricingLlmAdapter::price_billed_error` and `HOPPED_BILLS` already key on `billed_usage()`. The work is the two match arms in `llm_port.rs`. If a terminal event arrives with `usage: null` the error carries `billed: None` and the detail says "usage not reported; possibly billed" (this is the "flagged as unreconciled" of D-04; an error has no metadata map, so the flag is the variant itself plus its text).

### (iv) Stream timeout mechanics
Use one total deadline per call via `RequestBuilder::timeout(effective)`; reqwest applies it from connect to the end of the body, so it bounds a stream exactly as the client-wide timeout bounds today's chat stream `[VERIFIED: reqwest-0.12.28 src/async_impl/request.rs:285-293]`. Do **not** add an idle bound before the probe: `ClientBuilder::read_timeout` is client-wide only and would need a second client, and the inter-frame gap on a pro stream is unmeasured (S-03 claims a 30 s keepalive, LOW; the spec lists no `keepalive` event type, so the parser must ignore unknown types). P-06 records the max gap; a post-probe idle guard (`tokio::time::timeout` around `bytes_stream().next()`) can be added if justified. Also raise the per-line cap for this wire (finding Pitfall 7).

### (v) How the application layer learns the wire (D-05/D-06)
It mostly does not need to. `Treasurer::admit_for_model` is keyed on the **model id** and refuses `ModelUnpriced` for any unpriced model when a principal has a ceiling (`submission.rs:506`, re-derived at dispatch `worker.rs:2077-2090` as halt `model_unpriced`, HTTP `agent_controller.rs:346`, schedules `schedule/service.rs:392`). A pro id with no price row is therefore refused on the agent-kind surface with zero new code. Recommendation: (a) prove it with named tests (Treasurer with ceiling + `gpt-5.5-pro`/an override-moved model and no row -> `ModelUnpriced`; with a row -> admitted); (b) do **not** add wire knowledge to `src/application`; (c) do **not** add facade API (Treasurer builder) in this phase; (d) record that workflow-graph nodes use `admit` (no model) and per-superstep guards, so a pro node with no price row yields `cost: None` and a warn-once line until Phase 67's `AssistantResolver` listing method (todo `pricing-coverage-check-at-graph-registration`). If the owner insists D-06 must cover graph nodes now, the minimal mechanism is a composition-root-supplied `price_required` set (built-in ids + `wire: responses` overrides, exposed by one `pub fn` in `paladin-llm`) consulted by that listing; that is Phase 67's seam and facade API surface, so flag it (Open Question Q3).

### (vi) Module split of `adapter.rs`
See "Recommended Project Structure". Sequence: (1) golden pin commit (no source change); (2) extraction commit moving only shared plumbing to `http.rs` (`signals_insufficient_quota`, `snapshot_rate_limit_hints`, the body of `map_error_with_hints` as a free fn taking `api_key`, `authed_post`, and `run_with_retries(max_retries, attempt, may_retry)` whose chat predicate is exactly today's `!matches!(AuthenticationError|RateLimitExceeded|UsageLimitExceeded)`); chat/vision/embedding keep calling the same behaviour; `adapter.rs` keeps public paths via re-exports. Acceptance: the golden table and the existing 3,000 lines of in-file tests pass untouched.

## D-05 / Success Criterion 5: how to state it honestly

Roadmap SC5 says "until then the pro ids fail closed on pricing"; D-05 scopes refusal to deployments with the Treasurer active. Both are met by stating, in the plans, the docs and the verification, exactly this:

> With the Treasurer active and a principal that has a ceiling, an agent run on a model with no price row is refused (`ModelUnpriced`, HTTP 422 / halt `model_unpriced`) before any row is written and again at dispatch. This already covers every Responses-wire model, so the pro ids are refused until the operator adds a dated price row to `treasurer.pricing`. A caller using the adapter directly with no price table, a principal without a ceiling, and (until Phase 67) a model reached only through a workflow-graph node are **not** refused: the call returns `cost: None` and the existing one-time warning.

Verification must therefore name two proofs: the Treasurer-refusal test and an adapter-direct test showing `cost: None` plus the warn-once line on a pro call. Docs (RESP-10) carry the same sentence. Do not describe the adapter as "failing closed".

## Premise corrections and conflicts in CONTEXT.md (planner must resolve)

1. **D-09 vs D-11 contradict.** D-09: `wire: chat` "forces a listed id back to chat as the escape hatch if the built-in list is wrong". D-11: the typed error fires "before HTTP when a listed id is forced to chat by override". If it fires pre-HTTP, the escape hatch can never reach chat. Recommended reading (keeps D-09 whole): honour `wire: chat` (the call goes out); if the vendor answers the Responses-only 404, map it to the typed error (D-11's second branch). The pre-HTTP branch then only applies to routes that reach chat unintentionally (the vision path, F-5). Needs owner confirmation (Q1). Tests must pin whichever reading is chosen.
2. **D-12's premise is absent.** `LlmRequest` has no `tools` field (ADR-0042; `llm_port.rs:1174-1190`), no adapter sends or parses tools, `supports_tool_calling`/`supports_function_calling` are already `false` for OpenAI (`adapter.rs:596`) and nothing in `paladin_builder.rs` refuses an Arsenal on a `false` flag. Tool use is a **prompt-text envelope** (`middleware/tool_protocol.rs`, "prompt-level, not wire-level") that works unchanged on every adapter, pro included. D-12 is satisfied by construction (nothing can be dropped). Do **not** implement "refuse a Paladin with an Arsenal on a Responses model": it would break the working text protocol. Plan: pin that the Responses body never contains `tools`/`tool_choice`/`parallel_tool_calls`/`function_call` keys, keep the flags `false`, and say in the docs that wire-level tools are RESP-12 and text-protocol tools work as on every adapter. Confirm with owner (Q2).
3. **D-06 is narrower than existing behaviour on the agent surface** (see (v)); only the workflow-graph gap is real.
4. **`sse.rs` assumption** and **50.1 path** corrections are in the table above.
5. **Spec vs measurement disagree on the id list.** The vendor spec's `ResponsesOnlyModel` enum lists `gpt-5.5-pro`, `gpt-5-pro` (and `o3-pro`, codex ids...), lists `gpt-5.2-pro` under the *shared* ids, and does not mention `gpt-5.4-pro`, while the 50.1 probe measured chat-404 for all four. This confirms D-10: the list comes from measurement only.
6. **`gpt-5-pro` is scheduled to shut down 2026-12-11** (`x-openai-enum-deprecations`: `gpt-5-pro`, `gpt-5-pro-2025-10-06`, `o3-pro`; the 50.1 `/models` listing already showed `gpt-5-pro-2025-10-06 shutdown_date=2026-12-11`). It stays in the built-in list (harmless) but a probe call to it may 404; the owner checkpoint should decide whether to spend on it (Q6).

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| SSE line reassembly | A second splitter | `sse::SseLines` (add a bound parameter if needed) | Handles split reads/multibyte; already tested |
| Error redaction/bounding | Custom truncation | `redaction::{redact_credentials, bounded_excerpt, diagnostic_excerpt}` | Redact before truncate (security instructions) |
| 429 handling | Retry on 429 | `snapshot_rate_limit_hints` + `RateLimitExceeded`; Cadence paces (ADR-0058) | Retrying inside the loop multiplies attempts |
| Refusal/empty/finish classification | New rules | `classify_completion`, `StreamCompletion`, `bill` | One rule for all adapters |
| Usage sanity | Own total check | `usage_reconcile::UsageLog` (vendor `total_tokens` vs mapped, reasoning<=completion, cache<=prompt) | Catches a double-counted reasoning field automatically |
| Sampling/effort admission | Per-wire logic | `sampling::apply`, `reasoning::{in_force, admit}`, `map_reasoning`, `OPENAI_REASONING_WIRE` | Same spelling `none|minimal|low|medium|high|xhigh|max` on both wires |
| Backoff/jitter | New schedule | `exponential_backoff` + existing jitter | Keep pre-send retry identical |
| Per-call deadline | `tokio::time::timeout` wrappers or a second client | `RequestBuilder::timeout` | Verified to override the client default and cover the body |
| Pricing/settlement of failed calls | Anything in the adapter | `billed` on the error; `PricingLlmAdapter::price_billed_error`, spend scope | Already generic |
| Any OpenAI SDK crate | `async-openai` etc. | `reqwest`+`serde` | Forbidden, and bypasses redaction/no-redirect |

**Key insight:** the dangerous behaviours (retry, hop, mis-settlement) are decided by `LlmError::transience()` and `billed_usage()`. Getting the new variant and the pre/post-send split right is worth more than any amount of wire code.

## Runtime State Inventory

Not a rename/migration phase; the extraction commit moves private code only. Stated explicitly:

| Category | Items Found | Action Required |
|----------|-------------|------------------|
| Stored data | None: no id/key/string is renamed; verified by grep that no persisted store keys on adapter internals | none |
| Live service config | None (no external service holds `openai/adapter.rs` names) | none |
| OS-registered state | None | none |
| Secrets/env vars | `OPENAI_API_KEY`, `OPENAI_BASE_URL`, `OPENAI_ORGANIZATION`, `OPENAI_TIMEOUT_SECONDS`, `OPENAI_MAX_RETRIES` unchanged; no new variable | none |
| Build artifacts | None (no crate/package rename); `target/` is warm | none |

## Common Pitfalls

### Pitfall 1: A retried pro call is a second invoice (three retry layers)
**What goes wrong:** the adapter loop, Aegis `RetryPolicy`/`ModelRetryMiddleware` and `FallbackLlmAdapter` each re-send on Transient (and Unknown with `TransientAndUnknown`). Chat maps every `send()` error, timeouts included, to `NetworkError` (Transient) and a body-parse failure to `ProcessingError` (Unknown).
**How to avoid:** classify at the `reqwest::Error`; only `is_connect() && !is_timeout()` is `NetworkError`; everything post-send, **including parse failures, `error` events, stream read errors, 408 and 5xx**, is `PostSendFailure`. Status 429 keeps `RateLimitExceeded` (not accepted, not billed); other 4xx keep the shared mapping.
**Warning signs:** a mockito `expect(1)` that sees 2 hits; any `ProcessingError`/`Timeout` constructed in `responses.rs`.

### Pitfall 2: Settling on a non-terminal event, or Ok on EOF
**What goes wrong:** `response.created`/`in_progress` carry `usage: null` (spec sample); a stream that just ends looks like success (the chat stream already silently ends without `[DONE]`).
**How to avoid:** Pattern 4; test EOF-without-terminal, `error`-only stream, malformed frame, terminal followed by junk.

### Pitfall 3: Reasoning tokens counted twice
Spec example (`Reasoning`): `input 81, output 1035, reasoning 832, total 1116` = 81+1035, so reasoning is inside `output_tokens` `[CITED sample, unmeasured]`. Map `TokenUsage::new(input, output)` + `.with_reasoning(reasoning)` as sub-count only; pass `total_tokens` to `usage_log.record` so a disagreement is flagged, never silently repaired. `cache_write_tokens` (new field) -> `.with_cache_write`; treat as inside `input_tokens` pending P-04.

### Pitfall 4: The 4096 default output cap on a reasoning wire
`OpenAIConfig.max_tokens` defaults to `Some(4096)` and is indistinguishable from an operator choice; `max_output_tokens` includes reasoning `[CITED]`. Sending 4096 to a pro model at `high` is a likely billed `incomplete` with no text. Recommend (A1): on the Responses wire send `max_output_tokens` only when the request sets one (`PromptParameters.max_tokens`), else omit (vendor default), and document that `OpenAIConfig.max_tokens` is a chat-wire default; Phase 67 (REASON-08..10) owns the general budget policy. Also: spec `minimum: 16` for `max_output_tokens`; refuse < 16 before HTTP with `InvalidPrompt` naming it (the existing profile `check_max_tokens` is only an upper bound).

### Pitfall 5: `store` defaults to true (30-day retention)
`[CITED]` default true, "stored for at least 30 days". Send `store:false` on every Responses request, vision included, and assert the key in every body test. Never `previous_response_id`, `conversation`, `background`. Note: the spec says encrypted reasoning items are "populated by default" in responses (Pitfall 7).

### Pitfall 6: Parser reuse
Chat-shaped parsing cannot be reused: text is `output[].content[].text` (`output_text`), refusals are a `refusal` content part, reasoning is a separate `reasoning` item with `summary[].text`. `phase` (`commentary`/`final_answer`) exists on messages; if any message carries `final_answer`, return only those (P-12 records what pro emits; LOW).

### Pitfall 7: `SseLines` 4 MiB per-line bound vs the terminal event
The three terminal events carry the **whole** `Response` on one `data:` line, including reasoning items whose `encrypted_content` "is populated by default" `[CITED]` and `output` text. `SseLines::push` discards an unterminated line past 4 MiB with a `warn!`, which would silently lose the terminal event and turn a billed call into "stream ended without a terminal event". Add a bounded-but-larger cap for the Responses reader (value unmeasured; P-06 records the maximum `data:` line size) and make an over-long line a `PostSendFailure`, not a silent drop. The non-streaming path reads `response.text()` unbounded (existing behaviour on chat too).

### Pitfall 8: Shapes that differ from chat
Flat `text.format` json_schema (`{type,name,schema,strict}`, no nested `json_schema` object); `input_image.detail` is **required** (send `auto` explicitly; chat omits it for Auto); `max_tokens`->`max_output_tokens`; system via `input` role (no `instructions` needed); no `stop`, `frequency_penalty`, `presence_penalty`, `n`, `seed` in the spec `[CITED: R-02]`, so the profile for a Responses-wire model must report `stop_sequences = NotSent` (mask like `mask_effort`) and the builder then refuses an explicit stop by name.

### Pitfall 9: Unprofiled fallback sends the fabricated temperature
`fallback_profile` admits `temperature` Range(0,1) and `top_p`; through `PaladinExecutionService` the framework's fabricated `0.7` reaches the adapter and ADR-0061 omits only what the profile does not admit. Forum reports (S-07, LOW) say GPT-5.x reasoning models answer 400 "Unsupported parameter: temperature/top_p". Recommend (A12): for a Responses-wire model with no seed and no per-model override (`ProfileOrigin::AdapterDefault`), mask `temperature` and `top_p` to `NotSent` (omit-and-record, visible via `paladin.params_omitted`), until the probe (P-08) measures. This is the safe direction and keeps SC1 achievable for an unprofiled pro id.

### Pitfall 10: Client-wide timeout and the unmeasured default
The client is built once with `.timeout(config.timeout_seconds)`; use per-request `RequestBuilder::timeout` (overrides it). Never rely on `connect_timeout`: none is set, so a connect hang is a total-timeout error and is classified post-send (conservative).

### Pitfall 11: Exact-match ids and snapshots
`gpt-5.5-pro-2026-04-23` is not in the built-in list; document `wire: responses` for dated ids. Do not add prefix matching.

### Pitfall 12: Config typos silently inert on other providers
`ModelOverride` is shared by every provider and `deny_unknown_fields` only rejects *unknown* keys; add the `layers.rs` refusal (Discretion (ii)).

### Pitfall 13: Docs and examples traps
`switching-providers.md` already has a heading `## Responses` (line 463) meaning "response mapping"; name the new section `## OpenAI Responses wire` so `#responses` anchors stay valid. Stale sentences to rewrite: `switching-providers.md:454` ("served by the Responses API, which this adapter does not call") and `reasoning-effort.md:627` ("The OpenAI Responses API is not used"). `config.example.yml` additions must be mirrored uncommented in `tests/fixtures/config/config.example.full.yml` (round-trip test, key-path based) and YAML fences must load under `make check-doc-config`. Drift tests `switching_page_tests`/`reasoning_page_tests` derive cells from seeded rows: adding pro rows in the tail plan requires matching docs rows. `PROBE_DATES` must gain the Phase 66 date (append).

### Pitfall 14: Vision is a separate path
`generate_with_vision`/`analyze_image` hard-code `/chat/completions`, gate on `VISION_MODELS` (a pro id gets `ModelNotAvailable`), retry 429/5xx in their own loop, ignore sampling/effort/store, and return `cost: None` with no reasoning/cache usage. RESP-07 therefore needs a wire dispatch **inside** both methods: on the Responses wire build `input:[{role:"user",content:[{type:"input_text"},{type:"input_image",image_url,detail}]}]`, skip the chat allowlist (pro vision support is probe item P-11), go through the same no-retry classification, and map usage fully. `LlmRequest.attachments` on `generate` stay text descriptions on both wires (parity), so "vision inputs" means the `VisionCapableLlm`/`VisionPort` surface (behind feature `vision`). Confirm scope (Q7).

### Pitfall 15: Tests that sleep
Pre-send retries use `tokio::time::sleep` (1 s base, 10 s max): use `#[tokio::test(start_paused = true)]` (tokio `test-util` is already a dev-dep) or `max_retries: 0/1`.

### Pitfall 16: The `Wire` heading collision in the harness
`live_vendor_smoke::Wire` is per `ProviderSpec`; OpenAI needs both wires. Add a dedicated mode (e.g. `--responses`) rather than a second provider row (the file's doc and `PROVIDERS: [ProviderSpec; 10]` assume ten providers).

### Pitfall 17: Golden captured after the refactor proves nothing
Capture the chat golden table in a commit that touches no source file, then extract.

## Code Examples

### `ModelOverride` additions and validation
```rust
// Source: registry/mod.rs:374 pattern; deny_unknown_fields stays.
pub wire: Option<OpenAiWire>,                    // YAML: wire: responses | chat
pub reasoning_summary: Option<ReasoningSummary>, // YAML: reasoning_summary: auto | concise | detailed
pub timeout_seconds: Option<u64>,                // YAML: timeout_seconds
// validate(): timeout_seconds == Some(0) -> Err("timeout_seconds must be at least 1")
// apply_to(): unchanged (these are not ModelProfile fields)
```

### Retry predicate for the Responses wire
```rust
// Source: D-03; replaces the chat predicate only on this wire.
let may_retry = |e: &LlmError| matches!(e, LlmError::NetworkError(_)); // produced only for PreSend
// PostSendFailure, RateLimitExceeded, AuthenticationError, UsageLimitExceeded, UnsupportedParameter... all return at once.
```

### Terminal event to outcome
```rust
// Source: openai-openapi master: ResponseCompletedEvent/IncompleteEvent/FailedEvent each carry `response`.
match (status, details.reason) {
    ("completed", _)                         => finish = FinishReason::Stop,
    ("incomplete", Some("max_output_tokens")) => finish = FinishReason::Length,
    ("incomplete", Some("content_filter"))    => finish = FinishReason::ContentFilter,
    ("incomplete", other)                     => finish = FinishReason::Error(format!("incomplete: {}", other.unwrap_or("unspecified"))),
    ("failed", _)                             => return Err(post_send_failed(model, error, usage)),
    _                                         => return Err(post_send_failed(model, "unexpected status", usage)),
}
```

### mockito: a post-send timeout and a mid-stream abort
```rust
// Source: mockito-1.7.2 Mock::with_chunked_body (callback may sleep or return Err to abort); reqwest timeout via config.timeout_seconds
let m = server.mock("POST", "/responses")
    .with_chunked_body(|w| { std::thread::sleep(Duration::from_secs(3)); w.write_all(b"{}") })
    .expect(1).create_async().await;           // client timeout_seconds = 1  => exactly 1 hit, PostSendFailure
```

## Responses Claims Ledger (every claim keeps a tag)

`R-` rows are from the vendor OpenAPI `master` (fetched 2026-12-10), confidence M-to-H for shape, **not** behaviour. `S-` rows are search digests (LOW). `P-` links point at the probe items.

| ID | Claim | Source | Conf. | Settled / probe |
|----|-------|--------|-------|-----------------|
| R-01 | `POST /responses` documents 200/400/404/429/503 and declares **no** header parameters (no `Idempotency-Key`; only the Agents API endpoints declare one) | `[CITED: spec paths./responses.post]` | M | Idempotency honouring unmeasured: P-17 (low value, D-03 does not depend on it) |
| R-02 | Request fields: model, input, instructions, reasoning, text, store, stream, stream_options, include, max_output_tokens, temperature, top_p, previous_response_id, conversation, background, tools, tool_choice, parallel_tool_calls, truncation, service_tier, moderation, metadata, user, safety_identifier, prompt_cache_*, ...; **no** stop, frequency/presence_penalty, max_tokens, n, seed | `[CITED: spec CreateResponse (props walk)]` | M | A model may still reject temperature/top_p: P-08 |
| R-03 | `store` default true, retained >= 30 days; `max_output_tokens` min 16 and includes reasoning tokens | `[CITED: spec]` | M | - |
| R-04 | `reasoning` object: `mode, effort, summary, context, generate_summary(deprecated)`; `effort` enum `none,minimal,low,medium,high,xhigh,max`; `summary` enum `auto,concise,detailed` ("concise ... all reasoning models after gpt-5") | `[CITED: spec Reasoning, ReasoningEffort]` | M | Which levels a given pro model accepts: P-05, P-09 |
| R-05 | `text.format.json_schema` is flat `{type,name,schema,strict}`; `json_object` supported ("not recommended for gpt-4o and newer") | `[CITED: spec TextResponseFormatJsonSchema]` | M | Pro support: P-10 |
| R-06 | `EasyInputMessage` requires `role`,`content` (roles user/assistant/system/developer); `input_image` requires `detail` in `low|high|auto|original` | `[CITED: spec]` | M | Pro vision acceptance: P-11 |
| R-07 | `Response.status` enum `completed,failed,in_progress,cancelled,queued,incomplete` | `[CITED: spec]` | M | Which occur on non-background pro calls: observe in P-01..P-04 |
| R-08 | `incomplete_details.reason` enum `max_output_tokens,max_messages,content_filter,steered` | `[CITED: spec]` | M | Observed value: P-03/P-04 |
| R-09 | Stream events are typed by a `type` field inside the JSON; framing `event: <type>\ndata: {...}\n\n`; each event has `sequence_number`; the documented sample ends at `response.completed` with no `[DONE]` | `[CITED: spec x-oaiMeta Streaming example]` (docs sample, not a measurement) | M | Final bytes/`[DONE]` absence: P-06 |
| R-10 | `response.completed`, `response.incomplete`, `response.failed` each carry a full `Response` (incl. `usage`, `status`, `incomplete_details`, `error`); `created`/`in_progress` samples show `usage: null`; a separate `error` event type exists (`code,message,param`) | `[CITED: spec]` | M | **Whether usage is non-null on `incomplete`/`failed` for real pro calls: P-03/P-04 (highest priority)**; S-04 says samples show null and community reports conflict |
| R-11 | Delta events: `response.output_text.delta`, `response.refusal.delta`, `response.reasoning_summary_text.delta`; no `keepalive` type in the spec's event union; `stream_options` has only `include_obfuscation` (obfuscation field on deltas by default) | `[CITED: spec]` | M | Unknown/extra events actually sent: P-06 |
| R-12 | `usage`: `input_tokens, input_tokens_details{cached_tokens, cache_write_tokens, ...}, output_tokens, output_tokens_details{reasoning_tokens}, total_tokens`; nullable; spec Reasoning sample has total = input + output with reasoning inside output | `[CITED: spec ResponseUsage + sample]` | M | Real pro numbers, `cache_write_tokens`, `output_tokens` vs cap: P-04, P-18 |
| R-13 | `error.code` enum on a `failed` response includes `server_error`, `rate_limit_exceeded`, `invalid_prompt`, image codes, policy codes | `[CITED: spec ResponseErrorCode]` | M | A `failed` cannot be provoked on demand: owner-accepted unverified unless observed |
| R-14 | Reasoning items: `summary[].text`; `encrypted_content` "populated by default for reasoning items returned by POST /v1/responses" (important when `store` is false) | `[CITED: spec ReasoningItem]` | M | Size on the wire: P-06 |
| R-15 | Output message content parts are `output_text` or `refusal`; messages may carry `phase` `commentary|final_answer` | `[CITED: spec]` | M | What pro emits: P-12 |
| R-16 | The spec's Responses-only enum includes `gpt-5.5-pro`, `gpt-5-pro`; `gpt-5.2-pro` is under shared ids; `gpt-5.4-pro` is absent; `gpt-5-pro` and `o3-pro` carry "Announced shutdown date: 2026-12-11" | `[CITED: spec ModelIdsResponses / x-openai-enum-deprecations]` | M | List stays measurement-only (D-10); P-15 re-measures chat 404 wording |
| R-17 | `service_tier` enum `auto,default,flex,scale,priority,fast,ultrafast`; price rows depend on tier | `[CITED: spec]` | M | Owner prices only the default tier at the checkpoint (D-08) |
| S-01 | `gpt-5.5-pro`: efforts medium, high (default), xhigh; some requests take several minutes, background mode suggested; Responses/Batch only | `[CITED: search digest of developers.openai.com model page, not fetched]` | L | P-05, P-13 |
| S-02 | `reasoning.summary` can be refused with a 400 mentioning organisation verification (forums, LiteLLM issue) | `[CITED: search digest, community]` | L | P-09; error body shape recorded if the owner's org is unverified, else owner-accepted unverified |
| S-03 | OpenAI sends a keepalive streaming event about every 30 s in quiet periods (one forum reply) | `[CITED: search digest, community]` | L | P-06 |
| S-04 | Official samples show `usage: null` on terminal samples; community split on usage for `incomplete`/`failed` | `[CITED: search digest]` | L | P-03/P-04 |
| S-05 | Whether a dropped non-background request is still billed is undocumented; one forum user says non-streaming calls continue to completion | `[CITED: search digest, community]` | L | P-14 (owner reads the dashboard) |
| S-06 | Reported durations 7-19 min (third-party gateway), > 1 h (forum); 300 s TTFT timeouts in some client setups | `[CITED: search digest, third party]` | L | P-13 (D-02) |
| S-07 | GPT-5.x reasoning models answer 400 "Unsupported parameter" for temperature/top_p except at effort `none` (forums) | `[CITED: search digest, community]` | L | P-08 |
| S-08 | Other frameworks treat `error`/`response.failed` as terminal and do not re-POST because a failure can follow partial output | `[CITED: search digest of GitHub issues/PRs]` | L | Supports D-03/Pattern 4 |
| S-09 | A community report of `usage.output_tokens` inflated and exceeding `max_output_tokens` on a 5.6 model | `[CITED: search digest, community]` | L | P-18 |

## Live Probe: Items to Settle (written for the probe plan to lift)

**Shape (copy Phase 65's gate):** plan A (offline): add a `--responses` mode to `crates/paladin-llm/examples/live_vendor_smoke.rs` (raw wire like `--probe`, `store:false` always, content never printed, bodies redacted-then-bounded, a configurable per-call client timeout, a streaming reader that records frame types/gaps/sizes, `--dry-run` printing the call list and counts with no key and no network), record `66-SEED-PROBE.md` `## Planned runs` with the HEAD hash, per-mode call counts and per-call output caps; plan B (`checkpoint:decision`): owner approves candidates, spend ceiling (calls, max output tokens, currency if any), runner; plan C (`checkpoint:human-action`): owner runs `cargo run -p paladin-llm --example live_vendor_smoke --features openai -- --responses --models openai=<ids> > ~/paladin-probe/66-openai-raw-transcript.md` with `OPENAI_API_KEY` set only in that shell, the raw file stays outside the tree; tail plan: scrub (`scripts/check-key-shapes.sh`), curate, seed, owner rulings.

**Candidates:** the four pro ids (D-10), plus (recommended, needs owner approval as it is not a candidate to seed) one cheap **control** model already seeded and Responses-capable (for example `gpt-5.4-nano`, the adapter default) for endpoint-level questions, which keeps pro spend to model-specific questions. Pro calls should use small `max_output_tokens` (>= 16, bounded by the ceiling) except the one realistic-latency call per model.

| # | What to send | What to record (numbers/verdicts only, never content) | Settles |
|---|--------------|--------------------------------------------------------|---------|
| P-01 | Buffered, `store:false`, no effort, cap 512 | HTTP status, `status`, served `model`, output item types in order, elapsed ms, `usage` fields present/absent, `reasoning` item present, encrypted_content length, body bytes | R-07, R-14, baseline |
| P-02 | Buffered, tiny cap (16 and 64) | `status`, `incomplete_details.reason`, visible text present?, usage null or not | R-08, R-10 |
| P-03 | Streaming, effort medium, cap 1024 | event `type` sequence with counts, terminal type, `usage` non-null on terminal?, first-frame and first-delta latency, final bytes (any `[DONE]`?), whether `event:` lines present | R-09, R-10 |
| P-04 | Streaming and buffered at a cap small enough to force `response.incomplete` | usage on `response.incomplete` (null or populated), `output_tokens` vs cap, `total_tokens` = input+output?, `cache_write_tokens`, `reasoning_tokens` | **RESP-04**, R-12, S-04, S-09 |
| P-05 | Effort sweep `none,minimal,low,medium,high,xhigh,max` + one invalid, cap 512 | accepted/400 per value, vendor error `code`/`param` (redacted excerpt), reasoning tokens, elapsed | ADR-0062 rows, S-01 |
| P-06 | During P-03/P-04/P-13 streams | distinct frame types (incl. any `keepalive`-like), max inter-frame gap ms, max `data:` line bytes, whether `obfuscation` appears, any `response.failed`/`error` seen | Pitfall 7, (iv), S-03 |
| P-07 | Cap boundaries: 15 and 16 | 400 vs accepted and message | R-03 min 16 |
| P-08 | `temperature=0.5`, `top_p=0.5` (each alone, effort medium) on every model | accepted/400, message, `param` | S-07, Pitfall 9, sampling rows |
| P-09 | `reasoning.summary` = `auto`,`concise`,`detailed`, invalid, at effort medium, buffered and streamed | accepted/400 per level per model, summary present (length only), `response.reasoning_summary_text.delta` seen, error body shape if refused (organisation verification), time added | **D-14 accepted set**, D-15 mapping, S-02 |
| P-10 | `text.format` `json_object` and flat `json_schema` (`strict:true`) | accepted/400, output is valid JSON (boolean), message | R-05 |
| P-11 | `input_image` data URL (tiny PNG constant), `detail:auto` and `low` | accepted/400, input token delta, message | RESP-07, R-06 |
| P-12 | Any multi-message output seen | `phase` values present on messages | R-15, Pitfall 6 |
| P-13 | One realistic long streaming call per model (`high`, owner-set cap) | total wall-clock ms, time to first byte/delta, whether it exceeded 300 s, whether it was held by a total timeout the harness set | **D-02 re-ruling**, S-01, S-06, RESP-11 trigger |
| P-14 | One streaming call aborted client-side (harness timeout ~20 s) | client error kind (`is_timeout`); afterwards the **owner** reads the usage dashboard and attests whether it was billed (owner-attested) | D-04 "possibly billed" wording, S-05 |
| P-15 | Each pro id on `/v1/chat/completions` (404, unbilled) | status and message text | D-11 mapping strings (`not a chat model`, `only supported in v1/responses`) still current |
| P-16 | A chat-capable control model on `/v1/responses` | accepted | D-09 "any model can move by override" |
| P-17 | (control model, optional, 2 calls) same `Idempotency-Key` twice | same or distinct response ids | R-01, S-08-adjacent (D-03 independent) |
| P-18 | (from P-04/P-13) | `output_tokens` vs `max_output_tokens`; reasoning share | S-09, Phase 67 hint |
| P-19 | (optional, control model, 1 call) `background:true` with `store:false` | accepted/400 | only informs deferred RESP-11 |

Anything the probe cannot provoke (a real `response.failed`, an organisation-verification refusal on a verified org) is recorded as **owner-accepted unverified** exactly like Phase 65's quota body, never filled from documentation. Prices and their source/date are entered by the owner at the post-probe checkpoint (D-08); the probe does not fetch them.

## State of the Art

| Old approach | Current approach | Impact |
|--------------|------------------|--------|
| Chat Completions for everything | Responses is OpenAI's primary API; pro models are Responses-only | Needed for the four pro ids |
| Earlier project research used `manual_spec` (v2.3.0, no gpt-5 ids) | `master` spec is current (gpt-6.x/5.6 era, dated deprecations) | Many [L] items became [CITED] shapes |
| Chat nested `response_format.json_schema` | Flat `text.format` | New mapper required |
| Chat `reasoning_effort` | `reasoning: {effort, summary, mode, context}` | Same level spellings; nesting differs |
| `usage` prompt/completion | `input/output_tokens` + `cache_write_tokens` | New cache axis; keep inclusive contract |

**Deprecated/outdated:** `reasoning.generate_summary` (use `summary`); `gpt-5-pro`, `o3-pro` shut down 2026-12-11 per spec.

## Public-surface and procedure table

| Planned change | Crate / gated surface | What the gates see | Procedure |
|----------------|----------------------|--------------------|-----------|
| `LlmError::PostSendFailure` (+ ctor, `billed_usage`/`with_billed_usage` arms, rustdoc tweak on `UnsupportedParameter`) | `paladin-ports`; re-exported at the facade as `pub use paladin::prelude::LlmError` | `make api-surface`: the baseline (`.project/current-exports.txt`) lists re-exports as single `pub use` lines and does not expand enum variants, so it should read "unchanged" (**verify by running it**; if it differs, `make api-surface-update` + CHANGELOG). `scripts/check-semver.sh`: a variant on a `#[non_exhaustive]` enum is not a lint | `crates/paladin-ports/CHANGELOG.md` Unreleased/Added; MIGRATION.md 12.1 behavioural row (next id after M-B-66) and a 12.2 `N` manual row; **no** `Y` row, no allowlist entry, no crate-wide allow (`check-migration-allowlist.sh` reads `Y` rows only) |
| `ModelOverride.{wire, reasoning_summary, timeout_seconds}`; `OpenAiWire`, `ReasoningSummary` | `paladin-llm` (not in the facade baseline; `ModelOverride` is a facade re-export `src/lib.rs:231`, new enum types are not) | Additive on a `#[non_exhaustive]` struct; new pub enums additive; `consumer_surface_muster` builds `ModelOverride::default()` plus assignment and keeps compiling | `crates/paladin-llm/CHANGELOG.md`; MIGRATION 12.1 (behaviour: retry rule, 404 mapping, `store:false`, timeout) and 12.5 (new config keys); `# Examples` on new pub items. Do **not** re-export the enums from the facade (would change the baseline); decide in Q8 |
| 404 "responses-only" mapping on the chat wire (two body signatures) | behaviour | Error type for those two bodies changes from `ModelNotAvailable` to `UnsupportedParameter` | MIGRATION 12.1 row |
| `conformance` `Wire::OpenAiResponses`, new tests | private `#[cfg(test)]` | None | none |
| `live_vendor_smoke` `--responses` | example | None | `make test-llm-examples` |
| Docs / `config.example.yml` / full fixture | docs | `make check-doc-config`, drift tests | see Pitfall 13 |

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | On the Responses wire omit `max_output_tokens` unless the request sets it (the 4096 `OpenAIConfig.max_tokens` default is not applied) | Pitfall 4 | Unbounded pro spend per call if the owner expected a default cap; needs owner confirmation (not in CONTEXT) |
| A2 | Reuse `UnsupportedParameter` for wire/summary/tools refusals rather than new variants | Discretion (ii) | A reviewer may prefer dedicated variants (extra `paladin-ports` surface) |
| A3 | Variant name `PostSendFailure` with `billed: Option<Box<BilledUsage>>` | Pattern 3 | Naming only; shape must carry `billed` to reach settlement |
| A4 | 1800 s placeholder | (i) | Owner may prefer 900 s; both satisfy D-02 |
| A5 | Reading of D-09 vs D-11 (honour `wire: chat`, map 404) | Conflicts 1 | Owner may intend a pre-HTTP refusal and drop the escape hatch |
| A6 | D-12 satisfied by construction; no Arsenal-based refusal | Conflicts 2 | Owner may intend a refusal for Paladins with an Arsenal on pro models (would break the text protocol) |
| A7 | Do not re-export `OpenAiWire`/`ReasoningSummary` from the facade | Public-surface table | Consumers building `ModelOverride` in code need `paladin-llm` directly |
| A8 | A cheap control model in the probe is acceptable though outside the "four pro ids" candidate set | Probe | Owner may refuse widening; endpoint-level items then cost pro calls |
| A9 | Unprofiled Responses-wire models mask `temperature`/`top_p` to NotSent | Pitfall 9 | If pro accepts them, an explicit value is omitted (visibly) rather than sent until seeded |
| A10 | `incomplete` mapping (`Length`/`ContentFilter`/`Error("incomplete: ...")`) and `failed` -> `PostSendFailure` | (iii) | Callers wanting `incomplete` as an error must check `FinishReason::Length` |
| A11 | `cache_write_tokens` is inside `input_tokens` | Pitfall 3 | Mispriced cache-write axis if it is additive; `usage_reconcile` flags a total mismatch |
| A12 | With any message `phase == final_answer`, return only those | Pitfall 6 | Dropped commentary text if callers wanted it |

## Open Questions

1. **D-09 vs D-11 (escape hatch vs pre-HTTP refusal).** Known: both are locked and conflict for a listed id with `wire: chat`. Unclear: which the owner meant. Recommendation: honour `wire: chat`, map the vendor 404 (A5). Resolve at the start of planning (a `checkpoint:decision` or a discuss touch-up).
2. **D-12 premise.** No wire tools exist; Arsenal is a text envelope. Recommendation: satisfy by construction, add body-key pin tests and docs (A6); confirm no behavioural refusal is intended.
3. **D-06 on workflow-graph nodes.** Agent-kind admission already refuses any unpriced model; graph nodes are not enumerated until Phase 67's listing method. Recommendation: prove the agent-kind refusal, state the scoping honestly (see "D-05 / SC5"), leave graph enumeration to Phase 67 unless the owner wants it now (adds a facade/Treasurer surface).
4. **Default output budget on the Responses wire (A1).** Owner confirmation needed; Phase 67 owns the general policy.
5. **Placeholder timeout 900 vs 1800 s.** Pick at planning; re-rule post-probe.
6. **Probe candidate set.** `gpt-5-pro` shuts down 2026-12-11 per the spec; include a cheap control model? Decide at the spend checkpoint.
7. **Vision scope.** Confirm RESP-07 vision means the `VisionCapableLlm`/`VisionPort` (feature `vision`) surface, non-streaming, with `generate` attachments staying text descriptions on both wires.
8. **Facade re-exports** of the two new enums (deferred by default).

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| rustc / cargo | build, tests | yes | 1.97.1 (MSRV 1.94 toolchain installed) | - |
| cargo-semver-checks | `scripts/check-semver.sh` | yes | 0.50.0 | - |
| cargo-public-api + `nightly-2026-09-20` | `make api-surface` | yes | 0.52.0 | - |
| cargo-deny / cargo-audit | `make security` | yes | 0.22.3 / 0.23.0 | - |
| shellcheck, python3, node | gates, GSD tooling | yes | - | - |
| cargo-llvm-cov | coverage gate | **no** (CI `coverage` job only) | - | rely on CI; write tests first |
| mdbook | docs build | no | - | docs drift tests are `cargo test`; CI builds the book |
| `OPENAI_API_KEY` with pro access | live probe (RESP-09) | **no (human gate)** | - | wire code and scripted tests proceed without it; seeded rows wait |
| `developers.openai.com` / `platform.openai.com` | doc verification | **no** (proxy 403) | - | OpenAPI `master` via raw.githubusercontent.com; search digests tagged LOW |

**Missing with no fallback:** the owner's key and spend ceiling (blocks only the probe and seeded rows).

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust `cargo test` (unit + `mockito` 1.7.2 scripted vendor + golden files); coverage floor 82 % workspace lines in CI |
| Config file | `crates/paladin-llm/Cargo.toml` (default features `openai`,`mock`; `vision` for vision tests) |
| Quick run command | `cargo test -p paladin-llm --lib openai:: registry:: config::` |
| Full suite command | `cargo test -p paladin-llm --all-features --lib` then `cargo test -p paladin-ai --test provider_swap_matrix --test config_example_roundtrip` and `make check-gates` / `make api-surface` / `scripts/check-semver.sh --package paladin-llm` |

### Phase Requirements -> Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| RESP-01 | Chat request bytes unchanged for all 19 seeded ids + an unprofiled id, stream and non-stream; selector truth table (override beats list; exact match; dated alias not matched) | golden + unit | `cargo test -p paladin-llm --lib openai::wire openai::adapter::golden` | no, Wave 0 |
| PROV-05 | `generate` over `/responses` returns text, served model, usage once | mockito | `cargo test -p paladin-llm --lib openai::responses::generate` | no, Wave 0 |
| RESP-02 | Stream: deltas, one terminal on each of completed/incomplete/failed; EOF-without-terminal, `error` event, malformed frame, over-long line -> `PostSendFailure`; unknown event ignored | mockito `with_chunked_body` | `cargo test -p paladin-llm --lib openai::responses::stream` | no, Wave 0 |
| RESP-03 | Body has `store:false`, no `previous_response_id`/`conversation`/`background`/`tools`/`tool_choice`/`stream_options`, no `stop`/penalties; applies to vision too | unit | `cargo test -p paladin-llm --lib openai::responses::request` | no, Wave 0 |
| RESP-04 | Usage mapping once; reasoning inside output; `paladin.usage_unreconciled` on disagreement; billed error priced exactly once through `Pricing(Cadence(adapter))` and settled (swap-matrix ledger style) | unit + integration | `cargo test -p paladin-llm --lib openai::responses::usage` ; `cargo test -p paladin-ai --test provider_swap_matrix` | partial (matrix exists) |
| RESP-05 | Post-send timeout: exactly 1 request, `PostSendFailure`, `Permanent`; 5xx 1 request; connect refused retried `max_retries` times (paused clock); per-model and default timeout applied; Aegis predicate and fallback do not retry/hop | mockito + core/fallback tests | `cargo test -p paladin-llm --lib openai::responses::retry fallback::` | no, Wave 0 |
| RESP-06 | 404 bodies (both measured strings) -> `UnsupportedParameter{wire}` naming `wire: responses`; D-09/D-11 reading pinned | unit | `cargo test -p paladin-llm --lib openai::adapter::wire_error` | no, Wave 0 |
| RESP-07 | Vision dispatch on Responses; flat `json_schema`; `detail` always sent | unit (`--features vision`) | `cargo test -p paladin-llm --features vision --lib openai::vision` | partial |
| RESP-08 | Summary opt-in: body field, `LlmResponse.reasoning`, streamed fragments in order, refusal -> typed error naming setting, off -> `None`; YAML refuses unknown level; refused on non-openai provider | unit + config | `cargo test -p paladin-llm --lib registry:: config::layers::` | no, Wave 0 |
| RESP-09 | Probe docs: `66-SEED-PROBE.md` sections, `check-key-shapes`; seeded rows `*_seed_matches_the_transcript`, `PROBE_DATES` | script + unit | `./scripts/check-key-shapes.sh` ; `cargo test -p paladin-llm --lib registry::` | tail plan |
| RESP-09 (SC5) | Treasurer with ceiling refuses a pro id with no price row (`ModelUnpriced`), admits with a row; adapter-direct pro call returns `cost: None` | unit | `cargo test -p paladin-ai --lib treasurer::` | no, Wave 0 |
| RESP-10 | Docs mention wire, `store` default, timeout; no stale sentences; drift tests pass | docs gates | `make check-doc-config` ; `cargo test -p paladin-llm --lib registry::switching_page_tests registry::reasoning_page_tests` | partial |
| (cross) | Conformance suite instantiated for the Responses wire | conformance | `cargo test -p paladin-llm --lib conformance` | no, Wave 0 |
| (cross) | New variant: transience, billed carriage, labels | unit | `cargo test -p paladin-ports --lib llm_port` ; `cargo test -p paladin-battalion --lib llm_failure llm_decision` | no, Wave 0 |

### Sampling Rate
- **Per task commit:** `cargo test -p paladin-llm --lib openai:: ` (plus the touched module's filter) and `cargo fmt --check`.
- **Per wave merge:** `cargo test -p paladin-llm --all-features --lib`, `cargo clippy -p paladin-llm --all-features --all-targets -- -D warnings`, the swap matrix and config round-trip tests.
- **Phase gate:** full `cargo test`, `make clean-code`, `make api-surface`, `scripts/check-semver.sh`, `make security`, `make check-doc-config`, CI coverage >= 82 % before `/gsd-verify-work`.

### Wave 0 Gaps
- [ ] `crates/paladin-llm/tests/golden/openai_chat_requests/` (or an in-source table) captured **before any source edit**: 19 seeded ids + one unprofiled id x {stream false, true} (RESP-01)
- [ ] `openai/wire.rs` selector tests; `openai/responses.rs` request, parse, stream, usage, retry, timeout test modules
- [ ] Conformance fixture for `Wire::OpenAiResponses` with Responses bodies in `wire_defaults`
- [ ] `paladin-ports` unit and `# Examples` for `PostSendFailure`; `paladin-battalion` label/origin arms
- [ ] `config::layers` tests for the three keys on a non-openai provider and YAML parse errors
- [ ] Treasurer `ModelUnpriced` test for a pro id; adapter-direct `cost: None` test
- [ ] `66-SEED-PROBE.md` template (copy `65-SEED-PROBE.md` structure) and the `--responses` harness mode with dry-run tests
- No new framework install is needed.

## Security Domain

### Applicable ASVS Categories
| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no (library; the API key is the only credential) | Key is a header only; `RedactedKey` in `Debug` |
| V3 Session Management | no | - |
| V4 Access Control | partly | Treasurer admission (existing) |
| V5 Input Validation | yes | Typed serde enums for `wire`/`reasoning_summary`; `timeout_seconds >= 1`; lenient bounded parsing of vendor JSON; `max_output_tokens >= 16`; role whitelist |
| V6 Cryptography | no | none added; no hand-rolled crypto |
| V7 Error handling & logging | yes | Redact then bound (`diagnostic_excerpt`); never log prompts, keys or `encrypted_content`; model ids only |
| V8 Data protection | yes | `store:false` on every request (server retention otherwise >= 30 days) |
| V9 Communications | yes | HTTPS; client built with `redirect::Policy::none()` and reused unchanged (no credential replay on a 3xx) |

### Known Threat Patterns
| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Duplicate billing by retry/hop (denial of wallet) | Tampering / DoS | D-03/D-04: pre/post-send split, `Permanent` variant, tests with `expect(1)` |
| Credential echoed in a vendor error body | Info disclosure | Redact before truncate; conformance credential-redaction case for the new wire |
| Credential forwarded on redirect | Info disclosure | Existing no-redirect client; redirect case in the Responses conformance run |
| Prompt retained server-side by default | Info disclosure | `store:false` always; docs state it |
| Unbounded memory from a hostile `base_url` | DoS | Bounded SSE line (explicit larger cap, over-limit is an error); non-stream body read is unbounded as on chat (note, not new) |
| Silent loss of a billed terminal event | Repudiation | Over-long line and EOF are `PostSendFailure`, never Ok |
| Operator typo silently inert on another provider | Tampering (config) | Resolve-time refusal naming provider and key |

Manual credential-handling review (`security.instructions.md`) applies to `responses.rs`: error bodies, stream error items, summary text (never logged).

## Sources

### Primary (MEDIUM; vendor's own spec, not a measurement)
- `https://raw.githubusercontent.com/openai/openai-openapi/master/openapi.yaml` (fetched and parsed 2026-12-10): `CreateResponse`, `Response`, `ResponseUsage`, `Reasoning`, `ReasoningEffort`, `TextResponseFormatJsonSchema`, `EasyInputMessage`, `InputImageContent`, `ReasoningItem`, the stream event schemas, `paths./responses.post` (parameters, statuses, `x-oaiMeta` examples), `ModelIdsResponses` and `x-openai-enum-deprecations`.
- reqwest 0.12.28 (`src/error.rs`, `src/async_impl/request.rs`, `client.rs`, `body.rs`) and mockito 1.7.2 (`src/mock.rs`) in `~/.cargo/registry`.
- In-repo: `.planning/decisions/0042, 0050, 0052, 0058, 0061, 0062`, `65-SEED-PROBE.md`, `65-09/10/11` plans and summaries, 50.1 seed probe (milestones path), `.planning/research/*`, the code listed in the verification table.

### Secondary / Tertiary (LOW, web-search digests, not fetched)
- OpenAI model page for GPT-5.5 Pro (digest), OpenAI Developer Community threads on reasoning summaries, keepalive, billing on disconnect, sampling-parameter errors, and issues/PRs in `openai-agents-python`, `langchain4j`, `llm-d`, `gptme`, `ag2`, `llama_index` on terminal Responses events; a third-party gateway guide (apiyi, Dec 2026) for long durations.
- Not reachable: `platform.openai.com`, `developers.openai.com` (proxy 403), `github.com` (403).

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH - no new packages; versions read from the lockfile and crate source.
- Architecture: HIGH for placement and seams (code read), MEDIUM for the Responses shapes (vendor spec, no live measurement).
- Pitfalls: MEDIUM - money pitfalls derive from code and spec; pro-model behaviour pitfalls are LOW until the probe.
- Probe item list: HIGH as a plan, outcomes unknown.

**Research date:** 2026-12-10
**Valid until:** 2026-12-24 for vendor-side facts (fast-moving: spec shows gpt-6.x and dated shutdowns); in-repo facts are valid until Phase 66 plans land.
