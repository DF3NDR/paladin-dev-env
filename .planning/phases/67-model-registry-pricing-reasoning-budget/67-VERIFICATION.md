---
phase: 67-model-registry-pricing-reasoning-budget
verified: 2026-12-14T19:00:00Z
status: passed
score: 5/5 roadmap success criteria verified (8/8 requirement IDs satisfied)
behavior_unverified: 0
overrides_applied: 0
re_verification: false
gaps: []
deferred: []
human_verification: []
advisory_warnings:
  - id: WR-01
    summary: "BudgetLog logs every below-floor request once 256 distinct (model, cap) pairs are seen, under the default `warn` policy with a floor set. Log volume only; no request body changes. Does not break SC4."
  - id: WR-02
    summary: "Admin create/publish traffic draws from the same 256-name process-wide unpriced-model warn-once set as settle time. The shared set is what SC3 requires; the exhaustion risk is a design caveat, not a missing behaviour."
  - id: WR-03
    summary: "check-doc-models.sh does not scan crates/*/README.md or crates/*/examples. I grepped those paths and no retired or unseeded OpenAI id is present today. SC2 is met as written; the gate's reach is narrower than its stated purpose."
  - id: WR-04
    summary: "The seeded-id parser fails open if the OPENAI block's closing line changes. Today the block parses to 22 ids and the gate is green. Robustness issue, not a goal failure."
requirements_note: "MODEL-02 is SATISFIED by the evidence below. REQUIREMENTS.md line 81 and traceability row 246 should be ticked ([x] / Complete) by the orchestrator."
---

# Phase 67: Model Registry, Pricing & Reasoning Budget - Verification Report

**Phase Goal:** The framework does not spend on a model it cannot recognise, price or budget: retired ids are caught, an unpriced model is reported when a graph is registered, and a reasoning model's token budget can no longer silently produce an empty answer.
**Verified:** 2026-12-14
**Status:** passed
**Re-verification:** No, initial verification

I checked the code and docs directly and treated the SUMMARY claims as unproven. The mindset was that the tasks were done and the goal was missed. Every roadmap criterion held up.

## Goal Achievement

### Observable Truths (roadmap success criteria)

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | No deprecated `gpt-4` id remains as a default or fixture in `crates/*/src`, `src/`, `crates/doc-examples`, `tests/`; the 13 illustrative tokens in docs and examples, pricing-table key included, are replaced or flagged | VERIFIED | See "SC1 evidence" below. Only the documented exceptions remain. |
| 2 | A registry-membership check covers the remaining OpenAI ids and goes red on a retired id, shown on a planted one | VERIFIED | See "SC2 evidence" below. |
| 3 | An unpriced graph is reported at registration, the boot warning enumerates workflow assistants' node models, and the warn-once set is shared through an additive `pub fn` in `paladin-llm` | VERIFIED | See "SC3 evidence" below. |
| 4 | An operator can set a reasoning-budget policy (`ignore`, `warn`, `refuse`, opt-in `raise`); the default changes no request (golden test); an explicit `max_tokens` is never silently raised | VERIFIED | See "SC4 evidence" below. |
| 5 | An empty completion caused by reasoning reports effort and `reasoning_tokens`; docs explain the OpenAI compiled 4096 default and how to budget | VERIFIED | See "SC5 evidence" below. |

**Score:** 5/5 verified. 0 present-but-behavior-unverified. Every behaviour-dependent truth (refuse sends nothing, raise sends the floor and records metadata, the default leaves bodies untouched, warn-once sharing, enriched empty-completion detail) has a passing named test that I ran myself.

### SC1 evidence (MODEL-01, MODEL-02)

- I searched the whole repo for a bare `gpt-4` token, excluding `target`, `.git` and `.planning`. The pattern was `gpt-4` not preceded by `mock-` and not followed by `[A-Za-z0-9._-]`.
- In `crates/*/src`, `src/`, `crates/doc-examples` and `tests/`, the remaining hits are all documented exceptions:
  - `crates/paladin-memory/src/config/garrison.rs` and `crates/paladin-memory/src/garrison/token_counter.rs` use `gpt-4` as the tiktoken encoding name (D-23). These are allowlisted with reasons in `scripts/check-doc-models.allowlist`.
  - `tests/unit/settings_config_test.rs:108` asserts that same tokenizer default (D-23).
  - The frozen `tests/fixtures/config/v0.9.0-*` blobs (R-79).
  - The gate's own harness and fixtures under `tests/scripts/`.
