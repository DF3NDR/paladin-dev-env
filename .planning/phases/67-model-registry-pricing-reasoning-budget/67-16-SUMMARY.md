---
phase: 67-model-registry-pricing-reasoning-budget
plan: 16
subsystem: docs-registers
tags: [docs, migration, changelog, windows, treasurer, pricing, model-registry]

requires:
  - phase: 67
    provides: "Plans 67-02, 67-03, 67-04, 67-06, 67-07, 67-14 (and 67-01, 67-05, 67-12, 67-13, 67-15 for the reasoning-budget facts)"
provides:
  - "The reversed workflow node pricing contract in treasurer.md, the configuration guide and switching-providers.md"
  - "MIGRATION 12.1 M-B-74 to M-B-85, twelve 12.2 N rows, a 12.5 bullet, three 12.6 bullets, 12.8 steps 27 to 33"
  - "CHANGELOG [Unreleased] entries in the root and seven crates"
  - "WINDOWS row 67 (G15) closed as fixed by Phase 67"
affects: [67-17, 67-18]

tech-stack:
  added: []
  patterns:
    - "Registers are written from the SUMMARY 'Register items' lists, then checked against the code (error bodies, boot line, signatures)"

key-files:
  modified:
    - docs/src/architecture/treasurer.md
    - docs/src/getting-started/configuration.md
    - docs/src/user-guides/switching-providers.md
    - MIGRATION.md
    - CHANGELOG.md
    - crates/paladin-llm/CHANGELOG.md
    - crates/paladin-battalion/CHANGELOG.md
    - crates/paladin-ports/CHANGELOG.md
    - crates/paladin-web/CHANGELOG.md
    - crates/paladin-core/CHANGELOG.md
    - crates/paladin-content/CHANGELOG.md
    - crates/paladin-memory/CHANGELOG.md
    - .planning/WINDOWS.md

key-decisions:
  - "Run admission refusals carry details.model only; details.models exists only on create/publish (checked in ApiError::model_unpriced vs ::models_unpriced)"
  - "M-B-32 and 11.8 step 6 keep their v0.11.1 facts and gain a 'Superseded in v0.12.0' sentence, since section 11 is the released record"
  - "Reasoning-budget facts are registered here as the orchestrator brief asked; plan 67-18 must extend those rows, not add duplicates"

requirements-completed: [MODEL-05]
requirements-contributed: [MODEL-01, MODEL-04]

metrics:
  tasks: 2
  completed: 2026-12-14
status: complete
---

# Phase 67 Plan 16: Workflow node pricing contract and Phase 67 registers Summary

**The Treasurer docs now state when a workflow on an unpriced node model is refused, reported or stops boot, MIGRATION/CHANGELOG register every Phase 67 behaviour, default and surface change, and WINDOWS row 67 is closed as fixed.**

Tracer gate auto-approved by user instruction (orchestrator brief); `make check-doc-config`, `make check-doc-models` and the switching-page tests were green before Task 2.

## Task commits

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | Treasurer pricing contract in three docs pages | `ffe7762` |
| 2 | MIGRATION, CHANGELOGs, WINDOWS row 67 | `7cff2e3` |

The plan named one combined subject for both tasks; the tracer was committed alone, so there are two commits.

## New M-B ids (MIGRATION 12.1)

| Id | Subject |
|----|---------|
| M-B-74 | Workflow run on an unpriced node model refused at admission under a ceiling (submit, schedule-fired, fork) |
| M-B-75 | Create/publish of such a workflow assistant refused `422 model_unpriced` |
| M-B-76 | Code-registered graph with an unpriced node model stops boot under an allowance |
| M-B-77 | Boot warning text rewritten (and the scan stop line) |
| M-B-78 | Stored workflow versions listed at boot; no-Treasurer reporting once per process through the shared warn-once set |
| M-B-79 | `PaladinData::default()` / `PaladinBuilder`: `gpt-4` to `gpt-4o-mini` |
| M-B-80 | Memory extraction and temperature classifier: `gpt-4` to `gpt-4o-mini` |
| M-B-81 | Content analysis default: `gpt-3.5-turbo` to `gpt-4o-mini` |
| M-B-82 | CLI generators, onboarding, muster, error hints, help text (`gpt-4`/`gpt-4o`/`gpt-3.5-turbo` to `gpt-4o-mini`/`gpt-5.4-mini`) |
| M-B-83 | k8s manifests, `config.test.yml`, example configs (`gpt-4` to `gpt-4o-mini`); examples/ and docs now seeded ids only |
| M-B-84 | Reasoning-budget policy and floor (opt-in; nothing changes unset) |
| M-B-85 | `EmptyCompletion` length detail gained a parenthetical |

Also: twelve 12.2 `N` rows (`admit_for_models`, `AssistantAdminError::ModelUnpriced`, `WarGraph::node_models`, `WarGraphDoc::node_models`, `claim_unpriced_model_warning`, `AssistantResolver::workflow_node_models`, `ApiError::models_unpriced`, `ReasoningBudgetPolicy`/`ReasoningBudget`, `ModelOverride` fields, `LlmProviderConfig` fields and builders, the ten adapter configs, the two metadata-key constants); a 12.5 bullet for the YAML keys; three 12.6 bullets (assistant routes 422, run routes, the `AgentSpec.model` description string); 12.8 steps 27 to 33. No `Y` row was added, so the allowlist set-equality is unchanged.

