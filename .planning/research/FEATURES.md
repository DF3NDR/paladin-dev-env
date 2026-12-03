# Feature Research

**Domain:** Multi-provider LLM adapter completion and offline embeddings, inside an existing Rust hexagonal agent-orchestration framework (Paladin, crates at 0.11.1)
**Milestone:** v0.12.0 "Hardening, Provider Completion and Local Embeddings" (new-feature scope only)
**Researched:** 2026-12-02
**Confidence:** MEDIUM overall (see the per-claim tags and the Source Reachability section: OpenAI, OpenRouter and Anthropic docs hosts were unreachable from this session, so OpenAI wire facts rest on web-search digests and on knowledge of the API, and are tagged accordingly)

Confidence tags used below: [H] read on the vendor's official page or in the repo this session; [M] corroborated by search digests of official pages or multiple secondary sources; [L] from memory or a single secondary source, verify before it becomes a requirement.

## What Already Constrains These Features (read from the repo, [H])

These existing Paladin rules decide what "table stakes" means here, and they remove several things other frameworks do.

- **Evidence rule (ADR-0061, `registry/seeded.rs`):** a model profile row is written only from a dated live probe. Unmeasured models run on an adapter-wide fallback, carry `paladin.unprofiled_model`, and **refuse every explicit reasoning effort before HTTP**. Any "full provider" or "pro tier usable" requirement that includes seeded rows therefore depends on an operator live probe with a real key (`live_vendor_smoke`). Without it the feature ships but models stay unprofiled.
- **No wire tool calling today:** `OpenAIAdapter` declares `supports_tool_calling: false` and `supports_function_calling: false`; `LlmRequest` has no field a tool definition could travel in. The Responses wire must declare the same, not invent tool calling.
- **Effort is one setting with refuse-before-HTTP semantics** (`ReasoningEffort`, `EffortSupport::resolve`, `reasoning_fallback`, `llm.<p>.models.<id>.effort` override). Nothing is clamped or silently converted; unset means byte-for-byte unchanged requests.
- **Typed empties:** `response_guards::classify_completion` already turns empty text under `finish=length` into `LlmError::EmptyCompletion` with the bill attached. The reasoning-budget work extends this, it does not create it.
- **Port surface:** `EmbeddingPort` has `embed_text`, `embed_batch`, `dimension`, `model_name`; `EmbeddingError` has only `Network`, `RateLimited`, `InvalidInput`, `ProviderError`; `Embedding` carries `vector`, `model`, `dimension`, `token_count: Option<u32>`.
- **Compat-engine presets (z.ai, Kimi, Qwen, Grok) send no default `max_tokens`** (`default_max_tokens: None`), and the DeepSeek adapter's default is also `None`. Only `OpenAIConfig` compiles a default (4096, sent as `max_completion_tokens`).

---

## Category 1: OpenAI Responses API (PROV-05, pro tier)

### How it works (domain facts)

