# Phase 67: Model Registry, Pricing & Reasoning Budget - Context

**Gathered:** 2026-12-13
**Status:** Ready for planning

<domain>
## Phase Boundary

The framework does not spend on a model it cannot recognise, price or budget. This phase delivers
MODEL-01..05 and REASON-08..10:

- the retired `gpt-4` id is swept from defaults, fixtures, docs and examples, and a
  registry-membership check keeps a retired OpenAI id from coming back;
- a workflow graph whose node models lack a price row is reported at registration (and, by D-09
  below, refused when the Treasurer is active), the boot warning enumerates workflow assistants'
  node models, and boot and settle time share one warn-once set through an additive `pub fn` in
  `paladin-llm`;
- an operator can set a reasoning-budget policy (`ignore`, `warn`, `refuse`, opt-in `raise`) whose
  default changes no existing request; an empty completion caused by reasoning spending the budget
  reports the effort and `reasoning_tokens`; the docs explain the OpenAI compiled 4096 default and
  how to budget for reasoning models.

Out by roadmap decision: numeric per-model reasoning floors and an effort-to-share advisory
(REASON-11), and opt-in retry with a larger budget (REASON-12).

</domain>

<decisions>
## Implementation Decisions

The IDs below are Phase 67's own.

### Carried forward (locked earlier, not re-decided)
- No numeric reasoning floor is claimed by Paladin without a captured `finish_reason=length` body
  with `reasoning_tokens` (ADR-0061, REASON-11 out of scope).
- The reasoning stack is "refuse or record, never silently change" (ADR-0062). An explicit
  `max_tokens` is never silently raised (REASON-08).
- The Responses wire sends `max_output_tokens` only when the request sets a limit; the adapter's
  4096 default is not applied there, and a limit below the vendor minimum of 16 is refused before
  HTTP (66 D-20). The chat wire's default is unchanged.
- No agent fetches, recalls or estimates a price; nothing is compiled in (66 D-07, D-08).
- An adapter-direct call with no price table still returns `cost: None` with the warn-once line;
  refusal lives in the application layer, not inside the adapter (66 D-05).
- MODEL-05 is an additive `pub fn` in `paladin-llm`. The facade-only `make api-surface` will not
  see it: use `scripts/check-semver.sh --package <published name>` as the review evidence (ROADMAP
  Phase 67 scope notes, Phase 59).
- The frozen `tests/fixtures/config/v0.9.0-config.test.yml` keeps its `gpt-4` lines as a historical
  fixture (todo R-79).

### Reasoning policy shape (REASON-08)
- **D-01:** The policy reacts to an **operator-set floor**: a minimum output cap in config. It
  fires when a model whose profile says it reasons has an effective output cap below that floor.
  With no floor configured nothing fires under any policy value. Paladin ships no number.
- **D-02:** Policy and floor are **operator config only**: `llm.<provider>` with a per-model
  override under `llm.<provider>.models.<id>` (additive fields on the `#[non_exhaustive]`
  `ModelOverride`, as Phase 66 did for `wire` and the timeout). No `LlmRequest` field, no agent
  field and no `paladin-ports` change for the setting.
- **D-03:** Opt-in `raise` lifts **any** cap below the floor to the floor, whether the caller set
  it or a default supplied it. Every raise logs a line and records the requested and the effective
  value in response metadata, the way `reasoning_fallback` substitutions are recorded. "Never
  silently" is met by the operator opt-in plus the log line and the record.
- **D-04:** If a raised cap would take the call past the figure the Treasurer admitted it against,
  the call is **refused** with a typed error naming both numbers. Spend governance always wins;
  the cap is not quietly left unraised and admission is not re-run. (Research must first establish
  whether admission depends on the cap at all; if it does not, record that and D-04 has no trigger.)
- **D-05:** `warn` and `refuse` act before HTTP. `refuse` returns a typed error that names the
  model, the effective cap, the floor and the config key to change.

