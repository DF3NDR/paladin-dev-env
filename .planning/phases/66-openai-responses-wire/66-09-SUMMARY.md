---
phase: 66-openai-responses-wire
plan: 09
subsystem: llm-adapter
tags: [openai, responses-wire, pricing, treasurer, resp-09, resp-04, fail-closed, d-05, d-19, test-only]
status: complete

requires:
  - phase: 66-openai-responses-wire
    provides: "plan 66-05 `OpenAIAdapter::generate` over `/responses` for the pro ids (RESPONSES_ONLY_MODELS) and `LlmError::PostSendFailure` (plan 66-03) with a bill"
provides:
  - "Three adapter-direct tests in `crates/paladin-llm/src/pricing.rs`: an unpriced pro call is answered with `cost: None` and one warning; a priced pro call is costed once from the mapped usage; a billed `PostSendFailure` is priced once and re-pricing leaves it unchanged"
  - "Four Treasurer admission tests in `src/application/services/treasurer/tests.rs`: an unpriced pro id under a ceiling is `ModelUnpriced`; a priced one is admitted with a derived budget; an override-moved snapshot id is refused the same way; a principal with no ceiling is admitted"
affects: [66-12 docs (the who-is-and-is-not-refused statement), 66-14 owner price ruling, 66-16 dated example rows, Phase 67 graph-registration pricing check]

tech-stack:
  added: []
  patterns:
    - "Prove the fail-closed behaviour where it is enforced (Treasurer admission, keyed on the model id) and the deliberate non-refusal where it is not (adapter-direct callers); never move the refusal into the adapter"

key-files:
  created: []
  modified:
    - crates/paladin-llm/src/pricing.rs
    - src/application/services/treasurer/tests.rs

key-decisions:
  - "No production change. Both tasks are test-only; the production half of `pricing.rs` (everything above the test module) is byte-identical to HEAD~1 of Task 1, and `git diff --name-only` for `src/` on Task 2 is exactly `tests.rs`."
  - "Admission needs no wire knowledge: it is keyed on the model id, so a model moved onto the Responses wire by an operator override is covered with no application-layer import of `paladin-llm` (settles the Claude's-Discretion item)."
  - "All figures in the new tests are synthetic fixtures (5 and 30 per million in nano-currency); no vendor price was fetched, recalled or seeded (D-08)."

requirements-completed: []  # RESP-09 and RESP-04 advanced, neither complete: see "Requirements"

coverage:
  - id: D1
    description: "A pro-tier call through `PricingLlmAdapter` wrapping a real `OpenAIAdapter` (over a `/responses` mock, expect(1)) with no `gpt-5.5-pro` row returns `Ok` with `cost: None`, and the unpriced-model warning is once per distinct model"
    requirement: RESP-09
    verification:
      - kind: unit
        ref: "cargo test -p paladin-llm --lib pricing::tests::an_adapter_direct_pro_call_without_a_price_row_is_answered_with_no_cost ok (the process-wide warn set already holds the model after the call; a fresh `UnpricedModelWarnings` warns once per model)"
        status: pass
    human_judgment: false
  - id: D2
    description: "With a row the same call is costed from that row and the usage mapped once: 81 prompt, 1035 completion (832 reasoning as a sub-count), cost equals `(81*p + 1035*c)/1e6` computed from the row, and is not the figure a double-counted reasoning count would give"
    requirement: RESP-04
    verification:
      - kind: unit
        ref: "pricing::tests::a_priced_pro_call_is_costed_once ok"
        status: pass
    human_judgment: false
  - id: D3
    description: "A `PostSendFailure` carrying a bill is priced once by the decorator (`billed_usage().cost` set from the row, model preserved), and `price_billed_error` run again on the result leaves the figure and usage unchanged"
    requirement: RESP-04
    verification:
      - kind: unit
        ref: "pricing::tests::a_billed_post_send_failure_is_priced_once ok"
        status: pass
    human_judgment: false
  - id: D4
    description: "With the Treasurer active and a principal that has a ceiling, `admit_for_model` refuses `gpt-5.5-pro` with no row as `AdmissionError::ModelUnpriced { model: \"gpt-5.5-pro\" }`, and admits it with a derived budget (33_333 tokens at the synthetic dearest axis) once a row exists"
    requirement: RESP-09
    verification:
      - kind: unit
        ref: "cargo test -p paladin-ai --lib treasurer:: : an_unpriced_pro_model_is_refused_at_admission_under_a_ceiling, a_priced_pro_model_is_admitted_with_a_derived_budget ok"
        status: pass
    human_judgment: false
  - id: D5
    description: "An override-moved snapshot id (`gpt-5.5-pro-2026-04-23`) with no row is refused the same way; a principal with no ceiling is admitted on an unpriced pro id, deriving nothing and reading no ledger"
    requirement: RESP-09
    verification:
      - kind: unit
        ref: "treasurer::tests::a_model_moved_onto_the_responses_wire_is_refused_the_same_way, an_unpriced_pro_model_without_a_ceiling_is_admitted ok"
        status: pass
    human_judgment: false
  - id: D6
    description: "The application layer stays free of adapter knowledge: nothing under `src/application/services/treasurer/` imports `paladin_llm`"
    requirement: RESP-09
    verification:
      - kind: grep
        ref: "grep -rlE '^use paladin_llm|paladin_llm::' src/application/services/treasurer/ prints nothing"
        status: pass
    human_judgment: false

