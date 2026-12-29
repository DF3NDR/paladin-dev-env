---
phase: 70-ci-evidence-documentation-currency
plan: 09
subsystem: docs
tags: [codebase-map, concerns, testing, phase-gate, DOCS-14]

requires:
  - phase: 70-ci-evidence-documentation-currency
    provides: "70-01 CodeQL anchor clause; 70-02 setup-check output; 70-03 OpenAI header evidence; 70-08 guard steps in CI and make check-gates"
provides:
  - "CONCERNS.md and TESTING.md re-mapped from the tree at 948302af, each stamped with last_mapped_commit"
  - "Recorded local phase gate: nine commands, all exit 0, on e88440f2"
affects: [70-10, 70-11, 71, planning]

tech-stack:
  added: []
  patterns: []

key-files:
  created: []
  modified:
    - .planning/codebase/CONCERNS.md
    - .planning/codebase/TESTING.md
    - .planning/todos/completed/2026-11-05-refresh-codebase-concerns-and-testing-docs.md

key-decisions:
  - "The mapper output was checked against the tree and corrected in place where small and factual; nothing needed re-mapping"
  - "The two maps carry the date the mappers ran, 2026-12-26, not the date the plan was started"

patterns-established: []

requirements-completed: [DOCS-14]

coverage:
  - id: D1
    description: "CONCERNS.md and TESTING.md describe the tree at 948302af and name that commit"
    requirement: "DOCS-14"
    verification:
      - kind: other
        ref: "Task 1 verify command of 70-09-PLAN.md, run after commit e88440f2"
        status: pass
    human_judgment: true
    rationale: "The check proves paths, stamps and banned strings; whether the prose is right is a reading judgment. Claims were spot-checked, not all of them"
  - id: D2
    description: "The local phase gate is green on the tree with the phase's code and documentation"
    verification:
      - kind: integration
        ref: "the nine commands under Phase gate, all exit 0 on e88440f2"
        status: pass
    human_judgment: false

duration: ~25min in the continuation session; first session not timed
completed: 2026-12-26
status: complete
---

# Phase 70 Plan 09: Codebase Maps and Local Phase Gate Summary

**CONCERNS.md and TESTING.md re-derived from the tree at `948302af` by two `gsd-codebase-mapper` runs, corrected against the sources, and the nine-command local gate passing on the result.**

## Performance

- **Duration:** about 25 minutes for the continuation session (estimated from file times). The first
  session's active time and the mapper runs were not measured.
- **Started:** 2026-12-24T23:14:38Z. The wall-clock span to completion includes a container restart
  between 2026-12-24 and 2026-12-26.
- **Completed:** 2026-12-26
- **Tasks:** 2 of 2
- **Files modified:** 3, plus this summary and `deferred-items.md`

## Accomplishments

- Both maps now carry `Analysis Date: 2026-12-26` and `last_mapped_commit: 948302af...`; the other five
  maps are unchanged.
- The refresh todo of 2026-11-05 is closed.
- The full local gate passes. What is left of the phase is 70-10 and the bare-host walk of 70-11.

## Task Commits

1. **Task 1: re-map CONCERNS.md and TESTING.md** - `e88440f2` (docs)
2. **Task 2: phase gate** - no file needed a fix; recorded here and committed with the plan close

## How the maps were produced

The first executor had no agent-spawning tool and stopped before Task 1 step 2 finished. The
orchestrator then ran `gsd-codebase-mapper` twice (focus `concerns` writing CONCERNS.md only, focus
`quality` writing TESTING.md only). The continuation session did steps 4 to 6 and Task 2.

## Tracer Gate

Tracer gate pre-approved by the owner 2026-12-24 ("Approve, and later tracer gates"), on condition that
Task 1's verify commands are green. They exited 0 after `e88440f2`, so Task 2 went ahead.

## Old-concern dispositions

Every entry of the 2026-07-30 CONCERNS.md. "Still open" entries remain in the new map.

