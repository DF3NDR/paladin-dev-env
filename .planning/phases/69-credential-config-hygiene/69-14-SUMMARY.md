---
phase: 69-credential-config-hygiene
plan: 14
subsystem: cli
tags: [env-injection, EnvLookup, cli, run-export, graph-export, setup-check, hermetic-tests, hygiene]

requires:
  - phase: 69-credential-config-hygiene
    provides: "69-01 seam (EnvLookup, process_env, apply_env_overrides_from); 69-08 validate_from on RunStoreConfig / WaypointStoreConfig"
provides:
  - "render_run_export_with_env and render_graph_export_with_env (pub, additive); the old entry points delegate with process_env"
  - "run, trace, waypoint and assistant store openers take an EnvLookup (apply_env_overrides_from, validate_from, url_env read through the lookup)"
  - "setup_check provider and service readers (OpenAI, Anthropic, DeepSeek, Redis, Qdrant) take an EnvLookup; production passes process_env"
  - "run_export_test.rs, graph_export_test.rs, integration_tests.rs, cli_integration_test.rs, setup_check.rs hold zero process-env mutations and no env lock"
affects: [69-16, 69-17]

tech-stack:
  added: []
  patterns:
    - "Public entry point kept, additive pub *_with_env sibling takes the lookup"
    - "Per-test StoreEnv map instead of a serial env lock"
    - "Child-scoped environment (Command::env_remove) for subprocess tests"

key-files:
  created: []
  modified:
    - src/application/cli/commands/run.rs
    - src/application/cli/commands/graph.rs
    - src/application/cli/commands/setup_check.rs
    - tests/cli/run_export_test.rs
    - tests/cli/graph_export_test.rs
    - tests/cli/integration_tests.rs
    - tests/cli/mod.rs
    - tests/integration/cli_integration_test.rs
    - scripts/check-key-shapes.allowlist

key-decisions:
  - "D-09/D-11: render_run_export / render_graph_export keep their signatures and delegate to pub *_with_env siblings with &process_env"
  - "D-10: the NO_COLOR write in tests/cli/mod.rs stays: OutputFormatter and TableFormatter read NO_COLOR from the process, so set_override(false) alone is not enough (allowlist candidate for 69-16)"
  - "All five setup_check readers were converted (not only the OpenAI one) because they share the same env::var shape and live in the file the plan scopes"
  - "Tracer gate pre-approved by user (2026-12-16)"

requirements-completed: []  # HYG-07 contribution recorded below; plan 69-17 (phase gate) ticks every HYG requirement

coverage:
  - id: D1
    description: "Run export and graph export open their stores from an injected env; the 13 tests that used a shared serial env lock now pass maps and share no lock"
    requirement: "HYG-07"
    verification:
      - kind: unit
        ref: "cargo test -p paladin-ai --features cli --test cli --offline -- run_export graph_export (15 passed)"
        status: pass
    human_judgment: false
  - id: D2
    description: "An empty lookup fails closed for --run and --assistant (no process-env fallback)"
    requirement: "HYG-07"
    verification:
      - kind: unit
        ref: "run_export_run_flag_with_an_empty_env_fails_closed, graph_export_assistant_with_an_empty_env_fails_closed, and two doc tests on the _with_env functions"
        status: pass
    human_judgment: false
  - id: D3
    description: "CLI subprocess test removes OPENAI_API_KEY on the child only; setup-check readers read through a lookup"
    requirement: "HYG-07"
    verification:
      - kind: unit
        ref: "cargo test -p paladin-ai --features cli --test lib --offline -- cli_integration (26 passed); cargo test -p paladin-ai --features cli --lib --offline setup_check (11 passed, 3 ignored)"
        status: pass
    human_judgment: false

duration: ~50min
completed: 2026-12-16
status: complete
---

# Phase 69 Plan 14: CLI export commands and CLI tests stop writing the process environment Summary

**`paladin-cli run export` and `graph export` now open their stores from an injected `EnvLookup` (public entry points unchanged, delegating with `process_env`), and the CLI test suites pass store settings by map or scope them to the spawned child, so no CLI test shares an env lock or writes the test process's environment (one `NO_COLOR` write is kept, with its reason).**

## Accomplishments

