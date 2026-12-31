---
completed: 2026-12-31
created: 2026-12-30T00:00:00Z
title: "The commented sse samples in two example agent files are rejected when uncommented"
area: examples
severity: warning
files:
  - examples/cli_configs/paladin_with_arsenal.yaml
  - examples/cli_configs/paladin_full_config.yaml
  - tests/cli/doc_garrison_yaml_test.rs
owner: unassigned
found_by: phase 70 code review, finding WR-13 (70-REVIEW.md, re-run 2026-12-30)
settle_before: phase 71 (maintainer ruling on 70-UAT.md test 9, 2026-12-30)
---

## Problem

Four samples say "Uncomment to use" with `type: "sse"` (`paladin_with_arsenal.yaml` 104-141,
`paladin_full_config.yaml` 168-177). Each makes `agent run` fail.

## Evidence

The reviewer ran an agent file with a `type: "sse"` server: `type 'sse' is deprecated: the mislabeled
plain-HTTP adapter has been retired. Use 'streamable_http' instead.` `example_agent_files_load` checks
commented `garrison` samples only.

## What to do

The fix proposed in `70-REVIEW.md` (WR-13): use `type: "streamable_http"` with `endpoint`, rename the
headings, and check commented `# arsenal:` samples in the same test.

## Resolution

Resolved by quick task 261231-3ke on 2026-12-31, in commit `74f6ff42`. The four commented servers now
use `type: "streamable_http"`, the SSE headings and prose in both files are renamed, and Examples 2
and 3 of `paladin_with_arsenal.yaml` say that they replace the active `arsenal:` section, since a
file with two is refused.

Checked by the extended `example_agent_files_load`, which now also reads commented `# arsenal:`
samples and servers commented out of an active `mcp_servers` list, and by running `paladin-cli agent
run` on Example 2, uncommented, against a closed local port: it passed the type check and failed at
the connection. No MCP server was reached.

The same defect in the template of `agent new` is filed as
`2026-12-31-agent-new-template-shows-an-sse-server-the-loader-rejects.md`.
