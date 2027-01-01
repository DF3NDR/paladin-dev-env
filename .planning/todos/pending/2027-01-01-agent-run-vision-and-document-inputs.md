---
created: 2027-01-01T00:00:00Z
title: "paladin-cli agent run: --image cannot work, file vision settings are ignored, --document needs a feature the cli build lacks"
area: cli
severity: minor
owner: repo maintainer
dispositioned_by: owner, 2027-01-01, "Approve grouping" (phase 70.1 open-defect triage, group B, deferred to Phase 71)
---

## Problem

Logged during phase 70.1 and not changed there. Text as recorded in the phase's `deferred-items.md`:

- **`paladin-cli agent run --image` cannot work** (found in 70.1-05). `handle_agent_run` in `src/application/cli/commands/agent.rs` never calls `with_vision_adapter`, so a build with `--features cli,vision` stops with `No vision adapter registered for provider: openai. Available: []` (seen in a smoke run on 2026-12-31). `sentinel.md` now says so. A code fix or an owner decision is needed before release notes mention CLI vision.
- **`agent run` ignores `images`, `documents` and `vision_enabled` of the configuration file** (found in 70.1-05). The loader checks that the paths exist; `agent run` reads only `--image` and `--document`. The four `vision_*` and `document_*` files in `examples/cli_configs/` are built on those keys and their comments do not say so.
- **`--document` needs the `content-processing` feature, which `--features cli` does not include** (found in 70.1-05). It stops with `Document processing requires the 'content-processing' feature flag`. `sentinel.md` and `paladin_with_rag.yaml` say so; the install instructions and `agent run --help` do not.

## Not decided

How each is to be fixed. The owner deferred these to Phase 71; no design was chosen.
