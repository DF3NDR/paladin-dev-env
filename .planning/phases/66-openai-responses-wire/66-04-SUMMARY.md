---
phase: 66-openai-responses-wire
plan: 04
subsystem: llm-config
tags: [model-override, config-load, openai, responses-wire, reasoning-summary, resp-01, resp-05, resp-08]

requires:
  - phase: 50-llm-provider-parity
    provides: "`ModelOverride` and the per-provider `models` map that reaches each adapter config"
provides:
  - "`ModelOverride.wire`, `.reasoning_summary`, `.timeout_seconds` (public fields, YAML keys under `llm.openai.models.<id>`)"
  - "Public `#[non_exhaustive]` enums `registry::OpenAiWire { Chat, Responses }` and `registry::ReasoningSummary { Auto, Concise, Detailed }`"
  - "`registry::OPENAI_PROBED_SUMMARY_LEVELS` (crate-private, ships empty), read by `config::layers` at load"
  - "Config-load refusals for the three keys under a non-openai provider, an unprobed summary level and a zero timeout"
affects: [66-05 wire selector and per-model timeout, 66-06, 66-07 summary request, 66-12 MIGRATION 12.5 rows, 66-15 probe-accepted list]

tech-stack:
  added: []
  patterns:
    - "Hand-written `Deserialize` over a string so an unknown spelling fails with an error naming the valid ones through the `config` crate too"
    - "Refuse a key a provider does not read at `resolve`, beside the `reasoning_wire` refusal, rather than relying on `deny_unknown_fields` of a shared struct"

key-files:
  created: []
  modified:
    - crates/paladin-llm/src/registry/mod.rs
    - crates/paladin-llm/src/config/layers.rs
    - crates/paladin-llm/src/config/bridge.rs
    - crates/paladin-llm/CHANGELOG.md

key-decisions:
  - "`OpenAiWire` and `ReasoningSummary` implement `Deserialize` by hand over a `String` (derive kept for `Serialize` only). The derived impl works through serde_json, but the `config` crate's YAML path reports `enum X does not have variant constructor response`, which names no valid spelling; the plan's truth requires the valid spellings in the load error."
  - "For `openai`, `resolve` runs `ModelOverride::validate` on every override and reports a failure as a load problem, so a zero `timeout_seconds` (and any other invalid override) is refused at config load rather than only at adapter construction."
  - "The accepted summary list ships empty (FA-04): every `reasoning_summary` in YAML is refused at load until plan 66-15 fills it from the probe."

patterns-established:
  - "Refusal wording: `<subject>: \`llm.<provider>.models.<model>.<key>\` is only read by the \`openai\` provider`, built on `subject(provider, Some(model))` so the model id is escaped and bounded"

requirements-completed: []  # RESP-01, RESP-05, RESP-08 advanced (the operator keys exist and load) but not complete: the selector, the per-model timeout and the summary request are read by plans 66-05 to 66-07; RESP-08's configuration opt-in stays closed until the probe fills the accepted list (FA-04)

