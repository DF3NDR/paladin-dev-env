# Phase 66: OpenAI Responses Wire - Context

**Gathered:** 2026-12-10
**Status:** Ready for planning

<domain>
## Phase Boundary

A developer can call an OpenAI pro-tier model through the existing `OpenAIAdapter`, with `generate`
and `generate_stream`, over the Responses wire (`POST /v1/responses`). A pro call is charged exactly
once and never re-sent automatically, and every existing chat model's request stays byte-identical
(PROV-05, RESP-01 to RESP-10).

Out of scope (ROADMAP scope notes and REQUIREMENTS "Out of Scope"): background mode (RESP-11),
wire-level tool calling and its capability flags (RESP-12), `previous_response_id` chaining, hosted
tools, name-sniffing wire routing, routing existing chat models through the Responses wire by
default, a second OpenAI adapter, and any provider SDK.

</domain>

<decisions>
## Implementation Decisions

The IDs below are Phase 66's own.

### Carried forward (locked earlier, not re-decided)
- The Responses wire is a second wire inside `OpenAIAdapter`, not a second adapter. The first commit
  extracts the shared HTTP and error plumbing out of `openai/adapter.rs` with no behaviour change
  (ROADMAP Phase 66 scope notes, research synthesis).
- The selector is an operator override on the `#[non_exhaustive]` `ModelOverride` plus a
  crate-private list of Responses-only ids. It is not a new `ModelProfile` field (no `paladin-ports`
  change for the selector).
- Requests send `store:false` by default and never use `previous_response_id` (RESP-03).
- Usage settles once on `completed`, `incomplete` and `failed`; reasoning tokens are already inside
  `output_tokens` and are not added again; a stream that ends without a terminal event is an error,
  never a truncated success (RESP-02, RESP-04).
- Vision inputs and a structured `response_format` are mapped on the Responses wire, not refused
  (RESP-07).
- Probe first (ADR-0061): the dated live probe is the first plan, the wire code and scripted-vendor
  tests proceed without it, and the seeded rows are a separate human-gated tail plan. No [M] or [L]
  research item becomes an assumption before the probe runs.
- Operator gate shape follows Phase 65 (plan 65-09): offline probe plan with dry-run call counts
  first, owner `checkpoint:decision` on candidates and spend ceiling second, owner-run live probe
  third; the raw transcript never enters the tree. The spend ceiling is ruled at that checkpoint,
  not here.
- Explicit effort stays exact-or-refuse (ADR-0062); nothing is widened from memory.

### Pro timeout
- **D-01:** Every call on the Responses wire gets a built-in default timeout longer than the
  adapter-wide `timeout_seconds` (300 s), and an operator can set a per-model timeout under
  `llm.openai.models.<id>` as an additive field on `ModelOverride`. The built-in default applies to
  unprofiled pro ids with no configuration.
- **D-02:** The built-in default ships as a conservative placeholder (900 s was the example
  discussed), recorded as unmeasured. The number is re-ruled at the post-probe owner checkpoint from
  the latencies the probe measures, the way Phase 65 ruled its post-probe values.

### No-retry rule
- **D-03:** On the Responses wire the adapter's own retry loop never re-sends once the request bytes
  may have reached OpenAI. A timeout, a connection drop mid-response, a 5xx and a stream that dies
  all return on the first attempt. Only a failure that provably happened before sending (connect,
  DNS, TLS) is retried under `max_retries`. This is deliberately wider than RESP-05's "after a
  timeout". The chat wire's retry behaviour does not change.
- **D-04:** A post-send failure of a Responses-wire call surfaces as a distinct typed error that the
  Aegis `RetryPolicy` treats as permanent and that `FallbackLlmAdapter` does not hop on (the
  existing precedent is `UsageLimitExceeded`, which returns without a hop). The caller decides
  whether to spend again. The possibly-billed first attempt is flagged as unreconciled usage.
  — **Reversibility:** costly — the typed error is consumed by the fallback chain, the Aegis retry
  taxonomy and callers. `LlmError` is already `#[non_exhaustive]`, so a new variant is additive, but
  it is still a `paladin-ports` public-surface addition (`make api-surface-update`, CHANGELOG).

