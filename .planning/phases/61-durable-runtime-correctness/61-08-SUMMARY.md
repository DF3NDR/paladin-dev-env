---
phase: 61-durable-runtime-correctness
plan: 08
subsystem: docs-and-verification
tags: [adr-0058, fence-marker, migration, changelog, flake-proof, phase-gate, FIXES-09, FIXES-10, FIXES-11]

requires:
  - phase: 61-durable-runtime-correctness
    provides: plans 61-01 to 61-07 and 61-09 (the code changes this plan documents and proves)
provides:
  - "ADR-0058 group (g) accepts the fence-marker TTL cap with an honest bound and corrects the deterministic-result premise"
  - "MIGRATION 12.1 M-B-56..58, a 12.5 bullet and 12.8 checklist items for FIXES-07, FIXES-08, FIXES-12 and the two plan 61-09 redelivery fixes"
  - "CHANGELOG [Unreleased] Added / Changed / Fixed, plus the paladin-ports and paladin-storage entries for transition_with_outcome"
  - "61-CORRECTNESS-EVIDENCE.md: 20-run proof for the three formerly flaky tests, 800-invocation cancel stress, phase gate, CI-only and release-retirement lists"
affects: [phase-61 verification, v0.12.0 release]

tech-stack:
  added: []
  patterns:
    - "Comment-only Rust edit gated by a diff that strips comment lines (D-10)"

key-files:
  created:
    - .planning/phases/61-durable-runtime-correctness/61-CORRECTNESS-EVIDENCE.md
  modified:
    - .planning/decisions/0058-rate-pacing-cadence.md
    - crates/paladin-storage/src/redis_fence.rs
    - crates/paladin-storage/src/node_cache/redis.rs
    - MIGRATION.md
    - CHANGELOG.md
    - crates/paladin-ports/CHANGELOG.md
    - crates/paladin-storage/CHANGELOG.md

key-decisions:
  - "The ADR-0058 note states D-11's two figures and the exact condition: the marker expires before the entry only when the entry TTL is above 30 minutes; between 15 and 30 minutes it is capped below 2 x TTL but still outlives the entry (owner-approved at the tracer gate)"
  - "Loop B was run on cli plus the three default provider features after the plan's literal cli,llm-deepseek set failed seven unrelated tests deterministically"

patterns-established: []

requirements-completed: [FIXES-07, FIXES-08, FIXES-09, FIXES-10, FIXES-11, FIXES-12]

duration: not recorded (two sessions, split at the tracer checkpoint)
completed: 2026-12-07
status: complete
---

# Phase 61 Plan 08: Fence-marker acceptance, upgrade records and the flake proof Summary

**ADR-0058 now records the 30-minute fence-marker cap as accepted with its real bound, MIGRATION and CHANGELOG cover every behaviour change of phase 61, and the three formerly flaky tests passed 20 consecutive full-binary runs plus an 800-invocation stress on the final tree with the phase gate green (one feature-set deviation, below).**

## Performance

- **Tasks:** 3 of 3 (Task 1 tracer, Tasks 2 and 3 auto)
- **PLAN_START:** d7377654a062b07044b236eff13cb397e7b66110
- **FINAL_SHA (the tree the evidence was measured on):** 43c1fcf0b1187c391dfac33f29ad131e42b7f100
- **Commits:** e63bd33 (Task 1), 43c1fcf (Task 2), b478301 (Task 3 evidence file)
- **Files:** ADR-0058, two Rust files (comments only), MIGRATION.md, three CHANGELOGs, one new evidence file

## Accomplishments