duration: 35min
completed: 2026-12-10
---

# Phase 66 Plan 09: Pro-tier pricing, proved where it is enforced Summary

**The "pro ids fail closed on pricing" claim is now shown by seven named tests and stated honestly: Treasurer admission refuses an unpriced pro id (listed or override-moved) for a principal with a ceiling, while an adapter-direct caller with no price row is answered with `cost: None` and a one-time warning, and a billed `PostSendFailure` is priced exactly once. No production code changed.**

## Performance

- **Duration:** about 35 min (mostly cargo builds and the 115 s full-crate test run)
- **Completed:** 2026-12-10
- **Tasks:** 2 of 2 (Task 1 tracer, Task 2 auto)
- **Files:** 2 modified, both test code

## Accomplishments

- **Adapter-direct (Task 1, tracer).** A real `OpenAIAdapter` pointed at a `mockito` `/responses` server (one `completed` body, 81 in / 1035 out / 832 reasoning) wrapped in `PricingLlmAdapter`:
  - no `gpt-5.5-pro` row: `Ok`, `cost: None`, content `Hello`, usage as mapped (D-05: the adapter does not refuse);
  - a synthetic row: `cost.nanos()` equals `(81 * prompt_rate + 1035 * completion_rate) / 1_000_000`, computed in the test from the row, and differs from the double-counted figure;
  - a `MockLlmAdapter` returning `LlmError::post_send_failure(..).with_billed_usage(..)`: the decorator sets `billed_usage().cost` from the row, and `price_billed_error` applied again leaves cost and usage unchanged (RESP-04 settle-once at the pricing layer).
- **Treasurer (Task 2).** Beside the existing `ModelUnpriced` tests, using the existing `derive_policy`, `priced` and `admit_model` helpers and a test-local table with a synthetic `gpt-5.5-pro` row:
  - `an_unpriced_pro_model_is_refused_at_admission_under_a_ceiling`;
  - `a_priced_pro_model_is_admitted_with_a_derived_budget` (33_333 tokens: `1e9 * 1e6 / 3e10`, floored);
  - `a_model_moved_onto_the_responses_wire_is_refused_the_same_way` (`gpt-5.5-pro-2026-04-23`);
  - `an_unpriced_pro_model_without_a_ceiling_is_admitted` (`svc-b`, nothing derived, no ledger read).

## Who is and is not refused (the sentence plan 66-12 writes)

Plan 66-12 is not yet executed, so there is no shipped docs sentence to quote. Its plan (`66-12-PLAN.md`, truth on the pricing statement) fixes the statement, and these tests prove each clause:

> with the Treasurer active and a principal that has a ceiling, an agent run on a model with no price row is refused before it starts; a caller using the adapter directly with no price table, a principal without a ceiling, and, until Phase 67, a model reached only through a workflow-graph node are not refused and get `cost: None` with a one-time warning; nowhere does it say the adapter fails closed (D-05, D-06, D-19)