### Fail-closed pricing
- **D-05:** An unpriced Responses-wire call is refused only when the Treasurer (spend governance)
  is active. A library user who calls the adapter directly with no price table still gets a
  response with `cost: None` and today's warn-once line. The refusal therefore lives in the
  application layer at admission, not inside the adapter. (The user chose this over the recommended
  adapter-level refusal before HTTP.)
- **D-06:** The rule is keyed on the wire: with the Treasurer active it covers every model on the
  Responses wire, both the built-in Responses-only ids and any model an operator overrides onto the
  wire. Chat-wire models keep today's warn-only behaviour; the wider pricing-coverage check is
  Phase 67's.
- **D-07:** The seeded pro price rows live as dated, copy-paste rows in `config.example.yml` and the
  pricing docs, with the probe evidence file recording the prices, their date and their source.
  Nothing is compiled in. Fail-closed stays the permanent behaviour for an operator who has not
  added the rows; "seeded" does not mean bundled.
- **D-08:** The price numbers are supplied by the owner at the post-probe checkpoint (the same
  checkpoint that rules on the seeded model rows), with source and date, and recorded as
  owner-attested. No agent fetches or recalls prices.

### Wire override and id list
- **D-09:** The operator override is `llm.openai.models.<id>.wire` and works in either direction on
  any model. `wire: responses` moves any model onto the Responses wire (this is how a new pro id
  works before a release lists it). `wire: chat` forces a listed id back to chat as the escape hatch
  if the built-in list is wrong. With no override every existing model's request is unchanged.
- **D-10:** The built-in Responses-only list starts with the four ids the 50.1 probe measured
  returning a chat-endpoint 404 on 2026-10-20: `gpt-5.5-pro`, `gpt-5.4-pro`, `gpt-5.2-pro` and
  `gpt-5-pro`. The Phase 66 probe may add ids it measures the same way; its candidate set stays the
  four pro ids (no codex or o-series widening). Nothing is listed from documentation or memory.
- **D-11:** The typed "this model needs the Responses wire" error (RESP-06) fires in both places:
  before HTTP when a listed id is forced to chat by override, and by mapping OpenAI's "not a chat
  model / only supported in v1/responses" 404 for an unlisted id. In both cases the message names
  the fix: set `llm.openai.models.<id>.wire: responses`.
- **D-12:** A request that carries tools (Arsenal armaments) to a Responses-wire model is refused
  before HTTP with a typed error saying tool calling is not supported on the Responses wire yet. The
  model's capability flags report no tool support, so a Paladin with an Arsenal is caught at
  validation. Tools are never silently dropped.

### Reasoning summaries (RESP-08)
- **D-13:** The opt-in is per model in operator config: `llm.openai.models.<id>.reasoning_summary`
  on `ModelOverride`, off unless set. No `LlmRequest` field and no `paladin-ports` change.
- **D-14:** The value is a vendor summary level passed through exactly (for example `auto`,
  `concise`, `detailed`). Only levels the Phase 66 probe saw accepted are valid config values; any
  other value is refused at config load. The probe plan must therefore exercise the summary levels.
- **D-15:** If summaries are opted in and OpenAI refuses them (for example an unverified
  organisation), the call fails loud with a typed error naming the setting to turn off. Nothing is
  re-sent without summaries.
- **D-16:** Summary text lands in the existing typed fields: `LlmResponse.reasoning` for `generate`
  and `StreamingResponse.reasoning` fragments in wire order for `generate_stream`, streamed as they
  arrive. No new field and never `metadata`. With summaries off the field stays `None`, so
  serialized responses are unchanged.

### Owner rulings at planning (2026-12-10, after research)
`66-RESEARCH.md` found four places where the decisions above conflict with each other or with the
code. The owner ruled on each during `/gsd-plan-phase 66`. Where a ruling and an earlier decision
differ, the ruling wins.
- **D-17 (resolves D-09 vs D-11):** `wire: chat` on a built-in Responses-only id is honoured: the
  call goes to the chat wire. If OpenAI answers with its "only supported in v1/responses" 404, that
  maps to the typed error naming `llm.openai.models.<id>.wire: responses`. D-11's "before HTTP"
  branch does not apply to an explicit `wire: chat` override; it applies only to a code path that
  would reach chat without the operator asking for it (the vision path). Tests pin this reading.
