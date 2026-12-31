---
created: 2026-12-31T00:00:00Z
title: "The agent file from agent new shows a commented sse server that the loader rejects"
area: cli
severity: warning
files:
  - src/application/cli/templates/paladin_template.rs
owner: unassigned
found_by: quick task 261231-3ke
---

## Problem

The agent file that `paladin-cli agent new` writes has a commented MCP server with `type: sse`
(lines 84-87 of `src/application/cli/templates/paladin_template.rs`). Uncommented, it makes
`agent run` fail.

## Evidence

Run on 2026-12-31 with a debug `--features cli` build of `paladin-cli` and a dummy API key:

- `agent new -n MyAgent -o t.yaml -p openai`, then the `arsenal` section and the `api_service` server
  uncommented and `web_search` removed.
- `agent run -c t.yaml -i x`: exit 2, `arsenal.mcp_servers[api_service].type 'sse' is deprecated: the
  mislabeled plain-HTTP adapter has been retired. Use 'streamable_http' instead.`

## What to do

Use `type: streamable_http`, reword the comment above it, and add a test that loads the template's
commented server. `refused_servers` and `commented_servers` in
`tests/cli/doc_garrison_yaml_test.rs` do this for the example files.