- Task 1 (tracer): `render_run_export_with_env` and `render_graph_export_with_env` added; every store opener behind them (run repository, run trace store, waypoint store, assistant repository, and the four Postgres builders) takes the lookup, overlays with `apply_env_overrides_from(env)`, validates with `validate_from(env)` and resolves `url_env` through `env(url_env)` with the same error text. `run_export_test.rs` (7 tests, 8 calls) and `graph_export_test.rs` pass a per-test `StoreEnv` / `HashMap`; the `#[serial(paladin_cli_run_store_env)]` attribute and the four set/clear helper functions are gone. Two fail-closed tests (empty lookup for `--run` and for `--assistant`) and two runnable doc tests were added.
- Task 2: `setup_check.rs` readers take an `EnvLookup` (`check_openai`, `check_anthropic`, `check_deepseek`, `check_redis`, `check_qdrant`), production passes `&process_env`; the OpenAI test uses an empty map and two more tests cover an empty value and the other four readers. `cli_integration_test.rs` lost `EnvVarGuard` and runs the CLI through `run_cli_command_without_env(args, &["OPENAI_API_KEY"])`, which calls `Command::env_remove` on the child only. `tests/cli/integration_tests.rs` (a file not compiled: its `mod` line is commented out in `tests/cli/mod.rs`) lost its dead `TestContext` helper and the env capture/restore it needed.

## RED run (Task 1)

After parking the production change, the rewritten tests failed to compile:

```
error[E0432]: unresolved import `paladin::application::cli::commands::graph::render_graph_export_with_env`
  --> tests/cli/graph_export_test.rs:20:40
   |  no `render_graph_export_with_env` in `application::cli::commands::graph`
error[E0432]: unresolved import `paladin::application::cli::commands::run::render_run_export_with_env`
  --> tests/cli/run_export_test.rs:16:65
   |  no `render_run_export_with_env` in `application::cli::commands::run`
error: could not compile `paladin-ai` (test "cli") due to 2 previous errors
```

Task 2 RED (lib test) failed the same way: `error[E0061]: this function takes 0 arguments but 1 argument was supplied` for `check_openai`, `check_anthropic`, `check_deepseek`, `check_redis`, `check_qdrant` in `setup_check.rs` tests.

## Task Commits

| Task | Name | Commit |
| ---- | ---- | ------ |
| 1 (tracer) | CLI export commands read an injected env | e6c0a072 |
| 2 | CLI tests scope env to child processes | 4bea681b |

Tracer gate pre-approved by user (2026-12-16): the Task 1 verify (export tests plus clippy `-D warnings`) was green on the committed tree, so execution continued straight on.

## Verification

| Command | Result |
| ------- | ------ |
| `cargo test -p paladin-ai --features cli --test cli --offline -- run_export graph_export` | pass (15 passed) |
| `cargo test -p paladin-ai --features cli --test cli --offline` (run with `env -u NO_COLOR`) | pass (132 passed) |
| `cargo test -p paladin-ai --features cli --test lib --offline -- cli_integration` | pass (26 passed) |
| `cargo test -p paladin-ai --features cli --lib --offline setup_check` | pass (11 passed, 3 ignored) |
| `cargo test -p paladin-ai --features cli --doc --offline -- with_env` | pass (3 passed) |
| `cargo clippy -p paladin-ai --all-targets --offline -- -D warnings` | pass |
| `cargo clippy -p paladin-ai --features cli --all-targets --offline -- -D warnings` | pass |
| `cargo clippy -p paladin-ai --features cli,storage-postgres --all-targets --offline -- -D warnings` | pass |
| `cargo fmt --all --check` | pass |
| `bash scripts/check-key-shapes.sh` | OK, 0 credential key shapes (allowlisted: 8) |
| `make api-surface` | fails on drift from earlier 69 plans only; no line from this plan (the CLI module is behind `--features cli`, absent from the default-feature baseline) |

Acceptance greps: `set_var|remove_var` outside comments in `run_export_test.rs` and `graph_export_test.rs` = 0; in `integration_tests.rs`, `cli_integration_test.rs` and `setup_check.rs` = 0; `pub async fn render_run_export_with_env` = 1; `pub async fn render_graph_export_with_env` = 1.

## API drift (make api-surface, baseline not refreshed)

None from this plan. `render_run_export_with_env` and `render_graph_export_with_env` are new `pub` items, but they live under `application::cli`, which only exists with `--features cli`; the baseline is built with default features, so no line mentions them. Whoever refreshes a `cli`-feature baseline (none exists today) would see two added functions.

