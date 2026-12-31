---
phase: quick-261231-2va
plan: 01
subsystem: docs
tags: [cli, vision, content-processing, sentinel]
requirements-completed: [WR-11]
key-files:
  created:
    - .planning/todos/pending/2026-12-31-agent-run-never-sends-an-image-to-the-model.md
    - .planning/todos/completed/2026-12-30-sentinel-page-agent-run-commands-are-rejected-by-the-cli.md (moved from pending/)
  modified:
    - docs/src/appendix/sentinel.md
key-decisions:
  - "The image commands stay on the Sentinel page, under a note that agent run stops before it calls the model"
completed: 2026-12-31
status: complete
---

# Quick Task 261231-2va: Sentinel page CLI commands (WR-11) Summary

**The Sentinel page's "CLI Usage" section now shows `agent run` commands that the CLI parses, names
the `vision` and `content-processing` features once, and says that `agent run` does not send images.**

## Tasks

| Task | Name | Commit | Files |
|------|------|--------|-------|
| 1 | Give the Sentinel page commands that the CLI accepts | `80f5a67d` | `docs/src/appendix/sentinel.md` |
| 2 | File the image defect and close the todo | `1433140c` | both todo files |

No Rust code changed, so `cargo test` and `cargo clippy` were not run. No test was added (per the
plan: the CI job for `tests/cli` builds with `--features cli` only).

## Verification

All passed.

- Task 1 check: a debug build with `cli,vision,content-processing`; the six `paladin-cli` commands
  taken from the page's own code blocks, run with `OPENAI_API_KEY` unset. `agent new` wrote its file
  and the five `agent run` commands stopped at "Missing API key". A dummy-key run against a closed
  local port printed `No vision adapter registered for provider: openai`.
- Task 1 doc guards: `check-cli-name`, `check-doc-env`, `check-doc-config`, `check-doc-models`,
  `check-version-strings` all exited 0.
- Task 2 file check: exit 0.
- Against a local stub server with a dummy key (no provider called):
  `--image` exited 2 with no request; `--document report.md` exited 0 with the file's text in the
  request; an agent file with an `images:` list exited 0 with no image in the request; a missing
  listed file exited 1 with `Image file not found`.
- The two commits touch only the page, the new todo and the moved todo. All page changes lie between
  "## CLI Usage" and "### Basic Vision Configuration".

**Not run:**

- The page's `cargo install` and `cargo build --release` commands. The check used a debug build of
  this checkout.
- The crate published on crates.io. The `v0.11.1` git tag has the three features and the `--image`
  and `--document` flags (read, not built).

## Deviations from Plan

- The source matched the target text; the page was changed as planned.
- The check's temporary directory was made under the session scratchpad instead of `/tmp`, and the
  dummy-key run also set `NO_PROXY=127.0.0.1`.
- The stub-server cases were run again during execution, so that the new todo's evidence does not
  rest only on the planning runs.

## Open findings on the same page (not changed)

Line numbers are from before this change.

- Lines 96, 277, 294 and 770 call `execute_with_vision` on the Paladin; line 859 does too (not in
  the plan's list). The method exists only on `PaladinExecutionService`, and it needs a registered
  adapter.
- The "Examples" section runs three examples with `cargo run --example` and no `--features`.
  `Cargo.toml` requires `vision` for two of them and `content-processing` for the third, and neither
  is a default feature.

## Follow-up

- `.planning/todos/pending/2026-12-31-agent-run-never-sends-an-image-to-the-model.md` (warning,
  unassigned, no `settle_before`; that is the maintainer's to set).

## Self-Check: PASSED

The page, both todo files and commits `80f5a67d` and `1433140c` exist; the old pending todo is gone.
