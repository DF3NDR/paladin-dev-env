# Phase 67: Model Registry, Pricing & Reasoning Budget - Research

**Researched:** 2026-12-13
**Domain:** Rust workspace hardening: a repo-wide retired-id sweep, an offline registry-membership gate, a pricing-coverage check for workflow graphs, and an operator reasoning-budget policy in `paladin-llm`
**Confidence:** HIGH for everything read from the code at HEAD `946f435`; MEDIUM for the recommended designs; vendor documentation claims are UNVERIFIED (see Open Questions)

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

The IDs below are Phase 67's own.

#### Carried forward (locked earlier, not re-decided)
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

#### Reasoning policy shape (REASON-08)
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

#### Default output caps (REASON-10, todo 2026-12-10)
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

#### Unpriced graph nodes (MODEL-04, MODEL-05)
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

#### Id sweep and membership (MODEL-01, MODEL-02, MODEL-03)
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

### Deferred Ideas (OUT OF SCOPE)
- Per-request or per-agent reasoning-budget policy on `LlmRequest` (a `paladin-ports` change): not
  taken (D-02).
- Changing or removing the compiled 4096 default, or making `PromptParameters::default()` carry no
  cap: not taken (D-06, D-07).
- A live probe of `gpt-4o`, `gpt-3.5-turbo` and `gpt-4-turbo` to seed them: not taken; they are
  swept instead (D-16).
- Numeric per-model floors and an effort-to-share advisory (REASON-11); opt-in retry with a larger
  budget (REASON-12): out by roadmap decision.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| MODEL-01 | No deprecated `gpt-4` id remains as a default or fixture in `crates/*/src`, `src/`, `crates/doc-examples` or `tests/` | Re-measured: 687 lines in 129 `.rs` files (115 lines / 36 files are non-test defaults and rustdoc); a blind replace is unsafe in at least 5 known places (Pitfalls 1-4); non-`.rs` files and k8s/config copies sit outside the literal scope (Open Question 3) |
| MODEL-02 | The thirteen illustrative `gpt-4` tokens in docs and examples, pricing-table key included, are replaced or flagged | All 13 still present at HEAD (list in "Sweep measurements"); the pricing key moved from line 445 to `configuration.md:516`; sentinel and `grove.md:944` need judgement, not a literal swap |
| MODEL-03 | A registry-membership check covers the remaining OpenAI ids | 22 seeded OpenAI rows; 140 unseeded id tokens in the scanned copyable set (120 once 14 embeddings and 6 dated snapshots are excluded) and 188 in non-test Rust (115 are `gpt-4`, counted under MODEL-01; 31 are embeddings; about 40 are real ids to replace or allowlist); gate pattern, fixture harness and allowlist format all exist |
| MODEL-04 | A graph with unpriced node models is reported at registration; the boot warning enumerates workflow assistants' node models | Registration points, enumeration seam (`WarGraphDoc` / `WarGraph::node_order`), the exact "Treasurer active" condition, and the finding that the shipped server registers no code graphs (Open Question 1) |
| MODEL-05 | The warn-once set is shared between boot and settle time through an additive `pub fn` in `paladin-llm` | `UnpricedModelWarnings` / `UNPRICED_MODEL_WARNINGS` at `pricing.rs:82-130`; capacity 256; semver evidence via `scripts/check-semver.sh` |
| REASON-08 | Operator reasoning-budget policy (`ignore`, `warn`, `refuse`, opt-in `raise`) with a no-op default | Single seam: the six `sampling::check_max_tokens` call sites; config plumbing through `LlmProviderConfig` / `ModelOverride` / `Layered` / ten adapter configs; golden-request conformance harness exists |
| REASON-09 | An empty completion caused by reasoning spending the budget reports the effort and `reasoning_tokens` | `response_guards::empty_payload` (Length arm) and its 14 call sites; `TokenUsage.reasoning_tokens` is already mapped by OpenAI chat, Responses, DeepSeek, Anthropic and the compat engine |
| REASON-10 | Docs explain the OpenAI compiled 4096 default and how to budget for reasoning models | `PromptItem` constructors default to 1000, so the 4096 applies only when a request carries no cap (`openai/adapter.rs:700`); measured facts available in 66-SEED-PROBE P-04/P-18; vendor quotes need a human checkpoint |
</phase_requirements>

## Project Constraints (from CLAUDE.md)

- TDD (Red-Green-Refactor); workspace line-coverage floor 82% (`cargo llvm-cov --fail-under-lines`); every public API needs a doc test.
- Dependencies flow inward only (core, then ports, then adapters). The reasoning policy lives in `paladin-llm` (adapter layer) and must not import the facade.
- Ubiquitous language: Treasurer, Garrison, Citadel and so on. `Entity<T>` is deliberately generic; "node" means only a WarGraph/Campaign vertex (ADR-0060), so a workflow graph's node models are legitimately "node models".
- Before committing a parent task: `cargo test`, `cargo fmt --check`, `cargo clippy`, `make api-surface` (an intentional public-surface change is refreshed with `make api-surface-update` plus a CHANGELOG entry); conventional commit; stop after each major task.
- `make security` (cargo-audit + cargo-deny) and `cargo clippy -- -D warnings` on new code, plus the manual credential-handling review in `security.instructions.md`. Do not reintroduce Snyk; CodeQL is advisory only.
- No `unwrap()`/`expect()`/`panic!` in library code; prefer borrowing; lazy iterators.
- Security review items that apply here: redact before truncating anything embedded in an error or log; no log line interpolates a key; model ids that originate from stored assistants are caller-supplied text (escape them as `unpriced_model_warning_line` does).

## Summary

Phase 67 is mostly wiring and sweeping, not new technology, and it adds **no external packages**. The code already contains every seam the phase needs: one function that gates the effective output cap in all six request builders (`sampling::check_max_tokens`), a metadata-recording struct (`RequestNotes`), a per-adapter warn-once log pattern (`SubstitutionLog`), a cross-provider golden-body conformance harness (`tests/golden/reasoning_unset/*.json`), an offline gate script with a fixture-driven self-test (`scripts/check-doc-models.sh` plus `tests/scripts/check-doc-models_test.sh`), and a boot-time unpriced-model scan (`run_api_wiring.rs`). The work is to extend each, in the order the roadmap implies.

Seven findings change how CONTEXT.md's decisions can be implemented, and the planner must read them before writing plans (details under "Answers to the questions CONTEXT.md handed to research"): (1) Treasurer admission does **not** depend on the output cap, so D-04 has no trigger as written; (2) the shipped server registers **no** code workflow graphs, so D-10 has no trigger in shipped wiring; (3) `ModelProfile.reasoning` is `false` for **all 22** seeded OpenAI rows, so a policy keyed on it would never fire for the OpenAI models REASON-10 documents; (4) z.ai **does** report reasoning tokens on the measured success path, contrary to the CONTEXT wording; (5) the 4096 default is reached only when a request carries no cap, because every `PromptItem` constructor defaults to 1000; (6) the `gpt-4` tokenizer default is a tiktoken name, and swapping it changes the encoding; (7) the non-test Rust scan hits functional lists (`VISION_MODELS`, `RESPONSES_ONLY_MODELS`) that must stay as they are.

**Primary recommendation:** Build the policy as one pure module in `paladin-llm` called at the six `check_max_tokens` seams (not a decorator, because only the adapter knows the wire-specific effective cap), key "reasons" on `profile.reasoning || effort is Supported`, use the existing `LlmError::UnsupportedParameter` for refusals (no `paladin-ports` change), extend the existing gate script and fixture harness for membership, and implement D-09 through a new default method on `AllowanceAdmissionPort` plus a `WarGraph` node-model enumerator; treat D-04 as closed with no trigger and D-10 as a generic seam with a documented empty production input, unless the user decides otherwise (Open Questions 1 and 2).

## Answers to the questions CONTEXT.md handed to research

### Q1. D-04: does Treasurer admission depend on the output cap (`max_tokens`)?

**No. D-04 has no trigger as written.** [VERIFIED: codebase]

- Admission takes `(subject, run_id, model)` only: `AllowanceAdmissionPort::admit_for_model(&self, subject, run_id, model: &str)` (`crates/paladin-ports/src/input/allowance_admission_port.rs`, `admit_for_model` signature), implemented by `Treasurer::admit_for_model` (`src/application/services/treasurer/mod.rs:623-629`) which calls `admit_inner(subject, run_id, Some(model))`. No request, no cap.
- The figure it derives is a **run-level total**, not a per-call cap: `derive_from` (`src/application/services/treasurer/derive.rs:118-188`) computes `floor(remaining_nanos * 1_000_000 / dearest_price)` tokens and returns `DerivedTokenBudget`. `grep -n max_tokens src/application/services/treasurer/*.rs` returns only `derive_max_tokens` (a function name) and its tests.
- That total is enforced after the fact: `TokenBudget::after_model` compares `cumulative_tokens` after each response (`src/application/services/paladin/middleware/limits.rs`, docs at lines 141-192) and "the only overshoot is the one response the cutoff observes (the cutoff compares after a response completes, strictly `>`)" (`derive.rs:17-20`).
- Nothing in `src/` sets a per-call `max_tokens` from the derived budget, and `paladin-llm` has no access to it: `LlmRequest` (`crates/paladin-ports/src/output/llm_port.rs:1285-1323`) carries no scope, allowance or budget field, and D-02 forbids adding one.

