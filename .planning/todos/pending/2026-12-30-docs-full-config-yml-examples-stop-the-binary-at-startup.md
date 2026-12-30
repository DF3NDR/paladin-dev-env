---
created: 2026-12-30T00:00:00Z
title: "The full config.yml examples in the docs stop the binary at startup"
area: docs
severity: warning
files:
  - docs/src/deployment/docker.md
  - docs/src/deployment/kubernetes.md
  - docs/src/getting-started/configuration.md
  - tests/cli/doc_garrison_yaml_test.rs
owner: unassigned
found_by: phase 70 code review, finding WR-09 (70-REVIEW.md, re-run 2026-12-30)
settle_before: phase 71 (maintainer ruling on 70-UAT.md test 9, 2026-12-30)
---

## Problem

The whole `config.yml` examples on `docker.md` (190-241) and `kubernetes.md` (418-464) do not load:
the Docker one fails on `arsenal.default_timeout_seconds`, the ConfigMap on `queue.redis_db`. Both also
lack top-level fields `Settings` declares without a default. The verifier found the same for the
"Complete Example" on `configuration.md`. Plans 70-15 and 70-17 made only the `garrison` sections load.

## Evidence

The reviewer ran `paladin --config` on the two deployment blocks, extracted unchanged. The verifier
reported the `configuration.md` example as failing too. The defect predates phase 70.
`doc_garrison_yaml_test.rs` loads only the garrison section, as its header says.

## What to do

The fix proposed in `70-REVIEW.md` (WR-09): start the examples from `config.example.yml`, which loads, and
extend the test to load each whole `config.yml` block with `Settings::load_from_file`. Until then the
blocks could be marked as excerpts.