| Old concern | Disposition | Evidence |
|-------------|-------------|----------|
| Edition 2024 in Project Manifests | Wrong | ADR-0009; the edition is stable |
| Excessive unwrap()/expect() in Service Code | Still open, at other sites | Lock unwraps in `circuit_breaker.rs`, `herald_registry.rs`, `prompt_generation_service.rs`, `in_memory_adapter.rs`. The sites the old map listed are test code or `unwrap_or*`, which does not panic |
| System Log Integration Test Environment Pollution | Fixed | `36d55949` (plan 69-12) |
| MCP Streamable-HTTP Bearer Token Visibility | Fixed | `BearerToken` has a redacting `Debug` in `mcp_streamable_http_adapter.rs`. Fixing commit not identified (shallow clone) |
| API Key Validation in CLI Setup Check | Fixed | `provider_probe.rs` redacts the key, follows no redirect, and has tests for both. Fixing commit not identified |
| 383 clone() Calls Across src/ | Still open | About 750 in non-test `src/` by text count; no profile |
| Heavy Mutex/RwLock Contention in Orchestrator | Still open, unmeasured | `orchestration/mod.rs` |
| Large Service Files Complicate Maintenance | Still open | Line counts re-measured |
| MCP Configuration Validation Has Loose Coupling | Still open | List in `paladin_config.rs`, separate `match` in `arsenal.rs` |
| Commander Tests Incomplete (#[ignore]) | Fixed | No `#[ignore` in `commander.rs`; failure cases in `commander_error_paths_test.rs`. The missing Commander-level Phalanx failure test is listed |
| Content Processing Pipeline Has Unimplemented Handlers | Still open | The three readers in `file_content_fetcher.rs` return `None` |
| Trigger Condition Matching Incomplete | Fixed as a risk | `5c31cd90` (plan 69-04) refuses such triggers. The features are still listed as unimplemented |
| In-Memory Orchestrator State | Still open | `orchestration/mod.rs` |
| Single-Threaded Scheduler | Still open | `scheduler.rs` awaits each job. The old map's "spawns them as separate tasks" was wrong |
| Redis Queue Optional but Unpersisted by Default | Still open | `QueueService` is in-memory only |
| Unmaintained Dependencies Ignored in cargo-deny | Still open, governed | `deny.toml`, `SECURITY-EXCEPTIONS.md` |
| Vulnerable Dependencies in Optional Features | Still open, governed | `lopdf` and two `quick-xml` rows |
| reqwest Dual Version Risk | Still open | `Cargo.lock` has 0.12.28 and 0.13.4 |
| Error Path Testing Incomplete | Still open, narrowed | Phalanx and offline-passing invalid-key tests are listed. Stream errors are now in the adapter conformance suite (`conformance.rs`); the live tests still check only an invalid model. The old live-test sub-claim is not carried as its own entry |
| MCP Protocol Round-Trip Tests Incomplete | Fixed | `mcp_streamable_http_test.rs` covers 401, expired token, unknown tool, bad arguments, malformed response and handshake timeout |
| CLI Integration Tests Fragile | Still open, narrowed | Four tests in `cli_real_services_test.rs` always panic; four `tests/cli` modules are not compiled. The old "hard-coded timeouts, no isolation" sub-claims are not carried: `cli_integration_test.rs` uses a `TempDir` per test and sets no timeout |
| Notification Adapter Wiring Stub | Still open | `b7e0c556` (plan 69-09) made it a startup refusal; delivery is not wired |
| Grove Service Model Hardcoded | Fixed | The only model literal in `grove_service.rs` is in its test module. Fixing commit not identified |

## Phase gate

Run on `e88440f2` with a clean tree, `CARGO_INCREMENTAL=0` to save disk.

| Command | Exit | Result line |
|---------|------|-------------|
| `cargo fmt --all --check` | 0 | no output |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | 0 | `Finished dev profile`; no warning line |
| `cargo test --workspace` | 0 | 68 result lines: 8549 passed, 0 failed, 235 ignored |
| `make test-cli` | 0 | 145 passed, 0 failed |
| `make check-gates` | 0 | every guard reports OK; includes 45 dismissals, 105 ignored tests, 99 docs files |
| `make test-shell-guards` | 0 | every harness passed (last: `88 assertion(s) passed`) |
| `make doc-check` | 0 | `doc-check passed (ADR-0033)`; 738 doctests passed, 0 failed, 213 ignored |
| `make api-surface` | 0 | `API surface unchanged` (4471 items) |
| `make security` | 0 | `advisories ok, bans ok, licenses ok, sources ok`; `cargo audit` 9 allowed warnings |

During `cargo test` the session proxy refused three connections to `api.openai.com`; the tests that try
it accept that failure. No host was probed.

`git diff --name-only 11412be8 -- Cargo.toml Cargo.lock 'crates/*/Cargo.toml'` prints nothing: the phase
changed no dependency.

## Credential review

**No static taint analysis of first-party Rust gates a merge** (CodeQL is advisory only), so this manual
review is the control. Read, over the diff `11412be8..e88440f2`:

- `src/application/cli/commands/setup_check.rs` (full diff). Skip rows now print without `--verbose`; all
  five messages are fixed strings naming a variable, never its value. The connection and API error paths
  are unchanged by the phase.
- Added lines of the other CLI sources, `src/bin/paladin-cli.rs`, `worker.rs`, the templates,
  `examples/eval_scenarios_demo.rs` and the `paladin-core`, `paladin-llm` and `paladin-ports` changes:
  command-name strings and comments only. No log statement or `Debug` derive on a key-carrying type was
  added.
- Guard scripts' output: `check-doc-env.sh` prints path, line and variable name; `check-cli-name.sh`,
  path and line; `check-ignore-inventory.sh`, file and test names. `check-codeql-dismissals.sh` prints the
  register's `anchor` text, which is source text of a dismissed line (row 28 is a test literal); the
  register is already tracked.
- `Makefile` and `.github/workflows/ci.yml` additions: three guard steps and targets, no secret use.
- `70-CI-EVIDENCE.md` and `70-BARE-HOST-RUNBOOK.md`: public quotations and a procedure that asks for
  names only and for redaction.
- `tests/cli/setup_check_test.rs` (marker value, not key-shaped, asserted absent from both streams) and the
  verbose snapshot (names only).
- Credential-shaped additions in docs are placeholders. `scripts/check-key-shapes.sh`: 0 shapes in 5555
  files.

Result: no finding.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Mapper text corrected against the tree**
- **Found during:** Task 1, step 4
- **Issue:** Five line counts were one too high; a TESTING.md code sample was not the file's text; "no
  Phalanx-specific error-path test exists" overstated it, because the Phalanx service has partial-failure
  tests; `make test-integration-redis` was described as running the Redis tests, though it passes
  `--ignored` and the queue tests are not ignored.
- **Fix:** Corrected in place. Added that `scripts/run_integration_tests.sh` uses the same filter as the
  CI step, and added the four uncompiled `tests/cli` modules as a coverage gap.
- **Files modified:** `.planning/codebase/CONCERNS.md`, `.planning/codebase/TESTING.md`
- **Verification:** Task 1 verify command, exit 0
- **Committed in:** `e88440f2`

---

**Total deviations:** 1 auto-fixed (bug).
**Impact on plan:** None on scope. The mapper spawn moved to the orchestrator.

## Issues Encountered

- The container restarted between the first session and the mapper runs.
- `cargo audit` and `cargo deny` pass with warnings that predate the phase (no manifest, lockfile or
  exception file changed). Recorded in `deferred-items.md`.

## Known Stubs

None. The plan changed planning documents only.

## User Setup Required

None.

## Next Phase Readiness

- The gate ran before 70-10. After 70-10 edits `.github/workflows/ci.yml`, the workflow guards and the
  harnesses should run again.
- CONCERNS.md says nothing about the upload step's settings. TESTING.md only says the step exists.

## Self-Check: PASSED

The four files exist and commits `e88440f2`, `36d55949`, `5c31cd90` and `b7e0c556` are in the history.