coverage:
  - id: D1
    description: "`wire: responses|chat` and `timeout_seconds` under `llm.openai.models.<id>` reach `OpenAIConfig.model_overrides` unchanged through `openai_from_layers`"
    requirement: RESP-01
    verification:
      - kind: unit
        ref: "cargo test -p paladin-llm --lib config::bridge: openai_model_override_keys_reach_the_adapter_config ok"
        status: pass
    human_judgment: false
  - id: D2
    description: "`OpenAiWire` and `ReasoningSummary` are public, `#[non_exhaustive]`, snake_case, `Display` the YAML spelling and carry a compiling `# Examples`; a misspelt wire or level fails naming the valid spellings"
    requirement: RESP-08
    verification:
      - kind: unit
        ref: "registry::tests: the_wire_and_summary_enums_round_trip_through_serde, a_misspelt_wire_or_summary_level_names_the_valid_spellings ok; make check-api-examples exit 0 (105 entry points)"
        status: pass
    human_judgment: false
  - id: D3
    description: "A key under any provider other than `openai` is refused at load with a problem line naming provider, model and key; under `openai` wire and timeout load"
    requirement: RESP-05
    verification:
      - kind: unit
        ref: "cargo test -p paladin-llm --all-features --lib config::layers: openai_responses_keys_are_refused_outside_openai ok (kimi, anthropic, acme x three keys)"
        status: pass
    human_judgment: false
  - id: D4
    description: "No `reasoning_summary` level loads before the probe: the refusal names the level, `none yet` and `66-SEED-PROBE.md`"
    requirement: RESP-08
    verification:
      - kind: unit
        ref: "layers::tests::an_unprobed_reasoning_summary_level_is_refused_at_load ok (auto, concise, detailed each refused; asserts the accepted list is empty)"
        status: pass
    human_judgment: false
  - id: D5
    description: "`ModelOverride::validate` refuses `timeout_seconds: 0` naming the field, accepts 1; `apply_to` ignores the three fields; a zero timeout is refused at config load"
    requirement: RESP-05
    verification:
      - kind: unit
        ref: "registry::tests: a_zero_per_model_timeout_is_refused_naming_the_field, apply_to_ignores_the_wire_summary_and_timeout_keys; layers::tests::a_zero_per_model_timeout_is_refused_at_load ok"
        status: pass
    human_judgment: false
  - id: D6
    description: "No `paladin-ports` change, facade API baseline unchanged, semver clean"
    requirement: RESP-01
    verification:
      - kind: other
        ref: "make api-surface exit 0 'API surface unchanged' (4331 items); ./scripts/check-semver.sh --package paladin-llm exit 0 (222 pass); git diff --stat HEAD -- crates/paladin-ports/ empty"
        status: pass
    human_judgment: false

duration: 25min
completed: 2026-12-10
status: complete
---

# Phase 66 Plan 04: Per-model wire, timeout and reasoning-summary keys Summary

**Three typed per-model keys (`wire`, `timeout_seconds`, `reasoning_summary`) travel from `llm.openai.models.<id>` YAML to `OpenAIConfig.model_overrides`, and config load refuses them under any other provider, a zero timeout, and every summary level until the probe has accepted one.**

## Performance

- **Duration:** about 25 min (start time not captured at the top of the run; most of it cargo builds)
- **Completed:** 2026-12-10
- **Tasks:** 2 of 2 (tracer and refusals, committed together as the plan directs)
- **Files modified:** 4

## Accomplishments

- `OpenAiWire { Chat, Responses }` and `ReasoningSummary { Auto, Concise, Detailed }`: public, `#[non_exhaustive]`, snake_case on the wire, `Display` writing the YAML spelling, each with a compiling `# Examples` block. `ReasoningSummary`'s rustdoc states the spelling is passed to the vendor exactly (D-14) and that a level outside the three is a follow-up variant (FA-14).
- Three new `ModelOverride` fields with rustdoc naming their YAML keys; `validate` refuses `timeout_seconds: 0`; `apply_to` untouched. The struct `# Examples` shows the timeout field.
- `OPENAI_PROBED_SUMMARY_LEVELS: &[ReasoningSummary] = &[]` for plan 66-15 to fill.
- `config/layers.rs::resolve`: for a non-openai provider one problem line per present key (provider, model, key); for `openai`, override validation at load plus the probe-accepted check naming the level, `none yet` and `66-SEED-PROBE.md`.
- `crates/paladin-llm/CHANGELOG.md` `[Unreleased]` `### Added` entry stating that nothing reads the fields yet and that no summary level is accepted before the probe.

## Task Commits

1. **Task 1 (tracer) and Task 2: keys, enums, refusals, CHANGELOG** - `4603e09` (feat), one commit by the plan's own instruction

**Plan metadata:** committed separately with this summary (docs: complete plan).

## Gate results

`make api-surface`, verbatim:

```
Checking public API surface (toolchain: nightly-2026-09-20)...
Checking API surface for changes...
Extracting public API surface using cargo-public-api (toolchain: nightly-2026-09-20)...
API surface extracted to /tmp/tmp.KJQ1ga8tsA (4331 items)
API surface unchanged
```