Consequence: a raised cap cannot make an admission "stale", because admission never read the cap. What `raise` can change is the size of the single response that may overshoot the derived budget: from the original cap to the floor. That bound is already the documented overshoot rule. **Recommendation:** close D-04 in the plan as "no trigger; nothing to implement", state the overshoot bound in `docs/src/architecture/treasurer.md` and the budgeting docs, and do not add a typed error for it. If the user wants a hard guard, it belongs in the application layer (`PaladinExecutionService` holds `derived_token_budget` and `cumulative_tokens`) as a pre-call clamp or refusal, which is a separate design and plan (Open Question 2).

### Q2. D-16 and the folded todos: re-measured counts

HEAD is `946f435`. Commit `9eba21d9b` is not in this repository, so the old figures cannot be recomputed there; the old "643 sites in 126 `.rs` files" matches today's **quoted `"gpt-4"` anywhere in `.rs`** metric (650 lines in the same 126 files, +7). [VERIFIED: codebase grep]

| What | HEAD count | Command |
|------|-----------|---------|
| MODEL-01 literal scope (exact token `gpt-4`, `.rs`, `src/`, `tests/`, `crates/*/src`, `crates/doc-examples`) | **687 lines, 129 files** | `git ls-files '*.rs' \| grep -E '^(src/\|tests/\|crates/[^/]+/src/\|crates/doc-examples/)' \| xargs rg -c -P 'gpt-4(?![A-Za-z0-9._-])'` then sum |
| of which non-test (defaults, rustdoc, doc comments) | **115 lines, 36 files** (1 in `crates/doc-examples`) | classify by cutting each file at `#[cfg(test)]` followed by `mod` (see Pitfall 9) |
| of which test code | 572 lines | remainder; `tests/` alone is 106 lines in 40 files |
| Old-metric comparison: quoted `"gpt-4"`, all `.rs` | 650 lines, 126 files | `git ls-files '*.rs' \| xargs rg -c '"gpt-4"'` |
| Any substring `gpt-4` in `.rs` (includes `gpt-4o`, `-turbo`) | 924 lines, 180 files | `rg -c -F gpt-4` |
| Thirteen illustrative tokens (README, `docs/src`, `examples`, excluding `mock-gpt-4`) | **13, unchanged** | `rg -c -P '(?<!mock-)gpt-4(?![A-Za-z0-9._-])' README.md docs/src examples` |
| Unseeded OpenAI-shaped tokens in the scanned copyable set | **140** (`gpt-4o` 72, `gpt-3.5-turbo` 18, `gpt-4` 13, `gpt-5-pro` 8, embeddings 14, `gpt-4-turbo` 4, dated snapshots 6, `gpt-4-32k` 2, `gpt-4-vision-preview` 2, `gpt-4-invalid` 1 ...) | script in the Wave 0 list; regex in "Membership rule" |
| Unseeded tokens in non-test Rust | **188** in 53 files (`gpt-4` 115, `gpt-4o` 19, embeddings 31, `gpt-3.5-turbo` 7, `gpt-5-pro` 4 ...) | same |

The old "about 75" figure (`gpt-4o` 66, `gpt-3.5-turbo` 6, `gpt-4-turbo` 3) is now **72 / 18 / 4** for those three ids alone, so size the replacement as roughly **120 real ids** in copyable material once embeddings (14) and dated snapshots of seeded ids (6) are excluded, plus roughly **40** in non-test Rust once the 115 `gpt-4` tokens (counted under MODEL-01) and the 31 embedding tokens are removed from the 188 (the remainder is `gpt-4o` 19, `gpt-3.5-turbo` 7, `gpt-5-pro` 4, `gpt-4-turbo*` 3, `gpt-4-vision*` 3 and a few deliberate lookalikes in rustdoc about the dated-snapshot rule, such as `gpt-5.5-pro-20260423`, which need allowlist entries). Several of those 40 sit in functional lists that must not change (Pitfall 2).

The thirteen at HEAD: `grove.md:944`, `cli-setup-check.md:106,281`, `cli-usage.md:234`, `cli-onboarding.md:102,118`, `configuration.md:516` (the pricing key, moved from 445), `troubleshooting.md:290`, `paladin_full_config.yaml:63,263`, `basic_paladin.yaml:40`, `advanced_paladin.yaml:42`, `sentinel.md:877` (allowlisted).

### Q3. Which adapters carry a reasoning profile, and should any be excluded?

Seeded rows by `reasoning` flag and effort data (after resolving helper builders such as `glm_measured()`): [VERIFIED: `registry/seeded.rs`]

| Provider | rows | `reasoning = true` | rows with effort data |
|----------|------|--------------------|-----------------------|
| OpenAI | 22 | **0** (all `false`; the file header says Chat Completions never returns reasoning text) | 20 |
| Anthropic | 11 | 2 | 11 |
| DeepSeek | 2 | 2 | 2 |
| Kimi | 2 | 2 | 2 |
| Qwen | 13 | 9 | 13 |
| Grok | 6 | 5 | 5 |
| Gemini | 12 | 12 | 12 |
| Z.ai | 5 | 5 | 5 |

`ModelProfile::reasoning` is documented as "whether the default call returned reasoning text", and effort admission "never consults it" (`crates/paladin-ports/src/output/model_profile.rs:963-967`). So D-01's "a model whose profile says it reasons" needs a definition. **Recommended signal:** `profile.reasoning || matches!(profile.effort, EffortSupport::Supported(_))`, both read from the profile the adapter already resolved (seeded data overlaid with the operator's `ModelOverride`, including its existing `reasoning` and `effort` fields). With `reasoning` alone, the policy would never fire for `o3`, any `gpt-5.x` or any pro-tier id, which is precisely the case REASON-10 documents. A model nobody has measured (`Unmeasured`, `reasoning false`, for example `gpt-4o-mini`) is not covered until the operator declares it with the existing `reasoning: true` or `effort` override; document that.