### Default output caps (REASON-10, todo 2026-12-10)
- **D-06:** The OpenAI chat wire's compiled default of 4096 (`OPENAI_DEFAULT_MAX_TOKENS`) **stays**.
  No request changes. The default is subject to the floor and policy like any other cap.
- **D-07:** `PromptParameters::default()` keeps `max_tokens: Some(1000)`. The todo "Decide whether
  the default max_tokens 1000 starves reasoning calls on the OpenAI pro tier" closes as "no code
  change; documented; the operator floor and policy are the protection". No captured starving body
  exists (66-SEED-PROBE P-18).
- **D-08:** The budgeting docs may quote vendor advice (for example OpenAI's own reserve figure),
  **attributed to the vendor with source and the date read**, beside Paladin's measured facts (the
  4096 and 1000 defaults, the Phase 66 forced-incomplete rows). Nothing is presented as a Paladin
  measurement. A human confirms each vendor quote before it ships: the plan needs a checkpoint for
  that, and an agent must not write a vendor figure from memory.

### Unpriced graph nodes (MODEL-04, MODEL-05)
- **D-09:** A workflow graph with an unpriced node model is **refused when the Treasurer is
  active**, and only reported when it is not. This deliberately reverses the Phase 55 D-07 operator
  contract ("workflow assistants are not refused") and closes the gap 66 D-19 documented. (The user
  chose this over the recommended report-only option.)
  — **Reversibility:** costly — it changes a documented operator contract (the boot warning text,
  `docs/src/architecture/treasurer.md`, `switching-providers.md`, MIGRATION) and can stop a
  deployment that started cleanly on v0.11.x; undoing it means another contract change and
  MIGRATION row.
- **D-10:** A **code-registered** graph with an unpriced node model, found while the server starts
  with the Treasurer active, makes the **server refuse to start**. The error lists every unpriced
  node model per graph so the operator fixes the price table once.
- **D-11:** **Creating or updating** a workflow assistant through the API with an unpriced node
  model is refused (422 `model_unpriced`) when the Treasurer is active.
- **D-12:** An **already-stored** workflow version with an unpriced node model does not stop boot.
  It is listed in the boot warning, and its runs are refused at admission until a price row exists,
  as agent-kind runs already are.
- **D-13:** "Treasurer active" means the condition the boot warning uses today in
  `unpriced_reachable_models` (a Treasurer configured and a ceiling in force). With no Treasurer,
  every path only reports, through the shared warn-once set. A node whose model is known only at
  run time is caught at admission.
- **D-14:** These refusals need a MIGRATION row and a CHANGELOG entry, and the boot warning line
  (`unpriced_model_warning_line`, which today says "workflow assistants are not refused") is
  rewritten to match.

