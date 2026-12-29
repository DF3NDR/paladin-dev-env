---
phase: 65-z-ai-full-provider
plan: 07
subsystem: docs-drift-tests
tags: [docs, drift-test, switching-providers, reasoning-effort, z-ai, glm]

requires:
  - phase: 65-z-ai-full-provider
    provides: "z.ai adapter, fallback model profile, response mapping and the `llm.zai` block (plans 65-01 to 65-06)"
provides:
  - "z.ai rows on the switching-providers page (behaviour and Responses tables) checked against the adapter"
  - "z.ai `(declared wire)` row on the reasoning-effort page, `unverified:` with a reason, checked against the adapter"
  - "`switching_page_tests` and `reasoning_page_tests` pin ten providers, `zai` appended last"
affects: [65-08 MIGRATION and CHANGELOG, 65-10 operator probe, 65-12 docs sweep]

tech-stack:
  added: []
  patterns:
    - "A provider joins a docs drift test by one `PROVIDERS` entry, one `seeded_for` arm and (reasoning page) one `build_adapter` arm; rows with no seeded table are derived from the adapter's fallback profile"

key-files:
  created: []
  modified:
    - crates/paladin-llm/src/registry/mod.rs
    - docs/src/user-guides/switching-providers.md
    - docs/src/user-guides/reasoning-effort.md

key-decisions:
  - "z.ai is appended last in both PROVIDERS lists (least churn, matches 65-06)"
  - "The z.ai Usage cap cell says the mapping is unit-tested against scripted bodies and not live-captured"
  - "No z.ai value is seeded: seeded::ZAI stays empty until the dated operator probe (ZAI-05, ADR-0061)"

patterns-established:
  - "A fallback-profile row is held to the adapter cell by cell (`check_zai_fallback_row`), not only by its label"

requirements-completed: []

duration: 40min
completed: 2026-12-09
status: complete
---

# Phase 65 Plan 07: z.ai on the Two Docs Tables Summary

**The switching-providers and reasoning-effort pages now list z.ai as one of ten providers with rows that are true before the probe (adapter-wide fallback, unverified, no wire), and both drift tests fail if either side is edited alone.**

ZAI-06 is deliberately not ticked: the wider docs sweep belongs to plan 65-12.

## Accomplishments

- **switching-providers.md:** a behaviour row `| zai | (adapter-wide fallback) | unverified | not set | not set | 0.0 to 1.0 | 0.0 to 1.0 | not sent | up to 1 | no | object |`, a Responses row (content filter: `content_filter` and `sensitive`; usage cap: balance/plan business codes on a 429 map to `UsageLimitExceeded`, rate/capacity/unknown/unreadable stay `RateLimitExceeded`, "unit-tested against scripted bodies, not live-captured"; stop: at most one sent), the intro naming ten providers, and the "environment-only, unprofiled" section replaced by "Z.ai (unprofiled until its dated probe)".
- **reasoning-effort.md:** `| zai | (declared wire) | unverified: no wire is declared, so every explicit effort (off included) is refused before any HTTP call; a wire is seeded only from a dated operator probe (ZAI-05, ADR-0061) | unverified |`. The Z.ai bullet keeps the docs.z.ai candidates (`thinking`, top-level `reasoning_effort`) and "no wire before a dated live probe", and now says `llm.zai` accepts `reasoning_effort` and `reasoning_fallback` but they are refused at use while no wire is declared, and `reasoning_wire` is refused for a named vendor. The "no `llm.zai` block" claim is gone.
- **registry/mod.rs:** both drift modules take `PROVIDERS: [&str; 10]`; `reasoning_page_tests` gains `"zai" => seeded::ZAI`, a `ZaiAdapter` arm in `build_adapter` (read by `read_adapter` through it), and a test that the z.ai wire row cannot claim a wire or be removed.

## Task Commits

1. **Task 1 (tracer): z.ai rows on the switching-providers page** - `163fa1b` (docs). Owner approved the tracer gate.
2. **Task 2 (TDD): z.ai declared-wire row on the reasoning-effort page** - `a8d125a` (docs)

## RED evidence

