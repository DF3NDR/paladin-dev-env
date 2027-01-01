---
created: 2027-01-01T00:00:00Z
title: "Onboarding wizard: no way to skip a selected provider, no notice that an exported variable wins, sample step overwrites examples/"
area: cli
severity: minor
owner: repo maintainer
dispositioned_by: owner, 2027-01-01, "Approve grouping" (phase 70.1 open-defect triage, group B, deferred to Phase 71)
---

## Problem

Logged during phase 70.1 and not changed there. Text as recorded in the phase's `deferred-items.md`:

- **The wizard has no way to leave out a selected provider** (found in 70.1 gap closure (DOCS-17)). The key prompt (`PasswordPrompt` in `interactive/prompts.rs`) does not accept an empty answer and asks again, so `ApiKeyInputStep`'s "Skipping ... (no key provided)" and "No API keys provided" branches, and the closing screen's "No API key was validated" notice, cannot be reached from a terminal. The page says to press Ctrl+C.
- **The wizard does not say that an exported variable wins over the key it wrote** (found in 70.1 review fix (WR-01)). The wizard validates the entered key and checks that the written file gives it. A variable of the same name that is already exported in the shell is still the one `paladin-cli` uses, and the closing screen does not say so.
- **The wizard's sample step overwrites files in `examples/` without saying so** (found in 70.1-06). `generate_sample_configs` in `onboarding.rs` calls `std::fs::write` for four files and does not check whether they exist.

## Not decided

How each is to be fixed. The owner deferred these to Phase 71; no design was chosen.