- **D-18 (how D-12 is met):** D-12 is met by construction, with no behavioural refusal.
  `LlmRequest` has no tools field and Arsenal tools are a prompt-text protocol that works on every
  adapter. Tests pin that the Responses request body never contains `tools`, `tool_choice`,
  `parallel_tool_calls` or `function_call`; the capability flags stay `false`; the docs say
  text-protocol tools work as on every adapter and wire-level tools are RESP-12. A Paladin with an
  Arsenal is not refused on a Responses-wire model.
- **D-19 (scope of D-05/D-06):** Prove and document, do not extend. Treasurer admission already
  refuses any unpriced model for agent runs on either wire. Phase 66 adds a test that the Treasurer
  refuses an unpriced pro id (and admits it once a price row exists) and a test that an
  adapter-direct pro call returns `cost: None` with the warn-once line. The docs state that a model
  reached only through a workflow-graph node is not refused until Phase 67. No new facade or
  Treasurer surface in this phase.
- **D-20 (output cap):** On the Responses wire `max_output_tokens` is sent only when the request
  sets a limit; the adapter's 4096 default is not applied. A requested limit below the vendor
  minimum of 16 is refused before HTTP with a typed error. The chat wire's default is unchanged.

### Owner rulings at gap-closure planning (2026-12-11, after verification)
`66-VERIFICATION.md` (status `gaps_found`, 8 of 11 truths verified) left two owner decisions open
and recommended folding some `66-REVIEW.md` findings into the closure. The owner ruled on each
during `/gsd-plan-phase 66 --gaps`. Gap 1 (CR-02, a buffered pro call priced by the dated served
model id) needed no ruling and is closed in code.
- **D-21 (gap 2, CR-01, RESP-05):** Fix in code in this phase, not by a docs-only override. A
  timeout that cancels an in-flight Responses-wire call above the adapter (the Paladin execution
  wall-clock bound of `max_loops * 60 s`, and an Aegis `TimeoutPolicy` run or idle timeout) is not
  retried automatically. A test proves it: a response slower than a `TimeoutPolicy` under a
  `RetryPolicy` with `max_attempts: 3` produces exactly one request. `switching-providers.md` and
  MIGRATION item 22 are corrected to say what actually bounds a pro call. The owner accepted that
  this touches the execution service and the Aegis timeout classification, outside `paladin-llm`.
- **D-22 (gap 3, RESP-09):** Decided at an owner checkpoint during execution, after the gap 1
  pricing fix has landed. At that checkpoint the owner either enters dated, sourced prices or rules
  that fail-closed satisfies RESP-09, and the plan writes up whichever the owner chooses. D-07 and
  D-08 are unchanged: no agent fetches, recalls or estimates a price, and nothing is compiled in.
- **D-23 (review findings in the closure):** The closure plans also cover WR-04 (deterministic
  no-re-send tests), WR-01 (builder and serialisation errors reported as not sent), WR-05 (the
  checked SSE reader keeps the lines it read before an over-long line), WR-06 (the vision surface
  keeps the do-not-re-send signal), IN-01 and IN-02 (tests). WR-02 stays out because it reverses
  owner ruling 15 of 2026-12-10 (an absent `usage` on a `completed` body stays unflagged). WR-03,
  IN-03 and IN-04 were not selected and stay in `66-REVIEW.md`.

### Claude's Discretion
- The exact placeholder number in D-02, provided it is recorded as unmeasured and re-ruled after
  the probe.
- Names of the new typed errors and of the `ModelOverride` fields beyond the YAML keys fixed above
  (`wire`, `reasoning_summary`); the timeout key name.
- How `incomplete` and `failed` responses surface to the caller (finish reason versus error) within
  the locked "usage settles once on all three" rule, and how an error carries usage to settlement.
- Stream timeout mechanics (idle versus total) under D-01.
- How the application layer learns which wire a model resolves to for D-05/D-06.
- Module split of `openai/adapter.rs` in the no-behaviour extraction commit.