- `rg -P '(?<!mock-)gpt-4(?![A-Za-z0-9._-])' README.md docs/src examples` returns exactly one line: `docs/src/appendix/sentinel.md:877`. That is the planned "flagged" case, allowlisted with a reason (`scripts/check-doc-models.allowlist:13`), because swapping in a served id would make the "no vision" claim false.
- The research list of 13 sites is now clean:
  - `examples/cli_configs/{paladin_full_config,basic_paladin,advanced_paladin}.yaml` all read `model: "gpt-4o-mini"`.
  - The `treasurer.pricing` key at `docs/src/getting-started/configuration.md:544` is `gpt-4o-mini`. The text above it says "The prices in the example below are illustrative".
  - `git diff ff1c062..HEAD -- docs/src` shows the removed `gpt-4` lines in the CLI, troubleshooting and grove docs.
- `PaladinData::default()` and the other real defaults were swept (MIGRATION M-B-79..83 record them).
- `gpt-4-turbo`, `gpt-4-32k` and `gpt-3.5-turbo` remain in test code only. D-22 permits them as deliberate unseeded or unpriced ids, and 67-17-SUMMARY enumerates them.

### SC2 evidence (MODEL-03)

- `make check-doc-models` prints `OK: 807 file(s) scanned, 0 deprecated model literal(s) (allowlisted: 33); 22 seeded OpenAI id(s) read from crates/paladin-llm/src/registry/seeded.rs`. The ids are read from the seeded `OPENAI` block, so there is no second list.
- I planted `gpt-4o-2024-05-13` and `gpt-4-turbo` in a scratch tree, outside the repo. `scripts/check-doc-models.sh --root <scratch>` exited 1 and named `docs/src/x.md:1: unseeded OpenAI model id ...` for each.
- `bash tests/scripts/check-doc-models_test.sh` passed all 16 assertions. These include a retired id planted in docs, in a YAML `model:` value and in non-test Rust (fires), and test modules, `tests/` directories, seeded and dated ids (silent). A missing OPENAI block is a named `ZERO_SEEDED` failure.
- The gate is in `make check-gates` (`Makefile:293`) and in `.github/workflows/ci.yml:213`.

### SC3 evidence (MODEL-04, MODEL-05)

- **Additive pub fn:** `pub fn claim_unpriced_model_warning(model: &str) -> bool` at `crates/paladin-llm/src/pricing.rs:160` is a doc-tested `#[must_use]` function. It delegates to `UNPRICED_MODEL_WARNINGS.should_warn`. The settle-time `price_or_warn` (`pricing.rs:202`) draws from that same static, so boot and settle time share one set.
- **Callers:** boot uses it in `src/infrastructure/web/run_api_wiring.rs:1028`, and `src/application/services/treasurer/coverage.rs:93` uses it for create and publish.
- **Enumeration at boot:** `check_boot_pricing` (`run_api_wiring.rs:~1090`) collects `resolver.workflow_node_models()` for code-registered graphs and `scan_stored_models` for every stored workflow version. Under a Treasurer it lists them through the shared set. Without a Treasurer it reports through `PricingCoverage::report`. `unpriced_model_warning_line` is rewritten to say workflow runs are refused at admission. The old "workflow assistants are not refused" text survives only as a negative assertion in a test (`run_api_wiring.rs:2250`).
- **Reported at graph registration:**
  - `AssistantService::check` (`assistant/service.rs:97-118`) validates the definition, then calls `coverage.verdict(graph.node_models())`. A Refuse verdict becomes `ModelUnpriced`; a Report verdict logs through the shared set.
  - The coverage object is injected in production wiring (`run_api_wiring.rs:1556`). It is not test-only.
  - `WarGraph::node_models` recurses into nested battalion subgraphs (`graph.rs:790-803`).
  - Run admission uses `admit_for_models` (`run/submission.rs:539`; `Treasurer::admit_for_models` at `treasurer/mod.rs:676`).