- **Task 1**, after the `PROVIDERS` / `seeded_for` edits and before any row: `cargo test -p paladin-llm --all-features --lib switching_page_tests` failed with "the page has no behaviour row for provider 'zai' model (adapter-wide fallback)"; 6 passed, 7 failed (`switching_providers_page_lists_every_seeded_model`, `a_fallback_row_must_read_unverified`, `a_missing_response_mapping_row_fails_the_check`, `an_edited_value_fails_the_check`, `an_edited_verified_on_date_fails_the_check`, `an_extra_row_fails_the_check`, `rows_out_of_order_fail_the_check`). GREEN: 15 passed.
- **Task 2**, after the `PROVIDERS` / `seeded_for` / `build_adapter` edits and before the row: `cargo test -p paladin-llm --all-features --lib reasoning_page_tests` failed with "`### Declared wire per provider` has no row for zai (declared wire)"; 6 passed, 8 failed (`a_deepseek_cell_edited_in_a_copy_fails_naming_the_row_and_the_cell`, `a_missing_seeded_model_row_fails_the_check`, `an_edited_declared_wire_fails_the_check`, `an_edited_verified_on_date_fails_the_check`, `an_extra_model_row_fails_the_check`, `an_unmeasured_row_cannot_read_exact`, `every_measured_seeded_model_needs_its_row`, `the_reasoning_effort_page_agrees_with_the_adapters`). GREEN: 15 passed (14 existing plus the new z.ai wire-row test).

## Rows the drift tests derived

- **Switching page, behaviour table:** the z.ai row's provider/model label and `unverified` marker come from the registry; every value cell is compared with the adapter's unlisted-model fallback profile by `check_zai_fallback_row` (see deviation 1). Row order is the fixed provider order with `zai` last.
- **Switching page, Responses table:** the z.ai row's presence and position are derived; its prose cells are not compared.
- **Reasoning page, declared-wire table:** `ships_a_wire("zai")` is read from the adapter (`WireUnsupported` for the unlisted model), so the row must start `unverified:` with a non-empty reason and its `Verified on` cell must read `unverified`. A wire name there fails the test.
- **Reasoning page, per-model table:** `seeded::ZAI` is empty, so the drift test derives no z.ai model row, and none was added.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing critical functionality] The switching drift test did not hold the z.ai fallback row to the adapter**
- **Found during:** Task 1
- **Issue:** The test derived only the provider/model label and `unverified` for a fallback row, and only the provider order for the Responses table, so a hand-edited z.ai value cell would pass. That leaves threat T-65-24 (docs drift) unmitigated.
- **Fix:** Added `check_zai_fallback_row`, which builds `ZaiAdapter` and compares every value cell with the unlisted-model profile, plus a passing test and a mutation test. `expected_cells` was refactored to reuse the new `profile_cells`. Other providers' fallback rows are unchanged.
- **Files modified:** crates/paladin-llm/src/registry/mod.rs
- **Commit:** 163fa1b

**2. [Rule 2 - Missing critical functionality] No test pinned the z.ai wire row specifically**
- **Found during:** Task 2
- **Issue:** The generic checks would catch it, but the plan's behaviour line ("fails if the z.ai row is removed or claims a wire") had no test named for it.
- **Fix:** Added `the_zai_declared_wire_row_cannot_claim_a_wire_or_be_removed`.
- **Files modified:** crates/paladin-llm/src/registry/mod.rs
- **Commit:** a8d125a

---

**Total deviations:** 2 auto-fixed (both Rule 2). **Impact:** test-only additions, no scope change.

## Verification

- `cargo test -p paladin-llm --all-features --lib reasoning_page_tests`: 15 passed.
- `cargo test -p paladin-llm --all-features --lib switching_page_tests`: 15 passed.
- `make check-doc-config`: 161 YAML blocks, 0 failed.
- `cargo clippy -p paladin-llm --all-features --all-targets -- -D warnings` and `cargo fmt --all --check`: clean.
- `seeded.rs` is unchanged from `aa8e21c`; `seeded::ZAI` is still empty.
- Acceptance greps: `PROVIDERS: [&str; 10]` count 2, `[&str; 9]` count 0, `^| zai | (declared wire) | unverified:` count 1, "has no `llm.zai` block" count 0.

## Known Stubs

None. The z.ai rows say `unverified` / `(adapter-wide fallback)` on purpose; nothing is presented as seeded or live-verified.

## Left for plan 65-12

Wording that describes past measurements or counts without z.ai was left as written: "seven of the nine providers" (the 2026-10-22 effort probe, which did not include z.ai) and "any of the nine `*Config` types" in reasoning-effort.md, and "all nine adapters/providers" passages describing earlier measurements on the switching page. These belong to the docs sweep.

## Threat Flags

None. Docs and test-only changes; no new endpoint, auth path or trust boundary.

## Self-Check: PASSED

Added by the orchestrator (the executor's SUMMARY omitted the section): commits `163fa1b` and `a8d125a`
exist; `docs/src/user-guides/switching-providers.md` and `docs/src/user-guides/reasoning-effort.md`
carry the z.ai rows; `cargo test -p paladin-llm --all-features --lib -- switching_page_tests
reasoning_page_tests` reports 30 passed, 0 failed.
