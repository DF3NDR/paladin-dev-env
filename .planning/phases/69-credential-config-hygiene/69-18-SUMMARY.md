---
phase: 69-credential-config-hygiene
plan: 18
subsystem: testing
tags: [rustdoc, intra-doc-links, docker-test-image, shipped-config, ci, gap-closure]

requires:
  - phase: 69-credential-config-hygiene (plan 69-15)
    provides: tests/shipped_config_boot_test.rs, the shipped-config boot test
  - phase: 69-credential-config-hygiene (plan 69-06)
    provides: build_run_api_for_role, the builder paladin-server calls
  - phase: 69-credential-config-hygiene (plan 69-14)
    provides: the process_env doc links in graph.rs and run.rs
  - phase: 69-credential-config-hygiene (plan 69-17)
    provides: the phase gate state this gap closure starts from
provides:
  - The all-features `-D warnings` rustdoc bar passes locally (four links fixed, one latent one too)
  - A shipped-config test that accepts the Docker test image's tree shape and stays strict on a checkout
affects: [69-19, verify-work, ci]

tech-stack:
  added: []
  patterns:
    - "A repository-file test tolerates the Docker test image only by tree shape (no docs/, notes/, k8s/, .github/) plus an explicit file list, with a notice naming the absolute path of each file left out"

key-files:
  created: []
  modified:
    - src/application/cli/commands/graph.rs
    - src/application/cli/commands/run.rs
    - src/bin/paladin-server.rs
    - src/infrastructure/web/run_api_wiring.rs
    - tests/shipped_config_boot_test.rs

key-decisions:
  - "G-69-3 (B) fixed test-side: a shipped file may be absent only in a tree shaped like the Docker test image and only if it is one of the three files that image lacks; the image, .dockerignore, the workflows and entity_rename_guard are unchanged"
  - "The Secret-row tests return early only in the image-shaped tree; on a checkout a missing table row panics, so a deleted row cannot become a silent pass"

patterns-established:
  - "Image-shaped verification: build the Docker allowlist into a temp tree with its own CARGO_TARGET_DIR and require notices under that tree's own path, so a binary built from another tree cannot pass"

requirements-completed: [HYG-04, HYG-07]

coverage:
  - id: D1
    description: "All-features rustdoc bar passes with both the visible and the masked link defect fixed"
    requirement: "HYG-07"
    verification:
      - kind: other
        ref: "make doc-check"
        status: pass
      - kind: other
        ref: "make check-api-examples"
        status: pass
    human_judgment: false
  - id: D2
    description: "Shipped-config test passes in a tree shaped like the Docker test image and still fails on a checkout missing any of the five files"
    requirement: "HYG-04"
    verification:
      - kind: integration
        ref: "tests/shipped_config_boot_test.rs#a_checkout_missing_any_shipped_file_is_an_error"
        status: pass
      - kind: integration
        ref: "tests/shipped_config_boot_test.rs#a_docker_image_shaped_tree_skips_only_the_files_the_image_lacks"
        status: pass
      - kind: integration
        ref: "tests/shipped_config_boot_test.rs#a_docker_image_shaped_tree_missing_a_carried_file_is_an_error"
        status: pass
      - kind: integration
        ref: "tests/shipped_config_boot_test.rs#this_tree_yields_the_whole_table_unless_it_is_the_docker_image"
        status: pass
    human_judgment: false
  - id: D3
    description: "The CI jobs Code Quality and Docker Integration Tests are green on the pushed commit"
    requirement: "HYG-04"
    verification: []
    human_judgment: true
    rationale: "No Docker daemon in the execution environment and this plan does not push; only a CI run on a commit containing cc4a8a3f can show it"

duration: 18min
completed: 2026-12-22
status: complete
---

# Phase 69 Plan 18: Rustdoc links and the shipped-config test in the Docker image's tree Summary

