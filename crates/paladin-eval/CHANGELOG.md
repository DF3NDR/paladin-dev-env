# Changelog

All notable changes to `paladin-eval` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project follows lockstep workspace versioning.

## [Unreleased]

### Added

- `RunStatusValue::Cancelled` (serialised `cancelled`), so a scenario can assert
  `run_status: cancelled`; `run_status_matches` pairs it with `RunFinishStatus::Cancelled`
  (FIXES-04, Phase 61). Breaking for downstream exhaustive matches on `RunStatusValue`
  (MIGRATION 12.2, FIXES-04). The schema at `docs/schemas/eval-scenario.schema.json` is refreshed.

## [0.11.1] - 2026-11-06

### Changed

- Phase 55 (FIXES-04, `f70f03deb`): the rustdoc on `RunStatusValue`, `Assertion::RunStatus` and
  `run_status_matches` states that a run that finished `cancelled` matches no `run_status` value
  until the next minor adds one; the generated scenario schema's description strings and the eval
  guide's `run_status` row carry the same note. Documentation only; no public item is added or
  changed.

## [0.11.0] - 2026-10-26

### Changed

- Phase 42 (ALLOW-03, PLAT-09): source patterns updated for the new `TraceEvent::RunFinished.halt_reason`
  field and the `cause` on `RunOutcome::Halted`; no public item is added or changed. An eval scenario
  cannot yet assert `run_status: cancelled` (`RunStatusValue` has no `Cancelled` value), a deferred item.

## [0.10.1] - 2026-09-21

Patch release carried by the workspace-wide version bump (0.10.0 -> 0.10.1). No source
change in this crate — see the root `CHANGELOG.md`'s `[0.10.1]` section for the two
release-pipeline defects this patch fixes.

## [0.10.0] - 2026-09-18

### Added
- Initial release: the `.eval.yaml` scenario file format (`schema_version: "1"`,
  `graph_doc`/`registered` targets, scripted `llm` sequences and `match` rules,
  `interrupt_after_superstep`/`parley_responses`), golden-checked against
  `docs/schemas/eval-scenario.schema.json` (Phase 28, D-27/D-28).
- `ScenarioLlm`, a scripted `LlmPort` implementation with per-node routing,
  sequence-per-call scripts, prompt-substring match rules and request capture
  for failure rendering (D-30).
- The twelve OBS-FR-12 assertion evaluators (`final_state_field_equals`,
  `final_state_field_matches`, `field_json_path_equals`, `node_executed`,
  `node_not_executed`, `edge_fired`, `route_taken`, `run_status`,
  `total_tokens_max`, `supersteps_max`, `parley_raised`,
  `final_state_snapshot`) over `AssertionContext`, each with an
  `insta`-frozen actionable failure rendering (D-29).
- `ScenarioRunner`, the `eval_scenarios!` macro (`libtest-mimic`
  `harness = false` custom test target), `ScenarioPaladinPort`,
  `CapturingSink`, and the `interrupt_after_superstep` crash/resume driver
  (D-31, D-32).
- Gated live mode (`--live` + `PALADIN_EVAL_LIVE` + a configured provider
  credential, all three required) behind the crate's own `live` feature;
  content-bearing assertions are skipped under live mode unless a scenario
  opts in (D-35).
- Classified a composition crate under ADR-0031's own extracted-crate scope
  language — see `.planning/decisions/0048-paladin-eval-composition-crate.md`
  (ADR-0048) — and registered as the twelfth publishable crate in the
  release pipeline.

## [0.9.0] - 2026-09-01

Crate did not exist at this version — created in this same v0.10.0 cycle
(Phase 28). Listed here only so this file's version history reads
consistently against its sibling crates' changelogs, which all carry a
`0.9.0` entry.