### Folded Todos
- **Add OpenAI Responses API support so the pro tier (gpt-5.5-pro and siblings) is usable**
  (`.planning/todos/pending/2026-10-20-openai-responses-api-for-pro-tier.md`, `resolves_phase: 66`).
  The 50.1 seed probe got a 404 on all four pro ids on `/v1/chat/completions`. This phase is that
  todo: the wire, `live_vendor_smoke --probe` taught the Responses wire, and rows seeded from the
  operator's probe.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Scope and requirements
- `.planning/ROADMAP.md` §"Phase 66: OpenAI Responses Wire" — goal, five success criteria, scope
  notes, the human gate (RESP-09), and the "deliberately not in this phase" list
- `.planning/REQUIREMENTS.md` §"OpenAI Responses API (PROV, RESP)" — PROV-05, RESP-01 to RESP-10;
  §"v2 Requirements" (RESP-11, RESP-12); §"Out of Scope"
- `.planning/todos/pending/2026-10-20-openai-responses-api-for-pro-tier.md` — the folded todo and
  the 50.1 probe's 404 evidence for the four pro ids

### Research
- `.planning/research/SUMMARY.md` — must-have feature list for the wire, architecture placement,
  and the collected LOW-confidence Responses claims the probe must settle
- `.planning/research/PITFALLS.md` §"Pitfall 10" — the eight Responses pitfalls in order of money at
  risk (double invoice, usage on terminal events, reasoning-token double count, unpriced pro
  models, `store` default, parser reuse, request shape, probe first)
- `.planning/research/ARCHITECTURE.md`, `.planning/research/FEATURES.md` — wire selector placement
  and feature detail behind the summary

### Decisions and policy
- `.planning/decisions/0061-per-model-parameter-support-policy.md` — probe-evidence rule for seeded
  rows (governs D-10, D-14, RESP-09)
- `.planning/decisions/0062-reasoning-effort-fail-loud-policy.md` — exact-or-refuse and fail-loud
  (governs D-12, D-15)
- `.planning/decisions/0058-rate-pacing-cadence.md` — why 429s are not retried in the adapter loop
- `.planning/decisions/0050-treasurer-reservation.md`,
  `.planning/decisions/0052-mid-run-treasurer-enforcement.md` — Treasurer admission and settlement
  (governs D-05, D-06)
- `.github/instructions/security.instructions.md` — manual credential-handling review (redact
  before truncate, no redirects on credentialed clients)

### Probe precedent (Phase 65)
- `.planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md` — the probe record template (planned
  runs, owner approvals, live run record)
- `.planning/phases/65-z-ai-full-provider/65-09-PLAN.md`, `65-09-SUMMARY.md` — offline plan, owner
  checkpoint on bounds, owner-run live probe
- `.planning/phases/65-z-ai-full-provider/65-10-PLAN.md`, `65-11-PLAN.md` — scrub, seed, post-probe
  owner rulings and applying them
- `.planning/phases/50.1-consumer-surface-readiness/50.1-SEED-PROBE.md` — the 2026-10-20 run that
  measured the four pro ids' chat 404s

### Docs and registers this phase edits
- `docs/src/user-guides/switching-providers.md`, `docs/src/user-guides/reasoning-effort.md` —
  RESP-10 (wire, `store` default, timeout behaviour)
- `config.example.yml` — `llm.openai.models` overrides and the `pricing:` block (D-07)
- `MIGRATION.md` §12 and `CHANGELOG.md` — rows for any public-surface change (D-04)

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `crates/paladin-llm/src/openai/adapter.rs` (4443 lines): the chat wire. `make_request_with_retries`
  (~line 992) retries network, timeout and 5xx up to `max_retries` and never retries 429, auth or
  `UsageLimitExceeded`; D-03 needs a different rule for the second wire. `map_usage` (~line 973)
  is the reasoning-token reconciliation to copy.
- `crates/paladin-llm/src/openai/vision.rs`: existing vision mapping for the chat wire (RESP-07).
- `crates/paladin-llm/src/registry/mod.rs` `ModelOverride` (line 374): `#[non_exhaustive]`, already
  carries per-model `effort`, `json_schema`, limits; the home for `wire`, the per-model timeout and
  `reasoning_summary`. `registry/seeded.rs` holds seeded rows.
- `crates/paladin-llm/src/usage_reconcile.rs` (`USAGE_UNRECONCILED_METADATA_KEY`): the existing
  unreconciled-usage flag for D-04 and terminal-event settlement.
