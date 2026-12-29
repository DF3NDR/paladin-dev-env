---
phase: 67-model-registry-pricing-reasoning-budget
plan: 02
subsystem: treasurer-admission
tags: [treasurer, admission, pricing, workflow, war-graph, model-unpriced]

requires:
  - phase: 66
    provides: "Treasurer admit_for_model for agent-kind runs; ModelUnpriced 422 mapping"
provides:
  - "WarGraph::node_models (recursive, sorted, de-duplicated Paladin node models)"
  - "AllowanceAdmissionPort::admit_for_models (additive default method)"
  - "Treasurer::admit_for_models override (coverage-only check, no derived budget)"
  - "submit and fork hold workflow runs to the same unpriced-model refusal as agent runs"
affects: [67-06, 67-14, 67-16]

tech-stack:
  added: []
  patterns:
    - "Private AdmissionModels enum (None / Agent / Workflow list) selects the admission call"
    - "Coverage-only admission: refuse an unpriced model for a capped principal, derive no budget"

key-files:
  created: []
  modified:
    - crates/paladin-battalion/src/engine/graph.rs
    - crates/paladin-ports/src/input/allowance_admission_port.rs
    - src/application/services/treasurer/mod.rs
    - src/application/services/treasurer/tests.rs
    - src/application/services/run/submission.rs
    - .project/current-exports.txt

key-decisions:
  - "Refusal names one model: the first unpriced in sorted order (FA-67-03)"
  - "Fork of a non-workflow runnable keeps the plain admit it always used"
  - "Node-model coverage uses PriceTable::row exactly (exact, case-sensitive, no prefix match)"

requirements-completed: [MODEL-04, MODEL-01]

duration: tracer + continuation
completed: 2026-12-13
status: complete
---

# Phase 67 Plan 02: Workflow admission on unpriced node models Summary

**A workflow run (submit, schedule-fired, fork) whose graph names a model with no `treasurer.pricing` row is refused 422 `model_unpriced` before anything is persisted, for principals with a ceiling only.**

## Accomplishments

- `WarGraph::node_models` enumerates every Paladin node model, recursing into `Battalion` subgraphs, skipping `Function` and `Gate`.
- `AllowanceAdmissionPort::admit_for_models` added with a default body delegating to `admit`, so no implementor breaks; the Treasurer overrides it.
- `RunSubmissionService::submit` and `fork` pass the workflow's model list; a principal with no allowance entry, or with no ceiling, is admitted with no derived budget (D-13).
- Exhaustion refusal wins over `ModelUnpriced`, as for `admit_for_model`.
- File-local `gpt-4` sweep done in the five owned files (MODEL-01, D-15).
- Facade baseline refreshed: the only added item is `Treasurer::admit_for_models`.

## Task Commits

1. **Task 1 (tracer)** - `f4559df` feat(67-02): refuse a workflow submit on an unpriced node model under a ceiling
2. **Task 2 (part)** - `20848a5` wip(67-02): checkpoint unverified Task 2 edits pending tracer approval (see Deviations)
3. **Task 2 (finish)** - `e3002ae` feat(67-02): refuse workflow runs on unpriced node models at admission (facade baseline refresh)

## Verification (run at e3002ae)

| Command | Result |
|---------|--------|
| `cargo test -p paladin-battalion --lib` | pass, 913 passed |
| `cargo test -p paladin-ports` | pass, 315 lib + 239 other passed, 94 ignored (pre-existing) |
| `cargo test -p paladin-ports --doc allowance_admission_port` / `-p paladin-battalion --doc node_models` | pass (3 / 1) |
| `cargo test -p paladin-ai --lib run::` | pass, 313 passed |
| `cargo test -p paladin-ai --lib treasurer::` | pass, 152 passed |
| `make api-surface` before refresh | failed with exactly one added line, `Treasurer::admit_for_models` |
| `make api-surface-update` then `make api-surface` | exit 0, "API surface unchanged" |
| `scripts/check-semver.sh --package paladin-battalion` / `paladin-ports` | exit 0 / exit 0 (223 and 220 checks pass) |
| `cargo clippy -p paladin-battalion -p paladin-ports -p paladin-ai --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all --check` | exit 0 |
| `rg -c -P 'gpt-4(?![A-Za-z0-9._-])'` over the five owned files | no match (exit 1) |