### Id sweep and membership (MODEL-01, MODEL-02, MODEL-03)
- **D-15:** `gpt-4o-mini` replaces `gpt-4` everywhere it is a real default or a fixture standing in
  for a real model (it is seeded and already the docs' `default_model`). One literal, no synthetic
  test ids, no cross-crate constant.
- **D-16:** "Registry membership" means **a row in `crates/paladin-llm/src/registry/seeded.rs`**.
  An OpenAI id with no seeded row fails the check. The unseeded ids in copyable material
  (`gpt-4o`, `gpt-3.5-turbo`, `gpt-4-turbo` and the rest; about 75 sites by the 58-03 figures,
  to be re-measured) are replaced with a seeded id in this phase. No live probe and no dated
  allowlist for them.
- **D-17:** The check scans copyable material as today (README, `docs/src`, `examples/`) **plus
  non-test Rust**: defaults, rustdoc examples and doc-examples in `crates/*/src`, `src/` and
  `crates/doc-examples`. Test modules and `tests/` are swept once for `gpt-4` (MODEL-01) but are
  not gated on membership, so a negative test may name a bad id on purpose.
- **D-18:** All thirteen illustrative `gpt-4` tokens are **replaced with `gpt-4o-mini`**, the
  pricing-table key at `docs/src/getting-started/configuration.md` included. The price numbers
  under that key are labelled illustrative; no agent re-prices them.
- **D-19:** The check stays an offline script in `make check-gates` and CI. It reads the seeded ids
  out of `registry/seeded.rs` (one source of truth, no second list). The "goes red on a planted
  retired id" proof is a self-test fixture, not a temporary edit to real docs. The existing
  `sentinel.md` allowlist line stays.

### Rulings after research (2026-12-13, user answers at plan-phase)
- **D-20:** D-10 is built as a **seam, tested**: a pure check plus a default-empty listing method on
  `AssistantResolver`, exercised through `CodeWorkflowResolver` in tests. The shipped
  `paladin-server` registers no code graphs (ADR-0039), and the docs say so. No new public server
  input is added.
- **D-21:** For D-01, a model "reasons" when `profile.reasoning` is true **or** its reasoning-effort
  parameter is `Supported`. (`ModelProfile.reasoning` is false on all 22 seeded OpenAI rows, so the
  literal flag alone would never fire for them.) Seeded rows are not edited for this.
- **D-22:** Tests that need an unseeded or non-vision id (for example `vision.rs:1371`) name a
  **real retired id** such as `gpt-3.5-turbo` instead of `gpt-4`. The plan lists each such test.
  This is the one exception to D-15's single literal; tests are not membership-gated (D-17).
- **D-23:** The Garrison `tokenizer: "gpt-4"` default **stays**: it is a tiktoken encoding name,
  not a model id. It is recorded as a documented exception with a reason. No behaviour change and
  no MIGRATION row.
- [informational] D-04 has no trigger: research found Treasurer admission never reads the per-call
  output cap (`admit_for_model` takes subject, run id and model; `67-RESEARCH.md` Q1). Record that
  in the plan and the docs; build no guard for it.

### Claude's Discretion
- The default policy value and its name in config, provided an unset policy and an unset floor
  leave every request byte-identical (the golden request test).
- Config key names for the policy and the floor, and the names of the new typed errors.
- Which adapters the policy covers: every adapter with a reasoning profile unless research finds a
  reason to exclude one.
- Wording of the enriched `EmptyCompletion` detail (REASON-09), within: it names the effort in
  force and `reasoning_tokens` against the cap, and where a vendor reports no reasoning count
  (z.ai) it says "not reported" rather than guessing.
- Whether the membership rule extends `scripts/check-doc-models.sh` or sits beside it, and how the
  script tells an OpenAI id from another vendor's.
- The shape of the listing method on `AssistantResolver` that the boot enumeration needs, and the
  signature of the shared warn-once `pub fn`.
- Which seeded id replaces each unseeded one where `gpt-4o-mini` does not fit the example (for
  instance a vision example).

### Folded Todos
- **The deprecated gpt-4 model id in crates/*/src, src/, crates/doc-examples and tests/**
  (`2026-11-05-rust-side-gpt-4-model-id-sweep.md`, R-79): 643 sites in 126 `.rs` files at
  9eba21d9b. This is MODEL-01 (D-15).
- **Thirteen unflagged illustrative gpt-4 tokens remain in docs and examples**
  (`2026-11-05-thirteen-unflagged-illustrative-gpt-4-tokens.md`, R-81). The todo lists the 13
  sites. This is MODEL-02 (D-18).
- **A registry-membership model check for the other ids**
  (`2026-11-05-registry-membership-check-for-other-model-ids.md`, R-80). This is MODEL-03
  (D-16, D-17, D-19).
- **The pricing-coverage check at graph registration and enumerating workflow assistants' node
  models for the boot warning** (`2026-11-05-pricing-coverage-check-at-graph-registration.md`,
  R-19): needs a listing method on `AssistantResolver`. This is MODEL-04 (D-09..D-14).
- **Sharing the warn-once set between boot and settle time through an additive pub fn in
  paladin-llm** (`2026-11-05-share-warn-once-set-boot-and-settle.md`, R-20). This is MODEL-05.
- **Budget-aware default or reasoning-share hint for reasoning models that spend max_tokens
  thinking** (`2026-11-04-reasoning-budget-hint-for-deepseek-empty-completion.md`, DF-34). Its
  open design question (warn, refuse or raise) is answered by D-01..D-05; REASON-09 enriches the
  error.
- **Decide whether the default max_tokens 1000 starves reasoning calls on the OpenAI pro tier**
  (`2026-12-10-default-max-tokens-1000-vs-pro-tier-reasoning.md`). Closed by D-07.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Scope and requirements
- `.planning/ROADMAP.md` "### Phase 67: Model Registry, Pricing & Reasoning Budget" — goal, five
  success criteria, scope notes (what is out, the `check-semver.sh` evidence rule)
- `.planning/REQUIREMENTS.md` — MODEL-01..05, REASON-08..10; REASON-11 and REASON-12 are out

### Policy ADRs
- `.planning/decisions/0061-per-model-parameter-support-policy.md` — evidence rule: no measured
  claim without a dated probe
- `.planning/decisions/0062-reasoning-effort-fail-loud-policy.md` — refuse or record, never
  silently change

### Prior phase decisions
- `.planning/phases/66-openai-responses-wire/66-CONTEXT.md` — D-05..D-08 (pricing), D-19 (what was
  left to Phase 67), D-20 (Responses-wire output cap)
- `.planning/phases/66-openai-responses-wire/66-SEED-PROBE.md` — P-04, P-07, P-18 rows and
  `## Owner rulings` item 16 (the 1000 default)
- `.planning/milestones/v0.11.1-phases/55-correctness-fixes-test-hygiene-lint-bar/55-CONTEXT.md` —
  D-07, the operator contract D-09 reverses
- `.planning/milestones/v0.11.1-phases/58-crate-release/58-AUDIT-DISPOSITIONS.md` — R-19, R-20,
  R-79, R-80, R-81 register rows

### Research
- `.planning/research/FEATURES.md` "## Category 3: Reasoning-budget hint" — ecosystem survey,
  table stakes, confidence marks ([M]/[L] items are not assumptions)
- `.planning/research/SUMMARY.md` — reasoning-budget background caveats

### Folded todos
- `.planning/todos/pending/2026-11-05-rust-side-gpt-4-model-id-sweep.md`
- `.planning/todos/pending/2026-11-05-thirteen-unflagged-illustrative-gpt-4-tokens.md`
- `.planning/todos/pending/2026-11-05-registry-membership-check-for-other-model-ids.md`
- `.planning/todos/pending/2026-11-05-pricing-coverage-check-at-graph-registration.md`
- `.planning/todos/pending/2026-11-05-share-warn-once-set-boot-and-settle.md`
- `.planning/todos/pending/2026-11-04-reasoning-budget-hint-for-deepseek-empty-completion.md`
- `.planning/todos/pending/2026-12-10-default-max-tokens-1000-vs-pro-tier-reasoning.md`

### User-facing docs this phase edits
- `docs/src/user-guides/reasoning-effort.md` "Effort, output budget and timeout" — where the 4096
  and 1000 explanation and the budgeting method go
- `docs/src/getting-started/configuration.md` — the `gpt-4` pricing-table key (line 516 at scout
  time); new policy and floor keys
- `docs/src/architecture/treasurer.md`, `docs/src/user-guides/switching-providers.md` — state the
  workflow-node pricing contract D-09 changes

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `crates/paladin-llm/src/pricing.rs` — `UnpricedModelWarnings` (private struct) and the
  `UNPRICED_MODEL_WARNINGS` static: the settle-time warn-once set MODEL-05 exposes
- `src/infrastructure/web/run_api_wiring.rs` — `unpriced_reachable_models`,
  `unpriced_model_warning_line`, `report_unpriced_reachable_models`: the boot warning to extend
  with workflow node models and to rewrite for D-09
- `crates/paladin-llm/src/response_guards.rs` — `classify_completion`, `empty_payload`, `bill`:
  where the `EmptyCompletion` detail is built (REASON-09)
- `crates/paladin-ports/src/output/llm_port.rs` — `LlmError::EmptyCompletion` with `BilledUsage`;
  `ReasoningFallback` handling and `check_reasoning`: the pattern for a policy that refuses or
  records
- `scripts/check-doc-models.sh` and `scripts/check-doc-models.allowlist` — the existing deprecated-id
  gate (`DEPRECATED_IDS=("gpt-4")`), already in `make check-gates` and `ci.yml`
- `crates/paladin-llm/src/registry/seeded.rs` — the seeded model rows (the membership source)
- `scripts/check-semver.sh` — review evidence for the additive `pub fn`

### Established Patterns
- Operator per-model settings are additive fields on `ModelOverride` under
  `llm.<provider>.models.<id>`; invalid values are refused at config load
- Substitutions are opt-in, logged and recorded in response metadata (`paladin.params_omitted`
  style keys)
- Agent-kind runs on an unpriced model are refused at admission with 422 `model_unpriced` or
  halted at dispatch (`HaltReason::ModelUnpriced`)
- Offline gates are shell scripts with a named failure for "scanned nothing" and a
  reason-required, stale-detecting allowlist

### Integration Points
- `crates/paladin-llm/src/openai/adapter.rs` `OPENAI_DEFAULT_MAX_TOKENS` (4096);
  `crates/paladin-core/src/platform/container/prompt.rs` `PromptParameters::default()` (1000);
  `crates/paladin-llm/src/compat/engine.rs` `default_max_tokens` (None for compat presets)
- `src/application/services/run/resolver.rs` (`AssistantResolver`, `CodeWorkflowResolver::register`)
  and `src/application/services/parley/registry.rs` (`register`): graph registration points
- Real (non-test) `gpt-4` defaults: `crates/paladin-core/src/platform/container/paladin.rs`
  (`PaladinData` default model), `crates/paladin-memory/src/config/garrison.rs` (tokenizer
  default), `crates/doc-examples/src/support.rs`; rustdoc examples in `paladin-core`
  (`herald.rs`, `allowance.rs`, `cost.rs`)
- About 650 `"gpt-4"` literals in 126 `.rs` files at scout time, mostly test modules

</code_context>

<specifics>
## Specific Ideas

- The golden request test (success criterion 4) must show that with no policy and no floor set,
  request bytes are unchanged.
- Refusal errors should name both numbers and the config key to change, as the Phase 66 typed
  errors name `llm.openai.models.<id>.wire`.
- A boot failure under D-10 lists every unpriced node model for every graph in one error, not the
  first one found.

</specifics>

<deferred>
## Deferred Ideas

- Per-request or per-agent reasoning-budget policy on `LlmRequest` (a `paladin-ports` change): not
  taken (D-02).
- Changing or removing the compiled 4096 default, or making `PromptParameters::default()` carry no
  cap: not taken (D-06, D-07).
- A live probe of `gpt-4o`, `gpt-3.5-turbo` and `gpt-4-turbo` to seed them: not taken; they are
  swept instead (D-16).
- Numeric per-model floors and an effort-to-share advisory (REASON-11); opt-in retry with a larger
  budget (REASON-12): out by roadmap decision.

### Reviewed Todos (not folded)
`todo.match-phase` returned 40 keyword matches. Seven carry `resolves_phase: 67` and are folded
above. The other 33 are unrelated to this phase's scope (documentation currency, credential and
config hygiene, CI evidence, durable-runtime review findings, advisory alerts) and stay with the
phases that own them (68 to 71).

</deferred>

---

*Phase: 67-Model Registry, Pricing & Reasoning Budget*
*Context gathered: 2026-12-13*
