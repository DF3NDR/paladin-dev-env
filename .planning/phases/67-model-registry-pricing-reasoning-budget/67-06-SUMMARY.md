---
phase: 67-model-registry-pricing-reasoning-budget
plan: 06
subsystem: pricing-boot-report
tags: [pricing, boot, warn-once, workflow, treasurer, resolver]

requires:
  - phase: 67-02
    provides: "WarGraph::node_models, AllowanceAdmissionPort::admit_for_models, Treasurer::admit_for_models"
provides:
  - "paladin_llm::pricing::claim_unpriced_model_warning (shared warn-once pub fn)"
  - "WarGraphDoc::node_models (recursive, sorted, de-duplicated)"
  - "AssistantResolver::workflow_node_models (provided, default empty) on CodeWorkflowResolver and ChainedResolver"
  - "treasurer::coverage::PricingCoverage / CoverageVerdict (crate-private; reused by 67-14)"
  - "Boot check: D-10 refusal of unpriced code graphs, D-12 listing of stored workflow node models, D-13 no-Treasurer report"
affects: [67-14, 67-16]

key-files:
  created:
    - src/application/services/treasurer/coverage.rs
  modified:
    - crates/paladin-llm/src/pricing.rs
    - crates/paladin-battalion/src/engine/graph_doc.rs
    - src/application/services/run/resolver.rs
    - src/application/services/assistant/resolver.rs
    - src/application/services/treasurer/mod.rs
    - src/infrastructure/web/run_api_wiring.rs
    - .project/current-exports.txt

key-decisions:
  - "The boot check is one async fn, check_boot_pricing, so the D-10 refusal and the D-13 report are tested without a server"
  - "unpriced_code_graph_refusal is built on PricingCoverage::verdict, so boot and create/update (67-14) share one rule"
  - "The scan skips empty model strings for both agent-kind and workflow-kind versions"
  - "Agent-kind stored versions keep their boot behaviour (listed only under a Treasurer)"

requirements-completed: []
requirements-contributed: [MODEL-05, MODEL-04, MODEL-01]

completed: 2026-12-14
status: complete
---

# Phase 67 Plan 06: Shared warn-once set and workflow node pricing at boot Summary

**Boot now lists every unpriced node model of every stored workflow version, once per process through the same set settle time uses; an allowance plus an unpriced code-registered graph fails boot; with no Treasurer every unpriced workflow node model is still reported.**

## Task Commits

1. **Task 1 (tracer)** - `89d9f35` feat(67-06): `claim_unpriced_model_warning` and `WarGraphDoc::node_models`, retired-id sweep in both files
2. **Task 2** - `be975b1` feat(67-06): resolver listing method, `PricingCoverage`, boot check, boot line rewrite, `run_api_wiring.rs` sweep, facade baseline

Tracer gate auto-approved by user instruction.

## What changed

- `claim_unpriced_model_warning(model) -> bool` delegates to the static settle-time set (exact, case-sensitive, 256-name capacity, rustdoc with a compiling example).
- `WarGraphDoc::node_models()` recurses into `workflow` nodes, skips gates, returns a sorted `BTreeSet<&str>`.
- `run_api_wiring.rs`: scan renamed `StoredModelScan` / `scan_stored_models` / `collect_version_models`; it now reads workflow-kind versions (parsed as `WarGraphDoc`, unparseable bodies skipped) and records per-assistant `workflow_models`. `report_unpriced_reachable_models` claims through the shared set before each line. `check_boot_pricing` runs on every boot with a run store configured; the price table is now built outside the Treasurer branch.
- `unpriced_code_graph_refusal` (pure) names every graph id and every unpriced model in one escaped, sorted message.
- Boot line text:
  - Old: "... agent-kind calls on it are refused at admission (422 model_unpriced) or halted at dispatch (model_unpriced); workflow assistants are not refused; every stored version (including pinned older ones) of the agent-kind assistants stored at boot is checked, but workflow graph-node models, runtime-provisioned agents and agent-kind assistants or versions created after boot are not checked here -- add a treasurer.pricing row for it"
  - New: "... agent-kind calls on it are refused at admission (422 model_unpriced) or halted at dispatch (model_unpriced); workflow runs whose graph names it are refused at admission (422 model_unpriced) for a principal with a ceiling; every stored version (including pinned older ones) of the agent-kind and workflow-kind assistants stored at boot is checked, and assistants or versions created after boot are checked when created and when run, but runtime-provisioned agents are not checked here -- add a treasurer.pricing row for it"
- Stop line now reads "stored assistant scan ..." (was "stored agent-kind assistant scan ...") since the scan covers both kinds.

## Verification (run at be975b1 plus a test-only edit)

