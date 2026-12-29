---
phase: 66-openai-responses-wire
plan: 21
subsystem: llm-pricing
tags: [pricing, treasurer, openai, responses-wire, resp-09, d-22, owner-ruling, override, gap-closure]
status: complete

requires:
  - phase: 66-openai-responses-wire
    provides: "plan 66-18 (one price-key rule: a row keyed by the requested pro id settles buffered and streamed calls)"
provides:
  - "Operator-path test: a treasurer.pricing row keyed by the requested pro id, loaded by the real configuration loader, settles a dated served call"
  - "The owner's D-22 ruling (fail-closed), verbatim and dated, in 66-SEED-PROBE.md"
  - "One owner override in 66-VERIFICATION.md for the RESP-09 truth"
  - "Both docs pages cite the ruling and its date"
affects: [phase 66 re-verification (RESP-09 status is set there, not here)]

tech-stack:
  added: []
  patterns:
    - "An owner-gated requirement is closed by a recorded, dated, verbatim ruling and a frontmatter override, never by an agent-supplied figure"

key-files:
  created: []
  modified:
    - src/config/treasurer.rs
    - .planning/phases/66-openai-responses-wire/66-SEED-PROBE.md
    - .planning/phases/66-openai-responses-wire/66-VERIFICATION.md
    - docs/src/getting-started/configuration.md
    - docs/src/user-guides/switching-providers.md

key-decisions:
  - "D-22 (owner, 2026-12-12): fail-closed until an operator adds a row satisfies RESP-09; no price is supplied for the pro ids"

requirements-completed: []

duration: two runs (Task 1 in the prior run; Tasks 2-3 in this one, about 10 minutes)
completed: 2026-12-12
---

# Phase 66 Plan 21: The owner's D-22 ruling on pro-tier prices Summary

**The owner ruled `fail-closed` on RESP-09: no pro-tier price ships, an operator's own row keyed by the requested id settles buffered and streamed pro calls (proved on the configuration path), and the ruling is recorded verbatim with a VERIFICATION override.**

## Performance

- **Tasks:** 3 of 3 (Task 1 tracer ac1b8af; Task 2 decision, recorded in 303eb8b; Task 3 13c8d00)
- **Files created:** 0; **modified:** 5

## Accomplishments

- Task 1 (tracer): `a_pricing_row_keyed_by_the_requested_pro_id_settles_a_dated_served_call` in `src/config/treasurer.rs`. A synthetic (not a price, D-08) `treasurer.pricing` row keyed `gpt-5.5-pro`, loaded by the real loader, prices a buffered call that a real `OpenAIAdapter` reports as served by `gpt-5.5-pro-2026-04-23`: `cost` is `Some` and equals the loaded table's price of the usage. This was shown to the owner before the ruling.
- Task 2 (decision): the owner's reply `fail-closed` was recorded first, verbatim and dated, under `### Gap-closure ruling (D-22, 2026-12-12)` in 66-SEED-PROBE.md `## Owner rulings` (303eb8b), before anything else was written. The record also notes that before ruling the owner asked whether prices had ever been supplied; the repository shows none (the 2026-12-10 record, and the table has shipped empty since PRICE-01, D-07).
- Task 3 (fail-closed branch): a dated line under `## Prices`; one `overrides:` entry in the 66-VERIFICATION.md frontmatter (`must_have` the `gaps[2]` truth, `reason` quoting the ruling, `accepted_by: owner`, `accepted_at: 2026-12-12T15:07:00Z`); the no-price sentences in `configuration.md` and `switching-providers.md` gain the D-22 ruling and date.

## D-22 outcome

- **Option chosen:** `fail-closed` (not `prices`).
- **Ruling date:** 2026-12-12. Owner's reply, verbatim: `fail-closed`.
- **Meaning:** fail-closed until an operator adds a row satisfies RESP-09. No price was supplied, fetched, recalled or estimated; no figure appears anywhere (D-07, D-08).
- **Files written:** `src/config/treasurer.rs` (Task 1 test only); `66-SEED-PROBE.md` (ruling section; dated line and paragraph under `## Prices`); `66-VERIFICATION.md` (one `overrides:` entry; nothing else changed, `overrides_applied` left at 0 for the verifier to set); `docs/src/getting-started/configuration.md` and `docs/src/user-guides/switching-providers.md` (one sentence each).
- **Files deliberately untouched:** `config.example.yml`, `tests/fixtures/config/config.example.full.yml`, `MIGRATION.md`, `CHANGELOG.md`, `REQUIREMENTS.md`, ROADMAP.md requirement rows, every crate. `git diff --stat ac1b8af^ HEAD` over those paths prints nothing.
- **For the re-verifier:** gap 3 (`gaps[2]`) is closed by the override. RESP-09's checkbox in REQUIREMENTS.md is for re-verification to set (the rule in the plan: no agent edits it here). Fail-closed behaviour in force: admission refuses an unpriced pro id under a Treasurer ceiling (`ModelUnpriced`); an adapter-direct call returns `cost: None`; an operator's own row now settles.

## Verification

- `cargo test -p paladin-ai --test config_example_roundtrip`: 16 passed.
- `make check-doc-config`: 162 blocks, 0 failed. `make check-changelogs`: 11 crates covered. `./scripts/check-migration-allowlist.sh`: STATUS OK. `./scripts/check-key-shapes.sh`: 0 credential key shapes.
- `cargo test -p paladin-llm --all-features --lib registry::switching_page_tests`: 15 passed.
- Task 1 verify (`cargo test -p paladin-ai --lib config::treasurer`, `cargo fmt --all --check`): green in the prior run.

## Deviations from Plan

None - plan executed exactly as written.

Plan-text note: Task 1's precondition command `cargo test -p paladin-llm --lib pricing::a_priced_pro_call_is_costed_once` needs the `openai` feature to find the test; it passes with `--all-features`. Nothing else was changed for this.

## Auth gates

None.

## Known Stubs

None.

## Threat Flags

None. T-66-74 does not arise (no price written); T-66-75 mitigated (ruling quoted verbatim and dated before any other write, override carries `accepted_by` and `accepted_at`); T-66-76 mitigated by Task 1; T-66-77 mitigated (`check-key-shapes.sh` clean).

## Self-Check: PASSED

- ac1b8af, 303eb8b, 13c8d00 present in `git log`.
- `66-SEED-PROBE.md`, `66-VERIFICATION.md`, both docs pages and `src/config/treasurer.rs` exist and carry the changes above.
