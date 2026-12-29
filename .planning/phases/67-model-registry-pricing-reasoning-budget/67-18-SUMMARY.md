---
phase: 67-model-registry-pricing-reasoning-budget
plan: 18
subsystem: docs-registers
tags: [docs, reasoning-budget, vendor-quotes, migration, changelog, todos, phase-gates, REASON-10, MODEL-03]
status: complete

requires:
  - phase: 67
    provides: "reasoning-budget keys and types (67-01, 67-05, 67-12, 67-13), the enriched EmptyCompletion detail (67-15), MIGRATION/CHANGELOG rows for the reasoning facts (67-16), the model-id gate over non-test Rust (67-17)"
provides:
  - "The Reasoning Effort guide's budgeting section: Paladin's measured facts with dates, a method for choosing a floor, and a separate Vendor guidance subsection with three attributed quotes"
  - "The D-07 outcome in switching-providers.md, with a link to the budgeting section"
  - "Reasoning-budget keys in configuration.md, config.example.yml and its full fixture, with no recommended number"
  - "MIGRATION 12.1 M-B-86 and checklist item 34; M-B-84 extended; CHANGELOG entries for REASON-09, REASON-10 and the gate"
  - "Seven folded todos moved to .planning/todos/completed/ with resolution lines"
  - "Phase gate results on the final tree (below)"
affects: []

key-files:
  created: []
  modified:
    - docs/src/user-guides/reasoning-effort.md
    - docs/src/getting-started/configuration.md
    - docs/src/user-guides/switching-providers.md
    - config.example.yml
    - tests/fixtures/config/config.example.full.yml
    - MIGRATION.md
    - CHANGELOG.md
    - crates/paladin-llm/CHANGELOG.md
    - .planning/todos/completed/ (seven files moved from pending)

key-decisions:
  - "The three vendor quotes ship, copied from the human's reply with the tool's citation-link formatting left out of the quoted text; each carries vendor, section, URL as given and date read as given; the Gemini quote is presented as a fragment"
  - "No vendor figure is a Paladin default, example value or recommendation; the only example number in the docs stays the labelled EXAMPLE ONLY 3000"
  - "The documented 4096/1000 facts extend M-B-84 rather than adding a row (documentation only, no behaviour change); the gate's membership rule is a new row, M-B-86, because 67-16 and 67-17 did not register it"

requirements-completed: [REASON-10, MODEL-03]
requirements-contributed: [REASON-08, REASON-09, MODEL-03]

metrics:
  tasks: 3
  completed: 2026-12-14
---

# Phase 67 Plan 18: Document reasoning budgets, register the changes, close the todos Summary

An operator can now read why a reasoning call comes back empty, what Paladin's output-cap defaults are (OpenAI chat 4096 only when no cap is sent, 1000 on every `PromptItem`, no cap on the Responses wire unless set), and how to choose a floor and policy from their own calls, with three human-confirmed vendor quotes kept visibly apart from Paladin's own measurements.

## Tasks

| Task | Name | Commit |
| ---- | ---- | ------ |
| 1 (tracer) | An operator can read how to budget a reasoning model and copy the keys from the example config | 3732f7f |
| 2 (checkpoint, D-08) | A human confirms each vendor quote before it ships | no commit (changes nothing by design) |
| 3 | Ship the confirmed quotes, register the changes, close the todos, run every phase gate | 0a2f9b4 |

Tracer gate auto-approved by user instruction (Task 1 was committed on its own, then the plan went to the blocking D-08 checkpoint, which is not a tracer gate and was not auto-approved).

## Task 2: the human's checkpoint reply, verbatim

The reply below was pasted by the user as their checkpoint reply and is the human confirmation under D-08. Provenance, stated plainly: the quotes were obtained by a separate web-enabled agent outside this sandbox (vendor documentation hosts are blocked here) and pasted by the user; the reply does not say the user personally opened the links, and this summary does not claim they did. No agent in this plan fetched, recalled or estimated any of the figures.

