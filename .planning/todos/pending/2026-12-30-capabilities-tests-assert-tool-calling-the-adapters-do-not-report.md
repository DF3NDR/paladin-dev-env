---
created: 2026-12-30T00:00:00Z
title: "Three ignored capabilities tests assert tool-calling support that no adapter reports"
area: testing
severity: minor
files:
  - tests/integration/llm_live_api_tests.rs
  - crates/paladin-llm/src
  - docs/src/contributing/testing-guide.md
owner: repo maintainer
dispositioned_by: phase 70 UAT test 7 (audit of the ignored-test inventory, 2026-12-30)
---

## Problem

`test_openai_capabilities`, `test_deepseek_capabilities` and `test_anthropic_capabilities` fail whatever key
is set. Each asserts `capabilities.supports_tool_calling`, and the adapter returns `false`.

## Evidence

Run 2026-12-30 with dummy keys, no network needed:

```bash
OPENAI_API_KEY=x ANTHROPIC_API_KEY=x DEEPSEEK_API_KEY=x \
  cargo test --test lib --features "integration-tests live-api-tests cli s3-storage" -- --ignored _capabilities
```

All three panic at the "should support tool calling" assertion (lines 254, 389 and 522). The testing guide's
inventory now says "no setup makes it pass" for the three rows.

## What to do

Decide which side is stale: the tests, or the `supports_tool_calling` flag the adapters report. Not
established here. Then fix that side and update the three inventory rows.

The same audit found four tests that pass on any error (`test_*_error_handling` and
`test_openai_model_validation`): a rejected key or a transport error satisfies them. Consider asserting the
error variant.