The baseline diff is the added item line plus the regenerated header timestamp and the item count (4331 to 4332).

## D-22 test ids

`gpt-3.5-turbo` is the unpriced (retired) id; `gpt-4o-mini` is the real priced model elsewhere.

- `crates/paladin-battalion/src/engine/graph.rs`: `node_models_lists_each_paladin_model_once_in_order` (line ~6952)
- `crates/paladin-ports/src/input/allowance_admission_port.rs`: doc test on `admit_for_models` (line ~230)
- `src/application/services/treasurer/tests.rs`: `admit_for_models_with_one_unpriced_model_names_the_first_unpriced_in_order` (line ~2198)
- `src/application/services/run/submission.rs`: `a_workflow_with_an_unpriced_node_model_under_a_ceiling_is_refused`, `a_workflow_with_an_unpriced_node_model_is_admitted_without_a_ceiling`, `a_fork_of_a_workflow_with_an_unpriced_node_model_is_refused`

## Deviations from Plan

**1. [Process] Tracer commit split.** Task 1 said "do not commit yet"; the tracer feedback gate requires the proven slice committed (`f4559df`) before the human-verify checkpoint, so Task 1 was committed on its own.

**2. [Process] Unverified WIP commit `20848a5` is part of Task 2.** The previous executor had written Task 2's code before the gate; the orchestrator committed it unverified and pushed it. It was not amended or rewritten. It holds the fork admission change, `ForkFixture::with_graph`, the fork test, two more submit tests, 3 extra `node_models` tests, 8 `admit_for_models` Treasurer tests (edges a-f plus no-price-table and empty-list) and the remaining `gpt-4` sweep. This continuation reviewed it against the Task 2 action and acceptance criteria and re-ran every verify command; no fix was needed. `e3002ae` carries the verified baseline refresh and the plan's Task 2 subject.

No Rule 1-4 deviations beyond the above. No auth gates.

## Known Stubs

None.

## Threat Flags

None. T-67-05 (capped-principal workflow spend) and T-67-06 (uncapped principals) are mitigated and covered by the tests above; schedule-fired runs take the same `submit` path.

## Register items (for plan 67-16)

- **New public items:** `paladin_battalion::engine::WarGraph::node_models(&self) -> BTreeSet<&str>`; `AllowanceAdmissionPort::admit_for_models` (trait method with a default body); `Treasurer::admit_for_models` (impl override).
- **MIGRATION 12.1 behaviour change:** with the Treasurer active and a principal that has a ceiling, a workflow assistant whose graph names a model with no `treasurer.pricing` row is now refused `422 model_unpriced` on submit, schedule-fired run and fork. This reverses the Phase 55 D-07 "workflow assistants are not refused" contract and can stop runs that were admitted on v0.11.x. Principals with no ceiling, or with no allowance entry, are unaffected.
- **Root CHANGELOG entry (facade surface change):** `make api-surface-update` added `Treasurer::admit_for_models` to `.project/current-exports.txt`; plan 67-16 must add the root CHANGELOG entry. Plan 67-06 refreshes the baseline again for `AssistantResolver::workflow_node_models`.
- **Flagged assumptions held:** FA-67-03 (refusal names one model), FA-67-04 (Parley `GraphRegistry` gains no check).

## Self-Check: PASSED

- Commits `f4559df`, `20848a5`, `e3002ae` present in `git log`.
- `pub fn node_models` in graph.rs, `async fn admit_for_models` in the port and in treasurer/mod.rs, `Treasurer::admit_for_models` in `.project/current-exports.txt` all present.