## Allowlist candidate for 69-16

| File | Test / function | Variable | Blocking API |
| ---- | --------------- | -------- | ------------ |
| `tests/cli/mod.rs:52` | `ensure_no_color` (a `Once`, constant value) | `NO_COLOR` = `1` | `OutputFormatter::colors_disabled` (`src/application/cli/formatters/output.rs:94`) and `TableFormatter::new` (`table.rs:64`) call `std::env::var("NO_COLOR")` directly. `colored::control::set_override(false)` does not reach them: with the write deleted, `error_output_test::test_emoji_fallback` fails (snapshot shows emoji instead of `[OK]`; measured with `env -u NO_COLOR`). Removing the write needs a lookup parameter on those two formatters (a change outside this plan). |

No `#[serial]` attribute is involved: it is a once-only write of one constant value before any formatter reads it.

No other `set_var` / `remove_var` remains in this plan's files.

## Deviations from Plan

**1. [Rule 3 - Blocking] Plan verify commands ran 0 tests / did not build without the feature**
- **Found during:** Task 1
- **Issue:** `cargo test -p paladin-ai --test cli` fails with "target `cli` requires the features: `cli`"; `--lib setup_check` runs 0 tests without it.
- **Fix:** every cargo test and clippy command was run with `--features cli` (and once with `cli,storage-postgres` for the Postgres builders).

**2. [Rule 2 - Missing critical] Stale key-shape allowlist entry removed**
- **Found during:** Task 2 (`scripts/check-key-shapes.sh` failed with `STALE_ALLOW`)
- **Issue:** deleting the dead `TestContext` removed the only use of the mock Anthropic key literal (an `sk-ant-` shaped test value), so its allowlist entry exempted nothing.
- **Fix:** deleted that one line from `scripts/check-key-shapes.allowlist` (file added to Task 2's commit).
- **Commit:** 4bea681b

**3. [Minor] All five `setup_check` readers converted, not only the OpenAI one**
- The plan named the OpenAI key reader; Anthropic, DeepSeek, Redis and Qdrant readers have the identical shape in the same file, so they take the lookup too (all private, no public API change).

**4. [Minor] Extra tests and doc tests**
- Two fail-closed tests (empty lookup) and two runnable doc tests on the new public functions, beyond the plan's behavior list; they pin that an empty lookup never falls back to the process.

**5. [Note] `tests/cli/integration_tests.rs` is not compiled**
- Its `mod integration_tests;` line is commented out in `tests/cli/mod.rs` (Phase 2 scoping), so its conversion could not be exercised by a test run; the change is a pure deletion of an unused helper, and the file's remaining tests do not reference it.

**6. [Minor] Production change applied before the test rewrite, then parked to capture RED**
- I wrote the production seam first, saved it as a patch outside the repo, reverted those two source files, wrote the tests, captured the compile-failure RED above, and re-applied the patch.

**Total deviations:** 6 (1 blocking command fix, 1 critical-add, 4 minor/notes). **Impact:** none on scope; behaviour matches the plan.

## Known Stubs

None.

## Threat Flags

None. T-69-36 mitigated: no mock key is set anywhere on the test process; the dead helper that held mock keys is deleted and the one needed variable change is applied to the child with `env_remove`. T-69-37 mitigated: `render_run_export` and `render_graph_export` keep their signatures and pass `process_env`; the `_with_env` siblings are additive.

## HYG-07 contribution

The CLI export commands and setup check read the environment only through a lookup that production fills from the process; the 13 export tests and the CLI subprocess test no longer write the shared test-process environment or share an env lock. One constant `NO_COLOR` write remains, reasoned above. HYG-07 is not ticked here; 69-17 ticks every HYG requirement.

## Follow-ups for later plans

- 69-16: allowlist the `tests/cli/mod.rs` `NO_COLOR` write with the reason in the table above.
- `treasury.rs` has the same store-opener shape and was left on the process path by plan (its `apply_env_overrides()` is the production entry point, D-11).
- Optional later cleanup: give `OutputFormatter` / `TableFormatter` a colour-switch parameter so the `NO_COLOR` write can go.

## Self-Check: PASSED

- Files modified exist and carry the changes (run.rs, graph.rs, setup_check.rs, the five test files, the allowlist).
- Commits e6c0a072 and 4bea681b exist on the branch.
