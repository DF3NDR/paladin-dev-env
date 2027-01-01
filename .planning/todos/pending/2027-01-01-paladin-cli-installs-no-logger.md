---
created: 2027-01-01T00:00:00Z
title: "paladin-cli installs no logger; an omitted request parameter is not shown, and a Maneuver records none"
area: cli
severity: minor
owner: repo maintainer
dispositioned_by: owner, 2027-01-01, "Approve grouping" (phase 70.1 open-defect triage, group B, deferred to Phase 71)
---

## Problem

Logged during phase 70.1 and not changed there. Text as recorded in the phase's `deferred-items.md`:

- **`observability_level` has no visible effect in `battalion run`** (found in 70.1-13). It only drives `log` messages in `conclave_execution_service.rs`, and `paladin-cli` installs no logger (seen on 2026-12-31 with `RUST_LOG=trace`). The two Conclave example files now say so. It is not on the list of unapplied settings of 70.1-13 or 70.1-14; the todo on ignored settings that 70.1-14 files should name it.
- **A Maneuver records no omitted parameter, and no `paladin-cli` run shows one on the terminal** (found in 70.1 owner fix (`battalion run` default)). Seen on 2027-01-01 against a local stand-in with `gpt-5-mini`. With `-o <PATH>`, the result JSON of `agent run`, a Formation, a Phalanx and a Conclave (aggregator included) holds `run_metadata` with `paladin.params_omitted: "temperature"`. A Maneuver's result holds outputs, order and timing only, no `run_metadata`. There is no `--output json` value: `-o` takes a path. Without `-o` nothing says a parameter was left out, and the `warn!` is lost because `paladin-cli` installs no logger (row 70.1-13 above). Not changed.

## Not decided

How each is to be fixed. The owner deferred these to Phase 71; no design was chosen.
