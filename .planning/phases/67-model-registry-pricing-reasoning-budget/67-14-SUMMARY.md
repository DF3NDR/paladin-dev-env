---
phase: 67-model-registry-pricing-reasoning-budget
plan: 14
subsystem: assistant-admin-pricing-guard
tags: [pricing, treasurer, assistants, workflow, openapi, 422]
requires:
  - phase: 67-06
    provides: "PricingCoverage / CoverageVerdict, WarGraph::node_models"
  - phase: 67-09
    provides: "regenerated openapi.json baseline"
provides:
  - "AssistantAdminError::ModelUnpriced { models } (additive variant)"
  - "ApiError::models_unpriced(&[String]) -> 422 model_unpriced with details.model and details.models"
  - "Crate-private AssistantService::with_pricing_coverage and field"
  - "422 model_unpriced documented on POST /assistants and POST /assistants/{id}/versions"
affects: [67-16]
key-files:
  modified:
    - crates/paladin-ports/src/input/assistant_admin_port.rs
    - src/application/services/assistant/service.rs
    - src/application/services/assistant/tests.rs
    - src/application/services/treasurer/coverage.rs
    - src/infrastructure/web/run_api_wiring.rs
    - crates/paladin-web/src/error.rs
    - crates/paladin-web/src/assistant_controller.rs
    - crates/paladin-web/openapi.json
key-decisions:
  - "ModelUnpriced is declared AFTER Backend: an enum's implicit discriminants follow declaration order, and cargo-semver-checks fails the patch gate if Backend moves (4 -> 5)"
  - "Coverage is enforcing exactly when the Treasurer is built (treasurer.is_some()), report mode otherwise"
  - "No change to openapi_golden_v0_9.rs: the frozen golden compares only the six v0.9 agent paths; the assistant routes are not among them"
requirements-completed: []
requirements-contributed: [MODEL-04, MODEL-01]
completed: 2026-12-14
status: complete
---

# Phase 67 Plan 14: Refuse unpriced workflow assistants at create and publish Summary

**With the Treasurer active, creating or publishing a workflow assistant whose graph names a model with no `treasurer.pricing` row returns 422 `model_unpriced` (`details.model` first sorted, `details.models` all) and stores nothing; without a Treasurer it is stored and each unpriced model is reported once per process.**

## Task Commits

1. **Task 1 (tracer)** - `f06da76` feat(67-14): ports variant, service guard, `ApiError::models_unpriced`, controller mapping, retired-id sweep in `error.rs` and `assistant_controller.rs`
2. **Task 2** - `069bd38` feat(67-14): boot wiring, wiring test, OpenAPI 422 and regenerated `openapi.json`, `ModelUnpriced` moved after `Backend`, `coverage.rs` allowance narrowed

Tracer gate auto-approved by user instruction.

## What changed

- `AssistantService::check` validates, keeps the `Validated` value and, for `Validated::Workflow(graph)`, asks `PricingCoverage::verdict(graph.node_models())` before any repository call: `Refuse` returns `ModelUnpriced`, `Report` calls `report("assistant <id>", ..)`, `Clear` continues. `AssistantService::new` is unchanged (no coverage by default). Agent-kind is never checked.
- `run_api_wiring.rs` builds `PricingCoverage::new(price_table, treasurer.is_some())` once and installs it on the service the HTTP layer uses.
- `coverage.rs`: the file-wide `#![cfg_attr(not(feature = "web-server"), allow(dead_code))]` is removed (the create/publish caller now reaches `verdict`, `report`, `unpriced` in every feature set); only `PricingCoverage::new` keeps a narrow `cfg_attr` allowance because it is built solely by the web-server wiring and tests.
- `openapi.json` diff: exactly two added `"422"` responses (create and publish routes), 20 lines; regenerated with `UPDATE_OPENAPI=1 cargo test -p paladin-web openapi_matches_committed_baseline`. `tests/fixtures/openapi-v0.9.0.json` and `openapi_golden_v0_9.rs` untouched.

## Verification (real results)