Clause to test mapping: first clause is the two refusal tests; "adapter directly" is `an_adapter_direct_pro_call_without_a_price_row_is_answered_with_no_cost`; "principal without a ceiling" is `an_unpriced_pro_model_without_a_ceiling_is_admitted`; the Phase 67 graph-node clause is untested here by design (T-66-33, transferred) and is only noted in the test comments.

## Task Commits

1. **Task 1 (tracer): adapter-direct pro calls answered unpriced and priced once** - `ef199b3` (test)
2. **Task 2: Treasurer admission refuses unpriced pro-tier models** - `e8eee06` (test)

**Plan metadata:** committed separately with this summary (docs: complete plan).

Tracer gate: the tracer's `<verify>` (`cargo test -p paladin-llm --lib pricing::` and `cargo fmt --all --check`) passed after the Task 1 commit before Task 2 began.

## Deviations from Plan

None - plan executed exactly as written.

Notes, not deviations:

- Task 1 added the two helper-table functions and constants (`PRO_MODEL`, `PRO_PROMPT_RATE`, `PRO_COMPLETION_RATE`, `expected_pro_nanos`) to the test module; they are not production code.
- The plan's acceptance wording "no file under `treasurer/` names a wire" is read as its grep (no `paladin_llm` import): the new test comments mention the Responses wire in prose to explain why admission ignores it (the plan asks for that comment). No type, import or behaviour names a wire.

## Requirements

None marked complete in `REQUIREMENTS.md`; this plan advances both:

- **RESP-09** (live probe recorded, pro-tier model and price rows seeded from it, pro ids fail closed on pricing until then): the fail-closed-until-priced half is now proven; the dated live probe and the owner-attested price rows are plans 66-13 to 66-16 (no price was invented here, D-08). Stays Pending.
- **RESP-04** (usage settled once on `completed`, `incomplete`, `failed`, reasoning not double-counted, Treasurer charges a pro call exactly once): the pricing-layer settle-once is proven, but the end-to-end conformance across all outcomes and streaming is plans 66-10 and 66-11. Stays Pending.

## Known Stubs

None. No placeholder, empty-data or TODO text was added.

## Verification run

| Command | Result |
|---|---|
| `cargo test -p paladin-llm --lib pricing::` | 22 passed, 0 failed (the 3 new tests ok) |
| `cargo test -p paladin-ai --lib treasurer::` | 143 passed, 0 failed (the 4 new tests ok) |
| `cargo test -p paladin-llm --all-features --lib` | 1765 passed, 0 failed |
| `cargo test -p paladin-llm --lib openai::adapter::tests::golden` | 1 passed (chat golden files unchanged; `git diff --stat HEAD~2 -- crates/paladin-llm/tests/golden/` empty) |
| `cargo fmt --all --check` | clean |
| `cargo clippy -p paladin-llm --all-features --all-targets -- -D warnings` | clean |
| `cargo clippy -p paladin-ai --lib --tests -- -D warnings` | clean |
| `cargo check --workspace` | finished, no errors |
| `make api-surface` | "API surface unchanged" (4331 items) |
| `./scripts/check-semver.sh --package paladin-llm` | 222 pass, 32 skip, 0 failure(s) |
| production half of `pricing.rs` vs the parent of Task 1 (the plan's `diff <(git show HEAD~1:..)` form) | no output (unchanged) |
| `git diff --name-only HEAD~1 -- src/` after Task 2 | exactly `src/application/services/treasurer/tests.rs` |
| `grep -rlE '^use paladin_llm\|paladin_llm::' src/application/services/treasurer/` | no output |

Manual credential-handling review: no key, response body or log statement was added; the test key is the literal `sk-test-key` against a local `mockito` server and no live vendor call was made.

## Threat Flags

None. No new network endpoint, auth path, file access or schema was introduced; T-66-31 is mitigated by the existing `ModelUnpriced` refusal, now proven for listed and override-moved pro ids; T-66-32 is accepted and T-66-33 transferred to Phase 67 as the plan records.

## Self-Check: PASSED

- Modified files exist: `crates/paladin-llm/src/pricing.rs`, `src/application/services/treasurer/tests.rs`.
- Commits `ef199b3` and `e8eee06` are in `git log` on `claude/inspiring-rubin-pf3kvg`.
