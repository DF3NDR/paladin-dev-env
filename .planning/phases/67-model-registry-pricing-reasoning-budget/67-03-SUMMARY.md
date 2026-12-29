---
phase: 67-model-registry-pricing-reasoning-budget
plan: 03
subsystem: docs-gates
tags: [model-registry, doc-gate, shell, allowlist, gpt-4o-mini, docs]
status: complete

requires:
  - phase: 67
    provides: "seeded OpenAI registry block (22 ids) in crates/paladin-llm/src/registry/seeded.rs; examples/ swept by 67-19"
provides:
  - "scripts/check-doc-models.sh registry-membership rule: any OpenAI-shaped id with no seeded row in README.md, docs/src or examples/ fails the gate"
  - "Named failure ZERO_SEEDED (exit 2) when no OpenAI id can be parsed from seeded.rs"
  - "A clean copyable set: docs/src carries only seeded OpenAI ids, plus nine allowlisted lines"
affects: [67-17]

tech-stack:
  added: []
  patterns:
    - "The gate reads its member list from the seeded registry itself (--seeded), never from a second hand-kept list"

key-files:
  created:
    - tests/scripts/fixtures/check-doc-models/seeded.rs
    - tests/scripts/fixtures/check-doc-models/prefix_lookalikes/seeded.rs
    - tests/scripts/fixtures/check-doc-models/unseeded_openai/
    - tests/scripts/fixtures/check-doc-models/retired_in_prose/
    - tests/scripts/fixtures/check-doc-models/zero_seeded/
    - tests/scripts/fixtures/check-doc-models/seeded_members/
  modified:
    - scripts/check-doc-models.sh
    - scripts/check-doc-models.allowlist
    - tests/scripts/check-doc-models_test.sh
    - docs/src/appendix/ (9 pages)
    - docs/src/user-guides/paladin-agents.md
    - docs/src/user-guides/paladin-configuration.md
    - docs/src/getting-started/configuration.md
    - docs/src/operations/troubleshooting.md
    - docs/src/operations/performance-tuning.md

key-decisions:
  - "A token standing for a real model becomes gpt-4o-mini (D-15); a second distinct id is gpt-5.4-mini (gpt-5.4 / gpt-5.4-nano where a list needs more)"
  - "Retired context-window figures in the cli-setup-check sample output were dropped rather than attached to new ids, so no capability claim is invented"
  - "Vision snippets stay on gpt-4o-mini only; the sentinel.md vision model list shrank to it, since gpt-4o and gpt-4-vision-preview are unseeded"
  - "The configuration.md pricing example keeps its numbers; the intro now says they are illustrative and to take real prices from the vendor's pricing page (D-18)"

requirements-completed: []
requirements-contributed: [MODEL-03, MODEL-02]

metrics:
  tasks: 3
  completed: 2026-12-14
---

# Phase 67 Plan 03: Registry-membership rule for the model-id gate Summary

The doc-model gate now knows which OpenAI ids exist from the seeded registry and turns red on any other one in copyable material; the real tree was swept until it passes.

## Tasks

| Task | Name | Commit |
| ---- | ---- | ------ |
| 1 (tracer) | seeded.rs to the gate to a planted retired id | 8aae472 |
| 2 | docs/src appendix carries only seeded OpenAI ids | d8b8177 |
| 3 | guides, configuration and operations pages clean; full gate self-test on the real tree | 64ad4a0 |

## Before / after real-tree gate line

- Before (after Task 1, before the sweeps): `FAIL: 0 deprecated model literal(s) in 16 file(s); 58 unseeded OpenAI id(s)`
- After: `OK: 184 file(s) scanned, 0 deprecated model literal(s) (allowlisted: 9); 22 seeded OpenAI id(s) read from /home/user/paladin-dev-env/crates/paladin-llm/src/registry/seeded.rs`

## Allowlist entries (9 in total, 1 pre-existing, 8 added)

| Entry | Reason |
| ----- | ------ |
| `docs/src/appendix/sentinel.md` `// Not .model("gpt-4")  // ❌ No vision` (pre-existing, kept per D-19) | Troubleshooting line deliberately names the retired non-vision id as the wrong choice; a served id would make the claim false |
| 8 `gpt-5-pro` lines: `getting-started/configuration.md` (1), `user-guides/reasoning-effort.md` (2), `user-guides/switching-providers.md` (5) | Document the deliberately unseeded `gpt-5-pro` (owner decision 2026-12-10: no seeded row, its default call answered HTTP 404 on chat completions); the line must name the id to say it was not measured |

No entry was needed from 67-19: its SUMMARY lists no examples/ line kept on purpose.

`troubleshooting.md:101` (`// Not "gpt-4-invalid"`) was reworded rather than allowlisted.

## Verification (real results)

- `bash tests/scripts/check-doc-models_test.sh`: 12 assertions passed (includes PASS (fire) for `unseeded_openai`, `retired_in_prose`, `zero_seeded`)
- `make check-doc-models`: OK line above
- `make test-shell-guards`: 88 assertions passed
- `make check-doc-config`: 162 YAML blocks checked, 0 failed
- `cargo test -p paladin-llm --all-features --lib registry::switching_page_tests`: 15 passed
- `cargo test -p paladin-llm --all-features --lib registry::reasoning_page_tests`: 15 passed
- `rg -c -P '(?<!mock-)gpt-4(?![A-Za-z0-9._-])' README.md docs/src examples`: only `docs/src/appendix/sentinel.md:1`
- `shellcheck` was run in Task 1 on both scripts (previous executor)

## Deviations from Plan

**1. [Process] Task 1 committed alone, Tasks 2 and 3 as separate commits.** The plan said "do not commit yet" in Tasks 1 and 2 and prescribed one combined commit in Task 3 with subject `feat(67-03): add the registry-membership rule to the model-id gate and clean the copyable set`. The tracer feedback gate requires the tracer to be committed before expansion, so the work landed as three commits (8aae472, d8b8177, 64ad4a0). The Task 2 verify (no `docs/src/appendix/` hit) passed on its own commit.

**2. [Scope note] The sweep script touched Task 3 pages while doing Task 2.** One pass fixed every hit; the appendix files were committed for Task 2 and the remaining pages for Task 3, so the commit boundaries still match the plan.

No Rule 1-4 deviations beyond the above.

## Requirements

MODEL-03 is shared with 67-17 (non-test Rust), so it is not ticked here; this plan delivers the copyable-material half. MODEL-02 (thirteen illustrative `gpt-4` tokens) is complete for README.md, docs/src and examples/ (examples/ by 67-19, docs/src by this plan; the sentinel line stays allowlisted by decision D-19).

## Known Stubs

None.

## Threat Flags

None. The script is read-only text processing; T-67-08 (gate reading nothing) is mitigated by `ZERO_FILES` and `ZERO_SEEDED` with fixture cases, and T-67-09 by reason-required, stale-detecting allowlist entries.

## Self-Check: PASSED

Commits 8aae472, d8b8177 and 64ad4a0 exist in `git log`; the gate, harness and fixtures exist; verification commands above were run and passed.