```
1. OpenAI reasoning guide

* QUOTE: "OpenAI recommends reserving at least 25,000 tokens for reasoning and outputs" [developers.openai.com](https://developers.openai.com/api/docs/guides/reasoning)
* URL: https://developers.openai.com/api/docs/guides/reasoning (your platform.openai.com URL redirects here). The tool showed no anchors, so I have not added one.
* SECTION: Allocating space for reasoning
* DATE READ: 2026-12-14 (the tool served a stored copy retrieved 2026-12-13 23:47 UTC)

2. Anthropic extended thinking

* QUOTE: "Thinking tokens count toward the `max_tokens` limit for the turn"
* URL: https://platform.claude.com/docs/en/build-with-claude/extended-thinking#budget-rules-and-tuning (fetched as the `.md` version of this page)
* SECTION: Budget rules and tuning
* DATE READ: 2026-12-14

3. Google Gemini thinking

* QUOTE: "sets the maximum number of tokens a response can generate, including thought tokens" [ai.google.dev](https://ai.google.dev/gemini-api/docs/thinking)
* URL: https://ai.google.dev/gemini-api/docs/thinking#token-limits
* SECTION: Token limits and `max_output_tokens`
* DATE READ: 2026-12-14 (the tool served a stored copy retrieved 2026-11-02 16:53 UTC)
```

