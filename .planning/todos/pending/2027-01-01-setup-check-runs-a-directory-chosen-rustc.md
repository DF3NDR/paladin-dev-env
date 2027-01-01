---
created: 2027-01-01T00:00:00Z
title: "A directory can make paladin-cli setup-check run its own rustc"
area: cli
severity: minor
owner: repo maintainer
dispositioned_by: owner, 2027-01-01, "Approve grouping" (phase 70.1 open-defect triage, group B, deferred to Phase 71)
---

## Problem

Logged during phase 70.1 and not changed there. Text as recorded in the phase's `deferred-items.md`:

- **A directory can still make `setup-check` run its own `rustc`** (found in 70.1-08). Measured on 2026-12-31 with a harmless script: `RUSTUP_TOOLCHAIN=/proc/self/cwd/<dir>` in `.env`, or `path = "/proc/self/cwd/<dir>"` in a `rust-toolchain.toml` with no `.env`. The ruling refuses `LD_` and `DYLD_` only, and refusing more names would not close the second path (`check_rust_version` starts `rustc` in the working directory). `NODE_OPTIONS` and `PYTHONPATH` from `.env` also reach tool servers. Owner decision, worth taking before release notes are final.

## Not decided

How each is to be fixed. The owner deferred these to Phase 71; no design was chosen.
