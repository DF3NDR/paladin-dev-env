---
phase: 67-model-registry-pricing-reasoning-budget
plan: 19
subsystem: examples
tags: [examples, model-registry, gpt-4o-mini, gpt-5.4-mini, yaml, docs]

requires:
  - phase: 67
    provides: "seeded OpenAI registry block (gpt-4o-mini, gpt-5.4-mini) in crates/paladin-llm/src/registry/seeded.rs"
provides:
  - "Every OpenAI-shaped id in examples/ is a seeded id (22 ids read from the registry block)"
  - "The four MODEL-02 example sites name seeded ids"
affects: [67-03, 67-17]

tech-stack:
  added: []
  patterns:
    - "Verify scan subtracts the seeded list parsed from seeded.rs; no hand-written allowlist"

key-files:
  created: []
  modified:
    - examples/cli_configs/grove_llm.yaml
    - examples/cli_configs/grove_semantic.yaml
    - examples/cli_configs/grove_keyword.yaml
    - examples/cli_configs/council_moderated.yaml
    - examples/cli_configs/council_basic.yaml
    - examples/cli_configs/conclave_expert_panel.yaml
    - examples/cli_configs/conclave_code_review.yaml
    - examples/cli_configs/paladin_full_config.yaml
    - examples/cli_configs/advanced_paladin.yaml
    - examples/cli_configs/basic_paladin.yaml
    - examples/cli_configs/vision_single_image.yaml
    - examples/cli_configs/vision_document_combined.yaml
    - examples/cli_configs/vision_multiple_images.yaml
    - examples/vision_analysis.rs
    - examples/vision_battalion.rs
    - examples/conclave_expert_panel.rs
    - examples/paladin_with_config.rs

key-decisions:
  - "A token standing for a real model becomes gpt-4o-mini (D-15); the second distinct model is gpt-5.4-mini"
  - "Comment prose that ranked gpt-4 above gpt-3.5-turbo now ranks gpt-5.4-mini above gpt-4o-mini, keeping the original recommendation shape and adding no new capability claim"

requirements-completed: []
requirements-contributed: [MODEL-02, MODEL-03]

duration: tracer + continuation
completed: 2026-12-13
status: complete
---

# Phase 67 Plan 19: Replace unseeded OpenAI ids in the examples Summary

**All 17 example files (13 YAML configs, 4 Rust programs) now name only seeded OpenAI ids (`gpt-4o-mini`, `gpt-5.4-mini`); every YAML parses and `cargo check --all-features --examples` passes.**

## Tasks and commits

| Task | Name | Commit |
|------|------|--------|
| 1 (tracer) | Grove, Council and Conclave example configs on a seeded id | 485ed6d |
| 2 | Paladin and vision configs and the four Rust examples | af03344 |

Task 1 changed all 50 `"gpt-4o"` tokens in the seven Grove/Council/Conclave files to `"gpt-4o-mini"` (42 line changes) plus the `grove_llm.yaml:38` comment rewrite ("gpt-5.4-mini for best results, gpt-4o-mini for cost"; approved at the tracer gate).

## MODEL-02 sites (old to new)

| Site | Old | New |
|------|-----|-----|
| `paladin_full_config.yaml:63` | `gpt-4` ("Most capable") | `gpt-5.4-mini` ("Recommended for complex reasoning") |
| `paladin_full_config.yaml:64` | `gpt-3.5-turbo` | `gpt-4o-mini` ("Lower cost") |
| `paladin_full_config.yaml:262-263` | `gpt-3.5-turbo` (testing), `gpt-4` (production) | `gpt-4o-mini`, `gpt-5.4-mini` |
| `basic_paladin.yaml:40-41` | `gpt-4`, `gpt-3.5-turbo` | `gpt-5.4-mini`, `gpt-4o-mini` |
| `advanced_paladin.yaml:42` | `gpt-4, gpt-4-turbo, gpt-3.5-turbo` | `gpt-4o-mini, gpt-5.4-mini` |

Task 2 other edits: the three vision YAMLs `model: gpt-4o` to `gpt-4o-mini`; `vision_analysis.rs` (two code sites plus the error text that named `gpt-4o or gpt-4-vision-preview`, now `gpt-4o-mini`); `vision_battalion.rs` and `conclave_expert_panel.rs` `gpt-4o` to `gpt-4o-mini`; `paladin_with_config.rs` `.model("gpt-4-turbo")` to `.model("gpt-5.4-mini")`. The `claude-3-opus` mention in `advanced_paladin.yaml` is not an OpenAI id and was left alone.

## Lines kept on purpose (for plan 67-03 Task 3)

None. No unseeded id remains in examples/, so no allowlist entry is needed from this plan. `mock-gpt-4` lookalikes were not touched.

## Verification (real results)

- Seeded-list scan over all of `examples/` (22 ids parsed from the `static OPENAI` block): prints nothing, PASS
- `python3 -I` PyYAML parse of every `examples/cli_configs/*.yaml`: all parse, PASS
- `rg -c -P '(?<!mock-)gpt-4(?![A-Za-z0-9._-])' examples`: no matches (exit 1), PASS
- `cargo check --all-features --examples`: Finished, exit 0, PASS

## Deviations from Plan

None - plan executed as written. The plan's Task 2 action says to commit both tasks under one subject; Task 1 was already committed separately at the tracer gate, so Task 2 has its own commit.

## Known Stubs

None.

## Threat Flags

None. Threats T-67-41 and T-67-42 mitigated (YAML parsed, examples compiled, no kept-on-purpose lines).

## Requirements

MODEL-02 and MODEL-03 are shared with plans 67-03 and 67-17; this plan contributes the examples half and does not tick them in REQUIREMENTS.md.

## Self-Check: PASSED

Commits 485ed6d and af03344 exist; the 17 listed files are modified and committed.