## Facts verified against code, not memory

- **Run admission body has no `details.models`.** `run_controller::map_submission_error` calls `ApiError::model_unpriced(&model)` (details `{"model"}` only). `details.models` exists only on `POST /assistants` and `POST /assistants/{id}/versions` (`ApiError::models_unpriced`). The plan's first truth lists both fields together; the docs and MIGRATION state each where it applies.
- The boot line, the stop line and the code-graph refusal message are quoted from `run_api_wiring.rs`; the no-Treasurer report line from `treasurer/coverage.rs`.
- `ConformanceFixture::adapter_with_reasoning_budget` lives in a `#[cfg(test)]`-only private module of `paladin-llm`, so, unlike 67-15's SUMMARY ("an out-of-tree fixture must implement it"), no downstream code can implement it. It is a CHANGELOG line, not a MIGRATION row.
- The doc pages' "fork" route is `POST /threads/{id}/fork` (shares `map_submission_error`); `POST /runs/{run_id}/cancel` is unrelated.

## Garrison tokenizer (D-23)

The `tokenizer: "gpt-4"` default in `paladin-memory` is **unchanged**: it is a tiktoken encoding selector (`cl100k_base`), not a model id, so Garrison token counts do not move. It has no MIGRATION row. It is mentioned once in MIGRATION 12.1 M-B-80 and 12.8 step 31, and in the `paladin-memory` and root CHANGELOG, only to say it did not change.

## WINDOWS row 67 (G15)

Closed by hand in the three places the tool writes (the tool refuses a waived row): JSON entry `"id": 67` (`status` fixed, new `reason`, `resolved_at` = T), the table row, and the frontmatter (`waived_count` 53 to 52, `fixed_count` 57 to 58, `last_updated` = T = `2026-12-14T14:01:32.752Z`). `windows status` exits 0; `--pick ledger.fixed_count` prints 58 (was 57), `waived_count` 52, `open_count` 0.

## Deviations from Plan

**1. [Scope, per orchestrator brief] Reasoning-budget registers written here.** Plan 67-18 also lists "MIGRATION 12.1, 12.2 and 12.5 rows for the reasoning-budget keys and types, the two metadata keys and the enriched `EmptyCompletion` detail" and the root and `paladin-llm` CHANGELOG entries. The brief told this plan to reflect them, so M-B-84, M-B-85, five 12.2 rows, the 12.5 bullet and the CHANGELOG lines exist now. **67-18 should extend these rows (for example with the REASON-10 documentation links), not add duplicates**; this is the one item the orchestrator should reconcile before 67-18 runs. No reasoning-budget user documentation (REASON-10) was written.

**2. [Process] Section 11 edited.** M-B-32 and 11.8 step 6 sit in the released v0.11.1 record, so their v0.11.1 facts were kept and a "Superseded in v0.12.0" sentence was added rather than the history being rewritten.

**3. [Judgement] One MIGRATION row per default-id surface group** (M-B-79 to M-B-83) rather than one row per file; each row lists every file and its old and new id. The unpublished `paladin-doc-examples` crate's two defaults (`support.rs`, the `build_agent` anchor) get no row (not user-visible); they are in 67-04's table.

No Rule 1-4 deviations. No source code changed; `.project/current-exports.txt` untouched (4346 items).

## Verification (real results)

| Command | Result |
|---------|--------|
| `make check-doc-config` | OK, 162 YAML blocks, 0 failed |
| `make check-doc-models` | OK, 184 files, 0 deprecated literals (allowlisted 9), 22 seeded ids |
| `cargo test -p paladin-llm --all-features --lib registry::switching_page_tests` | 15 passed |
| `grep -c 'until Phase 67'` over the three pages | 0, 0, 0; `workflow assistants are not refused` 0 in treasurer.md and configuration.md |
| `./scripts/check-migration-allowlist.sh` | exit 0 |
| `make check-changelogs` | OK, 11 crates |
| `make check-gates` | exit 0 |
| `grep -c` for `admit_for_models` in MIGRATION, root and ports CHANGELOG; `claim_unpriced_model_warning` in llm CHANGELOG | 1, 1, 1; 1 |
| `node .claude/gsd-core/bin/gsd-tools.cjs windows status` | exit 0, counts agree |
| table-column count of every new 12.1 (4) and 12.2 (6) row | no mismatch |

Not run: `make api-surface` (no Rust change), `make test-shell-guards`, cargo workspace tests.

## Known Stubs

None.

## Deferred / noticed, not changed

- Stale comments "Graph nodes are not covered until Phase 67" remain in `src/application/services/treasurer/tests.rs` (lines near 2031, 2053, 2089); a docs plan may not change source.
- `switching-providers.md` still says whether the 1000 default cap should change for pro-tier calls "is an open question for Phase 67"; that is REASON-10 and belongs to plan 67-18.

## Threat Flags

None. T-67-34 mitigated (rows taken from SUMMARY register items and re-checked against the code and the removed-sentence greps); T-67-35 mitigated (M-B-76 and 12.8 step 29 say a code graph with an unpriced node stops boot under an allowance and how to fix it).

## Self-Check: PASSED

Commits `ffe7762` and `7cff2e3` are in `git log`; the 13 modified files are committed; every verification command above was run.