| Command | Result |
|---|---|
| `cargo test -p paladin-ports` | pass, 315 passed (unchanged count) |
| `cargo test -p paladin-ai --lib assistant::` | pass, 36 passed (29 before, +7 new) |
| `cargo test -p paladin-ai --lib treasurer::coverage` | pass, 3 passed |
| `cargo test -p paladin-ai --features web-server --lib run_api_wiring::` | pass, 58 passed (57 before, +1) |
| `cargo test -p paladin-web` | pass: lib 335 (334 before, +1), golden 5, openapi 10, doc error tests 4 (3 before, +1 `models_unpriced`) |
| `make api-surface` | exit 0, unchanged at 4346 items (no refresh needed) |
| `scripts/check-semver.sh --package paladin-ports` | first run FAILED (Backend discriminant 4 -> 5); after moving the variant: 220 pass, 0 failures |
| `scripts/check-semver.sh --package paladin-web` | 223 pass, 0 failures |
| `cargo clippy -p paladin-ai -p paladin-ports -p paladin-web --features web-server --all-targets -- -D warnings` | exit 0 |
| `cargo clippy -p paladin-ai --all-targets -- -D warnings` (default features) | exit 0 |
| `cargo fmt --all --check` | exit 0 |
| `rg -c -P 'gpt-4(?![A-Za-z0-9._-])'` over `error.rs`, `assistant_controller.rs` | no match |
| `git diff HEAD --stat -- tests/fixtures/openapi-v0.9.0.json` | empty |

Full-workspace `cargo test` not run (disk, scoped commands per the brief). Verify commands used `--lib`/package scopes, so no `--all-targets` test build was run; clippy `--all-targets` includes `benches/` only for `paladin-ai`'s own targets and passed.

## Deviations from Plan

1. **[Rule 1 - semver] Variant order.** The plan did not say where to put `ModelUnpriced`; the first placement (before `Backend`) failed `enum_no_repr_variant_discriminant_changed`. Moved after `Backend` with an explanatory comment.
2. **[Rule 3] Wiring test auth.** The allowance entry in the wiring test is keyed to the admin principal's name (`admin`), because boot refuses an allowance naming no key in `http.auth.api_keys`.
3. **Controller test form.** The 422 body test calls `map_admin_error` directly (plus the `ApiError::models_unpriced` doc test) rather than a full `create_assistant` handler call, since the handler's service is a stub without coverage; the full HTTP path is proven by the wiring test.
4. `openapi_golden_v0_9.rs` needed no edit (plan allowed "only if it enumerates per-route responses"; it covers only the six v0.9 agent paths).

## Warn-once ids claimed through the process-wide static (D-22)

`service tests`: `gpt-3.5-turbo-16k` (empty-table report case), `gpt-4-32k-0613` (populated-table report case). `run_api_wiring` test: `wiring-unpriced-wf-model`. (Refusal tests claim nothing; `gpt-3.5-turbo` there is used only on the refuse path.)

## Register items for plan 67-16

- New public items: `AssistantAdminError::ModelUnpriced { models: Vec<String> }` (paladin-ports, additive on a `#[non_exhaustive]` enum, declared last); `ApiError::models_unpriced(&[String])` (paladin-web). The facade API-surface baseline is unchanged (4346). The new service method `with_pricing_coverage` is crate-private.
- 12.1 behaviour row: with an allowance, `POST /assistants` and `POST /assistants/{id}/versions` of a workflow assistant naming an unpriced node model are refused (previously accepted); without an allowance they are stored and each unpriced model is reported once per process, whether or not `treasurer.pricing` has rows. Agent-kind unchanged.
- 12.6 HTTP row: `422 model_unpriced` on the two assistant admin routes, body `error.details = {"model": <first sorted>, "models": [<all sorted>]}`, no `Retry-After`; `openapi.json` documents it.
- MODEL-01 and MODEL-04 are shared across plans: contribution noted, none ticked.

## Known Stubs

None.

## Threat Flags

None. T-67-29 mitigated (refusal before any repository call; service, wiring and controller tests); T-67-30 accepted (only caller-submitted ids in `details`); T-67-31 mitigated (`PricingCoverage::report` escapes ids, plan 67-06).

## Self-Check: PASSED

Commits `f06da76` and `069bd38` exist; the eight modified files verified in `git diff --stat`.
