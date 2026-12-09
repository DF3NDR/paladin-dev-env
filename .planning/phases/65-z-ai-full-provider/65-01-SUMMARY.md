---
phase: 65-z-ai-full-provider
plan: 01
subsystem: llm-config
tags: [paladin-llm, z-ai, glm, llm-config, provider-factory, semver, migration-register]

requires:
  - phase: 50-llm-config-blocks
    provides: D-13 per-field layering (block, then env, then compiled default) and the block-driven factory suite
provides:
  - "`LlmConfig.zai: Option<LlmProviderConfig>` with its `get_provider_config(\"zai\")` arm and recogniser entry"
  - "An `llm.zai` YAML block (with `${ZAI_API_KEY}` placeholder and `ZAI_*` per-field fallback) driven to the mock vendor wire"
  - "paladin-llm half of the deliberate break measured and registered (MIGRATION 12.2 Y row, allowlist entry, crate-wide lint allow)"
  - "z.ai exercised as a block-driven provider in the factory suite; three vacuity guards green under `--no-default-features --features zai`"
affects: [65-02, 65-04, 65-08, paladin-ai facade register, MIGRATION 12.1/12.5]

tech-stack:
  added: []
  patterns:
    - "Provider-to-field invariant test (`every_compiled_provider_name_has_an_llm_block_field`) so an env-only provider cannot return"
    - "Break measured with cargo-semver-checks before any allow; allow, 12.2 row and allowlist entry land in the same commit as the field"

key-files:
  created:
    - .planning/phases/65-z-ai-full-provider/65-SEMVER-MEASUREMENT.md
  modified:
    - crates/paladin-llm/src/config/llm.rs
    - crates/paladin-llm/src/config/bridge.rs
    - crates/paladin-llm/src/provider_factory.rs
    - crates/paladin-llm/Cargo.toml
    - MIGRATION.md
    - .cargo/semver-checks-allowlist.toml

key-decisions:
  - "No layering change: per-field resolution stays per-agent model, then `llm.zai`, then `ZAI_*`, then compiled default (D-13)"
  - "`LlmConfig::validate` loses its z.ai-only feature-aware branch, so `default_provider: \"zai\"` validates in every build like every other provider"
  - "`LlmConfig` stays exhaustive (no `#[non_exhaustive]`); the field is the roadmap's one accepted break"
  - "The facade (`paladin-ai`) half of the register is deferred to plan 65-04"

patterns-established:
  - "Block-driven suite has no provider exception list: `block_driven_names()` is `provider_names()`"

requirements-completed: [ZAI-01, ZAI-02, ZAI-06]

duration: 15min
completed: 2026-12-09
status: complete
---

# Phase 65 Plan 01: llm.zai Block, Registered Break and Factory Suite Summary

**An operator's `llm.zai` YAML block (with `${ZAI_API_KEY}` placeholder and per-field `ZAI_*` fallback) now configures z.ai end to end to the mock wire; the paladin-llm `LlmConfig.zai` break is measured and registered in the same commit; the three z.ai vacuity guards pass because z.ai is genuinely block-driven.**

## Performance

- **Duration:** about 15 min in this continuation (Task 1 ran in the prior executor session)
- **Completed:** 2026-12-09
- **Tasks:** 2 of 2 (Task 1 tracer approved at the human-verify gate; Task 2 TDD)
- **Files modified:** 7 (6 source/governance files + 1 measurement file)

## Accomplishments

- `LlmConfig.zai` field, accessor arm and recogniser entry; YAML `llm.zai` block deserialises with the placeholder kept verbatim; `get_provider_config("zai")` and `("ZAI")` both resolve it.
- Tracer test `zai_llm_block_from_yaml_builds_the_adapter_and_reaches_the_mock_wire` proves the bearer is the variable's value and the placeholder text never reaches the wire.
- paladin-llm break measured (`constructible_struct_adds_field`, `LlmConfig.zai` only) and registered: MIGRATION 12.2 Y row, allowlist entry, crate-wide lint allow.
- z.ai joins the block-driven factory suite; precedence, `ZAI_BASE_URL` fallback and unset-placeholder behaviour pinned like Kimi.
- `LlmConfig::validate` no longer has a feature-aware registry branch.

## Task Commits

1. **Task 1 (tracer): llm.zai YAML block to the mock wire, break measured and registered** - `829456a010d16ccfee660da74c90304971ca4ad2` (feat)
2. **Task 2: z.ai joins the block-driven factory suite** - `6a806d761c04d408a8dc547c9c9c54bac8b9ca03` (test)

**Task 1 commit:** `829456a010d16ccfee660da74c90304971ca4ad2`

## RED evidence

Task 1, before the field existed, `cargo test -p paladin-llm --features zai --lib -- config::llm provider_factory`:

```
error[E0609]: no field `zai` on type `llm::LlmConfig`   --> crates/paladin-llm/src/config/llm.rs:1064:28
error[E0560]: struct `llm::LlmConfig` has no field named `zai`   --> crates/paladin-llm/src/config/llm.rs:1092:13
error[E0609]: no field `zai` on type `llm::LlmConfig`   --> crates/paladin-llm/src/provider_factory.rs:1685:24
error: could not compile `paladin-llm` (lib test) due to 3 previous errors
```

Task 2, before the suite edits, `cargo test -p paladin-llm --no-default-features --features zai --lib provider_factory`:

```
test provider_factory::tests::every_config_recognised_and_compiled_provider_name_resolves_through_create ... FAILED
test provider_factory::tests::from_config::create_from_config_builds_each_provider_from_its_block ... FAILED
test provider_factory::tests::from_config::concurrent_create_from_config_builds_independent_adapters ... FAILED
test result: FAILED. 15 passed; 3 failed; 0 ignored; 0 measured; 440 filtered out
```

(Task 2's RED was captured after Task 1 had added the field, so these three fail only on the vacuity guards, not on compilation.)

## Vacuity guards before and after

| Test (`--no-default-features --features zai`) | Before | After |
|---|---|---|
| `every_config_recognised_and_compiled_provider_name_resolves_through_create` | FAILED (no spelling exercised, vacuous) | ok (`"zai"` in `CONFIG_RECOGNISED_SPELLINGS`, now `[&str; 11]`) |
| `create_from_config_builds_each_provider_from_its_block` | FAILED (empty `wire_cases()`) | ok (z.ai `WireCase` `zai-block-model`) |
| `concurrent_create_from_config_builds_independent_adapters` | FAILED (empty `block_driven_names()`) | ok (`block_driven_names()` is `provider_names()`) |
| Totals | 15 passed, 3 failed | 22 passed, 0 failed |

The three guards' assertion lines were not touched; `git diff` for the guard strings (`no compiled-in spelling was exercised`, `this build compiles at least one provider`, `names.is_empty`) shows no removed lines. The four `not(feature = "zai")` build-shape exclusions are untouched (count 4 before and after).

Other runs after Task 2: `--features zai` 26 passed; `--all-features` 51 passed; default features 20 passed; all 0 failed. Clippy `-D warnings` clean on `--no-default-features --features zai --all-targets` and default `--all-targets`; `cargo fmt --all --check` clean.

## Credential review (security.instructions.md)

- `LlmProviderConfig`'s `Debug` prints `<redacted>` for `api_key` and the field is `skip_serializing`; test `a_zai_block_key_never_reaches_debug_or_serialised_output` proves both for `LlmConfig.zai` (neither the literal nor a substring appears in `Debug` or `serde_json` output).
- No log line added in either task interpolates a key. Task 2 touched only tests and one comment.
- The z.ai preset keeps `redirect_policy: Some(reqwest::redirect::Policy::none())` (`crates/paladin-llm/src/zai/adapter.rs:436`), so the bearer cannot follow a redirect to another host; unchanged.
- The unset-placeholder path is a construction error naming provider, model and `ZAI_API_KEY`, never a value (`zai_unset_placeholder_is_a_named_error_and_not_configured`).
- No SAST gates Rust here; this manual review is the control (per CLAUDE.md). `make security` is not run in this plan (no dependency change).

## Semver measurement (Task 1)

`cargo-semver-checks 0.50.0`, baseline `0.11.1`, `--release-type patch`. Before the allow, `./scripts/check-semver.sh --package paladin-llm` exited 1 with 223 checks (222 pass, 1 fail): `constructible_struct_adds_field`, `LlmConfig.zai` only. After the register edit it exited 0 (222 pass, 32 skip). `./scripts/check-migration-allowlist.sh` exits 0; `make api-surface` unchanged (4331). Recorded in `65-SEMVER-MEASUREMENT.md`; the facade section reads "Measured in plan 65-04."

## Deviations from Plan

None - plan executed exactly as written. The Task 2 steps (including adding `feature = "zai"` to the `chat_response` and `chat` closure `cfg` lists) were as specified. Task 1's measured lint matched the expected single lint, so the stop condition did not fire.

## Issues Encountered

None. Disk stayed above the 5G precondition (9G free at Task 2 start).

## Known Stubs

None.

## Threat Flags

None. No new network endpoint, auth path or trust-boundary surface beyond the planned `LlmConfig.zai` field (T-65-01..T-65-05 addressed as planned).

## Next Phase Readiness

- The paladin-ai facade half of the register is plan 65-04 (owner checkpoint on assumption A1); until then `./scripts/check-semver.sh --package paladin-ai` may be red if the facade fires. Do not push the phase branch for review before 65-04 completes.
- MIGRATION 12.1/12.5/12.8 rows and CHANGELOG entries belong to plan 65-08.

## Self-Check: PASSED

- Commits `829456a` and `6a806d7` present in `git log`.
- Files present: `crates/paladin-llm/src/config/llm.rs`, `crates/paladin-llm/src/config/bridge.rs`, `crates/paladin-llm/src/provider_factory.rs`, `.planning/phases/65-z-ai-full-provider/65-SEMVER-MEASUREMENT.md`.
