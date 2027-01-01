---
created: 2027-01-01T00:00:00Z
title: "Tests run by cargo test --workspace try to reach api.openai.com"
area: testing
severity: minor
owner: repo maintainer
dispositioned_by: owner, 2027-01-01, "Approve grouping" (phase 70.1 open-defect triage, group B, deferred to Phase 71)
---

## Problem

Logged during phase 70.1 and not changed there. Text as recorded in the phase's `deferred-items.md`:

- **Tests run by `cargo test --workspace` try to reach `api.openai.com`** (found in 70.1-14). The session's proxy refused three connections during a workspace run that passed (8561 tests). The `cli` target is not part of that run (`required-features = ["cli"]`), so the tests are others; which ones was not traced.

## Not decided

How each is to be fixed. The owner deferred these to Phase 71; no design was chosen.