- **Task 1 (FIXES-09).** ADR-0058 group (g) gains the "Amended 2026-12-07 (Phase 61, 57-REVIEW IN-05, FIXES-09)" paragraph and two corrected sentences; `redis_fence.rs` and `node_cache/redis.rs` changed by comment lines only (gate against PLAN_START empty for both files).
- **Task 2.** MIGRATION 12.1 rows M-B-56 (atomic terminal write, the at-least-once window, D-05 legacy rows, the two plan 61-09 redelivery fixes, D-20/D-21/D-22), M-B-57 (a disconnected caller's admitted submission still runs), M-B-58 (unquoted money over 15 significant digits refused); a 12.5 bullet; three 12.8 items. Root CHANGELOG `[Unreleased]` gains Added, Changed and a new Fixed section; paladin-ports and paladin-storage CHANGELOGs record `transition_with_outcome` (moved here from 61-01). `./scripts/check-migration-allowlist.sh` and `make check-changelogs` exit 0.
- **Task 3.** Evidence file written; see "Flake proof".

## Clamp figures (Task 1) and the D-11 threshold

Read from `redis_fence.rs`: `fence_marker_ttl_ms(entry TTL) = (2 x TTL).clamp(FENCE_MARKER_FLOOR = 5 min, FENCE_MARKER_CEILING = 30 min)`; the ceiling is `MIN_FENCE_COUNTER_TTL / 2`. So the marker lives 5 to 30 minutes after a fenced write, and the fencing guarantee lasts at most 30 minutes after the last write. 2 x TTL meets the 30-minute ceiling at an entry TTL of 15 minutes.

**Approved deviation from D-11's wording.** D-11 says the marker can expire before the entry "for an entry TTL above 15 minutes". The code shows that is imprecise: between 15 and 30 minutes the marker is capped below 2 x TTL but is still longer than the entry TTL, so it outlives the entry; it expires before the entry only when the entry TTL is above 30 minutes. The ADR note keeps both D-11 figures (30 minutes, 15 minutes) and states the exact condition, and the two Rust comments carry the same precision. The owner approved this at the tracer gate ("Approved").

Task 1 verification: comment-only gate empty for both Rust files; `grep -c 'Phase 61, 57-REVIEW IN-05'` prints 1; `deterministic result` has 0 hits in both files; `cargo fmt --all --check` passes; `cargo doc --offline -p paladin-storage --features redis-cache --no-deps` exits 0 with one pre-existing warning (`unresolved link to crate::redis::RedisQueueConfig` at `node_cache/redis.rs:94`, a doc comment this phase did not edit; not fixed here, out of scope). The plan's Task 1 verify filter `--lib redis_fence` matches 0 tests; `--lib fence` ran 12 passed (previous executor's record). Redis-tier tests are Docker-gated and CI-only.

## Flake proof

Full detail and raw `test result` lines are in `61-CORRECTNESS-EVIDENCE.md`.

- **FIXES-10, Loop A** (`--features web-server`, `-- --skip build_run_api_persists`, 20 runs): 20 of 20 `test result: ok. 1571 passed; 0 failed`; `local_cancel_signals_token ... ok` 20 of 20; `cross_instance_cancel_probe ... ok` 20 of 20.
- **Stress** (8 workers, `taskset -c 0`, 100 invocations each of the two cancel tests): 800 invocations, 800 `ok. 2 passed; 0 failed`, 0 failed (1,600 test executions).
- **FIXES-11, Loop B** (`--no-default-features --features cli,llm-openai,llm-anthropic,llm-deepseek`, 20 runs): 20 of 20 `test result: ok. 1678 passed; 0 failed`; `treasury_spend_prints_one_row_per_currency ... ok` 20 of 20. The exposure was eliminated; the cause was not established (D-19).
- **Fault matrix:** `fault_matrix` run: `test result: ok. 17 passed; 0 failed`; no route pinned as a defect (plan 61-09 fixed both); WINDOWS.md `open_count: 0`.

## Phase gate on FINAL_SHA (all exit 0)

`cargo test --offline --workspace` (63 `test result` lines, 7,973 passed, 0 failed, doc tests included); paladin-storage `--features sqlite,postgres --lib` (713 passed); `cargo test --offline -p paladin-eval`; `cargo fmt --all --check`; clippy `-D warnings` for the workspace (`--all-targets`), the facade `--features web-server --all-targets`, and the facade `--lib --profile test` on both the extended cli set and the plan's literal `cli,llm-deepseek` set; `make api-surface` (unchanged, 4,331 items); `./scripts/check-migration-allowlist.sh`; `make security`. Credential-handling review over the phase diff (`033cb65..43c1fcf`, src, crates, tests): no finding.

## Deviations from Plan

### Auto-fixed / Rule 3 issues