- MIGRATION M-B-74 to M-B-78 and the CHANGELOG record the reversal of the Phase 55 operator contract, as D-14 required.
- **Semver:** the `pub fn` is additive. The caller's gate results (`scripts/check-semver.sh`, 12 packages, 0 failures, and `make api-surface` unchanged) are taken as given; I did not re-run them.

### SC4 evidence (REASON-08)

- `crates/paladin-llm/src/reasoning_budget.rs` defines `ReasoningBudgetPolicy` with `Ignore`, `Warn` (default), `Refuse` and `Raise`. `judge` fires only when a floor is in force, the model reasons (D-21), a cap exists, and the cap is strictly below the floor. With no floor it returns `Pass` under every policy.
- No numeric floor is compiled in. Floor values appear only in test code and in the commented example config (`config.example.yml:46,63`, labelled as the operator's own number).
- Wiring:
  - The OpenAI chat builder (`openai/adapter.rs:~746`) calls `judge` before `sampling::check_max_tokens`.
  - Responses (`responses/request.rs`), the compat engine, Anthropic, DeepSeek, Gemini and the other adapters call `budget_log.apply`.
  - `raise` is logged on every call (`record_raise`, never deduplicated) and records `paladin.max_tokens_requested` and `paladin.max_tokens_effective` in response metadata. An explicit cap is therefore never raised silently, and never raised unless the operator set `raise` plus a floor.
  - Loading refuses a zero floor, a misspelled policy and a floor above a model's maximum output.
- **Golden request evidence:**
  - `git diff ff1c062..HEAD -- crates/paladin-llm/tests/golden` shows only 11 added files, all `reasoning_budget_raise/*.json`. The pre-existing `openai_chat_requests` and `reasoning_unset` goldens are untouched, so the default changed no request body.
  - I ran `openai::adapter::tests::golden::chat_request_bytes_match_the_pre_phase_66_golden_files`. It passed.
  - Conformance hooks cover `warn` and `ignore` (body unchanged), `refuse` (sends nothing) and `raise` (sends the floor, golden-compared per adapter). They run for openai-compatible, qwen, zai, kimi, ollama and the rest.
- **Tests run:** `cargo test -p paladin-llm --lib --features <all adapters> reasoning_budget` gave 74 passed, 0 failed.
- **Test-tier prohibitions (plan 67-01):** "MUST NOT raise unless the operator set `raise`" and "MUST NOT compile in a numeric floor" both have wired enforcement. These are the `verdict_table_over_policy_floor_model_and_cap` test, the conformance bodies-unchanged hooks, and the goldens. They are not unverified or flagged.

### SC5 evidence (REASON-09, REASON-10)

- **REASON-09:** `response_guards::CompletionFacts` carries effort, cap and `reasoning_tokens`. The `finish_reason=length` detail now ends `(effort: high; reasoning_tokens: 4096; max_tokens: 1000)`. An absent value reads `not reported`, `not set (vendor default)` or `none sent`; nothing is invented.
  - Every adapter builds facts with `for_request(&notes)` and `with_reasoning_tokens(...)`: OpenAI chat and stream, Responses buffered and stream, the compat engine, Anthropic, DeepSeek and Gemini. No call site passes `CompletionFacts::default()`.
  - `adapter_with_reasoning_budget` is a required conformance method.
  - Ran: 79 tests passed in the `response_guards`, `empty_completion`, `chat_request_bytes_match` and `claim_unpriced` filters.
- **REASON-10:** `docs/src/user-guides/reasoning-effort.md` has three relevant parts, and the code facts they state match the source (`OPENAI_DEFAULT_MAX_TOKENS = 4096` at `openai/adapter.rs:58`, `max_tokens: Some(1000)` at `paladin-core .../prompt.rs:152`):
  - "What cap a request carries when you set none" explains the 4096 chat default, the 1000 `PromptItem` default, the Responses-wire "no cap unless set" rule, and the Phase 66 P-04/P-18 evidence.
  - "Budgeting a reasoning model" has the two keys, per-policy behaviour, a method and an example marked "EXAMPLE ONLY".
  - "Vendor guidance" has three quotes, each attributed with URL and date read, and labelled as vendor advice rather than Paladin measurement (D-08).
- The vendor quotes were human-confirmed at the 67-18 checkpoint. Two were served from stored copies (2026-12-13 and 2026-11-02), and the docs say so explicitly. I treat them as human-confirmed content and did not re-fetch.

## Required Artifacts

| Artifact | Status | Details |
|----------|--------|---------|
| `scripts/check-doc-models.sh`, `.allowlist`, `tests/scripts/check-doc-models_test.sh` and fixtures | VERIFIED | Substantive, wired into Makefile and CI, fixture harness passes (16). |
| `crates/paladin-llm/src/reasoning_budget.rs` | VERIFIED | 820 lines; wired through all ten adapter configs and `config/layers.rs`. |
| `crates/paladin-llm/src/pricing.rs::claim_unpriced_model_warning` | VERIFIED | Public, doc-tested, used by boot, coverage and settle. |
| `src/application/services/treasurer/coverage.rs` | VERIFIED | Used by assistant create/publish and by boot. |
| `crates/paladin-llm/src/response_guards.rs::CompletionFacts` | VERIFIED | Used by every adapter with real facts. |
| `docs/src/user-guides/reasoning-effort.md` budgeting sections | VERIFIED | Substantive; code facts match source. |
| MIGRATION M-B-74..86 and CHANGELOG entries | VERIFIED | Present; they record the contract reversal and the new defaults. |

## Requirements Coverage

| Requirement | Source plans | Status | Evidence |
|-------------|--------------|--------|----------|
| MODEL-01 | 02, 04-11, 14, 16, 17 | SATISFIED (ticked) | SC1. Remaining `gpt-4` hits are the documented exceptions. |
| **MODEL-02** | 03, 19 | **SATISFIED, REQUIREMENTS.md still shows Pending** | The 13 tokens are replaced or flagged: the three YAML examples, the pricing key at `configuration.md:544`, the CLI and troubleshooting docs, and `grove.md`. The single remaining token is the allowlisted `sentinel.md:877`. The research verification command (`rg -c` equals 1) holds. **The orchestrator should tick `- [x] **MODEL-02**` at `REQUIREMENTS.md:81` and mark the traceability row at line 246 Complete.** |
| MODEL-03 | 03, 04, 07-10, 17, 18, 19 | SATISFIED (ticked) | SC2; planted id turns the gate red. |
| MODEL-04 | 02, 06, 14, 16 | SATISFIED (ticked) | SC3. |
| MODEL-05 | 06, 16 | SATISFIED (ticked) | SC3. |
| REASON-08 | 01, 05, 12, 13, 15, 18 | SATISFIED (ticked) | SC4. |
| REASON-09 | 15, 18 | SATISFIED (ticked) | SC5. |
| REASON-10 | 18 | SATISFIED (ticked) | SC5. |

All 8 requirement IDs are claimed by at least one plan's frontmatter, and no ID mapped to Phase 67 in REQUIREMENTS.md is orphaned. Plans 67-03, 04, 07-11 and 19 list requirements on later lines of their frontmatter; I read those lines.

## Anti-Patterns Found

- No `TBD`, `FIXME` or `XXX` markers in the `.rs` or `.sh` files this phase changed.
- Known stale comments, not gaps: `src/application/services/treasurer/tests.rs:2031, 2053, 2089` still say "until Phase 67". Cosmetic follow-up; the behaviour they describe is now implemented.
- `gpt-4` also appears outside the SC1 scan directories, all documented or historical, none a default:
  - `crates/paladin-battalion/tests/fixtures/graph_docs/*.json` are byte-compared golden fixtures. 67-09-SUMMARY records them as left on purpose.
  - `crates/paladin-core/tests/fixtures/pre_rename/paladin.json` is a historical fixture.
  - `crates/paladin-web/tests/fixtures/openapi-v0.9.0.json` and `openapi_golden_v0_9.rs` are the frozen v0.9 golden (67-17-SUMMARY).
  - `.github/copilot-instructions.md:437` (instruction doc, not gate-scanned) and `scripts/sdk-smoke/{smoke-config.yml,mock-llm.py}` (a mock server) are outside the gate's scope.
  - These are all outside the literal directories SC1 names. I record them as informational so a later sweep can decide on them; they do not fail SC1 as written.

## Code Review (67-REVIEW.md) vs the success criteria

I read the review: 0 critical, 4 warning, 5 info. None of it undermines a criterion as written.

| Finding | Effect on a success criterion |
|---------|-------------------------------|
| WR-01 (`BudgetLog` logs every call past 256 pairs) | SC4 is about the default changing no request and an explicit cap never being silently raised. The default has no floor, so nothing fires. The `warn` path never alters a request body, and past capacity it only logs more. The code comment states the behaviour, but the capacity doc comment and the "logged once per adapter instance" doc wording overstate boundedness. A fix is advisable (bucket the cap, or suppress with one announcement line). |
| WR-02 (admin traffic can exhaust the shared warn-once set) | SC3 requires the shared set. Exhaustion needs 256 distinct unpriced names, with no allowance configured. It is a design caveat worth a follow-up (a separate set for create/publish, or claim only after persistence). |
| WR-03 (gate does not scan `crates/*/README.md` or `crates/*/examples`) | SC2 says the check covers the remaining OpenAI ids and goes red on a planted one; it does. I grepped those uncovered paths for retired or unseeded ids and found none. The gate's reach is narrower than its stated purpose, so extend its scope. |
| WR-04 (seeded block parser fails open) | The parser reads 22 ids today, and the harness proves the missing-block and empty-block cases fail closed. The unclosed-block case is a robustness gap, not a current failure. |
| IN-01 to IN-05 | Minor. IN-04 (a policy set with no floor is silently inert) matches the intended D-01 semantics. IN-05 (`admit_for_models` fails open for a wrapper that does not forward it) is latent: only `Treasurer` and test doubles implement the port today. |

## Human Verification Required

None. The vendor quotes already went through the blocking human checkpoint in plan 67-18 (D-08). Nothing else in this phase needs a person to look at it. The 82% line-coverage floor (`cargo llvm-cov`) cannot be run here, so it is left to CI as the orchestrator noted. It is a project gate, not a truth of this phase.

## Gaps Summary

No gaps. All five roadmap success criteria and all eight requirement IDs hold against the code. The only bookkeeping item is that MODEL-02 is satisfied but still marked Pending in `.planning/REQUIREMENTS.md`. The orchestrator should tick it, and also tick the Phase 67 checkbox in `.planning/ROADMAP.md` (line 290, still `[ ]`). Suggested follow-ups, none blocking: fix WR-01 and WR-02 and widen the gate scope for WR-03 and WR-04. Refresh the three stale "until Phase 67" comments in `src/application/services/treasurer/tests.rs`. Decide separately whether to sweep `.github/copilot-instructions.md:437`, `scripts/sdk-smoke/*` and the battalion graph-doc fixtures.

## Commands I ran

| Check | Command | Result |
|-------|---------|--------|
| Model-id gate on the real tree | `make check-doc-models` | OK, 807 files, 0 deprecated, 22 seeded ids |
| Gate harness | `bash tests/scripts/check-doc-models_test.sh` | 16 assertions passed |
| Planted id | `scripts/check-doc-models.sh --root <scratch>` | exit 1, both planted ids named |
| Budget policy | `cargo test -p paladin-llm --lib --features <adapters> reasoning_budget` | 74 passed, 0 failed |
| Guards, golden, warn-once | same crate with filters `response_guards`, `chat_request_bytes_match`, `empty_completion`, `claim_unpriced`, `the_unset_golden` | 79 passed, 0 failed |

---

_Verified: 2026-12-14_
_Verifier: Claude (gsd-verifier)_
