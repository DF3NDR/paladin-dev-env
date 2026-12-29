---
phase: 65-z-ai-full-provider
plan: 08
subsystem: docs-migration-changelog
tags: [docs, migration, changelog, adr, z-ai, glm, llm-zai, usage-limit, finish-reason]

requires:
  - phase: 65-z-ai-full-provider
    provides: "llm.zai block (65-01), finish-reason arms (65-02), facade register decision (65-04), z.ai quota 429 override (65-05)"
provides:
  - "Operator-facing `### Z.ai` section (anchor `#zai`) with a machine-checked `llm.zai` YAML snippet"
  - "MIGRATION 12.1 rows M-B-61, M-B-62, M-B-63; a 12.5 bullet; 12.8 steps 15 to 18"
  - "CHANGELOG and paladin-llm CHANGELOG entries for LlmConfig.zai, validate, finish reasons and the quota 429"
  - "README, provider-expansion appendix, feature-flags page and ADR-0045 corrected to say z.ai is configured through llm.zai"
affects: [65-09, 65-10, 65-11, 65-12, phase 65 verification, v0.12.0 release notes]

tech-stack:
  added: []
  patterns:
    - "Register and changelog edits for a multi-plan phase are centralised in one late docs plan so earlier waves never conflict on MIGRATION.md or CHANGELOG.md"
    - "A superseded ADR bullet is answered by a dated amendment section; the original bullets are not edited"

key-files:
  created: []
  modified:
    - docs/src/getting-started/configuration.md
    - MIGRATION.md
    - CHANGELOG.md
    - crates/paladin-llm/CHANGELOG.md
    - crates/paladin-llm/README.md
    - docs/src/appendix/provider-expansion.md
    - docs/src/api-reference/feature-flags.md
    - .planning/decisions/0045-additional-llm-provider-selection.md

key-decisions:
  - "12.8 gains four steps (15 to 18), not three: the finish-reason change has its own step because a caller matching on the old text is a distinct audience from the struct-literal and fallback-chain ones"
  - "The 12.2 facade row is not duplicated: plan 65-04 already wrote the manual N row for paladin-ai | LlmConfig, so this plan only points at 12.2"
  - "Only the original wording of 'a documented Coding Plan recipe is not part of this release' replaces the grep-forbidden 'planned for a later release' (Task 1)"

patterns-established:
  - "Behaviour inferred from vendor documentation is labelled 'inferred ... unit-tested against scripted bodies, not live-captured' in MIGRATION, CHANGELOG and README alike"

requirements-completed: [ZAI-01, ZAI-03, ZAI-04]

duration: 35min
completed: 2026-12-09
status: complete
---

# Phase 65 Plan 08: Docs, MIGRATION and CHANGELOG for the z.ai Provider Summary

**The `llm.zai` block, the finish-reason mapping and the z.ai balance or plan 429 split are now documented where operators and library consumers look first (configuration guide, MIGRATION 12.1/12.5/12.8, both CHANGELOGs, README, reference pages, ADR-0045), with every "not live-verified" and "unprofiled" statement kept because the probe has not run.**

## Performance

- **Duration:** about 35 min across the two executor sessions (Task 1 ran before the tracer gate)
- **Completed:** 2026-12-09
- **Tasks:** 3 of 3 (Task 1 tracer approved at the human-verify gate)
- **Files modified:** 8

## Accomplishments

- Task 1 (tracer): `### Z.ai` replaces `### Z.ai (environment only)` in the configuration guide: provider `zai`, feature `llm-zai`, a fenced `llm.zai` YAML block (`api_key: "${ZAI_API_KEY}"`, `base_url`, `default_model: glm-5.3`, `timeout_seconds: 300`), the accepted keys, the per-field precedence (per-agent model, block, `ZAI_*`, compiled default), the exact `${NAME}` rule, billing and Coding Plan note, and the unchanged "Not live-verified" row. `make check-doc-config` parsed 162 blocks, 0 failed.
- Task 2: three MIGRATION 12.1 rows, a 12.5 bullet, four 12.8 steps, and `### Added` / `### Changed` entries in both CHANGELOGs; no entry still says there is no `llm.zai` block.
- Task 3: README, appendix and feature-flag page say z.ai is configured through `llm.zai` with the `ZAI_*` fallback; ADR-0045 gains one dated Phase 65 amendment.
- Pre-gate: `make security` and `cargo clippy --workspace --all-targets -- -D warnings` both pass on the final tree.

## Task Commits

1. **Task 1 (tracer): document the llm.zai block in the configuration guide** - `e7868ab` (docs)
2. **Task 2: register the z.ai behaviour changes in MIGRATION and the changelogs** - `6979b42` (docs)
3. **Task 3: describe z.ai as configured through llm.zai in the README and reference pages** - `9769679` (docs)

## MIGRATION ids used

The last 12.1 row before this plan was `M-B-60` (Phase 63, sqlx MySQL RSA). The next free ids, appended after it:

| ID | Change | Requirement |
|---|---|---|
| M-B-61 | The `llm.zai` section is now read; per field the block wins over `ZAI_*`; `default_provider: "zai"` validates in every build | ZAI-01 |
| M-B-62 | `sensitive` is `ContentFilter` (an empty `sensitive` answer is `Ok`); `model_context_window_exceeded` and `network_error` are `FinishReason::Error` with that text; every OpenAI-compatible preset, buffered and streaming | ZAI-03 |
| M-B-63 | A z.ai 429 with a balance or plan business code (14 codes: 1113, 1308 to 1311, 1313 to 1321) is `UsageLimitExceeded`: no retry, no Cadence pacing, no fallback hop; 1302, 1305, unknown codes stay `RateLimitExceeded`. Labelled "inferred from the vendor's business-code documentation ... unit-tested against scripted bodies; no live 429 has been captured" | ZAI-04 |

