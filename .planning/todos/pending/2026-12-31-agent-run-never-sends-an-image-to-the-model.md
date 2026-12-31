---
created: 2026-12-31T00:00:00Z
title: "paladin-cli agent run never sends an image to the model"
area: cli
severity: warning
files:
  - src/application/cli/commands/agent.rs
  - docs/src/appendix/sentinel.md
owner: unassigned
found_by: quick task 261231-2va
---

## Problem

In a `vision` build, `paladin-cli agent run --image` always stops with `No vision adapter registered
for provider: <provider>`. `handle_agent_run` builds `PaladinExecutionService::new(...)` and never
calls `with_vision_adapter`, so `execute_with_vision` finds no adapter.

The agent file's `images:` and `documents:` lists are checked for existence and never sent. Until now
that was recorded only in the Phase 70 `deferred-items.md`, under 70-15.

## Evidence

Run on 2026-12-31 with a debug build of `paladin-cli` (`cli,vision,content-processing`), a dummy API
key, `OPENAI_BASE_URL` pointing at a local stub server, and the agent file from
`agent new -p openai`:

- `agent run -c agent.yaml -i x --image photo.jpg`: exit 2,
  `No vision adapter registered for provider: openai. Available: []`; the server got no request.
- The same agent file plus an `images:` list naming an existing file, run without `--image`: exit 0;
  the requests held no image.
- The same list naming a missing file: exit 1, `Image file not found: ./photos/sample1.jpg`.

Read, not run: `examples/vision_analysis.rs` and `examples/vision_battalion.rs` also build the
service without a vision adapter.

## What to do

Register the adapter for the configured provider in `handle_agent_run`, with a test that the image
reaches the request. Decide whether the `images:` and `documents:` lists are sent or refused. Then
remove the limit from `docs/src/appendix/sentinel.md` ("Image Analysis", "Combined Vision and
Document" and the paragraph under "YAML Configuration").
