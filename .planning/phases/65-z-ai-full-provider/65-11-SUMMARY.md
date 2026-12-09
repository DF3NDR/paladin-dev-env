---
phase: 65-z-ai-full-provider
plan: 11
subsystem: llm
tags: [zai, adapter, reasoning-effort, default-model, adr-0061, owner-rulings]

requires:
  - phase: 65-z-ai-full-provider
    provides: "65-10: the dated seed and effort transcripts, five seeded z.ai rows and the owner rulings"
provides:
  - "z.ai effort wire declared as ReasoningWire::TopLevelEffort, seeded per model from 65-EFFORT-PROBE.md (verified_on 2026-12-09)"
  - "ZAI_DEFAULT_MODEL = glm-5.4 and a five-entry ZAI_FALLBACK_MODELS led by it, propagated to the example config, the full fixture, .env.example, the registry literals and the reasoning_unset golden"
  - "Adapter tests that describe the post-probe truth (seeded default is profiled; an unseeded id is not; seeded effort levels reach the wire; everything else is refused before any HTTP call)"
affects: [65-12]

tech-stack:
  added: []
  patterns:
    - "Owner ruling applied as named edits only; no-change rulings proven by an unchanged diff of the code they govern"
    - "Absence pin: a request with no effort carries no reasoning field, asserted as a full body literal for every seeded model and an unseeded id"

key-files:
  created: []
  modified:
    - crates/paladin-llm/src/zai/adapter.rs
    - crates/paladin-llm/src/registry/seeded.rs
    - crates/paladin-llm/src/registry/mod.rs
    - crates/paladin-llm/tests/golden/reasoning_unset/zai.json
    - docs/src/user-guides/reasoning-effort.md
    - docs/src/user-guides/switching-providers.md
    - config.example.yml
    - tests/fixtures/config/config.example.full.yml
    - .env.example

key-decisions:
  - "Default model is glm-5.4 (owner ruling 1, against the executor's earlier recommendation)"
  - "ZAI_FALLBACK_MODELS keeps all five probed ids (all answered HTTP 200, none failed): glm-5.4, glm-5.3, glm-5.2, glm-5.1, glm-5"
  - "Effort uses the existing TopLevelEffort wire with the measured levels plus auto; off stays refused (owner ruling 3)"

requirements-completed: [ZAI-05]  # quota-body shapes are owner-accepted unverified, see Rulings applied item 4
status: complete
completed: 2026-12-09
---

# Phase 65 Plan 11: Apply the owner's z.ai probe rulings Summary

**z.ai now declares the top-level `reasoning_effort` wire with per-model levels seeded from the 2026-12-09 probe, and `glm-5.4` is the shipped default model, named identically by the adapter, the example config, the full fixture and the env template.**

## Performance

- **Tasks:** 2 of 2 (Task 1 tracer, approved by the owner at the tracer gate; Task 2 auto)
- **Commits:** `6e7f3fb` (Task 1), `2111ce7` (Task 2)
- **Public surface:** unchanged (`make api-surface` reports "API surface unchanged", 4331 items);
  `git diff aa8e21c HEAD -- crates/paladin-llm/src/reasoning.rs crates/paladin-ports/` is empty

## Rulings applied

1. **Default model glm-5.4 -- applied.** `ZAI_DEFAULT_MODEL` and the head of `ZAI_FALLBACK_MODELS` (Task 2, `2111ce7`): `crates/paladin-llm/src/zai/adapter.rs`, `registry/mod.rs` (two `ZaiConfig::new` literals), `config.example.yml`, `tests/fixtures/config/config.example.full.yml`, `.env.example`, `tests/golden/reasoning_unset/zai.json`, `docs/src/user-guides/switching-providers.md`. Doc comment cites 65-SEED-PROBE.md owner ruling 1, not docs.z.ai.
2. **Stop cap for glm-5.3 / glm-5.4 -- no change to behaviour.** The adapter-wide `StopSupport::Supported { max: Some(1) }` is untouched; `git diff c428b91 HEAD` for the adapter shows no code line of it changed. The module-doc F8 note now cites the transcript and calls 1 "a floor and not a measured cap". The `up to 4` seed for glm-5/5.1/5.2 was already in place from 65-10.
3. **Effort wire, option B -- applied** (Task 1, `6e7f3fb`): `Unsupported` became `ReasoningWire::TopLevelEffort`; glm-5.3/5.4 seed `low`, `high`, `max` plus `auto`; glm-5/5.1/5.2 seed `minimal`, `low`, `medium`, `high`, `xhigh`, `max` plus `auto`; `off` is unseeded and refused. A request with no effort stays byte-identical (pinned). Gap items C (additive variant to recover `off`) and D (re-probe of `reasoning_effort: "none"`) are not built here.
4. **Quota mapping -- no change.** `ZAI_QUOTA_CODES` is untouched (no diff line); its doc comment already says owner-accepted unverified and cites 65-SEED-PROBE.md "429 re-verification". No 429 was captured; all 26 non-200 answers were 400s with codes 1210 or 1214, outside the list.
5. **`regain_hint` -- no change.** Stays `None`; no diff line touches it.
- **A. Temperature bound for glm-5.3/5.4 -- no change.** Seed stays `Range(0.0, 1.0)`.
- **B. Penalties -- no change.** Seed stays `NotSent`.

