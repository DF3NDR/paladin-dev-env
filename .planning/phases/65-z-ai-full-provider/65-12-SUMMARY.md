---
phase: 65-z-ai-full-provider
plan: 12
subsystem: docs
tags: [zai, migration, changelog, docs, phase-gates, adr-0061]

requires:
  - phase: 65-z-ai-full-provider
    provides: "65-10 seeded rows and owner rulings; 65-11 applied rulings (glm-5.4 default, top-level effort wire)"
provides:
  - "MIGRATION 12.1 rows M-B-64..M-B-66 and 12.8 steps 19-21 for the post-probe behaviour changes; M-B-63 evidence amended to owner-accepted unverified"
  - "Both CHANGELOG [Unreleased] sections carry the seeded rows (Added) and each ruling that changed behaviour (Changed)"
  - "README, configuration.md, provider-expansion.md, feature-flags.md, switching-providers.md, .env.example state z.ai's post-probe, dated evidence status"
  - "Every local phase gate green on the final tree"
affects: []

tech-stack:
  added: []
  patterns:
    - "Every post-probe doc entry cites 65-SEED-PROBE.md or 65-EFFORT-PROBE.md and the UTC date; unverified items keep the label"

key-files:
  created: []
  modified:
    - MIGRATION.md
    - CHANGELOG.md
    - crates/paladin-llm/CHANGELOG.md
    - crates/paladin-llm/README.md
    - docs/src/getting-started/configuration.md
    - docs/src/appendix/provider-expansion.md
    - docs/src/api-reference/feature-flags.md
    - docs/src/user-guides/switching-providers.md
    - .env.example

key-decisions:
  - "The quota mapping stays labelled owner-accepted unverified: the 2026-12-09 probe (140 calls) captured no 429, and all 26 non-200 answers were 400s with codes 1210 or 1214"
  - "ZAI-06 is ticked: every part of its text is delivered (docs, rustdoc, config.example.yml, both tables, the unread-pinning test removed)"

requirements-completed: [ZAI-05, ZAI-06]
status: complete
completed: 2026-12-09
---

# Phase 65 Plan 12: Post-probe docs and phase gates Summary

**MIGRATION, both CHANGELOGs and the z.ai status prose now say exactly what the 2026-12-09 probe established (five seeded models, effort wire, glm-5.4 default, stop cap) and what stays owner-accepted unverified (the quota mapping), and every local phase gate is green on the final tree.**

## Performance

- **Tasks:** 2 of 2 (Task 1 tracer, approved by the owner at the tracer gate; Task 2 gates)
- **Commits:** `faee20b` (Task 1). Task 2 changed no tracked file other than this SUMMARY and the planning state files.
- **Public surface:** unchanged (`make api-surface`: 4331 items, "API surface unchanged")

## MIGRATION ids used

| Id | Change (applied in) | Notes |
|----|---------------------|-------|
| M-B-64 | Default model `glm-5.3` to `glm-5.4`; fallback `glm-5.4, glm-5.3, glm-5.2, glm-5.1, glm-5` (65-11, owner ruling 1) | Affected: anyone relying on the default. Action: pin `ZAI_MODEL=glm-5.3` or a block `default_model` |
| M-B-65 | Explicit effort accepted through the top-level `reasoning_effort` wire (65-11, owner ruling 3) | glm-5.3/5.4: `low`, `high`, `max`, `auto`; glm-5/5.1/5.2: `minimal`, `low`, `medium`, `high`, `xhigh`, `max`, `auto`; `off` and budgets refused; no-effort requests byte-identical |
| M-B-66 | Five seeded models profiled (no `paladin.unprofiled_model`); stop up to 4 for glm-5/5.1/5.2, floor 1 for glm-5.3/5.4 and unseeded ids (65-10) | |
| M-B-63 (amended) | The plan 65-08 quota row's evidence sentence now reads "owner-accepted unverified" and cites the 2026-12-09 probe | No new row: quota list, `regain_hint`, temperature and penalties are unchanged |

Section 12.8 steps 19-21 added (default model, effort review, unprofiled-model alert and stop sequences). Every row maps to a change recorded as applied in 65-10-SUMMARY.md or 65-11-SUMMARY.md; nothing that did not land has a row.

## Task 1 evidence

- Both CHANGELOG `[Unreleased]` sections: `### Added` seeded-rows entry (65-SEED-PROBE.md, 65-EFFORT-PROBE.md, three UTC run times, commit `c2b4ad11`, 2026-12-09); `### Changed` default, effort wire, profiled models and stop cap. The old "no live call / seed probe / effort probe has run" sentences were replaced. Deferred follow-ups named: gap items C (additive variant to recover `off`), D (re-probe of `reasoning_effort: "none"`) and the stop re-probe.
- Prose: README "partly live-verified" callout; configuration.md example and compiled-default cell `glm-5.4`, the "not yet established" paragraph and live-verification row rewritten; provider-expansion.md z.ai paragraph rewritten (Max Context unset; usage measured by the 2026-12-09 `--usage` run).
- Checks passed at Task 1: `./scripts/check-migration-allowlist.sh`; `make check-changelogs` (11 crates); `make check-doc-config` (162 blocks, 0 failed); `make check-doc-models` (184 files, 0 problems).

## Gate results

Run one at a time on the final tree (HEAD `faee20b`, branch `claude/inspiring-rubin-pf3kvg`, 28G free throughout).

