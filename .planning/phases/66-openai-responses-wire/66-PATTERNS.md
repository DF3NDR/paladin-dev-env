# Phase 66: OpenAI Responses Wire - Pattern Map

**Mapped:** 2026-12-10
**Files analyzed:** 21 (create/modify)
**Analogs found:** 20 / 21 (the stream state machine for typed-event SSE has only a partial analog)

Line numbers were read from the live tree on 2026-12-10. `openai/adapter.rs` is 4443 lines, so every excerpt below is a targeted range. Re-read `registry/mod.rs`, `MIGRATION.md` and the allowlist at plan time because other phases shift them. Where CONTEXT.md and RESEARCH.md differ, RESEARCH.md ("What the Code Looks Like Today") is right, and where RESEARCH.md and the code differ, the code wins. This file does not re-argue the open questions in RESEARCH.md (D-09 vs D-11, D-12's absent premise, the 4096 `max_tokens` default); the planner resolves those.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|---|---|---|---|---|
| `crates/paladin-llm/tests/golden/openai_chat_requests/` or in-source golden table (commit 1, no source edit) | test | request-response | `tests/golden/reasoning_unset/openai.json` and in-source `openai_request_without_response_format_is_byte_identical_to_today` | role-match |
| `crates/paladin-llm/src/openai/http.rs` (NEW, extraction commit) | utility (shared HTTP plumbing) | request-response | `openai/adapter.rs` lines 88-135, 804-835, 998-1084 (the code it is extracted from) | exact (move) |
| `crates/paladin-llm/src/openai/wire.rs` (NEW) | utility (selector) | transform | `registry` exact-match lookups plus `layers.rs` provider gating | role-match |
| `crates/paladin-llm/src/openai/responses.rs` (NEW) | adapter (second wire) | request-response + streaming | `openai/adapter.rs` `make_single_request` / `make_streaming_request` / `map_usage` | role-match |
| `crates/paladin-llm/src/openai/adapter.rs` (MODIFY: dispatch, shrink, re-exports) | adapter | request-response | itself | exact |
| `crates/paladin-llm/src/openai/vision.rs` (MODIFY: wire dispatch) | adapter | request-response | itself (`:216` hard-coded `/chat/completions`) | exact |
| `crates/paladin-llm/src/registry/mod.rs` (`ModelOverride` +3 fields, `OpenAiWire`, `ReasoningSummary`, `PROBE_DATES`) | model / config | transform | `ModelOverride` at `:374` and its `effort` field | exact |
| `crates/paladin-llm/src/config/layers.rs` (refuse new keys outside `openai`) | config | transform | `reasoning_wire` refusal `:492-501` | exact |
| `crates/paladin-ports/src/output/llm_port.rs` (`LlmError::PostSendFailure`, ctor, `transience`, `billed_usage`, `with_billed_usage`) | model (error) | request-response | `LlmError::UsageLimitExceeded` `:507`, `Refusal`/`EmptyCompletion` billed arms `:893-946` | exact |
| `crates/paladin-battalion/src/.../llm_decision.rs`, `llm_failure.rs` (label arms) | utility | transform | their existing `UnsupportedParameter` arms | exact (RESEARCH cites `:~312`, `:~118`; not re-read) |
| `crates/paladin-llm/src/fallback.rs` and Aegis `aegis.rs` (tests only, no code change) | test | request-response | `fallback.rs:608-641` `after_failure` | exact |
| `crates/paladin-llm/src/conformance.rs` (`Wire::OpenAiResponses`) | test | request-response | existing `Wire::OpenAiChat` fixtures | exact |
| `crates/paladin-llm/src/registry/seeded.rs` (tail plan only: pro rows) | config (seed table) | transform | `seeded::OPENAI` (`:649`, 19 rows) | exact |
| `src/application/services/treasurer/` tests (`ModelUnpriced` for a pro id) | test | request-response | `admit_for_model` `mod.rs:623`, `AdmissionError::ModelUnpriced` `derive.rs:127` | exact |
| `crates/paladin-llm/examples/live_vendor_smoke.rs` (`--responses` mode) | utility (operator harness) | streaming + batch | its own `--probe` / `ProbeKind` | role-match |
| `66-SEED-PROBE.md` (+ offline plan, owner checkpoints) | docs (evidence) | batch | `.planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md`, `65-09-PLAN.md` | exact |
| `config.example.yml`, `tests/fixtures/config/config.example.full.yml` | config | file-I/O | their own `llm.openai.models` and `pricing:` blocks | exact |
| `docs/src/user-guides/switching-providers.md`, `reasoning-effort.md` | docs | n/a | each file's own sections (stale lines `:454`, `:627`; heading collision `## Responses` at `:463`) | role-match |
| `MIGRATION.md` 12.1/12.2(N)/12.5, `CHANGELOG.md`, `crates/paladin-ports/CHANGELOG.md`, `crates/paladin-llm/CHANGELOG.md` | docs (register) | n/a | each file's `[Unreleased]` and the 65 plans' rows | exact |
| Typed-event SSE stream state machine inside `responses.rs` | adapter | streaming | `make_streaming_request` `:1086-1199+` | partial (no typed-event analog exists) |

## Pattern Assignments

### `openai/http.rs` (utility, request-response) - extraction commit, no behaviour change

**Analog:** the code it moves, all in `crates/paladin-llm/src/openai/adapter.rs`.

**Quota-body detector** (lines 81-98), moves verbatim and is reused by the Responses 404/429 mapping:
```rust
const INSUFFICIENT_QUOTA: &str = "insufficient_quota";
fn signals_insufficient_quota(body: &str) -> bool {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(body) else { return false; };
    let Some(error) = value.get("error") else { return false; };
    ["code", "type"].iter()
        .any(|field| error.get(field).and_then(|v| v.as_str()) == Some(INSUFFICIENT_QUOTA))
}
```

**Status mapping, redirect pre-check, redaction** (lines 804-835). Convert to a free fn taking `api_key`. The Responses-only 404 branch (RESP-06) is added beside the `429 if signals_insufficient_quota` guard:
```rust
match status {
    300..=399 => LlmError::ProviderError { provider: OPENAI_PROVIDER.to_string(), status,
        message: format!("... Response excerpt: {}", crate::redaction::diagnostic_excerpt(body, &self.config.api_key)) },
    429 if signals_insufficient_quota(body) => LlmError::UsageLimitExceeded {
        provider: OPENAI_PROVIDER.to_string(), regain_hint: None },
    _ => map_http_status_with_hints(OPENAI_PROVIDER, status, body, &self.config.api_key, hints),
}
```

**Auth/org header block** duplicated at `adapter.rs:1051-1059`, `:1094-1102`, `:1343` and `vision.rs:214`. Extract once as `authed_post(client, base, path, key, org)`:
```rust
let mut req = self.client.post(&url)
    .header("Authorization", format!("Bearer {}", self.config.api_key))
    .header("Content-Type", "application/json");
if let Some(org) = &self.config.organization { req = req.header("OpenAI-Organization", org); }
```

**Retry loop** (lines 998-1043). Becomes `run_with_retries(max_retries, attempt_fn, may_retry_fn)`. The chat predicate stays exactly `!matches!(AuthenticationError | RateLimitExceeded | UsageLimitExceeded)`; the schedule is unchanged (1 s base, 10 s max, jitter `0..=delay/5`):
```rust
for attempt in 0..=self.config.max_retries {
    match self.make_single_request(request).await {
        Ok(response) => return Ok(response),
        Err(e) => {
            last_error = Some(e.clone());
            if matches!(e, LlmError::AuthenticationError(_) | LlmError::RateLimitExceeded { .. } | LlmError::UsageLimitExceeded { .. }) { return Err(e); }
            if attempt < self.config.max_retries {
                let delay = exponential_backoff(Duration::from_secs(1), attempt, Duration::from_secs(10));
                let jitter_ms = { let mut rng = rand::thread_rng(); rng.gen_range(0..=(delay.as_millis() / 5)) as u64 };
                tokio::time::sleep(delay + Duration::from_millis(jitter_ms)).await;
            }
        }
    }
}
```
Responses wire passes `may_retry = |e| matches!(e, LlmError::NetworkError(_))` (D-03); only the pre-send classifier produces `NetworkError` on that wire.

**Keep tests in `adapter.rs`** (`use super::*`) and widen moved items to `pub(super)` / `pub(crate)`; do not move the 3000 lines of tests in this commit. Golden table must be committed before this commit with no source change (Pitfall 17).

---

### `openai/responses.rs` (adapter, request-response + streaming)

**Analog:** `adapter.rs` `make_single_request` (`:1045-1084`) and `make_streaming_request` (`:1086-...`). The structure is copied; the error classification is deliberately different.

**Send and read pattern to copy, with changes** (lines 1061-1083). Chat string-erases `reqwest::Error` into `NetworkError`/`ProcessingError`. The Responses wire must classify at the `reqwest::Error` site (RESEARCH Pattern 2: `is_connect() && !is_timeout()` is PreSend, everything else is `PostSendFailure`), snapshot 429 hints before `.text()`, and route non-2xx through the shared mapper:
```rust
let response = req.json(request).send().await
    .map_err(|e| LlmError::NetworkError(format!("Request failed: {}", e)))?;   // chat: DO NOT copy this line
let status = response.status();
// Snapshot the 429 headers BEFORE `.text()` consumes the response (research Pitfall 2).
let hints = snapshot_rate_limit_hints(status, response.headers());
let response_text = response.text().await
    .map_err(|e| LlmError::ProcessingError(format!("Failed to read response: {}", e)))?;  // chat: Unknown transience; Responses must be PostSendFailure
if !status.is_success() { return Err(self.map_error_with_hints(status.as_u16(), &response_text, hints)); }
serde_json::from_str::<OpenAIResponse>(&response_text)
    .map_err(|e| LlmError::ProcessingError(format!("Failed to parse response: {}", e)))   // Responses: PostSendFailure
```
Use `err.without_url().to_string()` in messages so no URL or key enters an error.

**Per-request timeout** (the client is built once at `adapter.rs:637-649` with `.timeout(config.timeout_seconds)` and `.redirect(Policy::none())`). Reuse that client unchanged and add `req.timeout(Duration)` per call (RESEARCH (i)/(iv)); do not build a second client:
```rust
let client = Client::builder()
    .timeout(Duration::from_secs(config.timeout_seconds))
    .redirect(reqwest::redirect::Policy::none())   // never follow: credential header (security.instructions.md)
    .build()
```

**Usage mapping to copy** (`adapter.rs:973-988`), renamed to the Responses field names (`input_tokens`, `output_tokens`, `input_tokens_details.cached_tokens` / `cache_write_tokens`, `output_tokens_details.reasoning_tokens`, `total_tokens`). Reasoning stays a sub-count of output; the vendor total goes to the reconcile log, never copied:
```rust
let mut mapped = TokenUsage::new(usage.prompt_tokens, usage.completion_tokens);
if let Some(cached) = usage.prompt_tokens_details.and_then(|d| d.cached_tokens) { mapped = mapped.with_cache_read(cached); }
if let Some(reasoning) = usage.completion_tokens_details.and_then(|d| d.reasoning_tokens) { mapped = mapped.with_reasoning(reasoning); }
(mapped, usage.total_tokens)
```

**Stream terminal-chunk settlement to copy** (`adapter.rs:1135-1199`): hold state in the `flat_map` closure; reconcile once with `usage_log.record(provider, &model, &usage, vendor_total)` and attach `USAGE_UNRECONCILED_METADATA_KEY` metadata only on the `Ok` terminal chunk; run `StreamCompletion::finish(provider, &model, &finish_reason, &api_key)` for refusal/empty classification; stamp `stream_metadata` onto the terminal:
```rust
let mut sse = SseLines::default();
let stream = response.bytes_stream().map(Some)
    .chain(futures::stream::iter([None]))            // None = end of body: sse.finish() releases a last unterminated line
    .flat_map(move |chunk_option| {
        let chunk_result = match chunk_option {
            Some(read) => read.map(|bytes| sse.push(&bytes)),
            None => Ok(sse.finish()),
        };
        ...
        if let Some(value) = usage_log.record(provider, &model, &usage, held_vendor_total.take()) {
            terminal = terminal.with_metadata(USAGE_UNRECONCILED_METADATA_KEY, value);
        }
        terminal = terminal.with_usage(usage);
```
Differences the Responses reader must make (`adapter.rs:1167-1171` is chat-specific, `SseLines` itself is generic and reusable):
- Parse `line.strip_prefix("data:")` then `trim_start()` (chat requires `"data: "`), then dispatch on the JSON `type` field. There is no `[DONE]` sentinel.
- Emit exactly one terminal on `response.completed` / `response.incomplete` / `response.failed`, then ignore further lines.
- At the `None` end-of-body sentinel while still `Reading`, emit `Err(PostSendFailure)`, never a truncated `Ok` (chat silently ends today).
- Body-read errors, `error` events and over-long lines are `PostSendFailure`, not `NetworkError`/`ProcessingError`.
- Raise `SseLines`' 4 MiB per-line cap for this reader (terminal event carries the whole `Response`); an over-long line is an error, not a `warn!` and drop.

**Error-body redaction** (security.instructions.md): `crate::redaction::diagnostic_excerpt(body, &api_key)` redacts before truncating. Never log prompts, keys, summary text or `encrypted_content`.

**Request building**: reuse `sampling::apply`, `reasoning::{in_force, admit, mask_effort}`, `sampling::check_max_tokens`, `convert_to_messages`. New: flat `text.format`, `max_output_tokens` (min 16), `store:false`, no `tools`/`tool_choice`/`previous_response_id`/`stream_options`.

---

### `openai/wire.rs` (utility, transform)

**Analog:** exact-match registry lookups, plus the `ModelOverride` map held in `config.model_overrides`. No existing analog for a selector, so copy RESEARCH Pattern 1. Selector reads `config.model_overrides` directly, because `ModelOverride::apply_to` only merges profile fields and the new fields are not profile fields.

```rust
pub(crate) const RESPONSES_ONLY_MODELS: &[&str] =
    &["gpt-5.5-pro", "gpt-5.4-pro", "gpt-5.2-pro", "gpt-5-pro"]; // 50.1 probe 2026-10-20
pub(crate) fn wire_for(overrides: &BTreeMap<String, ModelOverride>, model: &str) -> OpenAiWire { ... }
```
`RESPONSES_DEFAULT_TIMEOUT_SECONDS` lives here as a `pub(crate) const` with an `UNMEASURED placeholder (Phase 66 D-02)` doc comment and a test pinning the literal. Precedent for a documented timeout constant: `registry::REASONING_DEFAULT_TIMEOUT_SECONDS` at `registry/mod.rs:67` (= 300, `pub(crate)`; it does not apply to OpenAI, whose `resolve_layers` passes `&|_| false`).

---

### `registry/mod.rs` `ModelOverride` additions (model, transform)

**Analog:** `ModelOverride` itself, `registry/mod.rs:371-407`.

**Attributes and field style to copy** (lines 371-374, 395-406):
```rust
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
#[non_exhaustive]
pub struct ModelOverride {
    ...
    /// Which reasoning efforts the model takes ... YAML key `llm.<provider>.models.<model-id>.effort`.
    pub effort: Option<EffortSupport>,
}
```
Add `pub wire: Option<OpenAiWire>`, `pub reasoning_summary: Option<ReasoningSummary>`, `pub timeout_seconds: Option<u64>`, each with a rustdoc naming its YAML key. Do not touch `apply_to`.

**Validation to copy** (`validate`, lines 420-439): append `if self.timeout_seconds == Some(0) { return Err("timeout_seconds must be at least 1".into()); }`. The struct-level rustdoc `# Examples` (lines 360-370) shows the doc-test shape (`ModelOverride::default()` plus field assignment, then `validate().is_ok()`); extend it, and give `OpenAiWire` and `ReasoningSummary` their own `# Examples` (`#[non_exhaustive]`, serde `snake_case`, `Display`). Typed enums make D-14 "refused at config load" fall out of serde.

`PROBE_DATES` at `registry/mod.rs:1405` (`["2026-10-15","2026-10-20","2026-12-09"]`, test `every_entry_carries_a_recorded_probe_date`): append the Phase 66 date, never overwrite.

---

### `config/layers.rs` (config, transform)

**Analog:** the `reasoning_wire` refusal, `config/layers.rs:492-501`:
```rust
let reasoning_wire = block.and_then(|b| b.reasoning_wire);
if reasoning_wire.is_some() && !SELF_HOSTED_PROVIDERS.contains(&provider) {
    problems.push(format!(
        "{subject_text}: `llm.{provider}.reasoning_wire` is only accepted for `ollama` and \
         `openai-compatible`; named vendors change their wire only through a Paladin release"
    ));
}
```
Copy this shape for `wire`, `reasoning_summary` and a per-model `timeout_seconds` set under any provider other than `openai`: one problem line naming provider and key, so a typo under `llm.kimi.models.x` is never silently inert. Test pattern: `a_reasoning_wire_is_refused_outside_the_self_hosted_providers` (`layers.rs:662-666`).

---

### `paladin-ports` `LlmError::PostSendFailure` (model, request-response)

**Analog:** `UsageLimitExceeded` for the variant and Permanent classification, `Refusal`/`EmptyCompletion` for the `billed` carriage. All in `crates/paladin-ports/src/output/llm_port.rs`.

**Variant declaration style** (lines 503-515): `#[error("...")]` with interpolated fields, rustdoc on each field, `# Examples` on the variant (see lines 487-502).

**Transience** (lines 1043-1049): add one Permanent arm. Update the comment that says `UnsupportedParameter` is "refused before any HTTP call" (a vendor-404 mapping is after HTTP and billed nothing):
```rust
LlmError::UsageLimitExceeded { .. } => Transience::Permanent,
LlmError::EmptyCompletion { .. } => Transience::Permanent,
LlmError::Refusal { .. } => Transience::Permanent,
// Refused before any HTTP call: the identical request is refused identically.
LlmError::UnsupportedParameter { .. } => Transience::Permanent,
```
The match is exhaustive in-crate, so the compiler will force this arm.

**Billed carriage** (lines 893-946): add a `PostSendFailure` arm to both. `with_billed_usage` keeps the other fields and boxes the bill; `billed_usage` joins the or-pattern:
```rust
LlmError::EmptyCompletion { detail, .. } => LlmError::EmptyCompletion { detail, billed: Some(Box::new(billed)) },
...
LlmError::EmptyCompletion { billed, .. } | LlmError::Refusal { billed, .. } => billed.as_deref(),
```
Update the rustdoc sentences ("`Some` only on an `EmptyCompletion` or `Refusal`") and the doc-test at `:885-890` (a transport error never carries a bill; `NetworkError` still must not).

**No change needed** in `fallback.rs` or `aegis.rs`: `fallback.rs:619-622` already returns a `Permanent` error without a hop and `:630` already routes `err.billed_usage()` into the hop-bill collector:
```rust
let hops_past = self.hop_on_refusal && matches!(err, LlmError::Refusal { .. });
if err.transience() == Transience::Permanent && !hops_past { return Err(err); }
```
Add tests asserting no hop and no Aegis retry for the new variant, and `# Examples` plus `crates/paladin-ports/CHANGELOG.md` entry. Run `make api-surface` to verify; per RESEARCH the baseline should read unchanged (re-exports are single `pub use` lines), but this was not verified here.

---

### Scripted-vendor tests (test, request-response)

**Analog:** the adapter's mockito tests, `adapter.rs:1654` (`use mockito::Server;`) and `:1688-1710`:
```rust
#[tokio::test]
async fn openai_non_2xx_routes_through_the_shared_mapper() {
    let mut server = Server::new_async().await;
    server.mock("POST", "/chat/completions")
        .with_status(503).with_body(r#"{"error":{"message":"overloaded"}}"#)
        .create_async().await;
    let result = adapter_at(&server.url()).generate(build_request(false)).await;
    match result { Err(LlmError::ProviderError { provider, status, .. }) => { ... } other => panic!(...) }
}
```
Copy for `/responses`, adding `.expect(1)` to prove no re-send on 5xx, timeout (`with_chunked_body` sleeping past `timeout_seconds`) and mid-stream abort. Use `#[tokio::test(start_paused = true)]` or `max_retries: 0/1` for the pre-send retry cases (Pitfall 15). A hit count of 2 on a post-send failure is the failure signal. The dedicated-mapping table test at `:1712-1721` is the shape for the 404-body to `UnsupportedParameter{param:"wire"}` cases. Note: in the test code `panic!` on a non-match is the crate's existing test idiom; library code must not.

---

### `conformance.rs` (test)

**Analog:** the private `#[cfg(test)]` module, `pub enum Wire { OpenAiChat, Gemini, Anthropic }`. Add `Wire::OpenAiResponses` with Responses bodies in `wire_defaults` (no public surface; RESEARCH). The credential-redaction and redirect cases must run for the new wire.

---

### `live_vendor_smoke.rs` `--responses` (utility, streaming + batch)

**Analog:** the same file's `--probe` and `ProbeKind` machinery (5666 lines; grep for `ProbeKind`, `PROBE_TIMEOUT_SECS`, `--dry-run` before reading, use offset/limit). Constraints from RESEARCH: add a dedicated `--responses` mode rather than a provider row (`PROVIDERS: [ProviderSpec; 10]` and `enum Wire { OpenAiChat, AnthropicMessages, GeminiGenerate }` assume ten providers); `PROBE_TIMEOUT_SECS = 120` would cut every pro call, so the Responses mode needs its own configurable timeout; `--dry-run` prints the call list and counts with no key and no network; content is never printed; bodies redacted-then-bounded. Gate with `make test-llm-examples`.

---

### Probe documents and owner gate (docs, batch)

**Analog:** `.planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md` (record template: planned runs, owner approvals, live run record) and plans `65-09-PLAN.md` (offline plan with dry-run call counts), `65-09-SUMMARY.md`, `65-10-PLAN.md` (scrub and seed), `65-11-PLAN.md` (owner rulings). The 2026-10-20 measurement is at `.planning/milestones/v0.11.0-phases/50.1-consumer-surface-readiness/50.1-SEED-PROBE.md` (moved; the folded todo still cites the old path). Shape: plan A offline (HEAD hash, per-mode call counts, per-call output caps), plan B `checkpoint:decision` (candidates, spend ceiling, runner), plan C `checkpoint:human-action` (owner runs the harness; raw transcript stays outside the tree, `./scripts/check-key-shapes.sh` before curating), tail plan seeds rows and applies owner rulings (D-02 timeout, D-08 prices, D-14 summary levels). Seeded rows follow `seeded::OPENAI` (`registry/seeded.rs:649`) and need `*_seed_matches_the_transcript`-style tests plus matching docs rows (drift tests `switching_page_tests`, `reasoning_page_tests`).

---

### Treasurer tests (test, request-response)

**Analog:** `Treasurer::admit_for_model` at `src/application/services/treasurer/mod.rs:623` and `AdmissionError::ModelUnpriced` at `derive.rs:127` (not re-read here; RESEARCH cites call sites `submission.rs:506`, `worker.rs:2077-2090`, `agent_controller.rs:346`, `schedule/service.rs:392`). Add named tests only: ceiling plus `gpt-5.5-pro` (and an override-moved model) with no price row gives `ModelUnpriced`; with a row, admitted. No wire knowledge goes into `src/application` (application must not import `paladin-llm`). Pair with an adapter-direct test showing `cost: None` plus the warn-once line for a pro call, which is the honest statement of D-05 in RESEARCH.

---

### Docs and config examples (docs / config)

- `docs/src/user-guides/switching-providers.md`: name the new section `## OpenAI Responses wire` (a `## Responses` heading already exists at `:463` meaning "response mapping"; do not collide with `#responses` anchors). Rewrite the stale sentence at `:454` ("served by the Responses API, which this adapter does not call"). Do not describe the adapter as "failing closed".
- `docs/src/user-guides/reasoning-effort.md`: rewrite stale `:627` ("The OpenAI Responses API is not used").
- `config.example.yml`: dated, copy-paste pro price rows under `treasurer.pricing` and the new `llm.openai.models.<id>` keys; mirror uncommented in `tests/fixtures/config/config.example.full.yml` (key-path round-trip test `tests/config_example_roundtrip.rs`); YAML fences must load under `make check-doc-config`.
- `MIGRATION.md` 12.1 behavioural rows (retry rule, 404 mapping, `store:false`, timeout), 12.2 `N` manual row for the new variant (no `Y` row, no allowlist entry), 12.5 new config keys; `CHANGELOG.md`; `crates/paladin-llm/CHANGELOG.md`; `crates/paladin-ports/CHANGELOG.md`. Precedent for rows: Phase 65 plans (`65-PATTERNS.md` rows for 12.1/12.2/12.5).

## Shared Patterns

### Redact before truncate, never log credentials
**Source:** `crates/paladin-llm/src/redaction.rs` (`diagnostic_excerpt`, `redact_credentials`, `bounded_excerpt`), used at `adapter.rs:820`.
**Apply to:** every error message and stream error item built in `responses.rs`; `PostSendFailure.detail`.
```rust
crate::redaction::diagnostic_excerpt(body, &self.config.api_key)
```

### No redirects on a credentialed client
**Source:** `adapter.rs:647` `.redirect(reqwest::redirect::Policy::none())` and the `300..=399` arm of `map_error_with_hints` (`:811-822`).
**Apply to:** the Responses wire (reuse the same client), the vision Responses path, and a redirect case in the new conformance run.

### 429 never retried in the adapter; quota 429 is permanent
**Source:** `adapter.rs:1015-1020` loop guard and `:823-826` mapping (ADR-0058).
**Apply to:** both wires; Responses `may_retry` is `NetworkError` only.

### Usage settled once, reconciled not copied
**Source:** `usage_reconcile::UsageLog::record` and `USAGE_UNRECONCILED_METADATA_KEY` (`adapter.rs:1182-1193`), `response_guards::{classify_completion, bill, StreamCompletion}`.
**Apply to:** `generate` and `generate_stream` on the Responses wire; an error carrying usage goes through `LlmError::with_billed_usage` so `PricingLlmAdapter::price_billed_error` and the hop-bill collector (`fallback.rs:630`) settle it with no new plumbing.

### Typed error taxonomy decides retry and hop
**Source:** `LlmError::transience()` (`llm_port.rs:1030-1049`).
**Apply to:** every error `responses.rs` constructs; never build `ProcessingError`, `Timeout` or `NetworkError` for a post-send failure (Unknown or Transient would be retried or hopped).

### Public-surface discipline
**Source:** CLAUDE.md "Before committing a parent task"; `make api-surface`, `scripts/check-semver.sh --package paladin-llm`.
**Apply to:** every plan that touches `paladin-ports` or `paladin-llm` public items; `# Examples` on all new public items (paladin-llm has `doctest = false`, so `make check-api-examples` is the gate).

## No Analog Found

| File | Role | Data Flow | Reason |
|------|------|-----------|--------|
| Typed-event SSE parser (`type`-dispatched events, terminal-or-error state machine) inside `openai/responses.rs` | adapter | streaming | Only chat-shaped SSE (`data: {choices...}` plus `[DONE]`) exists; `SseLines` (generic line reassembly) and the `flat_map` hold-and-emit closure are reusable, the state machine is new. Use RESEARCH Pattern 4 and the terminal-event table (R-09 to R-11). |
| Responses request/response serde types | model | request-response | No Responses shapes in the tree; use RESEARCH Pattern 5 and ledger R-02..R-15 with lenient structs, `output[]` items as `serde_json::Value`, no `deny_unknown_fields` |

## Metadata

**Analog search scope:** `crates/paladin-llm/src/openai/`, `crates/paladin-llm/src/{registry,config,fallback.rs}`, `crates/paladin-ports/src/output/llm_port.rs`, `.planning/phases/65-z-ai-full-provider/`.
**Not re-read (cited from RESEARCH.md):** `vision.rs`, `conformance.rs`, `live_vendor_smoke.rs`, Treasurer files, `paladin-battalion` label arms, `aegis.rs`, `seeded.rs`, docs and MIGRATION rows. Verify line numbers before planning against them.
**Pattern extraction date:** 2026-12-10
