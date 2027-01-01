---
created: 2027-01-01T00:00:00Z
title: "Retired Anthropic models in live-API tests and cli-testing.md; generated DeepSeek files name an unseeded model"
area: llm
severity: minor
owner: repo maintainer
dispositioned_by: owner, 2027-01-01, "Approve grouping" (phase 70.1 open-defect triage, group B, deferred to Phase 71)
---

## Problem

Logged during phase 70.1 and not changed there. Text as recorded in the phase's `deferred-items.md`:

- **Live-API tests name retired Anthropic models** (found in 70.1 gap closure (Anthropic model)). `registry/seeded.rs` records the claude-3 family as 404. `tests/integration/anthropic_provider_test.rs` (`claude-3-5-sonnet-20241022`, `claude-3-haiku-20240307`), `tests/integration/cli_real_providers_test.rs` line 147 and `tests/integration/vision_integration_test.rs` (`claude-3-5-sonnet-20241022`), `tests/integration/llm_live_api_tests.rs` (`claude-3-haiku-20240307`, `claude-3-5-sonnet-20240620`). They run only with a real key, so CI does not see it.
- **`cli-testing.md` recommends the retired model for the live tests** (found in 70.1 gap closure (Anthropic model)). `docs/src/appendix/cli-testing.md`, "Cost Considerations". It does not show generated output and the tests it describes still name the old ids; change both together.
- **Generated DeepSeek files name `deepseek-chat`, which is not seeded** (found in 70.1 gap closure (Anthropic model)). `registry/seeded.rs`: answered 200 at probe time, but absent from the vendor's listing and pricing page. `DEEPSEEK_DEFAULT_MODEL` is `deepseek-flash`. Not recorded as retired, so not changed.

## Not decided

How each is to be fixed. The owner deferred these to Phase 71; no design was chosen.