| Aspect | Chat Completions (what Paladin sends today) | Responses API (what the pro tier needs) | Confidence |
|---|---|---|---|
| Endpoint | `POST /v1/chat/completions` | `POST /v1/responses` | [H] repo + [M] |
| Which models | everything Paladin seeds today | `gpt-5-pro` is Responses-only per the model page; the 50.1 probe got 404 on chat for all four pro ids (three said "not a chat model", `gpt-5-pro` said "only supported in v1/responses"). Codex models and older pro/o-series pro models are also Responses-only. | [H] probe, [M] model page, [L] codex/o-series list |
| Input | `messages[]` of role/content | `input` (string or typed item array) plus top-level `instructions` (system prompt) | [M] |
| Output cap key | `max_completion_tokens` (Paladin renames its `max_tokens` to this) | `max_output_tokens`; covers reasoning plus visible answer | [M] reasoning guide digest |
| Effort key | top-level `reasoning_effort` | nested `reasoning: {effort, summary}` | [M] |
| Structured output | `response_format` | `text: {format: ...}` | [M] |
| Response body | `choices[0].message.content`, `finish_reason` | `output[]` of typed items (`message` with `output_text` or `refusal` parts, `reasoning`, `function_call`...), plus `status` (`completed`, `incomplete`, `failed`...) and `incomplete_details.reason` | [M]. Note: the `output_text` convenience is an SDK property, not a raw JSON field. Parse `output[]` yourself. [L] |
| Truncation signal | `finish_reason: "length"` | `status: "incomplete"` with `incomplete_details.reason: "max_output_tokens"` | [M] guide digest |
| Usage | `prompt_tokens`, `completion_tokens`, `completion_tokens_details.reasoning_tokens` | `input_tokens`, `output_tokens`, `output_tokens_details.reasoning_tokens`, `input_tokens_details.cached_tokens` | [M]/[L]; must pass `usage_reconcile` |
| Streaming | `data: {chunk}` lines, `data: [DONE]`, usage only if `stream_options.include_usage` | named SSE events: `response.created`, `response.output_text.delta`, `response.reasoning_summary_text.delta`, `response.completed` (carries the full final Response including usage), `response.incomplete`, `response.failed`, `error`; no `[DONE]` sentinel | [M] for the first four, [L] for the rest |
| Statefulness | stateless | `store` defaults to **true** (response retained server-side), `previous_response_id` chains turns; `store:false` plus `include: ["reasoning.encrypted_content"]` is the stateless pattern for reasoning continuity | [M] |
| Reasoning visibility | never returns reasoning text (Paladin's seeded OpenAI rows all say `reasoning: false`) | returns reasoning **summaries** when `reasoning.summary` is requested; raw chain of thought is never returned | [M]/[L] (summary availability can depend on org verification, [L]) |
| Pro model behaviour | n/a | `gpt-5.5-pro`: efforts `medium`, `high` (default), `xhigh`; `gpt-5-pro`: `high` only; requests can run for minutes, vendor suggests background mode | [M] model-page digests |

### How other multi-provider frameworks expose it

| Framework | Approach | Lesson for Paladin | Confidence |
|---|---|---|---|
| Vercel AI SDK | `openai(model)` is the Responses API by default since v5; `openai.chat(model)` opts out; Responses-only knobs (`store`, `previousResponseId`, `reasoningSummary`) live in `providerOptions` | One call surface, vendor knobs kept off the portable request. Matches Paladin's "no `LlmPort` change" goal. | [M] |
| LiteLLM | Separate `responses()` entry point; `openai/` prefix passes `/v1/responses` through natively; a bridge translates Responses calls to Chat Completions for providers without it | Treat Responses as a wire, not a provider. Do not build a Responses-to-Chat bridge (no demand: Paladin's port is the portable surface). | [M] |
| rust-genai | Chooses the adapter from the **model name**: `gpt-5*`/`gpt-6*` and any `gpt-*` containing `codex` or `pro` route to a Responses adapter | Name sniffing works until a vendor ships a `-pro` chat model; it also contradicts Paladin's evidence rule. Use an explicit per-model flag instead. | [M] |
| agent-sdk crates | "legacy models that require the Responses API are automatically routed" | Same lesson as above; a registry flag is the safer form of auto-routing. | [M] |
| LangChain | `use_responses_api` flag on the chat model | Explicit switch, with auto-detection when Responses-only params are used | [L] (not confirmed by search) |

### Table Stakes

| Feature | Why Expected | Complexity | Notes / Paladin dependencies |
|---|---|---|---|
| Responses wire in `OpenAIAdapter` for `generate` | Without it the four pro ids stay 404. This is the stated goal. | MEDIUM | New request/response types beside `OpenAIRequest`; must reuse `classify_completion`, `bill`, `usage_reconcile`, the redaction helpers, no-redirect client and key redaction exactly as the chat path does. |
| Per-model wire selection, consumer sees no `LlmPort` change | The todo's own sketch; every framework above keeps one surface | MEDIUM | New seeded profile field (wire: chat or responses) read by the adapter; honour the existing `llm.openai.models.<id>` override so an operator can route a new `-pro` model without a release. Unknown models stay on chat. Touches `ModelProfile` in `paladin-ports` (public surface: `make api-surface` and CHANGELOG). |
| Streaming (`generate_stream`) on the Responses wire | Pro requests run for minutes; a non-streaming call sits idle and is the most likely to hit the 300 s reasoning timeout | MEDIUM | Parse named SSE events through the existing `sse.rs`; text deltas to chunks; terminal `response.completed` supplies usage (no `include_usage` option exists here); `response.incomplete` and `response.failed` must map to the typed errors, never to a clean end. Use `StreamCompletion` so an empty stream is still `EmptyCompletion`. |
| Status and refusal mapping | Guards already promise "refusal wins, empty is typed" for every OpenAI-shaped adapter | LOW | `incomplete`+`max_output_tokens` to `FinishReason::Length`; `incomplete`+`content_filter` to `ContentFilter`; refusal part to `LlmError::Refusal`; `failed` to a provider error carrying the redacted vendor message. |
| Usage mapping with reasoning tokens | Treasurer and cost reporting need the bill; a pro call with a large hidden reasoning spend is the expensive case | LOW | `output_tokens_details.reasoning_tokens` and cached input to `TokenUsage`; absent means `None`, never a fabricated zero (D-00c). |
| Effort on the Responses wire (`reasoning.effort`) | Pro models are effort-driven; Paladin refuses effort on unprofiled models | MEDIUM | New `ReasoningWire` variant for the nested spelling. The pro rows are `medium/high/xhigh` and `high`-only: these need the live probe before seeding. |
| Output cap mapped to `max_output_tokens`, with the effective default shown | Reasoning counts against it, and `OPENAI_DEFAULT_MAX_TOKENS` is 4096 today, far below OpenAI's own advice of reserving about 25,000 tokens when starting with reasoning models [M] | LOW | The 4096 default is a trap on the new wire. Decide per wire: Responses default `None` (vendor default) or a profile-derived value, and document it. This is the OpenAI face of the reasoning-budget feature (Category 3). |
| `store` set explicitly, default `false` | Vendor default is `true` (server-side retention). Paladin owns memory (Garrison, Citadel) and is sold to enterprises; silently retaining prompts at the vendor is a data-governance surprise | LOW | Expose as a provider-level knob (`llm.openai.store` or per-model) with `false` default. Document that `true` is the vendor default. |
| Accurate capability flags per wire | `get_capabilities` must describe what the adapter does, per the existing comment in `declared_capabilities` | LOW | Tool calling stays `false`; vision depends on the decision below. |
| Vision/attachments and `response_format` either mapped or refused before HTTP | The chat wire supports both today (`supports_vision: true`, `ResponseFormat`); a model that silently drops them on the new wire is a regression | MEDIUM | Map `input_image` parts and `text.format`, or refuse with `UnsupportedParameter` for the first release of the wire. Pick one explicitly in requirements. |
| Timeout appropriate for pro tier | A pro request can exceed the 300 s `REASONING_DEFAULT_TIMEOUT_SECONDS` | LOW | Seed a longer per-model default from the probe, document the override. |
| `live_vendor_smoke --probe` knows the Responses wire; pro rows seeded from the probe | Required by the evidence rule; todo steps 2 and 3 | MEDIUM | Needs the operator's OpenAI key. This is the schedule risk: code can land without it, the seeded rows cannot. |
| Price rows for the pro ids (Treasurer) | Pro calls are the most expensive in the table; a spend ledger with no row cannot govern them | LOW | Config/pricing data and the pricing-coverage check, not code logic. |

### Differentiators

| Feature | Value Proposition | Complexity | Notes |
|---|---|---|---|
| Reasoning summaries surfaced in `LlmResponse` reasoning text/metadata | First time OpenAI reasoning is observable through Paladin; matches how DeepSeek, Kimi and z.ai `reasoning_content` already surface | MEDIUM | Opt-in (`reasoning.summary`), because it may need org verification [L] and adds output. Reuse the existing reasoning-text path in `compat/engine.rs` as the model. |
| Typed, actionable error when a Responses-only model is called on chat | Today the operator sees a vendor 404 string. Detecting "not a chat model" / "only supported in v1/responses" and saying "set `llm.openai.models.<id>.wire: responses`" turns a dead end into a one-line fix | LOW | Cheap, high value, and it covers future `-pro`/codex ids nobody seeded. |
| Operator override for wire per model | New pro/codex ids work the day they ship, same philosophy as the effort override | LOW | Falls out of the registry-flag design above. |
| `Budget(n)` semantic for Responses | Not applicable: the Responses wire carries effort levels, not token budgets | n/a | Keep `Budget` refused on this wire (existing rule). |

### Anti-Features

| Feature | Why Requested | Why Problematic | Alternative |
|---|---|---|---|
| `previous_response_id` / Conversations chaining | Saves resending history, cheaper input | Paladin owns state (Garrison/Citadel); server-held state cannot follow a request to another provider in an Aegis fallback chain, cannot be replayed from a Citadel snapshot, and `store:true` is a retention decision the operator should make deliberately | Stateless calls with `store:false`; history stays in Garrison. |
| Hosted tools (web search, file search, code interpreter, MCP via Responses) | They are the headline of the Responses API | Duplicates Arsenal (MCP) and breaks the "tools are Paladin's, not the vendor's" boundary; the port has no tool field | Arsenal. |
| Wire tool calling / function-call items | "The Responses API is agentic" | Paladin's chat wire does not do it; adding it for one wire creates a capability asymmetry that provider swap cannot hide | A separate, provider-wide tool-calling milestone. |
| Name-based auto-routing (`-pro` suffix means Responses) | Zero config | Fails the day a vendor ships a `-pro` chat model; unprofiled by evidence rule | Registry flag plus override plus the typed 404 hint. |
| Chat-to-Responses bridge for all OpenAI models | "Use the newer API everywhere" (Vercel's default) | Changes the bytes of every existing OpenAI request, violating "unset means byte-for-byte unchanged"; 24 models are already measured on chat | Responses only where the registry says so. |
| Background mode (`background:true`, poll `GET /responses/{id}`) in this milestone | Vendor's answer to multi-minute pro calls | Needs `store:true` (retention) [L], a poll/cancel lifecycle, and fits the durable runtime (v0.10) better than `LlmPort` | Streaming plus a longer timeout now; background mode as a later, separate feature. |
| Echoing raw/encrypted reasoning items back | Reasoning continuity across turns | Only matters with tool loops or stateful chains, both out of scope | Revisit with wire tool calling. |

---

## Category 2: z.ai (GLM) as a full provider

### What "full provider parity" means (derived from the nine seeded providers and the todo)

Paladin's providers share one shape. z.ai today has the adapter (feature `zai`, env-only config, `ZAI_*`) but lacks the rest. Parity means each item below exists and is covered by the same cross-provider tests:

| Parity item | Existing providers | z.ai today | Needed |
|---|---|---|---|
| `LlmConfig.<p>: Option<LlmProviderConfig>` block with `api_key` placeholder (`${ZAI_API_KEY}`), `base_url`, `default_model`, `default_temperature`, `timeout_seconds`, `max_retries`, `max_tokens`, `context_window`, `models`, `reasoning_effort`, `reasoning_fallback` | yes | no (block "is not read") | add; **deliberate semver break** (public constructible struct), so the release is 0.12.0, with MIGRATION section 12, semver allowlist row and re-pointed `check-migration-allowlist.sh` |
| Factory construction driven by the block (`zai_from_layers` bridge exists) with env fallback precedence | yes | env only | wire the block in; keep `ZAI_*` env as lower-precedence legacy |
| Agent host load path (`src/infrastructure/web/agent_host.rs`), `config.example.yml`, config-roundtrip fixtures | yes | no | add; remove the test that pins the block as unread |
| Seeded model table with measured profiles (window, max output, sampling shape, stop support, `reasoning` flag, effort profile with `effort_verified_on`) | yes (nine) | `ZAI: &[] = empty` | seed from live evidence |
| Reasoning-effort wire and profile | yes | `ReasoningWire::Unsupported`, every explicit effort refused | add wire; seed effort rows |
| Rows in switching-providers and reasoning-effort docs tables (drift tests pin them to nine providers) | yes | prose section only | add rows; update the drift tests to ten |
| `provider_swap_matrix` coverage | yes | no | add |
| Error classification from real quota/rate bodies (`error_override`) | where measured | none ("no quota-body capture") | needs captured bodies |
| Live `live_vendor_smoke` evidence | yes | none | needs `ZAI_API_KEY` |

### z.ai facts that shape the parity work (read on docs.z.ai today, [H] unless noted)

- **The flagship moved.** The chat-completion reference now lists `glm-5.4` as the default and flagship (1M context), above `glm-5.3`, the adapter's pinned default and fallback head (`ZAI_DEFAULT_MODEL = glm-5.3`, read 2026-11-17). Requirements must decide the default and the fallback list again rather than copy the old constants.
- **Reasoning wire:** `thinking: {type: enabled|disabled, clear_thinking}` plus top-level `reasoning_effort`. For `glm-5.4`, `glm-5.3` and `glm-5.3-flash*` thinking **cannot be disabled** and effort accepts only `low`, `high`, `max`; **the default effort is `max`** (an expensive default, same trap as Kimi's `kimi-k3`). `glm-5.2` also accepts `none`, `minimal` (skip thinking) and maps `low`/`medium` to `high`, `xhigh` to `max`: this is exactly the "vendor silently coerces" case Paladin's `EffortSupport` refuses rather than passes through, so the profile must list only what is distinct.
- **Reasoning text** arrives as `reasoning_content` in the message and `delta.reasoning_content` in streams (the compat engine already parses this field). The reference page's response schema omits it, the thinking guide documents it. The usage schema lists only `prompt_tokens`, `completion_tokens`, `total_tokens`, cached tokens: **no reasoning-token count is documented**, so `TokenUsage.reasoning_tokens` is `None` unless a live probe shows otherwise.
- **Finish reasons beyond OpenAI's:** `stop`, `tool_calls`, `length`, `sensitive`, `model_context_window_exceeded`, `network_error`. The compat engine maps an unknown string to `FinishReason::Error(..)` (safe), but `sensitive` is semantically `ContentFilter`, and `model_context_window_exceeded` must **not** become `Length` (that would trigger the "retry with a larger `max_tokens`" advice, which is wrong). Streams that die abnormally report through `finish_reason`, not an error code.
- **Errors:** HTTP 429 conflates rate limit (business code 1302, 1305 overload: transient) with balance and plan limits (1113, 1308, 1310, 1316-1321: not fixed by backing off). Cadence pacing and retry must not treat a balance 429 as a pace signal. The page does not classify retryability; this is an inference.
- **Parameters:** `temperature` 0.0-1.0 (default 1.0), `top_p` 0.01-1.0, `max_tokens` 1-131072, `response_format: json_object` only on `glm-5.4`/`glm-5.3`/`glm-5.3-flash`, `tool_choice` only `auto`, `stop` `maxItems` 4 in the schema **but prose says only one stop word is supported** (the adapter sends at most one, fail-closed; the live probe settles it). `do_sample:false` disables sampling params.
- **Endpoints:** general `https://api.z.ai/api/paas/v4`; the GLM Coding Plan has a different base URL, reachable today only by overriding the base URL. With the block, `llm.zai.base_url` is the supported way; the docs must say which billing each endpoint hits. `clear_thinking` defaults differ by endpoint for older models, but Paladin does not replay reasoning, so it is moot.

### Table Stakes

| Feature | Why Expected | Complexity | Notes / dependencies |
|---|---|---|---|
| `llm.zai` block read and honoured, with `${ZAI_API_KEY}` placeholder and env fallback | The user-visible half of "full provider"; every other provider has it | LOW-MEDIUM | `LlmConfig`, `provider_block` match arms, `zai_from_layers`, agent host, `config.example.yml`, roundtrip fixtures. Three `provider_factory` tests that fail under `--no-default-features --features zai` should pass once a block exists (todo item 7, confirm). |
| Semver-break hygiene | `LlmConfig` is public and constructible; CI will fail without it | LOW | MIGRATION section 12 (12.2 allowlist row), `.cargo/semver-checks-allowlist.toml`, script and its test re-pointed. CHANGELOG entry; `make api-surface-update`. |
| `provider_swap_matrix` and docs tables extended to ten providers | Swap-ability is Paladin's promise; drift tests enforce it | LOW | Update the drift tests in the same change or they fail. |
| Seeded model rows for the current models | Without rows, models run unprofiled, explicit effort is refused, context window is whatever the operator says | MEDIUM | **Blocked on live evidence** (`ZAI_API_KEY`, `live_vendor_smoke`). Seed only measured ids, probably `glm-5.4`, `glm-5.3` and what the key can reach. Docs-stated windows (1M, 200K) are vendor claims, not rows, under ADR-0061. |
| Effort profile and reasoning wire | `reasoning_effort` is the one cross-provider reasoning control; z.ai is the tenth | MEDIUM | List only distinct measured levels per model; thinking cannot be turned off on the 5.3+ line so `Off` is refused there; document that unset effort means vendor default `max`. |
| Finish-reason and error mapping for z.ai specifics | A `sensitive` stop or a context-window stop must not read as a clean stop or as "retry with more tokens" | LOW-MEDIUM | Preset-level mapping on the shared engine. Needs `error_override` bodies from the live probe for the quota/balance split. |
| Stop-sequence cap settled (1 or 4) | Todo item 6; wrong value either drops stops or fails requests | LOW | Resolved by the live probe; until then keep fail-closed at 1. |
| Default model and fallback list refreshed against the docs | Pinned `glm-5.3` is now one behind the documented flagship | LOW | Re-read docs.z.ai at implementation time; do not copy this file's numbers. |
| CI coverage figure for `zai/adapter.rs` checked | Todo item 8; the 82% workspace floor is a gate | LOW | Read the CI `coverage` job. |

### Differentiators

| Feature | Value Proposition | Complexity | Notes |
|---|---|---|---|
| Coding Plan endpoint as a documented, tested preset (`base_url` recipe and a swap-matrix case) | z.ai's cheapest access is the coding plan; operators will ask | LOW | Docs plus one test; no new code if the block exposes `base_url`. |
| Preserved-thinking / `clear_thinking` control | Needed only for multi-turn reasoning replay with tools | MEDIUM | Defer: requires reasoning replay in the port. |
| Accurate "effort default is max" warning in the docs table | Prevents a surprise bill; Paladin already does this for Kimi | LOW | Docs row. |

### Anti-Features

| Feature | Why Requested | Why Problematic | Alternative |
|---|---|---|---|
| Seeding rows from docs.z.ai without a probe | Fast, the tables are right there | Violates ADR-0061; the repo records past drift between docs and wire | Probe first; ship the block unseeded if the key is not available. |
| Passing `none`/`minimal`/`xhigh` through to `glm-5.2` because the vendor accepts them | Looks like more control | The vendor coerces them to other levels, which Paladin refuses by design | List only distinct levels. |
| z.ai-specific tools (`web_search`, `retrieval` tool types), `tool_stream` | Vendor features | Port has no tool field; Arsenal owns tools | Arsenal. |
| Multimodal GLM (vision/video/file) in this milestone | Vendor lists it for 5.4 and 5.3-Flash | Capability asymmetry; no live evidence; the adapter targets text-only | Later. |

---

## Category 3: Reasoning-budget hint (reasoning models that spend `max_tokens` thinking)

### How the ecosystem handles it

- **The mechanism is universal:** the output cap covers reasoning and the visible answer together on OpenAI (`max_output_tokens`, `max_completion_tokens`), DeepSeek (`max_tokens` includes the chain of thought), z.ai and Gemini. When thinking eats the cap the response ends `length` (or `incomplete`/`max_output_tokens`) with empty text, reasoning is still billed, and the fingerprint is "length plus non-empty reasoning plus empty content". [M]
- **Vendor defaults are generous when the cap is unset:** DeepSeek's reference says 8K non-thinking, 64K thinking, 128K at `reasoning_effort: max` [M, though an older DeepSeek page says 32K/64K and conflicts]. OpenAI advises reserving at least about 25,000 tokens for reasoning and output when starting [M]. So the failures in web3sec's report (2 of 3 repeats empty under a "tight explicit `max_tokens`") are caused by the caller's explicit cap, and Paladin's DeepSeek and compat presets send no cap by default. **The one Paladin default that is a real trap is the OpenAI adapter's compiled 4096.**
- **Frameworks' answers:**
  - OpenRouter: ties effort to a **share of `max_tokens`** (about 10% minimal, 20% low, 50% medium, 80% high, 95% xhigh/max) and rejects requests that set both effort and an explicit reasoning cap. [M for the percentages; a 1024 to 128000 clamp is quoted by a secondary source only, [L]]
  - Anthropic: `budget_tokens` must be strictly below `max_tokens`. [M, via secondary sources]. Paladin already enforces this class of rule: a `Budget` at or above the request's `max_tokens` is refused.
  - LiteLLM: standardises `reasoning_content` so callers can detect "thinking ate the budget"; it does not raise caps. [M]
  - None of the frameworks surveyed silently raises an explicit caller cap. [M, absence of evidence in search results, treat as likely rather than certain]
- **The todo's open design question** ("may the adapter warn, refuse or raise an explicit `max_tokens`?") has a Paladin-consistent answer: the codebase's whole reasoning stack is "refuse or record, never silently change" (nothing clamped, substitutions only on opt-in and always logged and recorded in metadata).

### Table Stakes

| Feature | Why Expected | Complexity | Notes / dependencies |
|---|---|---|---|
| Explicit policy for an explicit `max_tokens` on a reasoning model, default **no behaviour change** | The todo's entry condition; an unset policy must leave requests byte-for-byte as today | LOW | A three-valued setting mirroring `reasoning_fallback` (`ignore`/`warn` default, `refuse`, opt-in `raise`), settable on request, agent and provider with the same precedence. |
| Diagnostic enrichment of `EmptyCompletion` (finish `length`) | The error should say *why*: effort in force, `reasoning_tokens` consumed versus the cap, and what to do (larger cap or lower effort). Today it only says "reasoning likely consumed the budget" | LOW | `response_guards::empty_payload` plus the usage the adapter already attaches (`billed_usage`). Uses `reasoning_tokens` where the vendor reports them; for z.ai (no reasoning count documented) say "not reported" rather than guess. |
| Pre-flight warning when a seeded reasoning model gets a cap below a floor | The earliest, cheapest signal; avoids paying for a call that is likely to fail | MEDIUM | Needs a **measured** per-model floor or reserve in `ModelProfile` (ADR-0061 and CONTEXT D-00d: only from a captured `finish_reason=length` body with `reasoning_tokens`). Record `paladin.reasoning_budget_low` style metadata beside `paladin.params_omitted`. Without evidence ship the warning keyed on `ModelProfile.reasoning` plus effort, with no numeric floor claimed. |
| Docs: the OpenAI default-cap trap and the Responses-wire default | The existing page covers the concept but not the 4096 default that applies to reasoning OpenAI models | LOW | `docs/src/user-guides/reasoning-effort.md` "Effort, output budget and timeout". |

### Differentiators

| Feature | Value Proposition | Complexity | Notes |
|---|---|---|---|
| Effort-to-share advisory (`suggested_max_tokens(effort, answer_tokens)`) | Gives callers a number instead of prose; the OpenRouter precedent shows the idea works | LOW-MEDIUM | Pure function, advisory only. Shares must come from measured Paladin data, not OpenRouter's constants, to respect the evidence rule. |
| Opt-in "raise to floor" on an explicit cap, recorded in metadata (requested and effective, as `reasoning_fallback` does) | Removes the intermittent-empty failure for callers who prefer it | MEDIUM | Must stay inside any Treasurer admission figure that was derived from the original cap; recompute or refuse if it would exceed. Default off. |
| One bounded retry on `EmptyCompletion(length)` with a larger cap at the fallback-chain layer | Turns a 2-of-3 failure into success | MEDIUM-HIGH | A retry **spends money twice** under Treasurer governance; only as explicit opt-in with the second charge visible. Probably a later phase. |

### Anti-Features

| Feature | Why Requested | Why Problematic | Alternative |
|---|---|---|---|
| Silently raising a caller's explicit `max_tokens` | "Just make it work" | Changes cost and latency without telling anyone; breaks admission estimates; the exact thing Paladin refuses for effort | Warn by default; raise only on explicit opt-in, always recorded. |
| A compiled-in floor for every reasoning model | One setting, no probing | Wrong for models nobody measured; violates the evidence rule | Floor only on seeded rows with evidence. |
| Auto-converting effort levels to token budgets (or back) | Looks like a portable "budget" | Existing rule: nothing is converted between a level and a budget | Keep `Budget(n)` for wires that carry one. |
| Silent retry on empty length | Hides the failure | Double spend, retries masked in logs | Typed error, optional opt-in retry. |

---

## Category 4: Local offline embedding adapter (PR #68, `LocalEmbeddingAdapter`)

### What users expect of a local embedding adapter, against what the PR delivers

Read from `FETCH_HEAD:crates/paladin-llm/src/local/embedding.rs` and the PR's `memory-management.md` section ([H]).

| Expectation | What the PR does | Verdict |
|---|---|---|
| Reports its dimension | `dimension()` returns the pinned 384, checked on every output vector | Meets it. Requirements should add: Sanctum collections created at 1536 (OpenAI) must be refused or flagged, not silently mixed. The port-level `Invalid dimension` error exists; the doc example in main hard-codes 1536. |
| Batching | `embed_batch` sorts by length, sub-batches of 8, restores caller order; a single `Mutex` serialises inference on `spawn_blocking` | Meets it. Note: concurrent callers queue (one session). Fine for v0.12.0; document. fastembed's own default batch is 256 [M], the PR picks 8 deliberately. |
| Normalisation | CLS pooling, L2-normalised and re-checked per vector in f64; zero or non-finite vectors are an error | Meets it (bge-small-en-v1.5 is CLS plus L2, 384-dim [M]). Dot product equals cosine, which the port docs promise. |
| Model verification | Five pinned files plus the runtime library checked by size and sha256, the hashed bytes are the loaded bytes, symlinks refused, bounded read | Exceeds typical frameworks. |
| Offline guarantee | No downloader in the build (fastembed default features off), `hf-hub`/`ureq`/`reqwest` banned from the feature tree by a test, a 150 s network-logging test | Meets it, and is testable. |
| Identity | `local:BAAI/bge-small-en-v1.5@<40-hex revision>` as `model_name` | Good: a pin change is a new identity, so vectors are never mixed. Requirements should check Sanctum/Garrison actually **compare** `model_name` (the PR docs claim "a Sanctum snapshot built by one embedder is refused by another"; I found no such check in main's `sanctum_port.rs` or `paladin-memory`, so this is either PR-side code not seen here or an unbuilt claim: verify). |
| Clear error when the runtime library is missing | `LocalEmbeddingError::FileMissing` names the file and says "run the explicit local-embedder setup step (nothing is downloaded at run time)"; `ort::init_from(path)` is used so a bad library is a recoverable `Err`, not the panic that `ORT_DYLIB_PATH` lazy loading gives [M] | Meets it textually. Gap: every variant is flattened into `EmbeddingError::ProviderError(String)`, so a caller cannot tell "not set up" from "corrupted" from "inference failed" without matching on text, and a retry layer will treat a permanent setup error like a transient provider error. See requirements below. |
| Feature absent | Off by default, no new crates in a default build | A caller who forgot the feature gets a compile error (type missing), not a runtime error. Acceptable and conventional. |

### Table Stakes

| Feature | Why Expected | Complexity | Notes / dependencies |
|---|---|---|---|
| Adapter lands rebased on `main` (PR cut from `70657919`, v0.11.0) | It is the deliverable | MEDIUM | Re-run `make api-surface` (never run on the PR) and `make security` (new tree: `fastembed =7.1.0`, `ort =2.0.0-rc.13` load-dynamic, `sha2`; a `cargo-deny` pass for licences of the new tree and for the rc pin). `cargo-deny` and `cargo-audit` may flag the pre-release `ort`. |
| Typed setup-failure surface | A permanent "missing/corrupt/unsupported platform" must not be retried like a network blip, and an operator needs to branch on it | LOW-MEDIUM | Today only `ProviderError(String)`. Options: add an `EmbeddingError` variant (public-surface change, semver) or keep `LocalEmbeddingError` public and let `try_new` return it (the constructor is the only place setup errors occur; inference errors can stay `ProviderError`). The second option avoids touching the port. |
| Platform coverage stated honestly | The pinned spec names `libonnxruntime.so.1.31.0` and a Linux size/sha256: macOS, Windows and aarch64 operators cannot satisfy the pin | MEDIUM | Either document "Linux x86_64 only" loudly, or make `RuntimeLibrarySpec` selectable per target. Decide in requirements; do not discover it from a user report. |
| Setup step that produces the files | The adapter refuses to download; "an explicit setup step of your own" is the only guidance | MEDIUM | Without a documented, digest-verifying fetch script (outside the crate, e.g. `scripts/` or an `armory`-style command) the feature is hard to adopt. At minimum ship a doc recipe with the exact URLs/revision and `sha256sum -c` lines. |
| Documentation page for the feature (feature flag table, memory-management section) | The PR adds one; it must survive the rebase and the `#[ignore]`/doc inventories | LOW | `docs/src/user-guides/memory-management.md`, `crate-map.md`, feature-flags table. |
| Real-weights tests kept `#[ignore]` with a documented command and counted in the ignore inventory | CI cannot hold a 133 MB model; the todo set already includes the `#[ignore]` inventory | LOW | Three ignored tests in `local_embedding_real.rs`; add them to the inventory doc. |
| Coverage: the 82% workspace line floor | New 970-line module behind a feature | MEDIUM | CI must build the feature (`--features local-embeddings`) for the coverage job, or the file is unmeasured and the number is dishonest. Fake-backend tests (`EmbedBackend` seam) already cover most logic. |

### Differentiators

| Feature | Value Proposition | Complexity | Notes |
|---|---|---|---|
| Query/document asymmetry (`embed_query` with the bge instruction "Represent this sentence for searching relevant passages: ") | bge recommends the instruction on short retrieval queries and none on passages, though v1.5 loses only slightly without it [M]. PR sets `query_prefix: None` and never applies it | MEDIUM | The port has one `embed_text`, so this is a port change (new method with a default impl). Defer unless retrieval quality testing shows a gap; note it as known. |
| `token_count` populated | OpenAI's adapter fills it; the local one returns `None` | LOW | Tokeniser is already loaded; counting is cheap. Useful for Commissary window rationing. |
| Truncation signalling | Inputs longer than 512 tokens are silently truncated by the tokenizer; OpenAI errors beyond 8191. Silent truncation produces vectors for a prefix of the document | LOW-MEDIUM | Either return `InvalidInput` for over-long text (consistent with the port's "exceeds token limits" contract) or record `truncated` in metadata. Port docs say implementations "should support text chunking for inputs exceeding token limits". |
| Config-driven construction (`embedding:` block or `LocalEmbeddingConfig` from YAML) | Operators configure LLMs in YAML; embedders are built in code today (`OpenAIEmbeddingConfig`) | MEDIUM | No embedding config block exists for OpenAI either, so this is consistent to leave out of v0.12.0. |
| Warm-up and load-time reporting | Constructor reads and hashes about 133 MB plus the runtime on every `try_new` | LOW | Document the cost; reuse one adapter per process. |

### Anti-Features

| Feature | Why Requested | Why Problematic | Alternative |
|---|---|---|---|
| Downloading the model on first use (`hf-hub`) | "Just works" | Defeats the offline and supply-chain guarantee; test bans it | Explicit setup step with digest check. |
| Reading `ORT_DYLIB_PATH` | The usual `ort` load-dynamic idiom | Lets the environment redirect the loaded library past the sha256 check | Keep: verified path only, `init_from`. |
| Auto-selecting other models (any hub id) | Flexibility | Each needs pinned digests, dimension, pooling, prefix; "unmeasured" in Paladin terms | Ship one pinned spec; `LocalModelSpec` lets a later milestone add a second by evidence. |
| GPU execution providers | Speed | Larger attack surface, per-platform libraries, no verification story | CPU only. |
| Silent `ORT_DISABLE_TELEMETRY` handling | Convenience (set it for the user) | The crate forbids `unsafe` and env mutation is unsafe | Keep the refusal, but see the open question below. |

### Open question to resolve before this becomes a requirement ([L])

The adapter **refuses to construct unless `ORT_DISABLE_TELEMETRY=1`**, justified as "the official ONNX Runtime build carries a telemetry uploader that is on by default and only this environment variable stops it". I could not verify the variable. What I did find: the `ort` crate documents telemetry as on by default in **Microsoft-provided builds** (pyke's prebuilt binaries and source builds do not have it) and as implemented by the Windows ETW provider; ONNX Runtime's Privacy doc says telemetry is implemented for **Windows** builds only [M]. The pinned library here is a Linux `.so`. If that holds, the guard is protective on Windows and pure friction on the only platform the spec supports, and the "no outbound call in 150 s" test is the real evidence. Requirements should either (a) keep the guard with a cited source for the variable name, or (b) relax it on non-Windows targets and keep `with_telemetry(false)` plus the network test. This needs one read of ONNX Runtime's `Privacy.md`/`C_API.md`, which this session could not fetch.

---

## Feature Dependencies

```
LlmConfig.zai block
    |--requires--> semver-break hygiene (MIGRATION s12, allowlist, script) --blocks--> release as 0.12.0
    |--enables---> swap matrix + roundtrip + docs-table rows (ten providers)
    \--enables---> seeded rows --requires--> operator live probe (ZAI_API_KEY)
                                    \--enables--> effort profile (refused until seeded)

Responses wire (OpenAI)
    |--requires--> per-model wire flag in ModelProfile (public-surface change in paladin-ports)
    |--requires--> ReasoningWire variant (nested reasoning.effort)
    |--requires--> Responses SSE parser (named events, no [DONE], usage in response.completed)
    \--enables---> pro-tier rows --requires--> live_vendor_smoke --probe Responses support + OpenAI key
                                   \--enables--> pro price rows for Treasurer

Reasoning-budget policy
    |--enhances--> Responses wire (max_output_tokens default is the same hazard as OpenAI 4096)
    |--enhances--> z.ai seeding (z.ai reports no reasoning-token count)
    \--requires--> (for numeric floors) captured length-finish bodies per model

Local embeddings
    |--requires--> rebase on main + api-surface + security (cargo-deny on ort rc.13 tree)
    |--requires--> typed setup errors (port or constructor surface decision)
    \--enhances--> Sanctum/Garrison identity checks (model_name comparison; verify exists)

z.ai default-model refresh --conflicts--> copying the 2026-11-17 constants (glm-5.3 default)
Background mode / previous_response_id --conflicts--> Citadel/Garrison-owned state and Aegis fallback chains
```

### Dependency Notes

- **z.ai seeding and pro-tier seeding are both gated on operator keys.** Code, config, tests and docs can all land first; the seeded rows and effort profiles cannot. Plan the phases so the blocks and the wire merge unprofiled, and the seeding step is a small, separate, evidence-gated plan.
- **The z.ai block and the Responses wire both touch public surface** (`LlmConfig`, `ModelProfile`). Do them in one coordinated api-surface/CHANGELOG pass to avoid two breaks.
- **Reasoning-budget enrichment reuses the usage plumbing the Responses wire adds** (`reasoning_tokens` from `output_tokens_details`). Build the usage mapping first.
- **The embedding adapter is independent** of the three provider features and of the cleanup work except that the rebase must follow the security upgrades (the PR adds a large dependency tree and its `Cargo.lock` will conflict).

## MVP Definition

### Launch With (v0.12.0)

- [ ] Responses wire for `generate` and `generate_stream`, per-model wire flag, status/refusal/usage mapping, `store:false` default, effort on the nested key, vision/`response_format` mapped or explicitly refused, typed "use the Responses wire" error on chat 404 (Category 1 table stakes and the one cheap differentiator)
- [ ] `llm.zai` block, semver-break hygiene, swap matrix and docs rows, finish-reason and error mapping, default-model refresh (Category 2 table stakes)
- [ ] Reasoning-budget policy with default no-change, enriched `EmptyCompletion`, docs for the 4096 OpenAI default (Category 3 table stakes, without numeric floors)
- [ ] Local embedder rebased, api-surface and security clean, typed setup error, platform scope stated, setup recipe documented, coverage built with the feature (Category 4 table stakes)
- [ ] Operator-gated: live probes and seeded rows for pro tier and z.ai, if keys are available in the milestone window

### Add After Validation (v0.12.x)

- [ ] Reasoning summaries in `LlmResponse` (Responses wire), after the base wire is proven
- [ ] Numeric reasoning floors per model and the effort-to-share advisory, once captured length-finish bodies exist
- [ ] `token_count` and truncation signalling on the local embedder
- [ ] Coding Plan endpoint recipe and swap-matrix case for z.ai

### Future Consideration (v0.13+)

- [ ] Background mode for pro calls (fits the durable runtime better than the port)
- [ ] Wire tool calling across providers, then Responses tool items and reasoning replay
- [ ] Query/document asymmetry on `EmbeddingPort`, second local model spec, per-platform runtime pins
- [ ] Opt-in retry-with-larger-budget at the Aegis layer, once Treasurer can show the second charge

## Feature Prioritization Matrix

| Feature | User Value | Implementation Cost | Priority |
|---|---|---|---|
| Responses wire (generate) + per-model flag | HIGH | MEDIUM | P1 |
| Responses streaming | HIGH | MEDIUM | P1 |
| Responses effort, usage, status/refusal mapping | HIGH | MEDIUM | P1 |
| `store:false` default, capability flags, vision/`response_format` decision | MEDIUM | LOW | P1 |
| Typed "Responses-only model" hint on chat 404 | MEDIUM | LOW | P1 |
| `llm.zai` block + semver hygiene + swap/docs rows | HIGH | MEDIUM | P1 |
| z.ai finish-reason/error mapping, default-model refresh | MEDIUM | LOW | P1 |
| Live probes and seeded rows (pro tier, z.ai) | HIGH | MEDIUM (blocked on keys) | P1 |
| Reasoning-budget policy + enriched `EmptyCompletion` | MEDIUM | LOW | P1 |
| Local embedder rebase, api-surface, security | HIGH | MEDIUM | P1 |
| Typed local setup errors, platform scope, setup recipe | MEDIUM | LOW-MEDIUM | P1 |
| Reasoning summaries | MEDIUM | MEDIUM | P2 |
| Numeric reasoning floors / effort-share advisory | MEDIUM | MEDIUM | P2 |
| Local `token_count`, truncation signalling | MEDIUM | LOW | P2 |
| Opt-in raise-to-floor | LOW | MEDIUM | P3 |
| Background mode, tool calling on new wire, query asymmetry | MEDIUM | HIGH | P3 |

## Competitor Feature Analysis

| Feature | Vercel AI SDK / LiteLLM | rust-genai | Paladin approach |
|---|---|---|---|
| Responses routing | SDK default Responses with `.chat()` opt-out; LiteLLM separate entry point plus bridge | Name-based (`pro`, `codex`, `gpt-5*`) | Registry flag plus operator override; chat stays default; unknown is chat; typed hint on 404 |
| `store` / state | `store` default true, `previousResponseId` exposed | n/a | `store:false` default, no chaining (state is Garrison/Citadel's) |
| Reasoning visibility | `reasoningSummary` option | n/a | Opt-in summary, P2 |
| Budget vs cap | OpenRouter effort-as-share, Anthropic `budget_tokens < max_tokens`, LiteLLM exposes `reasoning_content` | n/a | Warn-by-default policy, enriched error, never silent raise |
| Provider config parity | per-provider options bags | per-adapter env | One `LlmProviderConfig` shape, drift-tested tables, evidence-seeded profiles |
| Local embeddings | fastembed-rs / ONNX typical: auto-download, mean pooling configurable | n/a | Verified-bytes, no download, pinned spec, refuse-on-mismatch |

## Cleanup Items That Change User-Visible Behaviour (note only)

- **`LlmConfig` gains `zai`:** source-breaking for anyone constructing the struct literally. This is the reason for 0.12.0.
- **`gpt-4` model-id sweep and registry-membership check:** may turn a previously accepted model id into a load-time refusal; flag in MIGRATION and CHANGELOG.
- **Treasurer webhook-secret placeholder refusal and empty-env wipe fix, News API key out of URLs/errors, worker pods no longer mounting admin keys:** each changes what a deployment must configure or what its logs contain.
- **`RunStatusValue::Cancelled` (FIXES-04):** a new enum value is visible to API consumers and `#[non_exhaustive]` handling.
- **Security upgrades (`rmcp` 3.x, `sqlx` 0.9, `utoipa` 6):** `rmcp` and `utoipa` are public-surface-adjacent; run `make api-surface` after each.

## Source Reachability and Verification Notes

- **Reached and read ([H]):** the three todo files, `PROJECT.md` current milestone, the repo adapters/registry/guards/docs, PR #68 source and docs (`git fetch origin feature/local-embeddings`), `docs.z.ai` chat-completion reference, thinking-mode guide, models overview and error-code page, `raw.githubusercontent.com` (the `ort` crate's `environment.rs`).
- **Not reachable from this session:** `platform.openai.com`, `developers.openai.com`, `openrouter.ai`, `docs.anthropic.com` (DNS failure or proxy 403: these hosts need adding to the session's network settings). OpenAI and OpenRouter facts above therefore come from web-search digests of those official pages ([M]) and from API knowledge ([L]); the specific items to re-verify against the live OpenAI reference before they become requirement text are: the exact Responses streaming event list (especially `response.incomplete`/`response.failed` payloads), `incomplete_details.reason` values, `reasoning.summary` availability and org-verification requirement, the `usage` field names, whether `background:true` requires `store:true`, and the full list of Responses-only model ids.
- **Not verified at all:** the ONNX Runtime `ORT_DISABLE_TELEMETRY` variable name (see the open question in Category 4).

## Sources

- Repo (read): `.planning/todos/pending/2026-10-20-openai-responses-api-for-pro-tier.md`, `2026-11-18-zai-llm-config-block-full-integration.md`, `2026-11-04-reasoning-budget-hint-for-deepseek-empty-completion.md`; `.planning/PROJECT.md` (Current Milestone); `crates/paladin-llm/src/{openai/adapter.rs,zai/adapter.rs,compat/engine.rs,registry/seeded.rs,response_guards.rs,config/llm.rs,provider_factory.rs}`; `crates/paladin-ports/src/output/{embedding_port.rs,sanctum_port.rs}`; `docs/src/user-guides/reasoning-effort.md`; PR #68 `crates/paladin-llm/src/local/embedding.rs`, `tests/local_embedding_real.rs`, `docs/src/user-guides/memory-management.md`, CHANGELOG entries.
- z.ai (official, read 2026-12-02): https://docs.z.ai/api-reference/llm/chat-completion, https://docs.z.ai/guides/capabilities/thinking-mode, https://docs.z.ai/guides/overview/overview, https://docs.z.ai/api-reference/api-code
- OpenAI (via search digests of the official pages, host unreachable): https://developers.openai.com/api/docs/models/gpt-5-pro, https://developers.openai.com/api/docs/models/gpt-5.5-pro, https://developers.openai.com/api/docs/guides/reasoning, https://developers.openai.com/api/reference/resources/responses/streaming-events, https://developers.openai.com/api/docs/guides/migrate-to-responses; community thread on empty `output_text` under `max_output_tokens`: https://community.openai.com/t/responses-api-empty-output-text-no-message-item-when-status-incomplete-due-to-max-output-tokens-reasoning-only-output/1373609
- Framework behaviour: Vercel AI SDK https://ai-sdk.dev/providers/ai-sdk-providers/openai ; LiteLLM https://docs.litellm.ai/docs/response_api and https://docs.litellm.ai/docs/reasoning_content ; rust-genai https://docs.rs/crate/genai/0.7.1 ; OpenRouter https://openrouter.ai/docs/use-cases/reasoning-tokens (search digest only)
- DeepSeek: https://api-docs.deepseek.com/guides/thinking_mode and https://api-docs.deepseek.com/api/create-chat-completion (search digest; two pages disagree on default caps)
- Embeddings: https://huggingface.co/BAAI/bge-small-en (instruction guidance, via search digest); fastembed source on docs.rs (default batch 256, `UserDefinedEmbeddingModel`); `ort` crate `environment.rs` (telemetry doc) https://raw.githubusercontent.com/pykeio/ort/main/src/environment.rs ; ONNX Runtime Privacy doc (search digest only)

---
*Feature research for: Paladin v0.12.0 provider completion, reasoning budgets and local embeddings*
*Researched: 2026-12-02*