**Four broken rustdoc links fixed so `make doc-check` exits 0, and `shipped_config_boot_test` now accepts a tree shaped like the Docker test image while still failing on a checkout that lost any shipped file. The Docker CI job itself is not yet confirmed.**

## Performance

- **Duration:** about 18 min wall clock, including the wait at the Task 1 checkpoint
- **Started:** 2026-12-22T19:55:24Z
- **Completed:** 2026-12-22T20:13:47Z
- **Tasks:** 2
- **Files modified:** 5 source and test files

## Accomplishments

- The two redundant `process_env` link targets (graph.rs, run.rs) and the two dangling `build_run_api_with_cadence` links (paladin-server.rs) are fixed. The second pair was hidden behind the first. One latent link of the same shape in run_api_wiring.rs is fixed too.
- The shipped-config table is read from a root path. In a tree with none of `docs/`, `notes/`, `k8s/`, `.github/`, the three files the image lacks are left out, each with a notice giving its absolute path.
- Four control tests prove that a checkout missing any of the five files fails, and that the image-shaped tree still demands the two files it carries.

## Task Commits

1. **Task 1: The all-features rustdoc bar passes** - `7c313e2a` (docs)
2. **Task 2: The shipped-config test accepts the Docker image's tree and nothing looser** - `cc4a8a3f` (fix)