Other register edits: 12.5 gains one bullet (the `llm.zai` keys, `reasoning_wire` refused for a named vendor, `default_provider: "zai"` validates in every build). 12.8 gains steps 15 (struct literal: `zai: None` or `..LlmConfig::default()`), 16 (review an `llm.zai` section, now read), 17 (z.ai before another provider in a fallback chain), 18 (callers matching on the old finish text). Section 12.2 is untouched: plans 65-01 (paladin-llm `Y` row) and 65-04 (facade manual `N` row, no allowlist entry) already wrote it, so the facade decision is not duplicated here.

`./scripts/check-migration-allowlist.sh` exits 0 (allowlist set-equal to the 12.2 `Y` rows; every crate-wide allow mirrored). `awk '/^## 12.1 /,/^## 12.2 /' MIGRATION.md | grep -c '^| M-B-'` prints 11 (eight before, three added).

## Security gate (pre-gate)

Run on the tree after the last task commit (`9769679`), 2026-12-09:

- `make security`: exit 0. `cargo audit` fetched the RustSec database (1630 advisories), scanned `Cargo.lock` (705 crate dependencies) and reported no vulnerabilities; it printed unmaintained-crate warnings only (for example `chrono` RUSTSEC-2026-0543, `chrono-tz` RUSTSEC-2026-0555, `dotenv`), none new from this plan, which changes no dependency. `cargo deny`: `advisories ok, bans ok, licenses ok, sources ok`, with `advisory-not-detected` warnings for stale allowlist entries in `deny.toml` (out of scope; not touched).
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0, `Finished dev profile` in 45.7 s.
- `make check-key-shapes`: `OK: 5224 file(s) scanned, 0 credential key shape(s) (allowlisted: 9)` (the docs snippet uses `${ZAI_API_KEY}` only; threat T-65-26).
- Plan-level verifications: `make check-doc-config` 162 blocks, 0 failed; `make check-doc-models` `0 deprecated model literal(s)`; `make check-changelogs` OK; the negative grep over the README, appendix and feature-flag page prints nothing; the repository-wide `llm.zai ... not read` grep prints nothing.
- No code changed in this plan, so no test run was needed beyond the doc checks above. The CodeQL scan stays advisory-only and was not part of this gate (CLAUDE.md).

## Statements kept as true

The probe (ZAI-05) has not run, so these stay, and the README, appendix, feature-flag page, configuration guide, both CHANGELOGs and ADR-0045 all still carry them:

- Z.ai is **not live-verified**: its base URL, default model `glm-5.3`, model list and temperature range are vendor-documented (docs.z.ai, 2026-11-17), not live-measured.
- Every z.ai model is **unprofiled** and an **explicit reasoning effort is refused** until the dated operator probe; the "Max Context" cell stays unset and no prices are shipped.
- The quota 429 code list is **inferred from vendor documentation and tested against scripted bodies**, not live-captured; the operator probe re-verifies it. Likewise the finish-reason strings come from docs.z.ai and scripted bodies.
- The Coding Plan endpoint is reachable only by pointing `base_url` (or `ZAI_BASE_URL`) at it with a Coding Plan key; the guide says "a documented Coding Plan recipe is not part of this release".
- ADR-0045's original bullets are unedited; the amendment states that the no-block, no-swap-matrix and no-`error_override` bullets are superseded and that the no-live-evidence bullet stays true.

Two repository hits for z.ai wording were inspected and kept on purpose: `configuration.md:166` (an operator with only `ZAI_*` variables and no `llm.zai` section keeps working as before) and a test doc comment in `provider_factory.rs:1570` describing the tracer case where no block exists. Neither says the section is unread.

## Deviations from Plan

### Auto-fixed Issues

None for code; this plan changed documentation only.

### Plan-text corrections (not Rule 1-3 fixes)

- **12.8 item count:** the plan said the checklist had twelve items; it had fourteen, so the new steps are numbered 15 to 18, and the finish-reason step is a fourth step the plan did not list.
- **Wording of M-B-61:** the plan's text said an `llm.zai` section "in a 0.11.x file" was ignored; v0.11.1 has no z.ai provider at all, so the row says "In `v0.11.1` there is no z.ai provider and an `llm.zai` section loaded without error and was ignored".
- **Task 2 first CHANGELOG pass:** the paladin-llm z.ai `### Added` entry still said "no `llm.zai` config block yet" after the first edit pass (the replacement had been defined but not applied); the acceptance grep caught it and it was fixed before the commit.

## Known Stubs

None. No code or UI file was created or modified.

## Threat Flags

None. No network endpoint, auth path or file-access surface was added; the only YAML in the docs uses a `${ZAI_API_KEY}` placeholder.

## Self-Check: PASSED

- All eight modified files exist (checked with `[ -f ]`).
- Commits `e7868ab`, `6979b42` and `9769679` are in `git log`.
- `git status --short` was clean before this SUMMARY was written.
- Acceptance greps re-run after the last commit: ADR amendment heading count 1; `not live-verified` in the README 1; `llm.zai` present in all three Task 3 files; MIGRATION 12.1 `UsageLimitExceeded` row contains "scripted"; 12.8 mentions `zai` twice or more.