Exit 0, as the plan predicted (the enums are not facade re-exports). No baseline refresh was run. `./scripts/check-semver.sh --package paladin-llm`: `222 checks: 222 pass, 32 skip`, `0 failure(s)`, exit 0. Plan 66-12 writes MIGRATION 12.5 rows from the keys listed above; the new public enums need an `N`-style row only if the register tracks `paladin-llm` additions there.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Derived `Deserialize` did not name the valid spellings through the `config` crate**
- **Found during:** Task 1 (first run of `a_misspelt_wire_or_summary_level_names_the_valid_spellings`)
- **Issue:** with `#[derive(Deserialize)]`, `wire: response` loaded through `config::Config` fails with `enum OpenAiWire does not have variant constructor response`, which names no valid spelling. serde_json would have named them; the YAML load path does not. The plan's truth requires the error to name the valid spellings.
- **Fix:** hand-written `Deserialize` for both enums (deserialize a `String`, match, else `serde::de::Error::unknown_variant(other, &[...])`); `Serialize` stays derived with `rename_all = "snake_case"`.
- **Files modified:** crates/paladin-llm/src/registry/mod.rs
- **Commit:** 4603e09

**2. [Rule 1 - Lint] clippy `field_reassign_with_default` in two new tests**
- **Found during:** Task 2 verify (`cargo clippy ... -D warnings`)
- **Fix:** struct-update construction in the two tests.
- **Commit:** 4603e09

### Interpretation notes (no fix needed)

**3. Tracer gate run as the autonomous branch.** The tracer's verify (`registry::` and `config::bridge` suites) was re-run green before Task 2; no intermediate commit, per the plan's single-commit instruction.

**4. Zero-timeout refusal at load.** The plan says "through the existing override-validation path". That path (`ModelRegistry::with_overrides`) runs at adapter construction, not at config load, so `resolve` calls `ModelOverride::validate` for `openai` overrides and reports a failure as a load problem. Other invalid openai overrides are therefore also reported earlier; they were refused at construction before, so no configuration that loaded cleanly is newly broken.

**5. Requirements left Pending.** RESP-01, RESP-05 and RESP-08 are advanced, not delivered: nothing reads the three fields yet (plans 66-05 to 66-07), and per FA-04 RESP-08's configuration opt-in stays closed until plan 66-15 fills the accepted list. `requirements mark-complete` was not run.

**Total deviations:** 2 auto-fixed (Rule 1), 3 interpretation notes. **Impact on plan:** none beyond the hand-written `Deserialize`.

## Issues Encountered

None beyond the deviations above.

## Authentication Gates

None. No live vendor call was made.

## Verification Run

- `cargo test -p paladin-llm --lib registry::` (tracer): 46 passed; `cargo test -p paladin-llm --lib config::bridge`: 4 passed
- `cargo test -p paladin-llm --all-features --lib config::`: 144 passed; `... registry::`: 96 passed; full `cargo test -p paladin-llm --all-features --lib`: 1657 passed, 0 failed
- `make api-surface`: exit 0, unchanged; `make check-api-examples`: exit 0 (105 entry points)
- `cargo clippy -p paladin-llm --all-features --all-targets -- -D warnings`: exit 0
- `cargo fmt --all --check`: exit 0
- `./scripts/check-semver.sh --package paladin-llm`: exit 0
- `cargo check --workspace --all-targets`: clean; `cargo test --test config_example_roundtrip`: 16 passed
- `git diff --stat HEAD -- crates/paladin-ports/`: empty before the commit (no `paladin-ports` change)

## Known Stubs

None. `OPENAI_PROBED_SUMMARY_LEVELS` is intentionally empty (D-14, FA-04) and is filled by plan 66-15; the three `ModelOverride` fields are not yet read by the adapter, which is the plan's stated scope.

## Threat Flags

None new. T-66-11 (keys under the wrong provider) is mitigated by the resolve-time refusal and the table test over kimi, anthropic and acme; T-66-12 (unprobed summary levels) by the typed enum plus the empty accepted list and a load error naming the evidence file; T-66-13 (zero timeout) by `validate` and the load-time refusal.

## Next Phase Readiness

Plan 66-05 can read `model_overrides[<id>].wire` and `.timeout_seconds` directly (they are not profile fields, so `apply_to` does not carry them). Plan 66-15 fills `OPENAI_PROBED_SUMMARY_LEVELS` and flips `an_unprobed_reasoning_summary_level_is_refused_at_load`'s empty-list assertion.

## Self-Check: PASSED

- FOUND: crates/paladin-llm/src/registry/mod.rs (contains `pub wire: Option<OpenAiWire>`, `OPENAI_PROBED_SUMMARY_LEVELS`)
- FOUND: crates/paladin-llm/src/config/layers.rs (contains `reasoning_summary` refusal)
- FOUND commit: 4603e09
