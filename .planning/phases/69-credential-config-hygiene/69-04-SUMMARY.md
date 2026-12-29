---
phase: 69-credential-config-hygiene
plan: 04
subsystem: orchestration-triggers
tags: [trigger, fail-closed, thiserror, non-exhaustive, paladin-core, orchestrator]

requires: []
provides:
  - "paladin_core::platform::container::trigger::TriggerConditionError (#[non_exhaustive]: PayloadConditionsUnsupported, CooldownUnsupported)"
  - "TriggerCondition::validate"
  - "Fail-closed Trigger::matches_event (false) and Trigger::start_processing (Err)"
  - "Refusal at Orchestrator::create_workflow_listener (index-naming) and WorkflowEventListener::create_trigger"
affects: [69-17]

tech-stack:
  added: []
  patterns:
    - "Fence, not finish: an unimplemented condition is a typed refusal at every entry point, never an implicit always-true"
    - "Validation lives on the data type (validate()) and is re-checked at use (matches_event, start_processing), so struct literals, serde and post-build mutation cannot bypass registration"

key-files:
  created: []
  modified:
    - crates/paladin-core/src/platform/container/trigger.rs
    - src/application/services/orchestration/mod.rs
    - crates/doc-examples/src/orchestration.rs
    - docs/src/user-guides/orchestration.md
    - crates/paladin-core/CHANGELOG.md

key-decisions:
  - "Payload is checked before cooldown, a fixed precedence; any Some cooldown (Some(0) included) is refused"
  - "create_workflow_listener maps the typed error to OrchestratorError::ConfigurationError (`workflow listener condition {index}: {error}`); create_trigger maps it to ListenerError::InvalidConfiguration (`workflow listener condition 0: ...`, since it only ever clones the first condition)"
  - "No JSONPath dependency: paladin-core/Cargo.toml is unchanged; Trigger::new and with_config stay infallible"
  - "Tracer gate pre-approved by user (2026-12-16)"

patterns-established:
  - "Error text names the feature only, never a JSONPath or payload value (asserted by a test that plants a path and checks it is absent)"

requirements-completed: []  # HYG-09 contribution recorded below; plan 69-17 (phase gate) ticks every HYG requirement

duration: n/a
completed: 2026-12-16
status: complete
---

# Phase 69 Plan 04: Trigger payload-condition and cooldown stubs become typed refusals Summary

**A trigger carrying a payload condition or a cooldown can no longer match or start: `TriggerCondition::validate()` refuses both with a typed `TriggerConditionError`, `Trigger::matches_event` fails closed, `Trigger::start_processing` returns `Err`, and workflow listener registration refuses the whole listener naming the first bad condition index.**

## Accomplishments

- Task 1 (tracer, HYG-09): `TriggerConditionError` (`thiserror`, `#[non_exhaustive]`, `Debug/Clone/PartialEq/Eq`) with `PayloadConditionsUnsupported` and `CooldownUnsupported`; `TriggerCondition::validate`. `Trigger::matches_event` returns `false` first when `validate()` fails; `Trigger::start_processing` returns `Err(e.to_string())` before touching any state. Both TODO comments (payload at the old :216, cooldown at the old :261) are gone. `Orchestrator::create_workflow_listener` validates every condition in declaration order and fails with `OrchestratorError::ConfigurationError("workflow listener condition {index}: ...")`; `WorkflowEventListener::create_trigger` validates the condition it clones and fails with `ListenerError::InvalidConfiguration`. Rustdoc on every new item and the two changed methods, with two doc tests (one shows `validate()` refusing a cooldown).
- Task 2: the `events` doc example sets `cooldown_seconds: None` and its rustdoc says payload conditions and cooldowns are refused; `orchestration.md` no longer lists them as working and names `PayloadConditionsUnsupported` / `CooldownUnsupported`, the registration failure, and the never-matches/never-starts guarantee for a trigger built another way; `paladin-core/CHANGELOG.md` Unreleased has "Added" (the two new items) and "Changed" (the two behaviour changes).

## Requirement contribution

- **HYG-09:** delivered (D-13, D-14, D-21, D-17 crate changelog). Not ticked; plan 69-17 ticks it and writes the root MIGRATION rows.

## Task Commits

1. Task 1 (tracer): `5c31cd90` fix(69-04): refuse unevaluated trigger payload conditions and cooldowns (HYG-09, D-21)
2. Task 2: `d6c3b5af` docs(69-04): orchestration guide and example state the trigger refusals (HYG-09, D-17)

Tracer gate pre-approved by user. Its `<verify>` was re-run after the Task 1 commit and passed: `20 passed` (trigger lib), `2 passed` (trigger doc tests), `103 passed` (orchestration lib), clippy clean.

## RED run (quoted)

Tests were added first, over code with no `validate` and no `TriggerConditionError`. `cargo test -p paladin-ai-core --lib trigger --offline` failed to compile, `12 previous errors`, for example:

```
error[E0599]: no method named `validate` found for struct `TriggerCondition` in the current scope
   --> crates/paladin-core/src/platform/container/trigger.rs:748:37
error[E0433]: cannot find type `TriggerConditionError` in this scope
   --> crates/paladin-core/src/platform/container/trigger.rs:752:28
error: could not compile `paladin-ai-core` (lib test) due to 12 previous errors
```

The orchestration tests (`create_workflow_listener_*`, `create_workflow_refuses_listener_with_cooldown`, `create_trigger_refuses_listener_holding_cooldown_condition`) were written in the same RED step; they sit in the root crate, which depends on the failing core crate, so they were not compiled separately. They went green with the implementation.

## GREEN runs

- `cargo test -p paladin-ai-core --lib trigger --offline`: `20 passed; 0 failed` (14 new).
- `cargo test -p paladin-ai-core --doc trigger --offline`: `2 passed; 0 failed`.
- `cargo test -p paladin-ai --lib orchestration --offline`: `103 passed; 0 failed` (6 new, including `create_workflow_listener_refuses_payload_condition_naming_index`, `create_workflow_listener_names_first_invalid_condition_in_order`, `create_trigger_refuses_listener_holding_cooldown_condition`).
- `cargo clippy -p paladin-ai-core -p paladin-ai --all-targets --offline -- -D warnings`: clean.
- `cargo fmt --check`: clean (after `cargo fmt -p paladin-ai-core -p paladin-ai`, which changed only the two Task 1 files).
- `make check-doc-examples`, `make check-doc-models`, `make check-changelogs`: pass. `scripts/check-key-shapes.sh`: `OK: 5482 file(s) scanned, 0 credential key shape(s)`.

Acceptance greps: no `TODO` left in `trigger.rs`; `pub enum TriggerConditionError` count 1; `non_exhaustive` present; `git diff HEAD -- crates/paladin-core/Cargo.toml` empty; `Trigger::new` and `with_config` still `-> Self`; `cooldown_seconds: Some` count in the doc example 0; `PayloadConditionsUnsupported` in the guide 1; `TriggerConditionError` in the crate CHANGELOG 1.

Test coverage of the plan's edge cases: payload-wins-when-both (`validate_payload_wins_when_both_are_set`); empty and `cooldown_seconds: None` Ok and behaviour unchanged (`validate_ok_*`, `valid_trigger_behaviour_is_unchanged`); `Some(0)` refused (`validate_refuses_zero_cooldown`); struct-literal, serde-deserialised (cooldown 60 in the wire form) and post-build-mutation triggers never match and never start (`literal_trigger_*`, `deserialised_trigger_*`, `post_build_mutation_is_caught`); a refused `start_processing` leaves status, attempt count and worker id untouched; listener with one valid and one invalid condition refused as a whole and the error names `condition 1`; an end-to-end `create_workflow` with a cooldown listener fails.

## Manual credential-handling review

Not a credential path. The one disclosure surface is the error text (T-69-12): the messages name the feature only, and `error_messages_say_not_implemented_and_echo_nothing` plants a JSONPath in `payload_conditions` and asserts it is absent from both the typed error and the `OrchestratorError` text. The webhook delivery code is untouched.

## Deviations from Plan

**1. Test-helper style (no behaviour change).** The doc example's cooldown line lost its trailing comment together with `Some(300)`, as the plan asked for a comment-free replacement; the refusal is stated in the function's rustdoc instead.

**2. `create_trigger` error text says `condition 0`.** The plan asked for the existing invalid-configuration variant; since `create_trigger` only ever clones `conditions.first()`, the message names index 0 so it reads like the registration error.

No Rule 1-4 deviations. No existing test relied on the stub: every existing `Trigger::new` caller already passed empty payload conditions and no cooldown, as the plan predicted.

## Known Stubs

None. The two stubs this plan targeted are removed; payload matching and cooldown tracking remain unimplemented by design and are refused (owner decision D-21; JSONPath and cooldown tracking are deferred to their own phases).

## Threat Flags

None. No new endpoint, auth path or trust boundary. Threats T-69-10 (fail-closed matching, tested by literal and by serde), T-69-11 (registration refusal naming the index) and T-69-12 (no payload or path in messages) are mitigated; T-69-SC accepted (no crate added).

## Follow-ups

- 69-17: tick HYG-09; add the root MIGRATION rows for the two behaviour changes (`matches_event` now `false`, `start_processing` now `Err` for such triggers) and the new public items, as the plan assigns.
- `WorkflowEventListener::should_process` (orchestration/mod.rs) still uses its own loose substring matching and ignores `source_pattern`, `min_priority` and time conditions. That is pre-existing and out of scope for HYG-09; it is not made worse, since registration now refuses the unevaluated conditions.

## Self-Check: PASSED

- All five modified files and this SUMMARY: FOUND.
- Commits `5c31cd90` and `d6c3b5af`: FOUND in `git log`.