**1. [Rule 3 - Blocking] Loop B's literal feature set fails seven unrelated tests, every run**
- **Found during:** Task 3, Loop B.
- **Issue:** `cargo test -p paladin-ai --lib --no-default-features --features cli,llm-deepseek` ended `FAILED. 1665 passed; 7 failed` in 20 of 20 runs. The seven are `config::agent_runtime::tests::*` (`build_chain_builds_a_steps_chain_paced_and_unpaced`, `build_chain_uses_the_documented_fixed_order`, `build_chain_with_model_fallback_builds_paced_and_unpaced`, `config_holds_no_credential`, `resolve_chain_builds_ports_in_configured_order`, `resolve_steps_builds_each_step_with_its_own_model_from_the_llm_blocks`, `resolve_steps_collects_every_failure_naming_provider_index_and_model`), each with `provider 'openai' / 'anthropic' is not compiled into this build`. They need `llm-openai` and `llm-anthropic`, which the crate default set carries and `--no-default-features` drops. Deterministic, same seven each time, not a flake; `src/config/agent_runtime.rs` is untouched by the phase. Both named treasury tests were `ok` in all 20 literal runs.
- **Fix:** Loop B re-run on `cli,llm-openai,llm-anthropic,llm-deepseek` (the `cli` feature plus the crate's default providers, the closest local match to CI's unified features). Two probe runs preceded the counted 20 (both green); they are not among the 20. All 20 counted runs are green. The 20 failing literal runs are recorded in the evidence file, not hidden.
- **Why not a checkpoint:** the plan's "stop on a failure of an unnamed test" rule is about a flake or regression; this is a feature-set artifact of the plan's own command (61-03 deviation 1 had added `llm-deepseek` by hand). The owner may still want the plan's wording corrected: the plan's literal command remains a failing configuration on this tree.
- **Files modified:** none (command-line only). **Commit:** b478301 (evidence).

### Approved deviation

**2. D-11 threshold wording** (see "Clamp figures" above): the marker expires before the entry only above 30 minutes, not above 15; owner-approved at the tracer gate.

### Plan-text corrections

- The plan's evidence acceptance names "the two out-of-scope cancel siblings"; 61-03 left three (`cancel_and_capture_done`, `same_instance_cancel_streams_done_cancelled`, `cross_instance_cancel_streams_done_cancelled`). The evidence file says three.
- The Task 1 verify filter `--lib redis_fence` matches 0 tests; `--lib fence` was used.

## Carried items, reported not expanded

- **ADR-0057 G14** (`.planning/decisions/0057-mid-run-halt-contract.md`, line 162, "The reason is written before the status flips") still describes the pre-61-04 order; plan 61-08 does not list that file, so it is **not edited**. The MIGRATION M-B-56 row says the reason now arrives with the status by atomicity. A one-paragraph "Amended" note in ADR-0057 is the follow-up.
- The three sibling cancel tests share the cancel race class and were not stress-targeted; the treasury flake's cause was not established (D-19).
- 61-06: other rows of the assertion table in `docs/src/user-guides/eval-harness.md` use an invalid `kind:` form (pre-existing, deferred).
- 61-05: a regression in the fork / no-Treasurer drop loops shows as a hang, not a failed assertion.

## CI-only items (not run here, not reported as passed)

`Semver Checks` (both deliberate breaks, assumption A2), `Postgres Storage Contract Suites (live server)` (61-01-SUMMARY has a live local 47-passed run from plan 61-01's commit, not FINAL_SHA), the `coverage` job's 82% floor, and the `feature-flags.yml` `Build & Test (cli)` job (exact `cli`-only set). Release-phase retirement: `trait_method_added` (paladin-ports) and `enum_variant_added` (paladin-eval) crate-wide allows and their allowlist entries, retired when the baseline re-pins to 0.12.0.

## Known Stubs

None. This plan changed documentation, comments and an evidence file only.

## Threat Flags

None. No code, endpoint or trust boundary changed.

## Authentication Gates

None.

## Self-Check: PASSED

- Files exist: 61-CORRECTNESS-EVIDENCE.md, the edited ADR-0058, MIGRATION.md, CHANGELOG.md and both crate CHANGELOGs.
- Commits e63bd33, 43c1fcf and b478301 are in `git log`; b478301's parent is 43c1fcf (FINAL_SHA).
- Evidence file: 41 `test result: ok` lines (20 + 20 + the fault matrix), 0 `test result: FAILED` lines, 22 / 20 / 21 lines matching the named-test `ok` greps (all at least 20).