How the reply was shipped (Task 3 step 1): all three quotes, text between the quotation marks only; the `[developers.openai.com](...)` and `[ai.google.dev](...)` pieces after two of the quotes are the fetching tool's citation formatting and are not part of the quoted text, so they are not in the page (the URL is in the attribution instead). Dates read exactly as given; the OpenAI quote adds that its date refers to a stored copy retrieved 2026-12-13 23:47 UTC and the Gemini quote that its date refers to a stored copy retrieved 2026-11-02 16:53 UTC; the Anthropic quote has no caveat. The OpenAI URL has no anchor, as given. The Gemini quote is marked as a fragment that begins part-way through the vendor's sentence and was not extended. The `### Vendor guidance` subsection opens by saying it is vendor guidance, not measured by Paladin, and that none of it is a Paladin default or recommendation; nothing is added beyond the three quotes, and the 25,000 figure appears nowhere else (not in config examples, defaults or Paladin's own prose). Task 2's acceptance check holds: Task 2 changed nothing; the shipping edit belongs to Task 3.

## Registers (Task 3 step 2)

67-16 had already written M-B-84 (floor/policy behaviour, `raise` logging every raised call, the two metadata keys), M-B-85 (the `EmptyCompletion` detail), five 12.2 rows (`ReasoningBudgetPolicy`/`ReasoningBudget`, `ModelOverride`, `LlmProviderConfig`, the ten adapter configs, the two `sampling` constants), the 12.5 bullet, checklist items 32 and 33 and the CHANGELOG lines for the policy keys and types. Extended, not duplicated:

- **M-B-84 extended** with the documentation-only facts (4096 only when no cap is sent, 1000 on every `PromptItem`, no Responses cap unless set, P-04/P-18, D-07) and a pointer to the guide.
- **M-B-86 (new): the model-id gate also fails on an unseeded OpenAI id in copyable material and non-test Rust (MODEL-03, D-16, D-17, D-19).** Neither 67-16 nor 67-17 had registered it (checked by grep). Checklist item 34 added.
- **New M-B ids: M-B-86 only.** The documented 4096 default did not get its own row: it is documentation of existing behaviour, not a change.
- CHANGELOG (root): a REASON-10 Added entry, a REASON-09 Changed entry (67-16 had only written the REASON-08 line there) and a gate Changed entry. `crates/paladin-llm/CHANGELOG.md`: a REASON-10 documentation entry (REASON-08 and REASON-09 were already there).
- Not changed, per brief: the `until Phase 67` comments at `src/application/services/treasurer/tests.rs:2031, 2053, 2089` are source, now stale because Phase 67 added the graph-node pricing check; left for a later source edit. Recorded here so the verifier sees them.

## Todos (Task 3 step 3)

Each todo was checked against the phase SUMMARYs before moving. All seven moved with `git mv` to `.planning/todos/completed/` (a `completed: 2026-12-14` front-matter line and a `## Resolution` section added):

| Todo | Resolved by |
| ---- | ----------- |
| rust-side-gpt-4-model-id-sweep | 67-04, 67-07 to 67-11 (sweep), 67-17 (gate over non-test Rust); the frozen v0.9.0 fixtures, the Garrison `tokenizer` default (D-23) and unseeded ids in test code (D-22) stay by design |
| thirteen-unflagged-illustrative-gpt-4-tokens | 67-03 (docs and gate), 67-19 (examples) |
| registry-membership-check-for-other-model-ids | 67-03, 67-17 |
| pricing-coverage-check-at-graph-registration | 67-02, 67-06, 67-14 |
| share-warn-once-set-boot-and-settle | 67-06 |
| reasoning-budget-hint-for-deepseek-empty-completion | 67-01, 67-05, 67-12, 67-13 (policy), 67-15 (detail), 67-18 (guidance) |
| default-max-tokens-1000-vs-pro-tier-reasoning | "no code change; documented; the operator floor and policy are the protection" (D-06, D-07, this plan) |

None was left open. Every other pending todo is outside this phase and untouched.

## Requirements

- **REASON-10: ticked** (this plan finishes it outright).
- **MODEL-03: ticked.** Contributing plans 67-03, 67-04, 67-07 to 67-11, 67-17 and 67-19 are all complete and `make check-gates` (which runs `check-doc-models`) is green on the final tree.
- **REASON-08 and REASON-09** were already ticked in REQUIREMENTS.md before this plan ran; the shipped evidence (67-01, 67-05, 67-12, 67-13, 67-15 and the registers here) is consistent with that. This plan contributes the docs and registers; nothing to tick.
- **MODEL-02** (the thirteen tokens) is still Pending in REQUIREMENTS.md and is not a requirement of this plan. The evidence (67-03, 67-19; `check-doc-models` green) looks sufficient, so it is left for the verifier to tick.

## Final phase gates (run once on the final tree)

| Gate | Result |
| ---- | ------ |
| `make check-doc-config`, `make check-doc-models` (after the vendor edit) | pass: 164 YAML blocks, 0 failed; 807 files, 0 deprecated literals, 22 seeded ids |
| `./scripts/check-migration-allowlist.sh` | pass |
| `make check-changelogs` | pass (11 crates) |
| `make check-gates` | exit 0 |
| `make test-shell-guards` | exit 0 (88 assertions passed) |
| `make api-surface` | exit 0, surface unchanged (4346 items) |
| `make security` | exit 0 (advisories ok, bans ok, licenses ok, sources ok) |
| `scripts/check-semver.sh` | exit 0: 12 packages checked against 0.11.1 at `--release-type patch`, 0 failures |
| `cargo test --workspace --features paladin-ai/web-server,paladin-ai/cli,paladin-ai/content-processing,paladin-ai/llm-all,paladin-ai/vision` | exit 0: 9796 passed, 0 failed, 246 ignored (includes `registry::reasoning_page_tests`, `registry::switching_page_tests` and `config_example_roundtrip`) |
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --features ... -- -D warnings` | **NOT RUN.** Free disk fell from 15 GB to 2.5 GB after semver and the workspace test build (below the brief's 8 GB stop line), and the brief forbids deleting anything. This plan changes no Rust. The last clippy on Rust changes was run per plan by 67-15 to 67-17 (scoped). A workspace clippy on the final tree is still owed: CI's clippy job, or a rerun once space is freed, closes it. |
| `cargo llvm-cov` / the 82% coverage floor | not run here (not installed); left to CI's `coverage` job |

Note on scope: the plan's verify uses `--all-targets` for clippy; it was not run at all, so the `--lib --bins --tests --examples` substitution for the benches did not come into play. The workspace test uses `cargo test --workspace` as written (benches are not built by `cargo test`).

Also left unverified: nothing was probed live; the vendor quotes are the human-supplied text, not re-fetched.

## Deviations from Plan

1. **[Rule 4-adjacent, process] Clippy not run** (disk), reported above rather than worked around.
2. **[Correction] `67-15-SUMMARY.md` wrongly says an out-of-tree `ConformanceFixture` must implement the new method.** It is `#[cfg(test)]` and private to the crate. The root CHANGELOG and MIGRATION entries written here do not repeat it; the crate CHANGELOG line by 67-15 already says no downstream code is affected.
3. **[Wording] `details.models` exists only on assistant create/publish 422 bodies** (M-B-75); nothing written here says otherwise.

## Known Stubs

None.

## Threat Flags

None. T-67-38 (vendor figures): mitigated, quotes were confirmed by a human at a blocking checkpoint and copied from the reply with URL and date. T-67-39: Paladin facts carry probe ids and dates and the vendor text is block-quoted and attributed in its own subsection. T-67-40: the docs say `raise` changes spend and is recorded in the two metadata keys, and no floor is recommended.

## Self-Check: PASSED

Commits 3732f7f and 0a2f9b4 exist; the seven todo files are under `.planning/todos/completed/` and absent from `pending/`; the marker comment is gone from `reasoning-effort.md`; the gate results above are from commands run on this tree.