Task 1 stopped at its tracer checkpoint; the user approved it, and a second executor did Task 2. `680ea307` (the orchestrator's STATE.md phase-start edit) sits between the two commits.

## RED runs

### Task 1

Command: `RUSTDOCFLAGS="-D warnings" cargo doc -p paladin-ai --all-features --no-deps --offline`. These results are transcribed from the first executor's handoff; they were not re-run.

- Before any edit, exit 101: `error: redundant explicit link target` at graph.rs:99:21 and run.rs:191:21 (`-D rustdoc::redundant-explicit-links`), then `error: could not document paladin-ai`.
- After fixing only those two, exit 101: `error: unresolved link to build_run_api_with_cadence` at src/bin/paladin-server.rs:633:41 and :694:7 (`-D rustdoc::broken-intra-doc-links`). This is the masked defect.

`cargo clean -p paladin-ai` was run once before step 1 (13.6 GiB removed), as the plan asked.

### Task 2

Command: `cargo test -p paladin-ai --offline --test shipped_config_boot_test`, with the four control tests added and no tolerance yet. Exit 101, `9 passed; 2 failed`:

```
a_docker_image_shaped_tree_missing_a_carried_file_is_an_error:
  the error names tests/fixtures/config/config.example.full.yml: k8s/server/secret.yaml.example should be readable: No such file or directory (os error 2)
a_docker_image_shaped_tree_skips_only_the_files_the_image_lacks:
  an image-shaped tree is accepted: k8s/server/secret.yaml.example should be readable: No such file or directory (os error 2)
```

The other two new tests passed in this run, as the plan predicted, because they pin behaviour that must not change. The step 1 refactor before it ran 7 passed, 0 failed, with two `dead_code` warnings for the items the control tests then used.

The RED state was recorded but not committed: the plan asks for one commit for Task 2, so there is no separate `test(69-18)` commit.

## Image-shaped tree result

The plan's second verify command exited 0. The tree was built from `git ls-files` over the Dockerfile's COPY list, with no `k8s/` or `scripts/`, its own `CARGO_TARGET_DIR`, and toolchain 1.97.1. It was 1.9 GB and was removed afterwards. `paladin-ai` compiled from the temp tree's path, and a notice appeared under that path for each of the three files.

| Target | Result |
|--------|--------|
| shipped_config_boot_test | 11 passed |
| entity_rename_guard | 9 passed |
| subgraph_formation_in_campaign | 38 passed |
| system_log_integration | 11 passed |
| treasurer_vocabulary_guard | 3 passed |
| unit | 442 passed, 11 ignored |
| war_engine_tracer | 3 passed |
| waypoint_retention_fault_injection | 3 passed |
| web_server_e2e | 0 tests with this feature set |

This tree only approximates the image: the image is `rust:latest`, and this run had no Redis, no RustFS and no file-storage suite.

## Verification on the final tree

| Command | Result |
|---------|--------|
| `make doc-check` | exit 0, three stages, 0 `warning:` lines, doctests 732 passed, 0 failed, 210 ignored |
| `make check-api-examples` | exit 0 |
| `make api-surface` | exit 0, unchanged |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | exit 0 |
| `cargo test -p paladin-ai --offline --test shipped_config_boot_test` | exit 0, 11 passed (7 original, 4 new) |
| same with `-- --nocapture`, counting notices under the checkout path | 0 |
| `cargo test --offline` (root package, default features) | exit 0, 3385 passed, 0 failed, 43 ignored |
| `make security` | exit 0 (`advisories ok, bans ok, licenses ok, sources ok`) |
| `grep -c '#\[ignore' tests/shipped_config_boot_test.rs` | 0 |
| `git diff --name-only 79cce34c -- .dockerignore docker .github Dockerfile* tests/entity_rename_guard.rs` | 0 files |
| Task 1 link greps and the `///`-only diff check | all 0 |

The new module docs name the `coverage` CI job as the place the full table is enforced. `scripts/coverage.sh` runs `cargo llvm-cov --workspace --features integration-tests,llm-all` on a checkout, which includes this target.

**Not run:** the Docker Integration Tests job (no Docker daemon); `cargo test --workspace`; `make coverage` (needs Redis and RustFS); the `paladin-ai` doctests inside the image-shaped tree (outside the plan's verify command).

## Unconfirmed until CI

G-69-3 is not proven closed until a `ci.yml` run on a commit that contains `cc4a8a3f` shows:

- **Code Quality** green, including "Check documentation (all features, -D warnings)".
- **Docker Integration Tests** green for both "Run integration tests in Docker" and "Run file storage contract suite in Docker". Under `shipped_config_boot_test` the log should show the not-checked notice for `/app/k8s/server/secret.yaml.example`, `/app/k8s/server/worker-secret.yaml.example` and `/app/scripts/sdk-smoke/smoke-config.yml`.
- The jobs skipped while those two were red (Example Muster, Docker Build, Kubernetes Smoke Test, End-to-End Tests, Publish Dry Run, Benchmark Regression Signal) running and green.

A run on `680ea307` or earlier does not count for the Docker job, because it lacks the Task 2 fix. This is recorded as open entry 114 (`unrun-verify`) in `.planning/WINDOWS.md`, so it blocks `/gsd-ship` until marked fixed or waived.

## Decisions Made

See `key-decisions` above. Both follow the plan.

## Deviations from Plan

No deviation rule was triggered. Three small departures from the plan's text:

1. `a_docker_image_shaped_tree_missing_a_carried_file_is_an_error` checks both carried files, not only the full fixture, so the must-have about a missing `config.example.yml` in the image-shaped tree has a test.
2. The image-shaped verify command ran with `mktemp -d -p <session scratchpad>` instead of plain `mktemp -d`, and with added lines that print the tree path, cargo's exit status and the tree size.
3. Beyond the plan's verify commands, `cargo test` and `make security` were run, as `CLAUDE.md` asks.

## Issues Encountered

`make security` passes but warns that `pin-project-lite` 0.2.17 in `Cargo.lock` is yanked. This plan did not touch `Cargo.lock`; it is logged in `deferred-items.md`.

## Known Stubs

None.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Plan 69-19 can run its final gate: the rustdoc bar it depends on passes.
- After the push, read the CI run described under "Unconfirmed until CI".
- `69-UAT.md` was not edited; verify-work reconciles G-69-3 from the plan's `gap_ids`.

## Self-Check: PASSED

All five modified files and the SUMMARY exist; commits `7c313e2a` and `cc4a8a3f` are ancestors of HEAD. This checks the files and commits, not the CI jobs listed above.
