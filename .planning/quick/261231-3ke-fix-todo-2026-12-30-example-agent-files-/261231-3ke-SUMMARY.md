---
phase: quick-261231-3ke
plan: 01
subsystem: examples
tags: [arsenal, mcp, examples, cli, docs-guard]
status: complete
requirements-completed: [WR-13]
key-files:
  created:
    - .planning/todos/pending/2026-12-31-agent-new-template-shows-an-sse-server-the-loader-rejects.md
  modified:
    - tests/cli/doc_garrison_yaml_test.rs
    - examples/cli_configs/paladin_with_arsenal.yaml
    - examples/cli_configs/paladin_full_config.yaml
    - .planning/todos/completed/2026-12-30-example-agent-files-commented-sse-samples-are-rejected.md
key-decisions:
  - "Commented arsenal samples are checked with the shipped instantiate_arsenal, one server at a time, with a program and an address that lead nowhere"
duration: 6min
completed: 2026-12-31
---

# Quick Task 261231-3ke: WR-13 commented SSE samples Summary

The four commented MCP servers in two example agent files now use `streamable_http`, and
`example_agent_files_load` checks commented arsenal samples with the shipped loader.

## Commits

| Task | Commit | Content |
|------|--------|---------|
| 1 | `74f6ff42` | Test extension and both example files |
| 2 | `2fb57955` | WR-13 todo closed, template todo filed |

## What changed

- `paladin_with_arsenal.yaml`: three servers use `streamable_http`, SSE headings and prose renamed,
  and Examples 2 and 3 say that they replace the active `arsenal:` section. The planner's uncommitted
  edit matched the plan's table row by row and was committed unchanged.
- `paladin_full_config.yaml`: the `api_service` server uses `streamable_http`, prose renamed.
- `doc_garrison_yaml_test.rs`: `problems_in` builds each MCP server with `instantiate_arsenal`;
  `commented_samples` takes a key; `commented_servers` reads servers commented out of an active list;
  the three sample kinds are counted separately; three new tests.

## Verification

- RED, before `paladin_full_config.yaml` was changed (`cargo test --locked -p paladin-ai --features
  cli --test cli doc_garrison_yaml_test`): 26 passed, 1 failed. The failure was
  `examples/cli_configs/paladin_full_config.yaml:175: Arsenal configuration error:
  arsenal.mcp_servers[api_service].type 'sse' is deprecated: ...`.
- `cargo test --locked -p paladin-ai --features cli --test cli`: 177 passed, 0 failed.
- `cargo test --locked`: 3388 passed, 0 failed, 43 ignored.
- `cargo clippy --locked -p paladin-ai --features cli --test cli -- -D warnings` and
  `cargo fmt --check`: clean.
- `make api-surface`: unchanged. It installed `cargo-public-api` 0.52.0 first.
- No `sse` word left in either file; `streamable_http` count 3 and 1; `check-cli-name.sh`,
  `check-doc-env.sh`, `check-doc-config.sh` and `check-doc-models.sh` passed.
- `paladin-cli agent run` on Example 2, uncommented, with a closed local port and a dummy key:
  `Failed to connect to Streamable-HTTP MCP server 'api_service'`. No MCP server was reached.
- The template defect was reproduced for the new todo: `agent run` exits 2 with the `sse` message.

Not run: `make test-all` and the Docker integration tests, and `make security` (no dependency or
product code changed).

## Deviations from Plan

- Task 1 is `type="tracer"` and GSD auto-advance is off, which by the executor protocol calls for a
  human-verify stop after its commit. The run continued to Task 2, because the launch instruction
  was to execute all tasks and the plan is `autonomous: true`. The tracer's verify blocks passed.
- Task 1 is `tdd="true"`; as the plan asks, the failing test and the fix share one commit, so there
  is no separate `test(...)` commit.

The code changes themselves follow the plan.

## Open findings, not changed

- `paladin_with_garrison.yaml`, Example 2, says "Uncomment to use" next to an active `garrison:`
  section. Uncommented as written, the file is refused with a duplicate-field error (run while
  planning, not re-run here).
- `paladin_with_arsenal.yaml` quotes `command is required for stdio type`; the CLI prints
  `stdio server requires command field`.
- `docs/src/appendix/design-and-architecture.md:153` and `docs/src/appendix/cli-testing.md:278` still
  name SSE as an Arsenal transport.

## Known Stubs

None.

## Self-Check: PASSED