## Task 1 evidence (tracer, `6e7f3fb`)

- Effort seeded from 65-EFFORT-PROBE.md (verified_on 2026-12-09). `zai_a_request_with_no_effort_carries_no_reasoning_field` pins the full body literal for all five seeded models and an unseeded id, and was green both on the old `Unsupported` wire and after the change.
- Tests: `zai_declares_no_reasoning_wire` became `zai_declares_the_top_level_effort_wire`; the refusal test split into `zai_seeded_levels_reach_the_wire_exactly_per_model` and `zai_refuses_what_the_probe_did_not_evidence_before_any_http_call` (mock expects 0 hits); the known red `zai_default_model_is_unprofiled_and_the_response_says_so` became `zai_seeded_default_model_is_profiled_and_an_unseeded_model_is_not` (`seeded::ZAI.is_empty()` count in adapter.rs is now 0).
- RED before the wire change: `zai::adapter::tests` 74 passed, 4 failed (the four tests named above). GREEN after: `zai::` 78 passed.
- Conformance fixture `effort_wire_value` reads `reasoning_effort` inline (public conformance surface untouched); `zai_seed_matches_the_transcript` asserts per-model effort and date; wire-row mutation test renamed `the_zai_declared_wire_row_cannot_be_demoted_edited_or_removed`.
- Docs: reasoning-effort.md wire row, five per-model rows and the Z.ai bullet; switching-providers.md heading "Z.ai (probed 2026-12-09)", unprofiled and stop bullets, behaviour row (usage measured 2026-12-09); adapter.rs module docs (provenance, F8, F9 effort table, usage, quota); seeded.rs header.

## Task 2 evidence (`2111ce7`)

- Test renamed to `zai_config_defaults_to_the_probed_endpoint_and_model_by_literal`; its literals now `glm-5.4` and `["glm-5.4", "glm-5.3", "glm-5.2", "glm-5.1", "glm-5"]` (written first and seen red, then the constants changed).
- Fallback list: no id removed. All five ids answered the 2026-12-09 probe (HTTP 200) and none failed, so `glm-5.3` is kept second. The list is now five entries, so the drift bound in `zai_fallback_list_leads_with_the_default_model` widened from `1..=4` to `1..=5`.
- Verification, all green: `cargo test -p paladin-llm --all-features --lib` 1644 passed 0 failed; `zai::` suite; `the_shipped_example_config_builds_every_agent_it_describes` 1 passed; `config_example_roundtrip` 16 passed; `provider_swap_matrix` 57 passed; `make test-llm-examples` 76 passed; `make check-doc-config` 162 YAML blocks, 0 failed; `cargo fmt --all --check` clean; `cargo clippy -p paladin-llm --all-features --all-targets -- -D warnings` clean; `make api-surface` unchanged.

## Deviations from Plan

### Approved unplanned edits (owner-approved before Task 2)

**1. switching-providers.md default-model sentence and adapter.rs F4/F5/default-model module docs** -- the "default model (`glm-5.3`)" sentence and the F4 row, F5 row and the F4/F5 bullet in the adapter module docs were rewritten to say `glm-5.4` is the owner's probe-based choice and that the vendor's own examples still name `glm-5.3`. Included in `2111ce7`.

### Auto-fixed Issues

**2. [Rule 3 - Blocking] `tests/golden/reasoning_unset/zai.json` named the old default**
- **Found during:** Task 2 (`unset_reasoning_leaves_the_wire_body_unchanged` failed)
- **Issue:** the golden body of an unset-effort request carries the default model id, `glm-5.3`.
- **Fix:** hand-edited the one id to `glm-5.4` (the only diff, no bless switch used). This is an intended change, not a wire-shape change.
- **Files modified:** `crates/paladin-llm/tests/golden/reasoning_unset/zai.json`