- `crates/paladin-llm/src/pricing.rs`: operator price table; an unpriced model keeps `cost: None`
  with a warn-once line. D-05 leaves this unchanged in the adapter.
- `crates/paladin-llm/src/sse.rs`: assumes `data: {choices...}` frames and a `[DONE]` terminator;
  Responses frames are typed by a `type` field with no `[DONE]`, so it cannot be reused as is.
- `crates/paladin-llm/examples/live_vendor_smoke.rs`: `--probe`, `--usage`, `--effort`, `--dry-run`,
  `--models`, `--timeout-seconds`; needs the Responses wire.
- `crates/paladin-llm/src/conformance.rs`: adapter conformance suite, including the unreconciled
  usage checks.

### Established Patterns
- `LlmResponse.reasoning` and `StreamingResponse.reasoning`
  (`crates/paladin-ports/src/output/llm_port.rs` ~1499 and ~1807) are typed, `None` when empty and
  skipped in serialization (D-16).
- `registry::REASONING_DEFAULT_TIMEOUT_SECONDS` (used by qwen and grok via `config/layers.rs` and
  `config/bridge.rs`) is the precedent for a longer built-in default timeout.
- `FallbackLlmAdapter` (`crates/paladin-llm/src/fallback.rs`) hops at once on a 5xx, timeout or
  network error and does not hop on `UsageLimitExceeded`; D-04 follows the second precedent.
- `LlmError` lives in `crates/paladin-ports/src/output/llm_port.rs` (line 383); `RetryPolicy` in
  `crates/paladin-core/src/platform/container/aegis.rs` (line 99).
- The HTTP client is built once with `.timeout(config.timeout_seconds)` (adapter ~line 638), so a
  per-model timeout needs a per-request timeout or a second client.

### Integration Points
- Treasurer admission and settlement: `src/application/services/treasurer/` (`guard.rs`,
  `evaluate.rs`, `derive.rs`, `policy.rs`) for D-05/D-06.
- Config layering: `crates/paladin-llm/src/config/layers.rs` and `bridge.rs` for the new
  `ModelOverride` keys and config-load validation (D-14).
- `crates/paladin-llm/src/provider_factory.rs` and `tests/provider_swap_matrix.rs`: no new row (one
  adapter), but the golden byte-identical chat request test (RESP-01) sits beside them.

</code_context>

<specifics>
## Specific Ideas

- The fix named in the typed wire error is literally `llm.openai.models.<id>.wire: responses`.
- "Seeded price rows" means dated copy-paste rows plus the evidence file, never compiled-in prices.
- D-03 is intentionally stricter than the requirement text: "a retried pro call is a second
  invoice" applies to any post-send failure, not only a timeout.
- D-05 is a tension the planner should resolve explicitly: the roadmap says the pro ids "fail closed
  on pricing", and the owner chose to scope that to deployments with the Treasurer active. The
  Responses docs (RESP-10) should say a direct adapter caller without a price table is not refused.

</specifics>

<deferred>
## Deferred Ideas

- Background mode for pro calls (RESP-11, v2): reconsidered only if the probe shows streaming cannot
  hold a pro call.
- Wire-level tool calling on the Responses wire (RESP-12, v2); until then D-12 refuses.
- Probing codex and o-series ids as Responses-only candidates: not in this phase's probe; reachable
  by `wire: responses` override.
- Per-request reasoning-summary opt-in on `LlmRequest`: a `paladin-ports` change, not taken.
- Compiled-in default price rows: not taken (D-07).

### Reviewed Todos (not folded)
`todo.match-phase` returned 40 keyword matches; 39 are unrelated to this phase's scope. The three
nearest were reviewed:
- "Budget-aware default or reasoning-share hint for reasoning models that spend max_tokens thinking"
  — `resolves_phase: 67` (REASON-08 to REASON-10).
- "The pricing-coverage check at graph registration ..." — `resolves_phase: 67` (MODEL); D-06 leaves
  the general check there.
- "OpenAI 429 header-name evidence rests on operator attestation" — `resolves_phase: 70`.

</deferred>

---

*Phase: 66-openai-responses-wire*
*Context gathered: 2026-12-10*
