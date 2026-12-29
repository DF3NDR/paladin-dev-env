# Reasoning Effort

This page explains how to tell a model how hard to think, what Paladin does when the model cannot
do what you asked, and exactly what each provider and model was measured to accept. Every
behaviour stated below is backed by the model registry (`crates/paladin-llm/src/registry/seeded.rs`),
by a test, or by the operator's live effort probe (`51-EFFORT-PROBE.md`, run on 2026-10-22 against
seven of the nine providers). Where nothing was measured, the page says so instead of presenting a
guess as fact. The [mapping table](#mapping-table) is checked against the built adapters by a test
(`registry::reasoning_page_tests`), so a row cannot say a model accepts an effort that its adapter
refuses.

The short version:

- One setting, `ReasoningEffort`, means the same thing on every provider: `low` is `low`, never
  "whatever the vendor calls its second step".
- It is set per request, per agent or per provider. Left unset at every level, **nothing is sent
  and every request is byte-for-byte what it was before this setting existed**. There is no
  compiled-in effort for any provider.
- A model that cannot honour the effort **refuses the request before any HTTP call** with
  `LlmError::UnsupportedParameter`. Nothing is clamped, rounded or converted between a level and a
  token budget unless you opt in to the nearest-level fallback, and even then only a level is ever
  swapped for a level.
- Reasoning tokens count against the output budget, and a reasoning model is slow. Effort, output
  budget and timeout belong in the same configuration block; see
  [Effort, output budget and timeout](#effort-output-budget-and-timeout).

## Values and spellings

`ReasoningEffort` has nine values. In YAML and JSON they are spelled:

| Value | Spelling | Meaning |
|-------|----------|---------|
| `Off` | `off` | Reasoning switched off, where the model allows it. |
| `Auto` | `auto` | Reasoning on, at the vendor's own default depth. Distinct from leaving the setting unset, which sends nothing at all. |
| `Minimal` | `minimal` | Level 0 of the six ranked levels. |
| `Low` | `low` | Level 1. |
| `Medium` | `medium` | Level 2. |
| `High` | `high` | Level 3. |
| `XHigh` | `xhigh` | Level 4 (not `x_high`). |
| `Max` | `max` | Level 5. |
| `Budget(n)` | `{budget: 2048}` | A reasoning-token budget. Only some wires carry one. |

The six levels run `minimal < low < medium < high < xhigh < max`. `Off`, `Auto` and `Budget` are not
levels: they are never ranked and never substituted for one another or for a level. In metadata and
log text the values print the same way (`xhigh`, `budget:2048`).

## Where to set it

Precedence, most specific first: the **request**, then the **agent**, then the **provider**, then
the vendor's own default (nothing sent). Each level is resolved field by field, so a request can
set only the effort and inherit the agent's fallback.

**1. On a request.** `LlmRequest::with_reasoning` (and `with_reasoning_fallback`). Note the name:
`LlmResponse::with_reasoning` records the reasoning *text* a vendor returned and
`TokenUsage::with_reasoning` records a reasoning-token *count*; only `LlmRequest::with_reasoning`
asks for an effort.

```rust,ignore
use paladin_ports::output::llm_port::{LlmRequest, ReasoningEffort};

let request = LlmRequest::new("deepseek-v4-pro", prompt).with_reasoning(ReasoningEffort::High);
let response = llm.generate(request).await?;
```

**2. On an agent.** `PaladinBuilder::reasoning_effort` (and `reasoning_fallback`) in code, or
`agents[].reasoning_effort` (and `agents[].reasoning_fallback`) in YAML. The agent's value rides on
every request the agent's execution makes, unless that request sets its own.

```rust,ignore
use paladin::application::services::paladin::paladin_builder::PaladinBuilder;
use paladin::core::platform::container::reasoning::ReasoningEffort;

let paladin = PaladinBuilder::new(llm_port)
    .system_prompt("You are a careful reviewer")
    .model("deepseek-v4-pro")
    .reasoning_effort(ReasoningEffort::High)
    .build()
    .await?;
```

```yaml
agents:
  - id: "reviewer"
    provider: "deepseek"
    model: "deepseek-v4-pro"
    system_prompt: "You are a careful reviewer."
    reasoning_effort: high
```

**3. On a provider.** `llm.<provider>.reasoning_effort` (and `llm.<provider>.reasoning_fallback`) in
YAML, or `with_reasoning_effort` / `with_reasoning_fallback` on any of the nine `*Config` types
(`DeepSeekConfig::with_reasoning_effort(ReasoningEffort::High)`). It applies to every request of
that provider that sets no effort of its own, and it is judged against **the request's own model**
each time (see [A provider-wide default](#a-provider-wide-default)).

```yaml
llm:
  deepseek:
    api_key: "${DEEPSEEK_API_KEY}"
    default_model: "deepseek-v4-pro"
    reasoning_effort: high
```

**4. The vendor's default.** With all three unset, nothing is sent. The vendor's own default
applies: for example, Kimi's `kimi-k3` defaults to `max`, which is why it is the model that most
needs this setting (see [the Kimi example](#a-working-kimi-configuration)).

The reasoning keys are block-only: there is no environment variable for them and no per-model
default. Only a provider-wide default exists.

## When the model cannot honour it

Every adapter asks one rule, `EffortSupport::resolve`, before it builds a request: does this
model, on this wire, take exactly this effort? If it does, the effort is sent as the vendor
spells it. If it does not, the call fails **before HTTP** with `LlmError::UnsupportedParameter`,
classified `Permanent` (so it is never retried and never fails over to a chain's next hop), with a
reason that says how to fix it:

```text
Unsupported parameter 'reasoning_effort' = 'medium' for provider 'deepseek' (model
'deepseek-v4-pro'): the vendor accepts that effort level but silently runs it as another; this
model accepts: ...
```

The cases that refuse, whatever the fallback:

- a level the model does not list, or one the vendor **silently coerces** (a request for `medium`
  that quietly ran `high` would change cost and latency without telling anyone);
- `Off` on a model that cannot run with reasoning off, `Auto` on a model with no vendor default
  depth to request;
- any `Budget` on a wire that carries no budget, or outside the span the model accepts, or at or
  above the request's `max_tokens` (the budget is part of the output cap and must leave room to
  answer);
- any explicit effort on a model nobody measured (see
  [Unmeasured models and the override](#unmeasured-models-and-the-override));
- any explicit effort on a provider whose wire is unverified (the mapping table says
  `unverified:` with the reason).

Nothing is converted between a level and a budget, in either direction.

## `reasoning_fallback`: the opt-in nearest level

`reasoning_fallback` is a second setting beside the effort, with the same three places (request,
agent, provider) and the same precedence. It has three values and defaults to `refuse`:

| Value | YAML | Behaviour |
|-------|------|-----------|
| `Refuse` | `refuse` | The default. A level the model lacks is refused. |
| `NearestLower` | `nearest_lower` | Cost- and latency-safe: use the nearest **lower** level the model lists. |
| `NearestHigher` | `nearest_higher` | Quality-safe: use the nearest **higher** level the model lists. |

"Nearest" is measured along `minimal < low < medium < high < xhigh < max` against the model's
measured levels. If no level exists in the chosen direction the request is still refused; the
direction is never flipped. A substitution logs a `warn!` and records both the requested and the
effective effort in the response metadata (see [Observability](#observability)).

```yaml
agents:
  - id: "summariser"
    provider: "gemini"
    model: "gemini-3.5-flash"
    system_prompt: "You summarise."
    reasoning_effort: xhigh
    reasoning_fallback: nearest_lower   # gemini-3.5-flash lists minimal..high, so xhigh runs as high
```

What the fallback **never** substitutes, with the opt-in set: `Off`, `Auto`, any `Budget`, a level the
vendor is known to coerce silently, and any model with no measured levels. Those still refuse.

A provider-level `llm.<provider>.reasoning_fallback` is honoured wherever the effort is judged: by
`PaladinBuilder::build`, by the agent host when it loads the configuration, by a fallback chain's
pre-flight and at send time. It always sits beneath an agent's or a request's own
`reasoning_fallback`, field by field: a block that says `nearest_lower` lets an agent's own
`medium` step down at build, and an agent that says `refuse` still wins over it.

## Unmeasured models and the override

Paladin writes an effort fact for a model only where a dated live probe measured it. A model with
no measured effort data (`unmeasured` in the table, or any model id the registry has never seen)
refuses every explicit effort rather than receive one by guess. The error names the key that
unlocks it:

```text
Unsupported parameter 'reasoning_effort' = 'high' for provider 'openai' (model 'gpt-4o-mini'):
no measured reasoning-effort data for this model; declare the model's efforts with the
`llm.openai.models.gpt-4o-mini.effort` override (see the Reasoning effort guide)
```

Declare what you know about the model in the `llm.<provider>.models.<model-id>.effort` override:

```yaml
llm:
  openai:
    models:
      my-new-model:            # a model id Paladin has not measured
        effort:
          supported:
            levels: [low, medium, high]    # strictly ascending, levels only
            off: false
            auto: true
            budget: {min: 1024, max: 32000}   # only where the wire carries a budget
```

`effort` also accepts the single words `unmeasured`, `wire_unsupported` and `no_reasoning` (a model
that does not reason: `off` becomes an exact no-op that sends nothing and every other effort is
refused). A malformed override (levels out of order, a coerced level that is also listed, a budget
with `min` above `max`, an unknown key) is a load error naming the field. An override states a
fact about the *model*; it cannot unlock what the adapter's *wire* cannot carry, so a `budget` on
a wire with no budget field stays refused.

The override replaces the seeded effort data for that model only; the probe date in the table is
the seed's own.

## Fallback chains

A `FallbackLlmAdapter` (the Aegis model fallback) judges the request against **every hop** before
the first HTTP call. Each hop is judged by its own `LlmPort::check_reasoning`, that is, its step
model plus its adapter's own `llm.<provider>.reasoning_effort` and `reasoning_fallback` beneath the
request's values. If any hop can neither honour the effort nor substitute under the fallback in
force, the whole request refuses, and the reason reads `fallback hop <index>: <reason>` with a
zero-based index naming that hop's provider and model. A misconfigured chain therefore fails on its
first call, not during an outage of hop 1. Each hop that is actually reached sends its own resolved
effort (a substitution may differ per hop), and the response metadata records the effort of the hop
that served.

A hop whose provider-level default its model cannot honour refuses the chain before the first call
even when the request sets no effort; the reason reads `fallback hop <index>: ...` and ends with
``(set by `llm.<provider>.reasoning_effort`)``. A request with no effort over hops that set no
default is never refused. A hop that reports no model profile refuses an explicit effort, and the
chain's own `model_profile` reports its effort as unmeasured whenever any hop has no profile.

## Build-time checks

`PaladinBuilder::build` asks the port's `LlmPort::check_reasoning` with the agent's effort and
fallback. The port's own provider-level defaults (`llm.<provider>.reasoning_effort` and
`reasoning_fallback`) therefore sit beneath the agent's values with the same precedence and the same
admission rule as every call, and a refusal is a `ConfigurationError` naming the provider, the
model, `reasoning_effort`, the value and the reason.

- An agent that sets no effort is still judged when the port has a provider-level default: a
  default its model cannot honour is refused at build, not on every call.
- A port that reports no model profile refuses an explicit effort, because nothing was measured.
- A fallback chain is judged hop by hop against each hop's own model and each hop's own defaults,
  not against a chain-wide profile; one hop that cannot serve the effort refuses the build, and the
  error names that hop.
- The agent host's load check takes the agent's own fallback before the block's, the order
  `paladin_llm::reasoning::in_force` applies on each call.
- Only the `Budget`-versus-`max_tokens` rule waits for the request, because the request's own cap
  is not known at build.

With `nearest_lower` or `nearest_higher` the build succeeds and the substitution happens per
request.

For callers who build adapters directly, `check_reasoning(model, effort, fallback)` pre-judges a
request without sending it: it returns `Ok(())` exactly when the adapter would admit that effort at
send time, and otherwise the same `UnsupportedParameter` error `generate` would return, with no
network call.

When an agent is built from YAML, the host names the line to change: an agent-level refusal ends with
``(set by `agents[<id>].reasoning_effort`)``, and a provider default the agent's model cannot honour
ends with ``(set by `llm.<provider>.reasoning_effort`)``. The adapter's own pre-HTTP check stays the
authority for per-request values.

## Self-hosted endpoints

Ollama and the generic OpenAI-compatible adapter talk to an endpoint only you can describe, so
neither ships a wire form: both declare `unverified` and refuse every explicit effort until you
supply two facts.

1. **The wire.** Where the endpoint parses a reasoning effort, with `llm.<provider>.reasoning_wire`
   (or `with_reasoning_wire` on `OllamaConfig` / `OpenAiCompatibleConfig`):

   | `reasoning_wire` | Field sent |
   |------------------|------------|
   | `top_level_effort` | top-level `reasoning_effort` (and `"none"` for `off`) |
   | `thinking_object` | `thinking: {type, effort}` |
   | `enable_thinking` | `enable_thinking` plus `thinking_budget` (no named levels) |
   | `unsupported` | the default: every explicit effort refuses |

2. **The levels.** Per model, with the `llm.<provider>.models.<model-id>.effort` override above.

Both are required before any effort is sent. The named vendors (OpenAI, Anthropic, DeepSeek,
Gemini, Kimi, Qwen, Grok) take **no** wire override: a `reasoning_wire` on one of those blocks is a
configuration error, because their wire changes only through a Paladin release after a dated
probe, so the table below stays the truth for them.

```yaml
llm:
  ollama:
    base_url: "http://localhost:11434"
    reasoning_wire: top_level_effort      # what you proved below, not a guess
    models:
      my-local-model:
        effort:
          supported:
            levels: [low, medium, high]
```

**Prove the field before you declare it.** The effort probe in the live smoke harness accepts an
`ollama` or `openai-compatible` target. It sends every candidate wire form with a deliberately
invalid value (`bogus-effort-51`) and with real levels, and prints numbers and verdicts only
(never response content):

```text
OLLAMA_BASE_URL=http://localhost:11434 \
cargo run -p paladin-llm --example live_vendor_smoke \
  --features openai,anthropic,deepseek,kimi,qwen,grok,ollama,gemini,zai,openai-compatible \
  -- --effort --models ollama=my-local-model
```

(`--models openai-compatible=<id>` with `OPENAI_COMPATIBLE_API_KEY` and
`OPENAI_COMPATIBLE_BASE_URL` set does the same for a gateway; `--effort --dry-run` prints the plan
with no network access and no credential read.) Two rows are your evidence:

- **The invalid-value row.** If a form's invalid value is **rejected** (HTTP 400 or 422), the
  endpoint parses that field. If it is **accepted** (2xx), the endpoint silently ignores the field:
  do not declare that wire. This is the Kimi lesson: Kimi answered 200 to an invalid top-level
  `reasoning_effort` because it ignores that field.
- **The low-versus-high effect row.** A real `high` should report more reasoning tokens than `low`.
  A field that parses but changes nothing is not worth declaring.

Paladin makes no network call when it builds an adapter, so declaring a wire verifies nothing: the
operator owns the verification, as with the capabilities preset the generic adapter already requires.

## Observability

When an effort is in force, the response records what was asked and what ran:

- `LlmResponse.metadata` carries `paladin.reasoning_requested` and `paladin.reasoning_effective`
  beside `paladin.served_by` and `paladin.served_model` (the constants are
  `REASONING_REQUESTED_METADATA_KEY` and `REASONING_EFFECTIVE_METADATA_KEY`). The values are the
  spellings above (`xhigh`, `budget:2048`). They differ only when you chose a substituting fallback.
  On a stream they ride on the terminal chunk. With no effort set, neither key is present.
- An agent run keeps the latest call's two keys in `PaladinResult.run_metadata`.
- The trace stream's `TraceEvent::NodeFinished` carries `reasoning_requested` and
  `reasoning_effective` (both absent when no effort was in force, so existing consumers see no
  change).
- `TokenUsage.reasoning_tokens` is filled whenever the vendor reports a count, and
  `LlmResponse.reasoning` holds the reasoning **text** where the vendor returns it.

## Mapping table

The cells below are read from the adapters, not typed by hand. `exact` means the effort reaches the
vendor as asked. `refused` means the request fails before any HTTP call with
`LlmError::UnsupportedParameter`. `refused (coerced)` means the vendor accepts the value but
silently runs it as another, so Paladin refuses it under every fallback. `no-op` would mean an
accepted effort that sends nothing; no seeded model uses it. `budget <min>-<max>` is the span of
reasoning-token budgets the model accepts. `Verified on` is the date of the live probe the row comes
from; `unmeasured` means the model was never probed, so every explicit effort on it is refused until
an operator declares what it takes (D-02), and `unverified` means the provider ships no wire form.

### Declared wire per provider

| Provider | Model | Wire field | Verified on |
|----------|-------|------------|-------------|
| openai | (declared wire) | `reasoning_effort` | 2026-12-10 |
| anthropic | (declared wire) | `output_config.effort` | 2026-10-22 |
| deepseek | (declared wire) | `reasoning_effort` | 2026-10-22 |
| kimi | (declared wire) | `thinking.effort` | 2026-10-22 |
| qwen | (declared wire) | `enable_thinking` + `thinking_budget` | 2026-10-22 |
| grok | (declared wire) | `reasoning_effort` | 2026-10-22 |
| gemini | (declared wire) | `thinkingLevel` | 2026-10-22 |
| ollama | (declared wire) | unverified: no default wire; the 2026-10-22 probe skipped it (no daemon configured) and only the operator knows the field the endpoint parses, so declare it with `llm.ollama.reasoning_wire` | unverified |
| openai-compatible | (declared wire) | unverified: no default wire; the 2026-10-22 probe skipped it (no endpoint configured) and only the operator knows the field the endpoint parses, so declare it with `llm.openai-compatible.reasoning_wire` | unverified |
| zai | (declared wire) | `reasoning_effort` | 2026-12-09 |

The OpenAI row's date is the latest effort probe of any seeded OpenAI row: the three pro-tier rows
(2026-12-10, measured over the Responses wire, where the field is `reasoning.effort`). The Chat
Completions rows, which carry `reasoning_effort`, were measured on 2026-10-22.

### Effort per model

| Provider | Model | Off | Auto | Minimal | Low | Medium | High | XHigh | Max | Budget | Verified on |
|----------|-------|-----|------|---------|-----|--------|------|-------|-----|--------|-------------|
| openai | `chat-latest` | refused | refused | refused | refused | refused | refused | refused | refused | refused | unmeasured |
| openai | `gpt-4o-mini` | refused | refused | refused | refused | refused | refused | refused | refused | refused | unmeasured |
| openai | `gpt-5` | refused | exact | exact | exact | exact | exact | refused | refused | refused | 2026-10-22 |
| openai | `gpt-5-mini` | refused | refused | exact | exact | exact | exact | refused | refused | refused | 2026-10-22 |
| openai | `gpt-5-nano` | refused | exact | exact | exact | exact | exact | refused | refused | refused | 2026-10-22 |
| openai | `gpt-5.1` | exact | refused | refused | exact | exact | exact | refused | refused | refused | 2026-10-22 |
| openai | `gpt-5.2` | exact | refused | refused | exact | exact | exact | exact | refused | refused | 2026-10-22 |
| openai | `gpt-5.2-pro` | refused | exact | refused | refused | exact | exact | exact | refused | refused | 2026-12-10 |
| openai | `gpt-5.4` | exact | refused | refused | exact | exact | exact | exact | refused | refused | 2026-10-22 |
| openai | `gpt-5.4-mini` | exact | refused | refused | exact | exact | exact | exact | refused | refused | 2026-10-22 |
| openai | `gpt-5.4-nano` | exact | refused | refused | exact | exact | exact | exact | refused | refused | 2026-10-22 |
| openai | `gpt-5.4-pro` | refused | exact | refused | refused | exact | exact | exact | refused | refused | 2026-12-10 |
| openai | `gpt-5.5` | exact | exact | refused | exact | exact | exact | exact | refused | refused | 2026-10-22 |
| openai | `gpt-5.5-pro` | refused | exact | refused | refused | exact | exact | exact | refused | refused | 2026-12-10 |
| openai | `gpt-5.6-luna` | exact | exact | refused | exact | exact | exact | exact | refused | refused | 2026-10-22 |
| openai | `gpt-5.6-sol` | exact | refused | refused | exact | exact | exact | exact | refused | refused | 2026-10-22 |
| openai | `gpt-5.6-terra` | exact | exact | refused | exact | exact | exact | exact | refused | refused | 2026-10-22 |
| openai | `gpt-6-astra` | refused | exact | refused | exact | exact | exact | exact | refused | refused | 2026-10-22 |
| openai | `gpt-6-luna` | exact | exact | refused | exact | exact | exact | exact | refused | refused | 2026-10-22 |
| openai | `gpt-6-sol` | exact | exact | refused | exact | exact | exact | exact | refused | refused | 2026-10-22 |
| openai | `gpt-6.1-sol` | refused | exact | refused | exact | exact | exact | exact | refused | refused | 2026-10-22 |
| openai | `o3` | refused | refused | refused | exact | exact | exact | exact | refused | refused | 2026-10-22 |
| anthropic | `claude-fable-5` | refused | exact | refused | exact | exact | exact | exact | exact | refused | 2026-10-22 |
| anthropic | `claude-fable-5-1` | refused | exact | refused | exact | exact | exact | exact | exact | refused | 2026-10-22 |
| anthropic | `claude-haiku-5-5` | exact | exact | refused | exact | exact | exact | exact | exact | refused | 2026-10-22 |
| anthropic | `claude-opus-4-6` | exact | exact | refused | exact | exact | exact | refused | exact | refused | 2026-10-22 |
| anthropic | `claude-opus-4-7` | exact | refused | refused | exact | exact | exact | exact | exact | refused | 2026-10-22 |
| anthropic | `claude-opus-4-8` | exact | refused | refused | exact | exact | exact | exact | exact | refused | 2026-10-22 |
| anthropic | `claude-opus-5` | exact | exact | refused | exact | exact | exact | exact | exact | refused | 2026-10-22 |
| anthropic | `claude-opus-5-5` | refused | exact | refused | exact | exact | exact | exact | exact | refused | 2026-10-22 |
| anthropic | `claude-sonnet-4-6` | exact | exact | refused | exact | exact | exact | refused | exact | refused | 2026-10-22 |
| anthropic | `claude-sonnet-5` | exact | refused | refused | exact | exact | exact | exact | exact | refused | 2026-10-22 |
| anthropic | `claude-sonnet-5-5` | refused | refused | refused | exact | exact | exact | exact | exact | refused | 2026-10-22 |
| deepseek | `deepseek-flash` | exact | exact | refused (coerced) | exact | refused (coerced) | exact | refused (coerced) | exact | refused | 2026-10-22 |
| deepseek | `deepseek-v4-pro` | exact | exact | refused (coerced) | exact | refused (coerced) | exact | refused (coerced) | exact | refused | 2026-10-22 |
| kimi | `kimi-k2.6` | exact | exact | refused | exact | refused | exact | refused | exact | refused | 2026-10-22 |
| kimi | `kimi-k3` | exact | exact | refused | exact | refused | exact | refused | exact | refused | 2026-10-22 |
| qwen | `qwen-flash` | exact | exact | refused | refused | refused | refused | refused | refused | budget 1-32768 | 2026-10-22 |
| qwen | `qwen-max` | exact | refused | refused | refused | refused | refused | refused | refused | refused | 2026-10-22 |
| qwen | `qwen-plus` | exact | exact | refused | refused | refused | refused | refused | refused | budget 1-32768 | 2026-10-22 |
| qwen | `qwen-plus-latest` | exact | refused | refused | refused | refused | refused | refused | refused | refused | 2026-10-22 |
| qwen | `qwen3.5-flash` | exact | exact | refused | refused | refused | refused | refused | refused | budget 1-32768 | 2026-10-22 |
| qwen | `qwen3.5-plus` | exact | exact | refused | refused | refused | refused | refused | refused | budget 1-32768 | 2026-10-22 |
| qwen | `qwen3.6-flash` | exact | exact | refused | refused | refused | refused | refused | refused | budget 1-32768 | 2026-10-22 |
| qwen | `qwen3.6-plus` | exact | exact | refused | refused | refused | refused | refused | refused | budget 1-32768 | 2026-10-22 |
| qwen | `qwen3.7-flash` | exact | exact | refused | refused | refused | refused | refused | refused | budget 1-32768 | 2026-10-22 |
| qwen | `qwen3.7-max` | exact | exact | refused | refused | refused | refused | refused | refused | budget 1-32768 | 2026-10-22 |
| qwen | `qwen3.7-plus` | exact | exact | refused | refused | refused | refused | refused | refused | budget 1-32768 | 2026-10-22 |
| qwen | `qwen3.8-flash` | exact | exact | refused | refused | refused | refused | refused | refused | budget 1-32768 | 2026-10-22 |
| qwen | `qwen3.8-max` | exact | exact | refused | refused | refused | refused | refused | refused | budget 1-32768 | 2026-10-22 |
| grok | `grok-4.20-non-reasoning` | refused | refused | refused | refused | refused | refused | refused | refused | refused | unmeasured |
| grok | `grok-4.20-reasoning` | refused | exact | refused | refused | refused | refused | refused | refused | refused | 2026-10-22 |
| grok | `grok-4.3` | refused | exact | exact | exact | exact | exact | exact | refused | refused | 2026-10-22 |
| grok | `grok-4.5` | refused | exact | exact | exact | exact | exact | refused (coerced) | refused | refused | 2026-10-22 |
| grok | `grok-4.6` | refused | exact | exact | exact | exact | exact | exact | refused | refused | 2026-10-22 |
| grok | `grok-4.7` | refused | exact | exact | exact | exact | exact | exact | refused | refused | 2026-10-22 |
| gemini | `gemini-3-flash-preview` | exact | exact | exact | exact | exact | exact | refused | refused | refused | 2026-10-22 |
| gemini | `gemini-3.1-flash-lite` | exact | refused | exact | exact | exact | exact | refused | refused | refused | 2026-10-22 |
| gemini | `gemini-3.1-pro-preview` | refused | exact | refused | exact | exact | exact | refused | refused | refused | 2026-10-22 |
| gemini | `gemini-3.5-flash` | exact | exact | exact | exact | exact | exact | refused | refused | refused | 2026-10-22 |
| gemini | `gemini-3.5-flash-lite` | refused | refused | exact | exact | exact | exact | refused | refused | refused | 2026-10-22 |
| gemini | `gemini-3.6-flash` | exact | exact | exact | exact | exact | exact | refused | refused | refused | 2026-10-22 |
| gemini | `gemini-3.7-flash` | refused | exact | refused | exact | exact | exact | refused | refused | refused | 2026-10-22 |
| gemini | `gemini-3.8-flash` | refused | exact | refused | exact | exact | exact | refused | refused | refused | 2026-10-22 |
| gemini | `gemini-4-argon` | exact | exact | refused | exact | exact | exact | refused | refused | refused | 2026-10-22 |
| gemini | `gemini-flash-latest` | refused | exact | refused | exact | exact | exact | refused | refused | refused | 2026-10-22 |
| gemini | `gemini-flash-lite-latest` | refused | refused | exact | exact | exact | exact | refused | refused | refused | 2026-10-22 |
| gemini | `gemini-pro-latest` | refused | exact | refused | exact | exact | exact | refused | refused | refused | 2026-10-22 |
| zai | `glm-5` | refused | exact | exact | exact | exact | exact | exact | exact | refused | 2026-12-09 |
| zai | `glm-5.1` | refused | exact | exact | exact | exact | exact | exact | exact | refused | 2026-12-09 |
| zai | `glm-5.2` | refused | exact | exact | exact | exact | exact | exact | exact | refused | 2026-12-09 |
| zai | `glm-5.3` | refused | exact | refused | exact | refused | exact | refused | exact | refused | 2026-12-09 |
| zai | `glm-5.4` | refused | exact | refused | exact | refused | exact | refused | exact | refused | 2026-12-09 |

How to read the table, vendor by vendor:

- **OpenAI.** Levels go in the top-level `reasoning_effort`; `off` is the vendor's `"none"`, accepted only
  where the probe's `none` row was accepted; `auto` sends nothing (the vendor's default depth) and
  is listed only where the default call reported reasoning tokens. `gpt-5`, `gpt-5-mini` and
  `gpt-5-nano` take `minimal` but not `xhigh`; `gpt-5.1` takes `low` to `high`. `gpt-4o-mini` and
  `chat-latest` were never probed and refuse every explicit effort.
- **Anthropic.** Levels go in `output_config.effort`. On `claude-opus-4-8`, `claude-opus-4-7`,
  `claude-opus-4-6` and `claude-sonnet-4-6`, whose thinking is off by default and where the probe
  measured no thinking tokens from `output_config` alone, the adapter sends `thinking: {type:
  adaptive}` beside the level so the level has something to adjust. `off` is `thinking: disabled`
  and `auto` is `thinking: adaptive`; each is listed only where the probe accepted it (the always-on
  models answered 400 to `disabled`). The 4.6 models do not list `xhigh` (400). No native model
  accepts `Budget`: the vendor documents a 1,024 minimum and "less than `max_tokens`" but no fixed
  maximum, and Paladin seeds a bound only from a documented maximum. The legacy `budget_tokens`
  form is never sent to a model that rejects it.
- **DeepSeek.** Levels go in `reasoning_effort`; `off` is `thinking: disabled` and `auto` is
  `thinking: enabled`. DeepSeek documents that `minimal` runs as `low` and `medium` and `xhigh` as
  `high`, so those three are `refused (coerced)`.
- **Kimi.** Levels go in `thinking.effort` (`thinking: {type: enabled, effort}`); `off` is `thinking:
  {type: disabled}` and `auto` is `thinking: {type: enabled}`. The vendor rejected `minimal`,
  `medium` and `xhigh` (400), so they refuse. Kimi's top-level `reasoning_effort` is **never sent**:
  the probe sent it an invalid value and Kimi answered 200, so the field is silently ignored.
- **Qwen.** The wire is `enable_thinking` plus `thinking_budget`. There are **no named levels**:
  every level refuses on every Qwen model, whatever the fallback, and a level is never converted
  to a budget. `off`, `auto` and a budget span of 1 to 32,768 are listed per model; `qwen-max` and
  `qwen-plus-latest` take `off` only. The 32,768 ceiling is the lowest of the figures the vendor
  documents and its rejections name; a budget between that and the larger observed bounds refuses.
- **Grok.** Levels go in the top-level `reasoning_effort`. Grok models cannot turn reasoning off, so
  `off` refuses everywhere. xAI treats `xhigh` as `high` on `grok-4.5`, so it is `refused (coerced)`
  there; `grok-4.20-reasoning` rejected every level and takes `auto` only. `grok-4.20-non-reasoning`
  was never probed.
- **Gemini.** Levels go in `generationConfig.thinkingConfig.thinkingLevel`, spelled in lower case
  (`low`, not `LOW`; the probe accepted both). `off` is `thinkingBudget: 0` and `auto` sends
  nothing. `minimal` is listed per model (six of twelve probed models accepted it). No native `Budget`
  is seeded: the vendor documents no maximum for the models probed.
- **Z.ai.** Levels go in the top-level `reasoning_effort` (the form the effort probe of 2026-12-09
  measured, `65-EFFORT-PROBE.md`); `auto` sends nothing, which is the probe's accepted default call.
  `glm-5.3` and `glm-5.4` always think: the vendor rejected `minimal`, `medium` and `xhigh` with
  "This model always engages in thinking and cannot be disabled; please use low, high, or max", so
  those refuse and only `low`, `high`, `max` and `auto` are `exact`. `glm-5`, `glm-5.1` and
  `glm-5.2` accepted all six levels. **`off` refuses on every Z.ai model:** this wire would send
  `reasoning_effort: "none"`, which the probe never sent; the form it did send for off, `thinking:
  {type: disabled}`, is not this wire's form, and `glm-5.3` and `glm-5.4` rejected it. Recovering
  `off` needs a wire variant that does not exist yet and is a follow-up, not shipped. On `glm-5`,
  `glm-5.1` and `glm-5.2` the probe's `minimal` and `thinking: disabled` calls both returned a
  two-token answer with no reasoning, so `minimal` behaves like off there; the reasoning-token
  counts of the other levels do not rise in order in these single samples, so the probe shows the
  levels are accepted, not that each changes the depth measurably. No `Budget` is seeded: the wire
  carries no budget field. A request that sets no effort carries no reasoning field at all. Any
  model id with no row is `unmeasured` and refuses an explicit effort until you declare it with
  the override. The vendor's own default applies when nothing is sent (the docs state thinking is
  enabled by default), which is why Z.ai defaults to a 300 s timeout for every model. `llm.zai`
  accepts `reasoning_effort` and `reasoning_fallback`, which are applied against the request's own
  model like every other provider's, and `reasoning_wire` is refused for a named vendor.
- **Ollama and OpenAI-compatible.** No wire, so no model row can be `exact`: see
  [Self-hosted endpoints](#self-hosted-endpoints).

A model id with no row (a model released after the probe, or one never probed such as
`kimi-k2.7-code` or `qwen-turbo`) is `unmeasured` too: it refuses an explicit effort until you
declare it with the override.

## Effort, output budget and timeout

Reasoning tokens are **output tokens**: they count against `max_tokens`, they are billed, and a
reasoning model spends them before it writes the first word of the answer. Three settings therefore
have to be chosen together:

- **Effort** sets how many reasoning tokens the model is invited to spend.
- **Output budget** (`max_tokens`, `llm.<provider>.max_tokens`) must be large enough for the reasoning
  *and* the answer. If the model uses the whole cap thinking, the call finishes `length` with no
  text and Paladin returns `LlmError::EmptyCompletion`. That error is a runtime **backstop**, not a
  validation: Paladin cannot know in advance how many tokens a question needs, so it cannot refuse
  a cap that is too small. A `Budget(n)` effort is the one case it can check, and it refuses a
  budget at or above `max_tokens`.
- **Timeout** (`timeout_seconds`) must outlast the slowest thing the effort can do. A seeded
  reasoning model defaults to **300 s**; an unseeded model keeps its provider's shorter default
  (60 s for Kimi). A model on OpenAI's Responses wire gets at least **1800 s** instead, which the
  owner kept after the 2026-12-10 probe without long-call evidence (the longest call took 30.3 s), and
  `llm.openai.models.<id>.timeout_seconds` sets it per model; see
  [the timeout rule](switching-providers.md#openai-responses-wire).

### What the measurements show

The motivating measurement was taken on `kimi-k3` on 2026-10-13: the same short mathematics
question ("how many n in 1..1000 make n²+n+41 prime"), `max_tokens: 16000`, non-streaming, the
operator's key:

| `thinking` sent | finish | wall time | reasoning tokens | answer |
|-----------------|--------|-----------|------------------|--------|
| `{type: enabled, effort: low}` | stop | 56 s | 1,906 | yes |
| `{type: enabled, effort: high}` | stop | 359 s | 13,164 | yes |
| `{type: enabled, effort: max}` | **length** | 473 s | 15,997 | **empty** |
| no `thinking` field (the vendor default) | **length** | 492 s | 15,997 | **empty** |
| `{type: disabled}` | stop | 2 s | none reported | yes |
| `{type: enabled, effort: low}`, `max_tokens: 64` | **length** | 5 s | 61 | **empty** |

What this shows:

- **An unconfigured `kimi-k3` request is a `max`-effort request.** On a one-line question `max` spent
  the whole 16,000-token cap and returned no answer after about eight minutes.
- **Effort is a real cost and latency lever.** `low` to `high` was about seven times the reasoning
  tokens and about six times the wall time.
- **`high` took 359 s, longer than the 300 s default**, so `high` on a hard question needs a
  timeout above that.
- **A cap that is too small fails quietly**: `low` with `max_tokens: 64` spent all 64 tokens
  thinking.
- **Thinking can be turned off** on `kimi-k3` (2 s), although the model's listing says it only
  thinks. Trust a probe over a listing.

The 2026-10-22 effort probe measured the same model through `thinking.effort` on a one-line
question (17 multiplied by 23) at a 2,048-token cap; every call finished `stop`:

| Request | Result | Reasoning tokens |
|---------|--------|------------------|
| no effort | accepted | 33 |
| `low` | accepted | 40 |
| `high` | accepted | 48 |
| `max` | accepted | 116 |
| `minimal`, `medium`, `xhigh` | rejected, HTTP 400 | n/a |
| `off` | accepted | none reported |
| `auto` | accepted | 71 |
| invalid value | rejected, HTTP 400 | n/a |

These are single calls, not averages. They show which values the vendor takes and that a higher
level reports more reasoning, not what any workload will cost.

### A working Kimi configuration

`kimi-k3` answered a mathematics question at `low` with a 16,000-token cap in 56 s, well inside a
300 s timeout. The block below restates exactly those measured values as **configuration**. None of
it is a compiled default: with `reasoning_effort` unset Paladin sends nothing and `kimi-k3` runs at
its own default, `max`.

```yaml
llm:
  default_provider: "kimi"

  kimi:
    api_key: "${MOONSHOT_API_KEY}"
    default_model: "kimi-k3"
    reasoning_effort: low     # measured: stop in 56 s, 1,906 reasoning tokens (2026-10-13)
    max_tokens: 16000         # the cap that measurement used
    timeout_seconds: 300      # restates the reasoning-model default so it is visible
```

To use `high`, raise `timeout_seconds` above the 359 s measured; to use `max`, expect to spend the
whole cap on a hard question. The seeded `kimi-k3` row lists `low`, `high`, `max`, `off` and `auto`;
a `reasoning_effort` it does not list (`medium`, say) fails when the agent is built, naming
`llm.kimi.reasoning_effort`, instead of at the first call.

### What cap a request carries when you set none

Every figure in this subsection is Paladin's own measured or read-from-source fact, not a vendor
statement. Paladin ships no recommendation for how large a cap a reasoning model needs.

- **A default prompt carries 1000.** Every `PromptItem` constructor builds its parameters from
  `PromptParameters::default()`, which sets `max_tokens` to **1000**. A request built that way
  carries a cap of 1000 on every adapter, and that cap wins over an adapter's own configured
  default. The framework's own small calls carry **500**: the system-prompt generator and the
  temperature classifier each set `max_tokens` to 500, so the reasoning-budget policy below
  covers them too.
- **The OpenAI chat wire has a compiled 4096.** `OpenAIConfig::new` and `from_env` configure a
  default `max_tokens` of **4096**, and the adapter sends it as `max_completion_tokens` only when
  the request carries no cap of its own (the request's cap, else the configured default).
  `llm.openai.max_tokens` replaces the configured default. Because a default prompt carries 1000,
  the 4096 is reached only by a request that carries no cap at all. It is unchanged by Phase 67.
- **The Responses wire sends no cap unless the request sets one.** For the pro-tier ids
  (`gpt-5.5-pro`, `gpt-5.4-pro`, `gpt-5.2-pro`) `max_output_tokens` is sent only when
  the request sets `max_tokens`, never from the chat default of 4096, and a value under 16 is
  refused before any request. A request built with defaults still sends 1000.
- **What the Phase 66 probe saw.** In the 2026-12-10 live probe (`66-SEED-PROBE.md`, run at commit
  `4b6daf44`), every forced-incomplete call (P-04, cap 16, effort `medium`) spent its whole cap on
  reasoning: `output=16/16`, `reasoning_share_pct=100`, no visible text (P-18). The answers to its
  trivial prompts used 23 to 58 output tokens in total. The probe therefore neither confirms nor
  refutes that a cap of 1000 starves a harder call, and no captured body shows a call starved by
  it. Phase 67 left the 1000 default and the 4096 default unchanged for that reason and made the
  operator's floor and policy, below, the protection.

### Budgeting a reasoning model

A reasoning model spends part of its cap thinking before it writes an answer, so a cap that suits
a chat model can leave it nothing to answer with. Paladin cannot know the right number for your
questions, so it ships **no floor value**; you state one, and a policy says what happens to a
request whose cap is below it.

**The two keys.** Both are set at provider level under `llm.<provider>` and per model under
`llm.<provider>.models.<id>`; for each key the per-model value wins over the provider-level one,
which wins over the default. Both are accepted under every provider, and they are operator
configuration only: there is no per-request or per-agent field for them.

| Key | Values | Unset means |
|-----|--------|-------------|
| `reasoning_budget_floor` | an integer of at least 1: the smallest output cap you accept for a reasoning model | no floor: **nothing fires under any policy** |
| `reasoning_budget_policy` | `ignore`, `warn`, `refuse`, `raise` | `warn` |

A zero floor, a misspelt policy, and a per-model floor above that model's known maximum output are
all refused when the configuration loads, naming the key.

**What each policy does.** A policy acts only when a floor is in force, the model counts as a
reasoning model, the request carries an effective cap, and that cap is strictly below the floor (a
cap equal to the floor passes). It acts before any HTTP request:

- `ignore` does nothing.
- `warn` sends the request unchanged and logs one line (target `paladin::reasoning`). Identical
  `warn` lines (the same model at the same cap) are logged once per adapter instance, so a hot loop
  of identical requests warns once.
- `refuse` fails the call with `LlmError::UnsupportedParameter` (parameter `max_tokens`) naming the
  model, the effective cap, the floor and the key to change. Nothing is sent.
- `raise` lifts the cap to the floor, whether you set the cap or a default supplied it. **Every**
  raised call logs a line (these are never deduplicated, because a raise changes what a call
  spends) and records two metadata keys on the response, `paladin.max_tokens_requested` (the cap
  the request carried) and `paladin.max_tokens_effective` (the cap sent). A floor above the
  model's known maximum output is refused rather than sent.

**Which models count as reasoning.** A model counts when its profile says it reasons, or when its
reasoning-effort support is `Supported` (a seeded row such as `gpt-5.4-mini` qualifies by its
effort row). A model nobody measured, such as `gpt-4o-mini`, has neither, so a floor does nothing
for it until you declare `reasoning: true` for it under `llm.openai.models.gpt-4o-mini`.

**Where it applies and where it does not.** The policy runs at the one place each adapter checks
the output cap, so it covers every text-generation call on all ten providers, including the
framework's own calls with small caps. It cannot cover the vision and embedding paths, which have
no output-cap seam of this kind. On a wire that sends no cap at all (the Responses wire with a
request that sets none), a policy never adds one.

**Admission does not read the cap.** The Treasurer's per-run admission never reads a call's
output cap, so `raise` does not change what a run is admitted against. It changes only the size of
the one response the run budget may overshoot. That is why a raise carries no admission guard.

**A method.** Make a few calls of your own and read the `reasoning_tokens` count and, when a call
comes back empty, the detail of the `EmptyCompletion` error (below). Pick a floor from what you
measured, start with `warn` so nothing changes while you watch the log, then move to `refuse` (to
find the callers that carry a small cap) or `raise` (to have the cap lifted for you, at a cost you
can see in the two metadata keys). The number in the example is a placeholder, not advice; choose
your own.

```yaml
llm:
  openai:
    api_key: "${OPENAI_API_KEY}"
    reasoning_budget_policy: warn      # provider level: applies to every model of this provider
    reasoning_budget_floor: 3000       # EXAMPLE ONLY: your own measured number, not Paladin's advice
    models:
      gpt-5.4-mini:
        reasoning_budget_policy: raise # per model: wins over the provider level for this model
        reasoning_budget_floor: 3000   # EXAMPLE ONLY: your own measured number, not Paladin's advice
```

**What an empty answer now says.** When a call ends `finish_reason=length` with no text, the
`EmptyCompletion` detail still begins with the same sentence and ends `; retry with a larger
max_tokens`, and now carries a parenthetical in between with the effort in force, the reasoning
tokens the vendor reported and the cap that was sent, on every adapter and on buffered and
streamed calls alike:

| Adapter | Parenthetical (as asserted in a test) |
|---------|---------------------------------------|
| OpenAI chat, effort `high` | `(effort: high; reasoning_tokens: 4096; max_tokens: 1000)` |
| OpenAI Responses | `(effort: not set (vendor default); reasoning_tokens: 64; max_tokens: 1000)` |
| Anthropic, effort `high` | `(effort: high; reasoning_tokens: 3; max_tokens: 4096)` |

A value the vendor did not send reads `not reported`, and a request that carried no cap reads
`max_tokens: none sent`. Code that compared the whole detail string must match its prefix instead.

### Vendor guidance

This subsection is vendor guidance, not measured by Paladin. Everything above this heading is
Paladin's own measured behaviour with its dates; the three quotes below are each vendor's own words,
confirmed by a human before they were added, and Paladin has not tested any of them. None of them is
a Paladin default, a Paladin recommendation or a value to copy into `reasoning_budget_floor`; you
choose your own floor from your own calls.

> "OpenAI recommends reserving at least 25,000 tokens for reasoning and outputs"

OpenAI, "Allocating space for reasoning", <https://developers.openai.com/api/docs/guides/reasoning>,
read 2026-12-14 (the date read refers to a stored copy of the page retrieved 2026-12-13 23:47 UTC).
This is the vendor's advice, not a Paladin measurement.

> "Thinking tokens count toward the `max_tokens` limit for the turn"

Anthropic, "Budget rules and tuning",
<https://platform.claude.com/docs/en/build-with-claude/extended-thinking#budget-rules-and-tuning>,
read 2026-12-14. This is the vendor's advice, not a Paladin measurement.

> "sets the maximum number of tokens a response can generate, including thought tokens"

Google, "Token limits and `max_output_tokens`", <https://ai.google.dev/gemini-api/docs/thinking#token-limits>,
read 2026-12-14 (the date read refers to a stored copy of the page retrieved 2026-11-02 16:53 UTC).
The quote is a fragment: it begins part-way through the vendor's sentence. This is the vendor's
advice, not a Paladin measurement.

## Notes and limits

### A provider-wide default

`llm.<provider>.reasoning_effort` applies to **every** model that provider serves, and each request
is judged against its own model. `llm.openai.reasoning_effort: high` therefore reaches
`gpt-4o-mini` too, which was never measured, and refuses every request for it (the reason ends with
``(set by `llm.openai.reasoning_effort`)``). Set a provider-wide default only where every model you
serve supports it; otherwise set the effort on the agent or the request. A per-model default is not
offered. Such a default is refused at build and at agent load as well as on every request, so a
default a model cannot honour is found when the agent is built.

### The node cache

The Aegis node cache key includes an agent's `reasoning_effort` and `reasoning_fallback` when they
are set, so an A/B run at `low` and then `high` is not served from the cache. An unset effort adds
nothing, so existing keys are unchanged. A **provider-level** default is not part of the key; see
[Cache key version and rotation](fault-tolerance.md#cache-key-version-and-rotation) before changing
`llm.<provider>.reasoning_effort`.

### Reasoning text is not requested

Asking for an effort does not ask the vendor to show its reasoning. Paladin fills
`LlmResponse.reasoning` only when the vendor sends reasoning text unprompted: OpenAI's Chat
Completions never does, Anthropic's thinking text defaults to omitted on current models, and
Gemini returns thought parts only with `includeThoughts`, which the adapter does not send.

OpenAI's Responses wire (the pro-tier ids; see
[OpenAI Responses wire](switching-providers.md#openai-responses-wire)) can return a reasoning
summary, and Paladin asks for one only on an explicit per-model opt-in,
`llm.openai.models.<id>.reasoning_summary`. A model with no such key sends no `reasoning.summary`,
and a summary OpenAI sends anyway is dropped. With the opt-in, the summary text lands in
`LlmResponse.reasoning` and, on a streamed call, in the `reasoning` fragments of the stream.

If OpenAI rejects a request that opted in as invalid (the `InvalidPrompt` error), the error keeps
its message and gains a closing sentence that names
`llm.openai.models.<id>.reasoning_summary` as the setting to remove. The request is never re-sent.
An authentication or rate-limit answer keeps its own error without that sentence.

**All three summary levels load from configuration.** Paladin passes the level to OpenAI exactly as
spelt, and `auto`, `concise` and `detailed` are the three it knows. The 2026-12-10 live probe sent
each at effort `medium`, buffered and streamed, to `gpt-5.5-pro`, `gpt-5.4-pro` and `gpt-5.2-pro`,
and every one answered 200 (an invalid value answered 400); the owner ruled the whole set accepted
(`66-SEED-PROBE.md`, P-09). Accepted does not mean it returns text: in that run a summary came back
for `concise` on all three ids, for `detailed` only on `gpt-5.2-pro` and for `auto` on none, on one
trivial prompt. A level OpenAI refuses for your organisation is the case the probe did not provoke,
so its exact error body is unverified; the adapter returns the generic error naming the setting
above. `gpt-5-pro` was not in the run.

### Sampling parameters can change meaning with effort

The probe sent `high` together with `temperature: 0.5` and the vendor refused (400) on all 17
OpenAI models, on 9 of the 11 Anthropic models, on both Kimi models and on `grok-4.20-reasoning`;
it accepted it on both DeepSeek models, all 12 Gemini models and the other four Grok models.
Paladin does not add a rule for this: a model's sampling profile, not its effort, decides what
sampling parameters are sent. If you set an effort on one of those models, leave `temperature` out.

### Not covered

- Models on OpenAI's Responses wire (the four pro-tier ids by default) carry the effort as
  `reasoning.effort` with the same spellings as `reasoning_effort` on Chat Completions; every other
  OpenAI model keeps the Chat Completions field. `gpt-5.5-pro`, `gpt-5.4-pro` and `gpt-5.2-pro`
  have a seeded effort row from the 2026-12-10 probe (`medium`, `high` and `xhigh` accepted, and the
  default call with no effort accepted and reporting reasoning tokens, so `auto` is accepted; `none`,
  `minimal`, `low` and `max` refused by the vendor), and `gpt-5-pro`, which that run did not
  cover, has none, so an explicit effort on it is refused until your own `effort` override declares
  what it takes (see [Unmeasured models and the override](#unmeasured-models-and-the-override)).
- The `paladin-cli` command-line tool's own agent YAML (`src/application/cli/config/paladin_config.rs`)
  has no effort key, and agents provisioned through the facade's `AgentSpec` carry none.
- Levels and bounds are not discovered from a vendor's model listing; they come from the dated
  probe or from your override.

See also: [Switching Providers](switching-providers.md) for the sampling and limits profile each
model carries, [Provider Expansion](../appendix/provider-expansion.md), and
[Paladin Configuration](paladin-configuration.md).