| # | Command | Result (last line) |
|---|---------|--------------------|
| 1 | `cargo test -p paladin-llm --no-default-features --features zai --lib provider_factory` | `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 466 filtered out` |
| 2 | `cargo test -p paladin-llm --all-features --lib` | `test result: ok. 1644 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` |
| 3 | `make test-llm-examples` | `test result: ok. 76 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` |
| 4 | `cargo test -p paladin-ai --features llm-all,web-server --test provider_swap_matrix --test config_example_roundtrip` | `config_example_roundtrip`: `ok. 16 passed; 0 failed`; `provider_swap_matrix`: `ok. 57 passed; 0 failed` |
| 5 | `cargo test -p paladin-ai --lib --features web-server,llm-all the_shipped_example_config_builds_every_agent_it_describes` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1572 filtered out` |
| 6 | `make check-gates` | `OK: 3 startup file(s) and 30 config source file(s) probed, 0 config-rendering log line(s), 0 credential field(s) in derived-Debug types` (preceded by `OK: 5229 file(s) scanned, 0 credential key shape(s) (allowlisted: 9)`); exit 0 |
| 7 | `make test-shell-guards` | `88 assertion(s) passed.`; exit 0 |
| 8 | `make api-surface` | `API surface unchanged` (4331 items); exit 0 |
| 9 | `CARGO_INCREMENTAL=0 SEMVER_PRUNE_LOCAL_CACHE=1 ./scripts/check-semver.sh --package paladin-llm` | `semver: paladin-llm: 222 checks: 222 pass, 32 skip`; `semver: 1 package(s) checked against 0.11.1 at --release-type patch; 0 failure(s)` |
| 10 | `CARGO_INCREMENTAL=0 SEMVER_PRUNE_LOCAL_CACHE=1 ./scripts/check-semver.sh --package paladin-ai` (measured locally by 65-SEMVER-MEASUREMENT.md; 28G free) | `semver: paladin-ai: 223 checks: 223 pass, 31 skip`; `0 failure(s)` |
| 11 | `make security` | exit 0; advisory DB fetched live (`Loaded 1630 security advisories`, `Scanning Cargo.lock for vulnerabilities (705 crate dependencies)`); cargo-deny: `advisories ok, bans ok, licenses ok, sources ok` (warnings only: duplicate `thiserror`, unused-advisory-allowlist entries) |
| 12 | `cargo clippy --workspace --all-targets -- -D warnings` | `Finished dev profile [unoptimized + debuginfo] target(s) in 54.18s`; exit 0 |
| 13 | `cargo fmt --all --check` | exit 0, no output |

## Statement sweeps

- `grep -rn 'a_zai_yaml_section_still_loads' crates` prints nothing.
- `grep -rn -i 'llm.zai.*not read\|not read.*llm.zai\|environment-only' docs/src crates/paladin-llm src config.example.yml` prints one line, a false positive that was reviewed and left unedited: `crates/paladin-llm/src/provider_factory.rs:564` (`/// environment-only.`), the rustdoc of `provider_is_available` contrasting itself with `list_available_providers`, which reads only the process environment. It says nothing about z.ai or `llm.zai`, and the line predates Phase 65 (introduced under Phase 58).

## Coverage

pending CI. `cargo-llvm-cov` is not installed here and the plan forbids running it locally (a second instrumented target tree). The CI `coverage` job (82% workspace line floor, ADR-0006) has not run on this branch yet. The verifier fills in the figures for `crates/paladin-llm/src/zai/adapter.rs` and the workspace total from the CI run.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Stale z.ai status claims outside the plan's file list**
- **Found during:** Task 1 (status-prose sweep)
- **Issue:** `.env.example` still said the `zai` block was ignored; `docs/src/api-reference/feature-flags.md` line 55 (`llm-zai` row) carried the pre-probe wording; `docs/src/user-guides/switching-providers.md` had four present-tense "all nine" provider claims that are false with ten providers.
- **Fix:** `.env.example` comment corrected; feature-flags row now says five models were live-probed on 2026-12-09 and the quota mapping is unverified; "all nine" became "ten". Past-tense measurements ("seven of the nine providers were probed" in switching-providers.md and reasoning-effort.md; the v0.11.0 line in upgrading.md) were left, since they record what was measured at the time.
- **Files modified:** `.env.example`, `docs/src/api-reference/feature-flags.md`, `docs/src/user-guides/switching-providers.md`
- **Commit:** `faee20b`

### Plan acceptance note

The plan's Step 2 sweep says the first grep "must print nothing"; it prints the one unrelated false positive above. Treated as a pass on the substance (no statement that `llm.zai` is unread remains) and recorded rather than editing an unrelated rustdoc sentence.

## Known Stubs

None. No placeholder values were introduced.

## Threat Flags

None. No code, endpoint or trust boundary changed in this plan. T-65-38 (overclaimed evidence) mitigated: every post-probe entry cites the transcript and date, and the quota mapping keeps its "owner-accepted unverified" label. T-65-39 mitigated by gate 11. T-65-40 mitigated by gate 6.

## Self-Check: PASSED

- Commit `faee20b` present in `git log` on `claude/inspiring-rubin-pf3kvg`.
- `65-12-SUMMARY.md`, `MIGRATION.md`, `CHANGELOG.md`, `crates/paladin-llm/CHANGELOG.md` exist; `grep -c '65-SEED-PROBE.md'` is at least 1 in each of MIGRATION.md, CHANGELOG.md and crates/paladin-llm/CHANGELOG.md; `owner-accepted unverified` appears in MIGRATION.md.
- All 13 gate commands above exited 0.