**Cover all ten adapters through one helper; exclude only what has no `check_max_tokens` seam.** The six call sites are `openai/adapter.rs:701`, `openai/responses/request.rs:230`, `deepseek/adapter.rs:709`, `anthropic/adapter.rs:531`, `gemini/adapter.rs:647` and `compat/engine.rs:846`; the compat engine alone serves Kimi, Qwen, Grok, Z.ai, Ollama and OpenAI-compatible. No capability reason to exclude an adapter was found. Out of scope by construction (they never call `check_max_tokens`): the vision paths (`openai/vision.rs`, `anthropic/vision.rs`) and the embedding adapters. State that in the docs. Two interactions to design for:
- **Responses wire:** it sends a cap only when the request sets one (66 D-20), so with no cap there is nothing "below the floor"; the policy must treat an absent cap as "does not fire" on every wire (the vendor's own default applies).
- **Anthropic:** a cap is always sent (4096 compiled default, `anthropic/adapter.rs` tests at `:2947`, `:4261`); `reasoning::judge` already refuses a `Budget(n) >= max_tokens`, and the Anthropic suite has a test named `a_budget_that_leaves_no_output_room_is_refused_and_never_raises_max_tokens`, which is the precedent the policy extends. Gemini's treatment of thinking tokens against its output cap was not checked here; the shared helper does not depend on it.

### Q4. D-13: the exact condition `unpriced_reachable_models` uses for "Treasurer active"

The pure function takes two booleans, `treasurer_configured` and `has_ceiling`, and returns an empty list unless both are true (`src/infrastructure/web/run_api_wiring.rs:781-797`). The **only production caller passes the literals `true, true`** (`run_api_wiring.rs:1266-1274`), and it sits in the `else` arm of `if treasurer_config.allowance.is_empty() { None } else { ... }` (`run_api_wiring.rs:1233`). So in production "Treasurer active" means exactly: **the run store is enabled and `treasurer.allowance` has at least one entry**. `has_ceiling` is never `false` outside the unit test (`run_api_wiring.rs:2017`). It is a boot-wide, coarse condition: whether a *given principal* has a ceiling is decided later, per request, by `Treasurer::evaluate(subject)` ("a principal with no ceiling is admitted with no budget and no ledger read", `derive.rs:66-67`). A run-store-disabled boot returns early (`run_api_wiring.rs:1080-1088`) and scans nothing.

The "reachable" set at boot is the model of every code-registered agent plus every agent-kind version of every stored assistant (`run_api_wiring.rs:1258-1265`, `scan_stored_agent_models` at `:877`). Workflow-kind versions are skipped (`collect_agent_version_models` filters `AssistantKind::Agent`, `:949`).

### Additional findings that change implementation

1. **The shipped server registers no code workflow graphs** [VERIFIED: codebase]. `paladin-server` states it "registers no `WarGraph`s (ADR-0039)" (`src/bin/paladin-server.rs:653-654`); the run resolver is `ChainedResolver(StoredAssistantResolver, CodeAgentResolver)` (`run_api_wiring.rs:1146-1156`), and `build_run_api*` takes an `AgentRegistry`, not graphs. `CodeWorkflowResolver` and `GraphRegistry` are used only by tests and library embedders. D-10 therefore has no production trigger until some input carries code graphs (Open Question 1).
2. **`PromptItem` constructors default to `max_tokens: Some(1000)`** (`crates/paladin-core/src/platform/container/prompt.rs:149-159, 207, 224`). The OpenAI chat wire resolves `params.max_tokens.or(self.config.max_tokens)` (`openai/adapter.rs:700`), so 4096 applies only when a caller builds a request whose parameters carry `max_tokens: None`. REASON-10 must say this precisely.
3. **z.ai reports reasoning tokens** on the measured success path: "the usage run reports reasoning tokens for all five" (reasoning 46, 27, 290, 56, 236 against completion 49, 30, 293, 59, 240; `65-SEED-PROBE.md` lines 385-395, run 2026-12-09). The compat engine maps `completion_tokens_details.reasoning_tokens` (`compat/engine.rs:973-974`). Whether z.ai reports it on a `finish_reason=length` empty body was never captured. The "not reported" wording must therefore key on `usage.reasoning_tokens == None`, never on the provider name.
4. **Framework-internal calls carry small explicit caps**: `prompt_generation_service.rs:138` (500) and `temperature_service.rs:152` (500, with a hard-coded `"gpt-4"` model at `:142`). A configured floor with `refuse` will refuse these too; say so in the docs.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Reasoning-budget policy decision (ignore / warn / refuse / raise) | Adapter layer (`paladin-llm`) | Config layer (`LlmProviderConfig`, `ModelOverride`) | Only the adapter knows the effective cap (explicit, config default, or none on the Responses wire) and the resolved profile; `paladin-ports` stays untouched (D-02) |
| Enriched `EmptyCompletion` detail | Adapter layer (`response_guards`) | Port error type (`LlmError`, unchanged: `detail` is a `String`) | The guard already builds the payload and sits next to the usage mapping |
| Warn-once set shared boot and settle | `paladin-llm::pricing` (additive `pub fn`) | Facade boot wiring (`run_api_wiring.rs`) | The set is a process-wide static in `paladin-llm`; the facade calls it (MODEL-05) |
| Workflow node-model enumeration | `paladin-battalion` (`WarGraph` / `WarGraphDoc`) | Facade resolvers | The graph owns its nodes; recursion into `NodeSpec::Battalion` belongs next to the type |
| Pricing coverage at admission for workflows | Application layer (`RunSubmissionService` + `Treasurer`) | Ports (`AllowanceAdmissionPort`, default method) | Refusal lives in the application layer, not the adapter (66 D-05) |
| Pricing coverage at assistant create/update (422) | Application layer (`AssistantService`) | HTTP layer (`paladin-web` `ApiError`) | Same layer rule; the controller only maps the typed error |
| Boot report / boot refusal | Facade wiring (`build_run_api_with_engine_port`) | `paladin-llm` warn-once set | Boot is composition-root work |
| Registry-membership gate | Offline script (`scripts/`) | `make check-gates`, `ci.yml` | Same tier as `check-doc-models.sh`; reads `seeded.rs` as text |
| Budgeting documentation | `docs/src` | Rustdoc, MIGRATION, CHANGELOG | Vendor figures need a human checkpoint (D-08) |

## Standard Stack

No new libraries. Everything is the existing workspace stack. [VERIFIED: Cargo.toml, Cargo.lock]

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `paladin-llm` | 0.11.1 (workspace) | Adapters, registry, pricing decorator, config layering | Where the policy, warn-once `pub fn` and enriched error live |
| `paladin-ports` | 0.11.1 | `LlmError`, `ModelProfile`, `AllowanceAdmissionPort`, `AssistantAdminError` | Reused as-is for the policy; one additive default method and one additive error variant for D-09/D-11 |
| `paladin-battalion` | 0.11.1 | `WarGraph`, `WarGraphDoc`, `NodeSpec` | Node-model enumeration |
| `paladin-ai` (facade crate, lib name `paladin`) | 0.11.1 | `run_api_wiring.rs`, `AssistantService`, `RunSubmissionService`, `Treasurer` | Boot, admission and create-time checks |
| `paladin-web` | 0.11.1 | `ApiError::model_unpriced`, assistant controller | 422 mapping |
| `thiserror`, `serde`, `log` | workspace | Errors, config, warn lines | Existing conventions |
| `tiktoken-rs` | 0.6.0 (locked) | Garrison tokenizer | Mapping `gpt-4o-` prefix to `o200k_base` verified in the local registry source; see Pitfall 3 |

### Supporting
| Tool | Version | Purpose | When to Use |
|------|---------|---------|-------------|
| Python 3 (stdlib only, run with `-I`) | 3.13.18 here | Gate scanner, as `check-doc-models.sh` already embeds | Membership gate |
| `cargo-semver-checks` | 0.50.0 here | Evidence for the additive `pub fn` | `scripts/check-semver.sh --package paladin-llm` (and each other crate that gains public items) |
| `shellcheck` | present | Lints the gate script (`lint-shell`) | Before committing the script |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| In-adapter policy at `check_max_tokens` | A `ReasoningBudgetLlmAdapter` decorator composed like `with_pricing` | A decorator gives a structural "no layer when unset" no-op, but it cannot see the adapter's wire-specific default cap (4096 on chat, none on Responses) or the resolved profile without duplicating `wire_for`/layering; rejected |
| `LlmError::UnsupportedParameter` for refusals | A new `LlmError` variant | A variant is a `paladin-ports` change that D-02 rules out for the setting and adds MIGRATION/semver-allowlist work; `UnsupportedParameter { param: "max_tokens", ... }` already names provider, model, value and a reason, and `reasoning::judge` already uses it for the budget-versus-cap refusal |
| Extending `check-doc-models.sh` | A sibling script | Extending reuses the allowlist, the stale-entry detection, the zero-files failure and the fixture harness; recommended |

**Installation:** none.

**Version verification:** no package is added or upgraded; `tiktoken-rs` 0.6.0 is the locked version (`Cargo.lock`).

## Package Legitimacy Audit

This phase installs no external packages. The audit is therefore empty by construction.

| Package | Registry | Age | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----|-----------|-------------|---------|-------------|
| (none) | - | - | - | - | - | - |

**Packages removed due to [SLOP] verdict:** none
**Packages flagged as suspicious [SUS]:** none

## Architecture Patterns

### System Architecture Diagram

```
                       OPERATOR CONFIG (YAML / env)
  llm.<provider>.{policy, floor}   llm.<provider>.models.<id>.{policy, floor}   treasurer.pricing
        |                                   |                                         |
        v                                   v                                         v
  LlmProviderConfig --layers.rs--> Layered --bridge.rs--> <Adapter>Config      PriceTable (Treasurer)
  (validate at load: policy enum, floor >= 1)                                          |
                                                                                       |
 REASONING BUDGET (REASON-08/09/10)                                                    |
 LlmRequest --> adapter.build_request                                                  |
                  | effective cap = params.max_tokens or adapter default (None on Responses)
                  | profile = seeded + ModelOverride (wire-masked)
                  v
              sampling::check_max_tokens (existing: profile max)
                  v
              reasoning_budget::judge(policy, floor, profile, cap)   <-- NEW pure fn
                  |-- ignore / no floor / cap >= floor / model does not reason --> Pass (body unchanged)
                  |-- warn  --> log once per (model, cap), Pass
                  |-- refuse--> Err(UnsupportedParameter{max_tokens,...})  (before HTTP, before retry loop)
                  '-- raise --> cap := floor, log, RequestNotes{requested, effective} -> response metadata
                  v
              HTTP --> response --> classify_completion(.., CompletionFacts{effort, cap, usage})
                                         '-- Length + empty --> EmptyCompletion{detail: effort, reasoning_tokens/cap}

 PRICING COVERAGE (MODEL-04/05)
  stored workflow create/update --> AssistantService --> Validated::Workflow(graph) --> graph.node_models()
        | Treasurer active & any model unpriced ----> AssistantAdminError::ModelUnpriced --> 422 model_unpriced
        '-- otherwise ---------------------------------> report via shared warn-once pub fn
  POST /runs, fork, schedule fire --> RunSubmissionService.admit_and_persist
        '-- Runnable::Workflow(graph) --> admit_for_models(subject, run_id, graph models)
              ceiling applies & unpriced --> RunSubmissionError::ModelUnpriced (422)   [D-12]
  boot (allowance non-empty) --> scan stored versions (agent AND workflow kinds) + code graphs
        |-- stored unpriced  --> warn lines (shared warn-once set), boot continues   [D-12]
        '-- code-graph unpriced --> Err listing every model per graph, server refuses to start   [D-10]
  settle time (paladin-llm PricingLlmAdapter::price_or_warn) --> same warn-once set (MODEL-05)

 ID GATE (MODEL-01/02/03)
  registry/seeded.rs --parse "model:" rows--> seeded ids --+
  README, docs/src, examples, non-test Rust --scan--------->+--> OpenAI-shaped id not seeded? --> FAIL
                                                             |    retired id (gpt-4)? --> FAIL
  tests/scripts/fixtures/check-doc-models/<case>/ (planted id) proves the red path
```

### Recommended Project Structure

```
crates/paladin-llm/src/
├── reasoning_budget.rs        # NEW: ReasoningBudgetPolicy, settings, pure judge(), warn-once log
├── response_guards.rs         # EDIT: CompletionFacts + enriched Length payload
├── pricing.rs                 # EDIT: one additive `pub fn` over UNPRICED_MODEL_WARNINGS
├── sampling.rs                # EDIT: RequestNotes gains the raise keys; METADATA_KEY consts
├── registry/mod.rs            # EDIT: ModelOverride gains the two additive fields (+validate)
├── config/{llm,layers,bridge}.rs  # EDIT: provider-level keys, layering, validation, plumbing
└── {openai,deepseek,anthropic,gemini,compat}/…  # EDIT: call the helper at the six seams
crates/paladin-battalion/src/engine/{graph,graph_doc}.rs  # EDIT: node-model enumeration
crates/paladin-ports/src/input/{allowance_admission_port,assistant_admin_port}.rs  # additive
src/application/services/{treasurer,run,assistant}/…       # admission + create-time checks
src/infrastructure/web/run_api_wiring.rs                   # boot enumeration, boot refusal, new line text
crates/paladin-web/src/{error,assistant_controller}.rs     # 422 mapping
scripts/check-doc-models.sh, tests/scripts/…               # membership rule + fixtures
docs/src/…, MIGRATION.md, CHANGELOG.md, config.example.yml # docs and contract rows
```

### Pattern 1: One pure budget judge, called where the cap is already judged
**What:** a crate-private function in a new `reasoning_budget` module that takes the resolved settings (policy, optional floor), the profile and the effective cap and returns a verdict; each of the six request builders calls it directly after `check_max_tokens`.
**When to use:** every request that reaches an adapter's request builder (buffered and streamed share the builder, so both are covered).
**Rules the planner should pin with tests:**
- Fires only when a floor is set, the cap is `Some(c)` with `c < floor`, and the model "reasons" (`profile.reasoning || effort Supported`).
- Precedence per field: per-model override, then provider block, then default (`ignore`, no floor).
- Order: policy first, then `check_max_tokens`, so a raised cap is still held to the profile's `max_output_tokens`; validate at config load that a floor above a known profile maximum is flagged, otherwise `raise` produces a refusal that blames `max_tokens` the caller never set.
- `refuse` returns `LlmError::unsupported_parameter("max_tokens", cap, provider, model, reason)` where `reason` names the effective cap, the floor and the exact key (`llm.<provider>.models.<id>.<floor key>` or the provider-level key, whichever supplied the floor), exactly as `reasoning::judge` names `llm.<provider>.reasoning_effort`. `UnsupportedParameter` is `Permanent` and is raised before the retry loop.
- `warn` logs once per `(model, cap)` per adapter instance using the `SubstitutionLog` pattern (bounded `HashSet`, `target: "paladin::reasoning"`).
- `raise` writes two metadata keys through `RequestNotes::into_metadata` (new `pub const` names beside `PARAMS_OMITTED_METADATA_KEY`) and logs once per `(model, requested, effective)`.
**Example:**
```rust
// Source: crates/paladin-llm/src/openai/adapter.rs:700-701 (existing seam this extends)
let max_tokens = params.max_tokens.or(self.config.max_tokens);
sampling::check_max_tokens(OPENAI_PROVIDER, &request.model, &profile, max_tokens)?;
// NEW, same place in each of the six builders:
let budget = reasoning_budget::judge(&self.budget_settings, OPENAI_PROVIDER, &request.model, &profile, max_tokens)?;
let max_tokens = budget.effective_cap(max_tokens); // unchanged unless policy == raise
```

### Pattern 2: Config plumbing follows `reasoning_effort` / `reasoning_fallback`
The two provider-level reasoning keys travel `LlmProviderConfig` (`config/llm.rs:29-96`, with a hand-written `Debug` and `new()` that must list the new fields) to `Layered` (`config/layers.rs:216-218, 569-570`) to the ten adapter configs (`openai`, `deepseek`, `anthropic`, `gemini`, `kimi`, `qwen`, `zai`, `grok`, `ollama`, `openai_compatible`; each declares `pub reasoning_fallback`) through `config/bridge.rs` (each constructor copies `reasoning_effort`/`reasoning_fallback`, for example `bridge.rs:171-172`). The per-model part rides the existing `model_overrides: BTreeMap<String, ModelOverride>` that every adapter already holds. Validation at load follows `layers.rs:509-558` (collect `problems`, name the full key path); `ModelOverride::validate()` is the place for "floor >= 1". The policy and floor apply to **every** provider, so unlike `wire`/`timeout_seconds` they need no "only the openai provider" refusal. Recommended key names, matching the flat house style: `reasoning_budget_policy` and `min_output_tokens` at both levels (final names are Claude's Discretion).
**Do not** put the fields on `ModelProfile` (a `paladin-ports` change). Like `wire`, they are not profile fields, so `ModelOverride::apply_to` ignores them.

### Pattern 3: Enrich the Length payload with a facts struct
`classify_completion` (`response_guards.rs:57-88`) has no usage, effort or cap today. Add a crate-private `CompletionFacts<'a> { effort: Option<String>, output_cap: Option<u32>, reasoning_tokens: Option<u32> }` argument (also taken by `StreamCompletion::finish`). Only the `FinishReason::Length` arm changes, keeping the existing sentence so existing assertions that the Length detail contains `max_tokens` still pass (`response_guards.rs:229-241`, `anthropic/adapter.rs:2066`, `gemini/adapter.rs:2776` and others); the non-length arm must keep **not** containing `max_tokens` (`response_guards.rs:239, 258`, `zai/adapter.rs:1100`). Suggested text: `finish_reason=length with empty content (N raw chars) -- reasoning likely consumed the entire max_tokens budget (effort: high; reasoning_tokens: 4096 of max_tokens 4096); retry with a larger max_tokens`, with `effort: not set (vendor default)`, `reasoning_tokens: not reported` and `max_tokens: none sent` for the absent cases. The call sites are the 14 `classify_completion` / `completion.finish` callers: OpenAI chat (`adapter.rs:1135, 1253`), Responses (`responses/mod.rs:381`, `responses/stream.rs:318`), DeepSeek (`adapter.rs:1125, 1271`), Anthropic (`:653, :1070`), compat engine (`engine.rs:1321, 1540`), Gemini (`:789` and its stream loop). `usage` is already in scope at each (it feeds `bill`), the effort in force is `reasoning::in_force(...)`, and the cap is the same expression the request builder used. `detail` stays a `String`, so `paladin-ports` is untouched. Redaction: the new text names effort and integers only, never a body or key.

### Pattern 4: Shared warn-once as one additive `pub fn`
Expose a single function in `paladin_llm::pricing` over `UNPRICED_MODEL_WARNINGS` (for example `pub fn first_unpriced_model_warning(model: &str) -> bool`, true exactly once per model per process). The facade boot report calls it before logging each line; `price_or_warn` keeps calling the same set. Document that it shares the 256-name capacity (`pricing.rs:80`) with settle time, so boot enumeration of many distinct names can suppress later settle-time warnings; stored models are caller-supplied, so keep the existing `escape_debug` on the boot line. Review evidence: `scripts/check-semver.sh --package paladin-llm` (package name `paladin-llm`, lockstep baseline 0.11.1); `make api-surface` will not see it.

### Pattern 5: Workflow node models and admission (MODEL-04, D-09..D-14)
- **Enumeration:** add a node-model enumerator on `WarGraph` (walk `node_order()` and `node(id)`, take `NodeSpec::Paladin { paladin, .. }` and `paladin.data.model`, recurse into `NodeSpec::Battalion { graph, .. }`; `Function` nodes are opaque and `Gate` has no model) and one on `WarGraphDoc` for the boot scan of stored versions (`nodes[].paladin.model`, recursing `nodes[].workflow.graph`; the document form cannot contain a `function` node, `graph_doc.rs:270-330`). Both are additive public items in a published crate (`paladin-battalion`), so run `scripts/check-semver.sh` for it too.
- **Boot:** extend `scan_stored_agent_models` / `collect_agent_version_models` (`run_api_wiring.rs:877-967`) to also read workflow-kind versions; the new line text replaces "workflow assistants are not refused" and the "graph-node models ... not checked" clause (`:806-817`; the test at `:2061-2068` asserts the old text). Keep `unpriced_reachable_models` as the pure, table-tested filter; D-09's "refuse" is a separate admission-time behaviour, so the boot function stays report-only except for D-10.
- **Admission (D-12):** `admit_and_persist` takes `model: Option<&str>` (`submission.rs:492`) and `submit` derives it only for `Runnable::Agent` (`:620-624`); fork passes `None` (`:798`). Add a default method on `AllowanceAdmissionPort`, for example `admit_for_models(subject, run_id, models: &[String])`, defaulting to `admit` (like `admit_for_model`'s default) and overridden by `Treasurer` to refuse `AdmissionError::ModelUnpriced` when the principal has a ceiling and any model lacks a row, with **no derived budget** (engine nodes are guarded per superstep). This keeps the "principal with no ceiling is unaffected" rule that agent-kind runs already follow. Fork and schedule-fired runs must take the same path (fork resolves the run's frozen assistant first).
- **Create/update (D-11):** `AssistantService` holds no price table today (`service.rs:61-83`); add an optional guard set only when the Treasurer is built (`run_api_wiring.rs:1233`), run after `validator.validate` returns `Validated::Workflow(graph)`, and return a new additive `AssistantAdminError::ModelUnpriced { models }` (the enum is `#[non_exhaustive]`), mapped in `paladin-web/src/assistant_controller.rs:274-295` to `ApiError::model_unpriced`, whose `details` today is exactly `{ "model": <name> }` (`error.rs:208-218`); a multi-model refusal needs a `models` list, so decide the details shape and regenerate the OpenAPI baseline (`UPDATE_OPENAPI=1`, Pitfall 7).
- **Boot refusal (D-10):** see Open Question 1.
- **Listing method:** a default `AssistantResolver` method returning workflow-kind node models per assistant id (default empty, so no implementor breaks) is an additive trait change that **will** show in `.project/current-exports.txt` (`AssistantResolver` and its implementors are in the baseline): run `make api-surface-update` and add a CHANGELOG entry. For stored assistants the paged repository scan already used at boot is the better source; the resolver method is needed for `CodeWorkflowResolver` and `ChainedResolver` aggregation.
- **Docs and contract rows to rewrite:** `docs/src/architecture/treasurer.md:106-113`, `docs/src/getting-started/configuration.md:559-570` ("known, open gap (`.planning/WINDOWS.md` row 67)" and "until Phase 67"), `docs/src/user-guides/switching-providers.md:601`, `MIGRATION.md` M-B-32 and upgrade step 6 (`:158`, `:281`), new rows from M-B-74 in section 12.1 (behaviour) and 12.6 (HTTP), and close WINDOWS row 67 (G15).

### Pattern 6: Membership gate extends the existing script
Reuse `check-doc-models.sh` machinery (discovery, reason-required stale-detecting allowlist `path|substring|reason`, named zero-files failure, `OK:`/`FAIL:` summary). Add:
- **Seeded source:** parse `SeededProfile { model: "…" }` rows from `crates/paladin-llm/src/registry/seeded.rs` with a multi-line regex over the `pub(crate) static OPENAI` block (22 ids; verified extraction), a flag to point the scanner at a fixture copy, and a named failure when zero ids parse (mirror `ZERO_FILES`).
- **OpenAI-shaped token rule:** `gpt-<digit>…`, `chatgpt-…`, `o<1|3|4>[-mini|-pro|…]`, `text-davinci-…`, `davinci…`, `gpt-image-…`, `dall-e-…`, `whisper-1`, `chat-latest`; exclude `text-embedding-*` (embedding ids have no row in the profile registry: 14 copyable and 31 non-test Rust tokens), and treat `<seeded-id>-YYYY-MM-DD` as seeded, mirroring `pricing.rs::undated_snapshot` (6 copyable tokens). Confirm both exclusions with the user (Open Question 4).
- **Non-test Rust:** add `src/`, `crates/*/src` and `crates/doc-examples` to discovery; skip `tests.rs`, `*_tests.rs`, `crates/*/tests`, and everything from a `#[cfg(test)]` immediately followed by `mod` (Pitfall 9). Only flag ids inside string literals and doc/comment text; real functional lists need allowlist entries with reasons: `openai/vision.rs:160-166` (`VISION_MODELS`: `gpt-4o`, `gpt-4-vision-preview`, `gpt-4-turbo`, `gpt-4-turbo-2024-04-09`), `openai/wire.rs:34-35` (`gpt-5-pro`, deliberately unseeded, owner decision 2026-12-10), the rustdoc lines that deliberately show dated-snapshot lookalikes, and any doc line that deliberately names an unseeded id. (The CLI templates and the `gpt-4o` doc examples are real defaults and examples: replace them, do not allowlist them.)
- **Self-test:** new cases under `tests/scripts/fixtures/check-doc-models/<case>/` run by `tests/scripts/check-doc-models_test.sh` (it already runs failing cases first, then passing cases, then the real tree): a planted retired/unseeded OpenAI id goes red, seeded and embedding and dated-snapshot ids pass, an unparsable seeded file is the named failure. The real gate passes today (`OK: 184 file(s) scanned ... allowlisted: 1`) and the harness passes (8 assertions), so the baseline is green.

### Anti-Patterns to Avoid
- **A blind `sed` of `gpt-4` to `gpt-4o-mini`** across tests and defaults (Pitfalls 1-4).
- **Keying the policy on `profile.reasoning` alone** (never fires for OpenAI).
- **A new `LlmError` variant or an `LlmRequest` field** for the setting (violates D-02).
- **Raising a cap before `check_max_tokens`** and then letting the profile limit refuse a value the caller never wrote.
- **Writing a vendor figure into docs from memory** (D-08, ADR-0061).
- **A second list of seeded ids** in the gate (D-19: parse `seeded.rs`).
- **Deriving "Treasurer active" differently at admission and at boot** without saying so: boot is coarse (any allowance entry), admission is per principal.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Refusal before HTTP naming provider, model, value and fix | A new error type | `LlmError::unsupported_parameter(...)` as in `reasoning::judge` | Already `Permanent`, already redaction-safe, no ports change |
| Warn once per (model, value) per adapter | A new dedup structure | The `SubstitutionLog` shape in `reasoning.rs:190-238` (bounded set, `PoisonError::into_inner`) | Library code must not panic on a poisoned lock |
| Recording a substitution on the response | A bespoke metadata path | `RequestNotes` + `into_metadata` (`sampling.rs:370-405`) | One place stamps every adapter identically |
| Tracing graph nodes | A string search over documents | `WarGraph::node_order()` / `node()` and typed `WarGraphDoc` | Nested `workflow` nodes and registration order are already modelled |
| Price lookup | A second "is it priced" rule | `PriceTable::row` (exact, case-sensitive) | The boot warning, admission and dispatch must never disagree (`run_api_wiring.rs:773-780`) |
| Gate scaffolding | A new script | `check-doc-models.sh` plus its fixture harness | Allowlist, stale detection, zero-files failure and the red-path proof exist |
| Dated-snapshot normalisation | New string logic | `pricing.rs::undated_snapshot` / `priced_row_key` (crate-private; mirror the rule in the script) | One rule everywhere |
| Golden-body proof | A hand-written byte comparison | `ConformanceFixture::unset_reasoning_leaves_the_wire_body_unchanged` and `tests/golden/reasoning_unset/*.json` | 11 providers/wires already covered, with a bless switch |

**Key insight:** every piece of this phase has a sibling already in the tree. The risk is not missing machinery but drifting from it (a second price rule, a second seeded list, a second refusal shape).

## Runtime State Inventory

MODEL-01 and MODEL-02 are a string replacement, so the five categories are answered explicitly.

| Category | Items Found | Action Required |
|----------|-------------|------------------|
| Stored data | Stored assistants' `definition.body.model` (agent kind) and `nodes[].paladin.model` (workflow kind) in the run store (SQLite/Postgres) may carry `gpt-4` or other retired ids written by operators; Phase 67 does not rewrite them. Run rows and waypoints store frozen assistant refs, not model ids. Token-budget Garrison caches are keyed by text, not model | **None for this repo's code.** Document in MIGRATION that stored assistants naming an unseeded or unpriced model are listed at boot (D-12); do not migrate data. Code edit only |
| Live service config | `k8s/configmap.yaml:14` (`default_model: "gpt-4"`) and `k8s/server/secret.yaml.example:89` are copied into clusters; `scripts/sdk-smoke/smoke-config.yml:47` and `mock-llm.py:9,40,66` point at a mock | Outside the literal MODEL-01 path list but real defaults operators copy: sweep or allowlist with reasons (Open Question 3). The mock server's `gpt-4` is a stand-in for a mock, so it can stay with a reason |
| OS-registered state | None: no Task Scheduler, launchd, systemd or pm2 entry names a model id. `rg -l -P 'gpt-4(?![A-Za-z0-9._-])' docker .github Makefile Dockerfile* release.toml deny.toml` finds only `.github/copilot-instructions.md` (an agent-instruction file imported by `CLAUDE.md`, whose `config.yml` example shows `default_model: "gpt-4"`); it is not runtime state, but it is copyable text and the user may want it updated | None for runtime; optional doc edit |
| Secrets and env vars | None: no secret key or env var name embeds a model id (`APP_*`, `OPENAI_API_KEY` etc. are provider-named). `OPENAI_MODEL`-style env defaults would carry an id by value only | None |
| Build artifacts | `crates/paladin-web/openapi.json:3070` embeds the doc comment `LLM model identifier (e.g. "gpt-4")` taken from a `ToSchema` field doc; the drift test `openapi_matches_committed_baseline` fails until regenerated with `UPDATE_OPENAPI=1`. `insta` snapshots under `tests/cli/snapshots/*.snap` (4 files) contain the `[default: gpt-4]` string. `.project/current-exports.txt` changes with any public trait change | Regenerate openapi, edit or re-bless the snapshots in the same task as their source string; `make api-surface-update` for the trait method |

## Common Pitfalls

### Pitfall 1: A fixture that stood in for "an unseeded, unprofiled model" is silently upgraded
**What goes wrong:** `gpt-4` is unseeded (adapter-wide fallback profile); `gpt-4o-mini` is seeded (`temperature` 0..1, `stop` max 4, no penalties, window 128000, max output 16384, `reasoning false`). Tests that assert fallback-profile behaviour change meaning. Known cases: `window.rs:274-434` (a window table keyed `gpt-4` against `resolve_context_window`), `vision.rs:1371` (`assert!(!OpenAIAdapter::is_vision_model("gpt-4"))`, which would flip because `gpt-4o-mini` is in `VISION_MODELS`), and the 10 files holding both `gpt-4` and `gpt-4o-mini`.
**How to avoid:** sweep file by file with the suite running; for the few tests whose meaning needs an unseeded id, name one on purpose (D-17 lets tests do so) and keep it out of the membership scan. D-15 says "no synthetic test ids", so record each such test and its chosen id in the plan rather than inventing a constant (Open Question 5).
**Warning signs:** a test that passes only after its expected value was edited.

### Pitfall 2: Functional model lists are not examples
**What goes wrong:** the non-test scan finds ids inside `VISION_MODELS` (`vision.rs:160-166`), `RESPONSES_ONLY_MODELS` (`wire.rs:34-35`) and the paladin-content default `model: "gpt-3.5-turbo"` (`content_llm_analysis_service.rs:29`). Replacing the first two breaks vision routing and the Responses-only list.
**How to avoid:** allowlist the two lists with reasons; replace the content default (a real default, `gpt-4o-mini`) and fix its comment at `crates/doc-examples/src/content.rs:94`.

### Pitfall 3: The Garrison `tokenizer: "gpt-4"` default is a tiktoken name, not a model id
**What goes wrong:** `crates/paladin-memory/src/config/garrison.rs:35,106` and `config.test.yml:76` feed `tiktoken_rs::get_bpe_from_model`. In 0.6.0 `gpt-4` maps to `cl100k_base`; `gpt-4o-mini` maps through the `gpt-4o-` prefix to `o200k_base` (`tokenizer.rs` lines 37, 53-54 in the vendored crate). Counts change for every default Garrison, and tests with expected counts break. `gpt-5*` ids are **not** recognised by tiktoken-rs 0.6.0, so do not pick a `gpt-5` id here.
**How to avoid:** replace with `gpt-4o-mini` (the o200k encoding is the correct one for that model), re-derive expected counts, and add a MIGRATION behaviour row; or, if the user prefers zero count drift, keep it as an allowlisted tokenizer name (Open Question 6).

### Pitfall 4: Doc comments on schema types feed generated artifacts
**What goes wrong:** `agent_registry.rs:62`, `validator.rs:43` and `config/agents.rs:392` carry `(e.g. "gpt-4")` that reaches `crates/paladin-web/openapi.json:3070`. Editing the comment without regenerating fails `openapi_matches_committed_baseline`.
**How to avoid:** `UPDATE_OPENAPI=1 cargo test -p paladin-web openapi_matches_committed_baseline`, reviewed as part of the sweep task. Note `crates/paladin-web/tests/fixtures/openapi-v0.9.0.json` is a frozen historical baseline and stays.

### Pitfall 5: Semantics of "explicit `max_tokens` is never silently raised"
`raise` lifts an explicit cap too (D-03), so the guarantee is "opt-in, logged, recorded", not "never changed". Test both: with policy unset an explicit low cap is byte-identical; with `raise` set the log line and both metadata keys exist. The `PromptParameters::default()` cap of 1000 is an *explicit-looking* value on every default `PromptItem`, so `raise` and `refuse` will act on default agent calls whenever a floor above 1000 is set. That is by design; document it.

### Pitfall 6: Warn-once capacity and key mismatch
The set holds 256 names (`pricing.rs:80`). Boot enumerates requested ids; settle time warns on the **served** id, which may be a dated snapshot (`gpt-5.5-pro-2026-04-23`) with a different key than the requested `gpt-5.5-pro`, so one unpriced model can still log twice. Decide whether the new `pub fn` normalises with `undated_snapshot`; if not, say so in its rustdoc.

### Pitfall 7: OpenAPI and `paladin-web` contract for the 422
`ApiError::model_unpriced(model: &str)` emits `details: {"model": ...}` (`error.rs:208-218`); the OpenAPI golden test file lists it four times (`openapi_golden_v0_9.rs`). A multi-model refusal on assistant create changes the documented 422 body shape for `/assistants`. Regenerate the baseline and add the response to the route's documented responses.

### Pitfall 8: Boot condition drift
Boot's "Treasurer active" is `allowance` non-empty (coarse); admission refuses only a principal that has a ceiling. Do not make boot refuse workflow graphs "for principals without ceilings", and say so in the boot error text. The boot refusal (D-10) is a deployment-time blocker for a state that is harmless for uncapped principals; that is the cost D-09's reversibility note records.

### Pitfall 9: The `#[cfg(test)]` heuristic
Nine files in scope have a leading `#[cfg(test)]` on a non-module item (`deepseek/adapter.rs:46`, `src/bin/paladin-server.rs:674`, `agent_host.rs:144`, `cadence.rs:389`, `parse.rs:266` ...). Cutting at the first `#[cfg(test)]` hides real code after it. Cut only at `#[cfg(test)]` immediately followed (skipping other attributes) by `mod <name> {` or `mod <name>;`; the counts in this document use that rule.

### Pitfall 10: Floor above the model's maximum
A floor larger than `profile.max_output_tokens` can never be satisfied: `refuse` refuses every call and `raise` hits `check_max_tokens`. Flag it at config load when the profile is known, or at least produce a message that names both numbers and both keys.

### Pitfall 11: Existing negative assertions about `max_tokens` text
Seven-plus tests assert the Length detail contains `max_tokens` and the non-Length detail does not. Enrich only the Length arm.

### Pitfall 12: Insta and golden updates
`tests/cli/help_output_test.rs:58` builds the `[default: gpt-4]` help text inside the test, and four `.snap` files hold it; `cargo-insta` is not installed here, so edit the snapshot files by hand or set `INSTA_UPDATE`, and review the diff. The OpenAI chat goldens (`tests/golden/openai_chat_requests/`) use `UPDATE_OPENAI_CHAT_GOLDEN=1` and must not be re-blessed to make a policy change pass.

## Code Examples

### Existing refusal shape the policy should mirror
```rust
// Source: crates/paladin-llm/src/reasoning.rs:473-480 (VERIFIED: codebase)
if let (ReasoningEffort::Budget(budget), Some(cap)) = (resolved.effective, max_tokens)
    && budget >= cap
{
    return Err(refuse(format!(
        "a reasoning budget must be below max_tokens ({cap}); the budget is {budget}. Raise \
         max_tokens above the budget or lower the budget"
    )));
}
```

### Existing metadata recording the raise keys should join
```rust
// Source: crates/paladin-llm/src/sampling.rs:370-405 (VERIFIED: codebase)
pub(crate) struct RequestNotes { pub params_omitted: Option<String>, /* ... */
    pub reasoning_requested: Option<String>, pub reasoning_effective: Option<String> }
// Add: max_tokens_requested / max_tokens_effective, stamped only when a raise happened,
// so an unset policy leaves the metadata exactly as it was.
```

### Existing golden-body proof the no-op default rides on
```rust
// Source: crates/paladin-llm/src/conformance.rs:2001-2042 (VERIFIED: codebase)
pub async fn unset_reasoning_leaves_the_wire_body_unchanged<F: ConformanceFixture>() {
    let request = request_for_model(F::default_model());
    let (raw_body, result) = send_capturing_raw::<F>(request, F::success_body()).await;
    // compares raw_body to tests/golden/reasoning_unset/<provider>.json
}
```

### Existing boot pure filter, to extend rather than replace
```rust
// Source: src/infrastructure/web/run_api_wiring.rs:781-797 (VERIFIED: codebase)
fn unpriced_reachable_models<'a>(treasurer_configured: bool, has_ceiling: bool,
    prices: &PriceTable, reachable: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    if !(treasurer_configured && has_ceiling) { return Vec::new(); }
    reachable.into_iter().filter(|m| prices.row(m).is_none())
        .map(str::to_owned).collect::<BTreeSet<_>>().into_iter().collect()
}
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Quickstart used `gpt-4` | `gpt-4o-mini` (seeded 2026-10-15) | Phase 58 gate (DF-18) | The retired id fails with `model_not_found`; the gate catches only the exact copyable form |
| Workflow assistants unrefused when unpriced | Refused at admission when a principal has a ceiling (this phase) | Phase 67, D-09 | Reverses Phase 55 D-07; needs MIGRATION row |
| Pro tier on Chat Completions | Responses wire (Phase 66) | 2026-12-10 | No cap is sent unless the request sets one |

**Deprecated/outdated in the repo:** `claude-3-5-sonnet-20241022` and `claude-3-opus` appear in docs and doc comments but are out of this phase's OpenAI-only membership scope; note them for a later pass.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | "Reasons" should be `profile.reasoning` OR effort `Supported`; CONTEXT only says "profile says it reasons" | Q3, Pattern 1 | If the user meant the literal `reasoning` flag, the policy never fires for OpenAI and REASON-10's docs would describe an inert protection |
| A2 | Absent cap means the policy does not fire (Responses wire, compat presets with no default) | Q3 | If `raise` should also supply a cap where none was sent, that is a new request change D-03 does not authorise |
| A3 | `UnsupportedParameter` is an acceptable "typed error" for refusals; no new variant | Pattern 1 | If a distinct variant is wanted, it is a `paladin-ports` change plus a MIGRATION 12.2 / semver-allowlist row |
| A4 | Embedding ids (`text-embedding-*`) and `<seeded>-YYYY-MM-DD` snapshots are outside the membership rule | Pattern 6 | If the user wants them gated, the seeded registry needs embedding rows or a second source, contradicting D-19 |
| A5 | Flat config keys `reasoning_budget_policy` and `min_output_tokens` | Pattern 2 | Naming only; Claude's Discretion |
| A6 | Replacing the Garrison tokenizer default with `gpt-4o-mini` is acceptable despite the encoding change | Pitfall 3 | Silent change of token counts for default Garrisons unless a MIGRATION row says so |
| A7 | Boot refusal (D-10) should be exercised through a generic code-graph seam even though shipped wiring has no code graphs | Open Question 1 | Dead code in production wiring if the user expected a live trigger |
| A8 | The facade crate's published name is `paladin-ai` and `paladin-llm`'s is `paladin-llm` | Pattern 4 | Wrong `--package` argument silently checks nothing (the script itself guards with a zero-check tripwire) |
| A9 | Gemini maps no `reasoning_tokens` today | Pattern 3 | If it does, the "not reported" arm is simply unused there; not verified file-by-file |

## Open Questions (RESOLVED)

Resolution record (planner revision, 2026-12-13). Q1, Q2, Q5 and Q6 were ruled by the user at
plan-phase (CONTEXT.md "Rulings after research"); Q7 is resolved by a blocking human checkpoint.
Q3 and Q4 had **no user ruling**: each is recorded below as a **planner decision taken from this
document's own recommendation**, so the user can see it and overrule it.

1. **D-10 has no production trigger. What should feed code-registered graphs into server boot?**
   - What we know: `paladin-server` registers no `WarGraph`s (ADR-0039, `paladin-server.rs:653-654`); `build_run_api*` builds `ChainedResolver(Stored, CodeAgent)` internally and accepts only an `AgentRegistry`; `CodeWorkflowResolver` and `GraphRegistry` are library/test types.
   - What's unclear: whether D-10 is meant to bind embedders who compose their own resolver, or whether the wiring should gain a code-graph input.
   - Recommendation: implement the check as a pure function plus a default-empty `AssistantResolver` listing method exercised with `CodeWorkflowResolver` in tests, document that the shipped server has none, and add the wiring input only if the user asks. Do **not** invent a new public server input unprompted.
   - **RESOLVED by D-20 (user ruling):** a tested seam, a pure check plus a default-empty `AssistantResolver::workflow_node_models`, exercised through `CodeWorkflowResolver`; no new public server input. Planned in 67-06 Task 2 (FA-67-09); documented in 67-16.

2. **D-04: close as "no trigger", or add an application-layer cap guard?**
   - What we know: see Q1; admission never reads the cap and the derived figure is a run-level total with a documented one-response overshoot.
   - Recommendation: close D-04 as not applicable and document the overshoot bound; offer the pre-call clamp in `PaladinExecutionService` as a separate future item.
   - **RESOLVED by the D-04 informational note (user ruling):** "D-04 has no trigger"; no guard is built. Recorded in 67-01 (truths and the `reasoning_budget.rs` module doc) and in the docs by 67-16 (`treasurer.md`) and 67-18 (`reasoning-effort.md`).

3. **Sweep scope beyond the literal path list.** Real defaults outside `crates/*/src`, `src/`, `crates/doc-examples`, `tests/`: `k8s/configmap.yaml:14`, `k8s/server/secret.yaml.example:89`, `config.test.yml:19,76`, `config.example.yml:336` (a commented pricing key), `tests/fixtures/config/config.example.full.yml:321`, `scripts/sdk-smoke/*`, `crates/paladin-web/openapi.json:3070`, `examples/` `mock-gpt-4` (a lookalike, fine). Recommendation: sweep the deployable copies (k8s, `config.example.yml`, `config.test.yml`), and list the rest as allowlisted or frozen with reasons. The gate does not scan `k8s/` or the root config files today.
   - **RESOLVED (planner decision, no user ruling; the recommendation above taken as written; FA-67-14 in 67-04):** 67-04 Task 3 sweeps the deployable copies (`k8s/configmap.yaml:14`, `k8s/server/secret.yaml.example:89`, `config.test.yml:19`, the commented pricing key at `config.example.yml:336` and its mirror `tests/fixtures/config/config.example.full.yml:321`); `config.test.yml:76` is the tokenizer and stays (D-23); `crates/paladin-web/openapi.json:3070` is regenerated by 67-09; `scripts/sdk-smoke/*` (a stand-in name for a local mock server), `tests/fixtures/config/v0.9.0-config.test.yml` (R-79) and `crates/paladin-web/tests/fixtures/openapi-v0.9.0.json` stay frozen, with reasons in 67-04's SUMMARY. The gate is not extended to `k8s/` or the root config files. The user can overrule this.

4. **Confirm the membership exclusions** (embeddings, dated snapshots of seeded ids) and how to treat `gpt-5-pro` (8 copyable and 4 non-test tokens; deliberately unseeded). Recommendation: exclude the first two by rule; allowlist `gpt-5-pro` lines with the owner-decision reason or reword them.
   - **RESOLVED (planner decision, no user ruling; the recommendation above taken as written; FA-67-07 in 67-03):** `text-embedding-*` ids and `<seeded id>-YYYY-MM-DD` dated snapshots are outside the membership rule by construction (67-03 Task 1); `gpt-5-pro` lines are allowlisted with the owner-decision reason (2026-12-10) or reworded, in copyable material (67-03) and non-test Rust (67-17). The user can overrule this.

5. **Tests that need an unseeded id** (Pitfall 1) versus D-15's "no synthetic test ids". Recommendation: allow a real retired id (for example `gpt-3.5-turbo`) in those few tests, list them in the plan, and rely on D-17 (tests are not membership-gated). The final call is the user's.
   - **RESOLVED by D-22 (user ruling):** such tests name a real retired id such as `gpt-3.5-turbo`; each sweep plan lists its D-22 tests in its SUMMARY.

6. **Garrison tokenizer** (Pitfall 3): replace and add a MIGRATION row, or allowlist the tokenizer name?
   - **RESOLVED by D-23 (user ruling):** the `tokenizer: "gpt-4"` default stays as a documented tiktoken-encoding exception; no behaviour change and no MIGRATION row (67-04 Task 2 comment, 67-17 allowlist entries).

7. **Vendor documentation could not be fetched in this session.** `platform.openai.com` did not resolve (`getaddrinfo ENOTFOUND`), and per the tool's instruction no other vendor host was tried. The OpenAI reserve-for-reasoning figure D-08 mentions is therefore **UNVERIFIED and needs a human**: candidate pages are `https://platform.openai.com/docs/guides/reasoning` and the `developers.openai.com/api/docs/...` host that `seeded.rs` already cites. No figure appears anywhere in this document, and the docs task must carry a `checkpoint:human-verify` before any vendor quote ships, with the source URL and the date read beside it. Paladin's own measured facts are available without a fetch: 66-SEED-PROBE P-04/P-18 (every forced-incomplete call spent its whole cap on reasoning: `output=16/16`, `reasoning_share_pct=100`, no visible text; answers to trivial prompts used 23 to 58 output tokens; measured 2026-12-10 at commit `4b6daf44`, three pro ids) and the `kimi-k3` table already in `reasoning-effort.md:537-544` (2026-10-13).
   - **RESOLVED by the 67-18 checkpoint (D-08):** 67-18 Task 2 is a blocking `checkpoint:human-verify`; a vendor quote ships only as the human supplies it, with its source URL and the date read, and on `none` the page carries no vendor figure. No agent writes a vendor figure.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| cargo / rustc | all code tasks | yes | cargo 1.97.1 (MSRV 1.94 per roadmap) | - |
| python3 (stdlib) | gate scanner | yes | 3.13.18 | - |
| cargo-semver-checks | MODEL-05 review evidence | yes | 0.50.0 (`target/semver-checks` caches the 0.11.1 baseline for `paladin_llm` and `paladin_ai_core`) | - |
| shellcheck | lint the gate script | yes | present | - |
| cargo-llvm-cov | 82% coverage gate | **no** | - | CI's `coverage` job; locally run `cargo test` and rely on new-code unit tests |
| cargo-insta | CLI snapshot updates | **no** | - | edit the four `.snap` files by hand, or `INSTA_UPDATE` with the crate's own harness |
| cargo-nextest | not required | no | - | `cargo test` |
| Network to vendor docs | D-08 vendor quotes | **no** (`platform.openai.com` unresolved) | - | Human checkpoint (Open Question 7); crates.io, github.com and docs.z.ai are reachable |
| `paladin-llm` default test build | quick runs | yes | `cargo test -p paladin-llm --lib` compiled and ran in 2m14s cold (features `openai`, `mock`) | other adapters need `--features "anthropic deepseek kimi qwen zai grok ollama openai-compatible gemini"` |

**Missing dependencies with no fallback:** none.
**Missing dependencies with fallback:** `cargo-llvm-cov`, `cargo-insta`, vendor documentation access.

## Validation Architecture

`.planning/config.json` has `workflow.nyquist_validation: true`.

### Test Framework
| Property | Value |
|----------|-------|
| Framework | `cargo test` (unit, integration, doc tests), `tokio::test`, `mockito` for HTTP, `insta` snapshots, committed golden JSON, plus bash regression harnesses under `tests/scripts/` |
| Config file | per-crate `Cargo.toml`; no extra runner config |
| Quick run command | `cargo test -p paladin-llm --lib reasoning_budget:: ` (new module), `cargo test -p paladin-llm --lib pricing::`, `bash tests/scripts/check-doc-models_test.sh` (seconds) |
| Full suite command | `cargo test --workspace` plus `make check-gates` and `make test-shell-guards` |

### Phase Requirements to Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| MODEL-01 | No `gpt-4` token in the scoped `.rs` set (documented exclusions: gate fixtures, frozen v0.9.0 fixtures, any kept negative test) | sweep verification | `git ls-files '*.rs' \| grep -E '^(src/\|tests/\|crates/[^/]+/src/\|crates/doc-examples/)' \| xargs rg -c -P 'gpt-4(?![A-Za-z0-9._-])'` returns nothing but listed exceptions; then `cargo test --workspace` | command only; add a guard so it cannot regress (extend the gate to the retired-id check over non-test Rust) |
| MODEL-02 | Thirteen tokens replaced, sentinel flagged | gate | `./scripts/check-doc-models.sh` and `rg -c -P '(?<!mock-)gpt-4(?![A-Za-z0-9._-])' README.md docs/src examples` equals 1 (sentinel, allowlisted) | gate exists; count is new |
| MODEL-03 | Unseeded OpenAI id is red; seeded, embedding and snapshot ids are green; unparsable seeded source is a named failure | shell regression | `bash tests/scripts/check-doc-models_test.sh` | harness exists; new fixture cases are Wave 0 |
| MODEL-03 | The real tree is green | gate | `./scripts/check-doc-models.sh` | exists |
| MODEL-04 | Node-model enumeration incl. nested `Battalion` and `WarGraphDoc` | unit | `cargo test -p paladin-battalion node_models` | new, Wave 0 |
| MODEL-04 | Boot pure filter, new line text, workflow versions scanned, scan-stop line | unit | `cargo test -p paladin-ai --features web-server --lib run_api_wiring::` | extend existing tests at `:2017`, `:2061` |
| MODEL-04 | Workflow submit/fork/schedule refused when ceiling and unpriced; uncapped principal unaffected | unit | `cargo test -p paladin-ai --lib run::submission::` and `treasurer::` | extend (`submission.rs` recording-Treasurer tests) |
| MODEL-04 | Assistant create/update returns 422 `model_unpriced` | unit + HTTP | `cargo test -p paladin-ai --lib assistant::` and `cargo test -p paladin-web assistant_controller` | extend |
| MODEL-04 | OpenAPI baseline matches | golden | `cargo test -p paladin-web openapi_matches_committed_baseline` | exists; regenerate |
| MODEL-05 | Boot and settle share one set; boot-claimed model does not warn again at settle; capacity respected | unit | `cargo test -p paladin-llm --lib pricing::` | extend |
| MODEL-05 | Additive public API evidence | semver | `scripts/check-semver.sh --package paladin-llm` (and `paladin-battalion`, `paladin-ports`, `paladin-ai` as touched) | exists |
| REASON-08 | Verdict table: ignore / warn / refuse / raise x (no floor, floor below, at, above cap) x (reasons, does not reason) x (explicit cap, default cap, no cap) | unit (pure fn) | `cargo test -p paladin-llm --lib reasoning_budget::` | new, Wave 0 |
| REASON-08 | Golden request: unset policy/floor leaves all 11 bodies byte-identical; `ignore`/`warn` with a floor also identical; `refuse` sends no HTTP; `raise` sends the floor | golden + conformance | `cargo test -p paladin-llm --features "anthropic deepseek kimi qwen zai grok ollama openai-compatible gemini" --lib conformance` | existing goldens in `tests/golden/reasoning_unset/`; policy cases new (needs a fixture hook, see Wave 0) |
| REASON-08 | Config load: invalid policy, zero floor, floor above a known max refused with the full key path | unit | `cargo test -p paladin-llm --lib config::` | extend |
| REASON-08 | An explicit `max_tokens` is unchanged without opt-in; raise is logged and recorded | unit | `cargo test -p paladin-llm --lib` filter `raise` | new |
| REASON-09 | Length empty completion names effort, `reasoning_tokens` against the cap, "not reported" when `None`; stop arm unchanged | unit per adapter family | `cargo test -p paladin-llm --lib response_guards::` plus one test per adapter family | extend `response_guards.rs` tests |
| REASON-10 | Docs state 4096 vs 1000 precisely, the method, the policy keys; vendor quotes carry source and date | manual + gates | `./scripts/check-doc-config.sh`, `mdbook build docs` if available, human checkpoint for vendor quotes | docs exist; checkpoint is a plan task |

### Sampling Rate
- **Per task commit:** the task's own quick command above plus `cargo fmt --check` and `cargo clippy -p <crate> -- -D warnings`.
- **Per wave merge:** `cargo test --workspace`, `make check-gates`, `make test-shell-guards`, `make api-surface`.
- **Phase gate:** full suite green, `scripts/check-semver.sh` clean for each crate gaining public items, `make security`, before `/gsd-verify-work`.

### Wave 0 Gaps
- [ ] `tests/scripts/fixtures/check-doc-models/<case>/` cases for unseeded id red, seeded green, embedding and snapshot green, zero-seeded failure, and a fixture seeded-source flag.
- [ ] `crates/paladin-llm/src/reasoning_budget.rs` with its test module (verdict table) before any adapter edit.
- [ ] A conformance hook so each of the 11 fixtures can build its adapter with a policy and floor (new optional `ConformanceFixture` method), plus goldens for the `raise` body.
- [ ] `WarGraph` / `WarGraphDoc` enumerator tests in `paladin-battalion`.
- [ ] A recorded decision for each of Open Questions 1, 2, 5 and 6 before the plans that depend on them.
- [ ] Framework install: none.

## Security Domain

`security_enforcement` is not set to false, so this section applies.

### Applicable ASVS Categories
| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | no auth change |
| V3 Session Management | no | - |
| V4 Access Control | yes | Pricing refusal is per principal ceiling; the 422 must not widen what an unprivileged caller can learn (the model name is the caller's own or the stored definition's) |
| V5 Input Validation | yes | Config load refuses an unknown policy value, a zero or oversized floor, with the full key path; model ids from stored definitions are escaped in log lines (`escape_debug`, T-55-21/24 precedent) |
| V6 Cryptography | no | none |
| V7 Error Handling and Logging | yes | New refusal, warn and raise lines name provider, model, integers and config keys only; never a key, a prompt or a response body; redact before bounding any vendor text |
| V14 Configuration | yes | New keys documented in `config.example.yml` and the configuration guide; defaults are inert |

### Known Threat Patterns for this stack
| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Log injection through a caller-supplied model id in boot or admission text | Tampering | `str::escape_debug` as in `unpriced_model_warning_line`; JSON-encode in the 422 `details` |
| Warning-suppression by exhausting the 256-name warn-once set with attacker-chosen model strings | Denial of service (of observability) | Keep the capacity bound; boot adds only stored models; document the shared capacity |
| Refusal text leaking a credential | Information disclosure | Text carries model, caps and key names only; none of `api_key`, headers or bodies |
| Admission bypass: a workflow run on an unpriced node model spends without metering | Elevation (spend) | D-09/D-12 refusal at admission plus create-time 422; the boot report for stored versions |
| `raise` increasing spend unexpectedly | Tampering | Opt-in only, logged, recorded in metadata; Treasurer total-token budget still cuts the run (bounded one-response overshoot) |
| Unpinned new dependency | Supply chain | None added; `make security` still runs |

## Sources

### Primary (HIGH confidence): the repository at HEAD `946f435`
- `src/infrastructure/web/run_api_wiring.rs` (boot scan, `unpriced_reachable_models`, call site, resolver chain)
- `src/application/services/treasurer/{mod,derive}.rs`, `src/application/services/run/{submission,resolver}.rs`, `src/application/services/assistant/{service,resolver,validator}.rs`
- `crates/paladin-llm/src/{pricing,reasoning,sampling,response_guards,conformance,provider_factory}.rs`, `registry/{mod,seeded}.rs`, `config/{llm,layers,bridge}.rs`, adapters' request builders
- `crates/paladin-ports/src/{input/allowance_admission_port,input/assistant_admin_port,output/llm_port,output/model_profile}.rs`
- `crates/paladin-battalion/src/engine/{graph,graph_doc}.rs`, `crates/paladin-core/src/platform/container/{prompt,cost}.rs`
- `scripts/check-doc-models.sh`, `scripts/check-doc-models.allowlist`, `tests/scripts/check-doc-models_test.sh`, `scripts/check-semver.sh`, `Makefile`
- `docs/src/{architecture/treasurer,getting-started/configuration,user-guides/reasoning-effort,user-guides/switching-providers}.md`, `MIGRATION.md` section 12
- `.planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md`, `.planning/phases/66-openai-responses-wire/{66-CONTEXT,66-SEED-PROBE}.md`, `.planning/decisions/0062-*.md`, todos folded by CONTEXT
- `~/.cargo/registry/src/*/tiktoken-rs-0.6.0/src/tokenizer.rs` (model-prefix mapping)

### Secondary (MEDIUM confidence)
- None used.

### Tertiary (LOW confidence / unverified)
- Vendor documentation: not fetched (host unreachable). Nothing in this document depends on it.

The `research-plan` / `research-store` seam was not used: this phase needed no library or web research, so no provider fetch or cache digest applies. No knowledge graph exists (`.planning/graphs/graph.json` absent).

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH, no new dependencies and every seam read at HEAD.
- Architecture: MEDIUM-HIGH, the seams are verified; the exact shape (decorator versus in-adapter, trait method names) is a recommendation.
- Pitfalls: HIGH for the code-evidenced ones (1-4, 6-9, 11, 12); MEDIUM for 5 and 10 (design consequences).
- Counts: HIGH, reproducible with the stated commands; heuristics noted.

**Research date:** 2026-12-13
**Valid until:** 2026-12-27 for the counts (the id-sweep numbers drift with every merge); the design findings hold until the files named above change