**3. [Rule 1 - Bug] Stale "unprofiled / refused" comments in the example files this plan edits**
- **Found during:** Task 2
- **Issue:** `config.example.yml` said every z.ai model runs on the fallback profile and effort is refused until a probe is recorded; `.env.example` said no seed or effort probe has run. Both became false after the probe and Task 1.
- **Fix:** rewrote those comment lines to state the probe date, the default and the five seeded models. No key or value changed beyond `default_model` / `ZAI_MODEL`.
- **Files modified:** `config.example.yml`, `.env.example`

### Gap-plan items

None built here. Items C (additive `ReasoningWire` variant to recover `off`) and D (re-probe of `reasoning_effort: "none"`) from owner ruling 3, and the optional different-prompt stop re-probe from ruling 2, remain deferred follow-ups; the orchestrator plans them with `/gsd-plan-phase 65 --gaps` if wanted.

## Handoff to plan 65-12

Prose and files naming `glm-5.3` as the z.ai default that this plan did not touch (65-12 owns them):

- `docs/src/getting-started/configuration.md` line 145 (example block `default_model: "glm-5.3"`) and line 162 (table cell, compiled default `glm-5.3`); both must say `glm-5.4`.
- `crates/paladin-llm/README.md` line 37: "default model (`glm-5.3`)" and the same sentence's "not live-verified ... no seed probe or effort probe has run, so every Z.ai model is unprofiled and an explicit reasoning effort is refused", which is now false.
- `.env.example` still says "this release has no `llm.zai` block in config.yml, and a `zai:` section there is silently ignored" (pre-existing, and contradicted by the shipped `llm.zai` block); left unchanged because it predates this plan.
- Informational only: `crates/paladin-llm/examples/live_vendor_smoke.rs` lines 2808-2812 mention `glm-5.3` in a comment about documented effort levels; no edit needed.

What MIGRATION.md (12.1 row) and both CHANGELOGs must say:

- **Behavioural default change:** the z.ai default model (`ZAI_DEFAULT_MODEL`, `ZAI_MODEL` fallback, `llm.zai.default_model` in the shipped example) moves from `glm-5.3` to `glm-5.4`; a deployment that relied on the compiled default is now billed and answered by `glm-5.4`; pin `ZAI_MODEL=glm-5.3` or `default_model: "glm-5.3"` to keep the old behaviour. `ZAI_FALLBACK_MODELS` is now `glm-5.4, glm-5.3, glm-5.2, glm-5.1, glm-5` (five entries).
- **New capability:** an explicit reasoning effort is now accepted for the five seeded z.ai models over the top-level `reasoning_effort` field (glm-5.3/5.4: `low`, `high`, `max`, `auto`; glm-5/5.1/5.2: `minimal`, `low`, `medium`, `high`, `xhigh`, `max`, `auto`); `off` and budgets are still refused; requests with no effort are byte-identical to before. Any other model id stays unprofiled and refuses explicit effort.
- **Profiled models:** `glm-5`..`glm-5.4` no longer carry `paladin.unprofiled_model`; stop sequences up to 4 for glm-5/5.1/5.2, floor of 1 for glm-5.3/5.4 and unseeded ids.
- **Not changed:** quota code list (owner-accepted unverified), `regain_hint`, temperature bound, penalties; no public type, variant or field was added.

## Known Stubs

None.

## Threat Flags

None. No new endpoint, auth path or trust-boundary surface; T-65-35 does not apply (`regain_hint` unchanged); T-65-37 (default-model wallet impact) is recorded above for the MIGRATION row.

## Requirements

ZAI-05 is ticked: the dated live probe is recorded (65-SEED-PROBE.md, 65-EFFORT-PROBE.md, 2026-12-09), and the model table and effort profile are seeded from it with the owner-chosen default. Caveat: the quota-body shapes the requirement lists were not observable (no 429 could be provoked); the owner accepted that explicitly (ruling 4, owner-accepted unverified). ZAI-06 is not ticked (docs, rustdoc and the table sweep belong to 65-12).

## Self-Check: PASSED

- Commits `6e7f3fb` and `2111ce7` present in `git log`.
- `grep -c 'pub const ZAI_DEFAULT_MODEL: &str = "glm-5.4"'` in adapter.rs is 1; `default_model: "glm-5.4"` appears once in each of `config.example.yml` and `tests/fixtures/config/config.example.full.yml`; `# ZAI_MODEL=glm-5.4` appears once in `.env.example`.
- `grep -c 'seeded::ZAI.is_empty()'` in adapter.rs is 0; the `reasoning.rs` and `paladin-ports` diff against `aa8e21c` is empty.