| Command | Result |
|---|---|
| `cargo test -p paladin-llm --all-features --lib pricing::` | pass, 32 passed |
| `cargo test -p paladin-llm --all-features --doc pricing` | pass |
| `cargo test -p paladin-battalion --lib graph_doc` / `--doc node_models` | pass (19 / 2) |
| `cargo test -p paladin-ai --features web-server --lib run_api_wiring::` | pass, 57 passed |
| `cargo test -p paladin-ai --lib run::resolver` / `assistant::resolver` / `treasurer::` | pass (6 / 8 / 155) |
| `make api-surface` before refresh | failed, added lines all `workflow_node_models` |
| `make api-surface-update` then `make api-surface` | exit 0, unchanged (4332 to 4346 items, 14 added lines, all `workflow_node_models`) |
| `scripts/check-semver.sh --package paladin-llm` / `paladin-battalion` | exit 0 / exit 0 |
| `cargo clippy -p paladin-ai -p paladin-llm -p paladin-battalion --all-features --all-targets -- -D warnings` | exit 0 |
| `cargo fmt --all --check` | exit 0 |
| `cargo check -p paladin-ai` (default features) | exit 0, no dead-code warning |
| `grep -c 'workflow assistants are not refused'` in run_api_wiring.rs | 0 |
| `rg -c -P 'gpt-4(?![A-Za-z0-9._-])'` over the three owned source files | no match |

The full-workspace `cargo test` was not run (disk constraint, scoped commands per the brief). The last edit after the final full `run_api_wiring::` run changed only a test's string literal (a `concat!`); that single test was re-run and passed.

## Deviations from Plan

1. **Task 1 / Task 2 split of `run_api_wiring.rs`.** The plan's Task 1 includes `run_api_wiring.rs` edits (scan rename, shared-set claim, line rewrite, sweep), but those hunks interleave with Task 2's in the same file and could not be staged separately without interactive staging. The tracer commit therefore holds `pricing.rs` and `graph_doc.rs` (the shared `pub fn`, `node_models`, their tests and the sweep); every `run_api_wiring.rs` change landed in the Task 2 commit. The tracer gate was auto-approved, so no stop was lost.
2. **Two commits instead of one** (the orchestrator brief asks for one commit per task; the plan text names a single subject for both).
3. **[Rule 1 - test text]** `build_run_api_rejects_an_invalid_price_row` asserted the config path `treasurer.pricing.gpt-4.prompt`; after the id sweep it asserts `treasurer.pricing.gpt-4o-mini.prompt`. The plan's `gpt-4(?![A-Za-z0-9._-])` check does not catch that form; the sweep covered it anyway.
4. **[Rule 2]** Empty model strings are skipped in the agent-kind scan as well as the workflow one (an empty model names nothing and would otherwise be listed as unpriced).
5. `#![cfg_attr(not(feature = "web-server"), allow(dead_code))]` at the top of `coverage.rs`: its boot caller is behind `web-server` and its create/update caller arrives in 67-14.

## Warn-once ids claimed through the process-wide static (D-22)

`pricing.rs` tests: `gpt-3.5-turbo`, `gpt-4-32k`, `GPT-4-32K`, `gpt-4-32k ` (trailing space), `gpt-4-turbo-2024-04-09`, `gpt-4-turbo`, and the empty name. `coverage.rs` tests: `coverage-report-a` to `-d`. `run_api_wiring.rs` tests: `boot-refuse-*` (never claimed, refusal path), `boot-empty-table-model`, `boot-rows-model`, `boot-populated-table-model`, `stored-wf-old-model`, `stored-wf-new-model`, `stored-agent-model-quiet`, `stored-wf-treasurer-model`; priced ids `boot-priced-model` and `boot-priced-stored-model` (one per test that claims it).

## Notes for later plans

- Plan 67-16 must add the CHANGELOG entry for the public surface change (`AssistantResolver::workflow_node_models`, `paladin_llm::pricing::claim_unpriced_model_warning`, `WarGraphDoc::node_models`).
- Plan 67-14 reuses `PricingCoverage::verdict` / `report` for create/update.
- MODEL-01, MODEL-04, MODEL-05 are shared across plans (MODEL-05 also appears in 67-16): contribution noted here, none ticked.

## Register items for plan 67-16

- New public items: `claim_unpriced_model_warning(&str) -> bool`; `WarGraphDoc::node_models(&self) -> BTreeSet<&str>`; provided trait method `AssistantResolver::workflow_node_models`.
- Boot refusal (D-10): with an allowance configured, a code-registered workflow graph naming a model with no `treasurer.pricing` row fails boot with one message listing every graph and model. The shipped server registers no code graphs, so it reads an empty map and only tests prove this path (FA-67-09).
- With no allowance (D-13), boot reports every unpriced node model of stored workflow versions and code graphs once per process; agent-kind boot behaviour is unchanged (FA-67-08).
- New boot line text: see above.

## Known Stubs

None.

## Threat Flags

None. T-67-16 mitigated (`escape_debug` on every model, graph id and context; tested with a newline in a graph id and a model); T-67-17 shared capacity documented in the `pub fn` rustdoc; T-67-18 table-tested pure check plus boot-level test.

## Self-Check: PASSED

Files and commits verified: `coverage.rs` present; commits `89d9f35` and `be975b1` exist.
