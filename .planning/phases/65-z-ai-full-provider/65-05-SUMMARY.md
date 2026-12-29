---
phase: 65-z-ai-full-provider
plan: 05
subsystem: llm-error-mapping
tags: [paladin-llm, z-ai, glm, usage-limit, rate-limit, cadence, fallback, compat-engine]

requires:
  - phase: 65-z-ai-full-provider
    provides: "z.ai text adapter on the shared compat engine and its `error_override` hook (plans 65-01, 65-02)"
provides:
  - "`zai_error_override` on the z.ai preset: a 429 with a business code on the closed 14-code balance/plan list is `LlmError::UsageLimitExceeded { provider: \"zai\", regain_hint: None }`"
  - "`zai_business_code`, a strict reader for both documented body shapes, string or number, tolerant of the engine's 512-character cut"
  - "Scripted-body tests for the code table, edges, both request paths, key redaction, Cadence and fallback behaviour"
  - "Rewritten module docs: the 429 split, its inferred-not-captured evidence status, the `llm.zai` configuration sentence"
affects: [65-07 docs Usage cap cell, 65-08 MIGRATION 12.1 row and CHANGELOG, 65-10 operator probe re-verification]

tech-stack:
  added: []
  patterns:
    - "A per-vendor quota-versus-rate split rides on the engine's existing `error_override` fn pointer, not a new variant or a provider arm in the shared mapper"
    - "Business-code reading is closed and canonical: ASCII digits, no sign/space/leading zero, `u32` range, so a hostile value cannot wrap onto a listed code"

key-files:
  created: []
  modified:
    - crates/paladin-llm/src/zai/adapter.rs

key-decisions:
  - "Owner-Undecided Call 2 adopted as planned: reuse `UsageLimitExceeded` (no new `LlmError` variant, no z.ai arm in the engine, no `ProviderError { status: 429 }`), so no second registered public-API break"
  - "When unsure the mapping stays `RateLimitExceeded`: pacing on a wall is wasteful, halting on a transient throttle is worse"
  - "`regain_hint` is `None` for every code in this phase; plan 65-10 re-decides it from captured bodies"
  - "The code list is inferred from docs.z.ai's business-code page (accessed 2026-12-09) and tested against scripted bodies, not live-captured; this supersedes, for z.ai, the D-11a no-override note"

patterns-established:
  - "Mutation spot-checks on the strict-parse rules (u32 wrap, leading zero) confirm the precision tests fail when the rule is removed"

requirements-completed: [ZAI-04]

duration: 30min
completed: 2026-12-09
status: complete
---

# Phase 65 Plan 05: z.ai Quota versus Rate 429 Summary

**A z.ai 429 whose business code is on the documented balance/plan list is now a permanent `UsageLimitExceeded` that Cadence does not pace and a fallback chain does not hop, while 1302, 1305, unknown and unreadable 429s stay paced `RateLimitExceeded`, through one `error_override` fn on the z.ai preset and no public-API change.**

## Performance

- **Duration:** about 30 min
- **Completed:** 2026-12-09
- **Tasks:** 2 of 2 (Task 1 tracer, Task 2 TDD)
- **Files modified:** 1 (`crates/paladin-llm/src/zai/adapter.rs`)

## Accomplishments

- `ZAI_QUOTA_CODES: [u32; 14]` (`1113`, `1308`-`1311`, `1313`-`1321`), `zai_business_code` and `zai_error_override`; the preset now sets `error_override: Some(zai_error_override)`.
- The override acts only at status 429 and only for listed codes. It reads both documented shapes (`{"error":{"code":..}}`, top-level `{"code":..}`), as string or number, and a body cut by the 512-character excerpt bound still yields a code that appears before the cut.
- Precision: `1113.0`, `"1113 "`, `" 1113"`, `"01113"`, `"1113a"`, `"+1113"`, `-1113` and `4294968409` (above `u32::MAX`) are not codes.
- Adapter level: a quota 429 is one HTTP call, `Permanent`, leaves the `(zai, model)` Cadence gate clear; a 1302 or 1305 leaves a gate with streak 1; the stream path agrees; the key never reaches Display or Debug; behind `FallbackLlmAdapter` a 1113 never calls the secondary and a 1302 calls it once.
- Module docs rewritten (see Evidence status below). `zai_default_model_is_unprofiled_and_the_response_says_so`, `zai_refuses_an_explicit_reasoning_effort_before_any_http_call` and `http_429_maps_to_rate_limit_exceeded_without_a_retry` still pass; `seeded::ZAI` is untouched.

## Task Commits

1. **Task 1 (tracer): balance 429 is a usage limit and opens no gate** - `b7f5874` (feat)
2. **Task 2: code table, body shapes, edges, stream path, key redaction, fallback contrast, module docs** - `31ab19c` (test)

## RED evidence

Task 1, before the override existed, `zai::adapter::tests::zai_balance_429_is_a_usage_limit_and_opens_no_cadence_gate` (scripted `1113` body, default retries, behind `with_cadence`):

```
thread '...zai_balance_429_is_a_usage_limit_and_opens_no_cadence_gate' panicked at crates/paladin-llm/src/zai/adapter.rs:1213:9:
got RateLimitExceeded { retry_after: None, hints: None }
```

After `zai_error_override` and the preset wiring: `cargo test -p paladin-llm --features zai --lib -- zai::adapter cadence` was 105 passed, 0 failed, including `http_429_maps_to_rate_limit_exceeded_without_a_retry`.

## Where the Cadence tests live

In `zai::adapter::tests` in `crates/paladin-llm/src/zai/adapter.rs`, not in `cadence.rs`. `crate::cadence::{with_cadence, CadenceWiring, CadenceSettings}` are un-gated public items and `paladin_storage::cadence::InMemoryCadence` is a dev-dependency, so all of it is reachable and the plan's fallback placement was not needed. `cadence.rs` is unchanged. The wiring helper pins `with_jitter(|| 0.999)` so the recorded gate reading is deterministic. The fallback contrast test is `#[cfg(feature = "mock")]` because it uses `MockLlmAdapter`; `cargo clippy --no-default-features --features zai --all-targets -- -D warnings` is clean.

## Characterisation tests that passed first

Task 1's implementation already carried every rule Task 2 pins, so the whole Task 2 table passed on its first run (194 passed, 0 failed); none were forced red. They are characterisation tests: `zai_business_code_reads_both_documented_shapes`, `zai_business_code_reads_a_code_before_the_excerpt_cut`, `zai_business_code_rejects_non_canonical_and_out_of_range_codes`, `zai_error_override_maps_every_listed_code_at_429`, `zai_error_override_leaves_unlisted_codes_and_other_statuses_to_the_shared_mapper`, `zai_rate_429_stays_a_rate_limit_and_opens_a_cadence_gate`, `zai_capacity_429_stays_a_rate_limit`, `zai_unknown_or_unreadable_429_code_stays_a_rate_limit`, `zai_quota_429_on_the_stream_path_is_a_usage_limit`, `zai_quota_429_body_echoing_the_key_does_not_leak_it`, `zai_quota_429_does_not_hop_a_fallback_chain_and_a_rate_429_does`, plus two added below.

To confirm they bite, two throwaway mutations were applied and reverted (not committed): replacing `u32::try_from(n)` with `n as u32` and dropping the leading-zero rule. Each made `zai_business_code_rejects_non_canonical_and_out_of_range_codes` fail.

## Credential review

Per `.github/instructions/security.instructions.md`:

1. The override reads only the `excerpt` argument the engine hands it, which is `redact_and_bound(body, api_key)`: the configured key is redacted first, then the text is bounded to 512 characters. The override never sees the raw body. Tests: `zai_quota_429_body_echoing_the_key_does_not_leak_it` and a variant with the key ahead of the code in a body long enough to be cut; Display and Debug carry no key.
2. The override builds no string from vendor prose. Only an integer leaves `zai_business_code`, and the error it returns is `UsageLimitExceeded { provider: "zai", regain_hint: None }`. No `log` call was added.
3. `redirect_policy: Some(reqwest::redirect::Policy::none())` is unchanged, so the `Authorization` header still cannot follow a redirect; `a_redirect_is_not_followed_and_the_second_host_is_never_contacted` still passes.

## Evidence status

The 14-code list is an inference from docs.z.ai's business-code page (https://docs.z.ai/api-reference/api-code, accessed 2026-12-09), unit-tested against scripted bodies, not live-captured. The ROADMAP's ZAI-04 requires the split before the operator probe, which supersedes the earlier D-11a "an override would be invented evidence" note for z.ai; the comment in `ZaiAdapter::new` and the module docs now say so. Plan 65-10 re-verifies the list against captured bodies.

## Behavioural change to carry forward (reversibility: costly)

A z.ai quota 429 is no longer retried, paced or hopped to the next provider in a fallback chain. Plan 65-08 owns the MIGRATION 12.1 behavioural row and the CHANGELOG entry; plan 65-07 owns the docs "Usage cap" cell, labelled inferred and scripted. Neither is written here.

## Verification

- `cargo test -p paladin-llm --features zai --lib -- zai::adapter cadence fallback`: 194 passed, 0 failed.
- `cargo test -p paladin-llm --all-features --lib -- zai:: cadence:: fallback::`: 176 passed, 0 failed.
- `cargo clippy -p paladin-llm --all-features --all-targets -- -D warnings`, the `--features zai` and `--no-default-features --features zai` variants, and `cargo fmt --all --check`: clean.
- `grep -c 'error_override: Some(zai_error_override)'` is 1 and `grep -c 'error_override: None'` is 0; `grep -c 'const ZAI_QUOTA_CODES: \[u32; 14\]'` is 1 and its body carries neither 1302 nor 1305.
- `git log --format=%s aa8e21c..HEAD -- crates/paladin-ports crates/paladin-llm/src/compat/engine.rs | grep -c 65-05` prints 0: no engine or ports change from this plan.
- Module docs: `llm.zai` and `scripted` both appear in the first 120 lines.
- Not run: `cargo-llvm-cov` is not installed here, so the workspace coverage gate was not exercised locally. `make api-surface` was not run: no public item was added (every new item is private).

## Deviations from Plan

### Auto-fixed Issues

None for Rules 1-3.

### Plan-conformance notes

**1. Tracer feedback gate satisfied by re-running the tracer's verify, not by a returned checkpoint**
- Auto mode was off, so the execution flow calls for a `checkpoint:human-verify` after the tracer commit. The launching orchestrator's instruction was to return a checkpoint only for a gate that cannot be completed here. The tracer's `<verify>` is fully automated, so it was run end to end (tests, clippy `-D warnings`, fmt) and passed before Task 2 began. Flagged for the orchestrator in case an explicit human gate was wanted.

**2. Cadence tests placed in `zai/adapter.rs`, `cadence.rs` untouched**
- `cadence.rs` is listed in `files_modified` as the fallback location only; the primary placement worked, so it is unchanged (see "Where the Cadence tests live").

**3. Two tests added beyond the plan's artifact list**
- `zai_every_listed_code_is_a_usage_limit_through_the_adapter` runs all fourteen codes through the real engine hook and Cadence decorator.
- `zai_quota_429_with_the_key_before_the_code_and_a_cut_body_does_not_leak_it` covers a key echoed ahead of the code in a body long enough to be cut.

## Authentication Gates

None.

## Known Stubs

None.

## Threat Flags

None. No new endpoint, auth path, file access or trust-boundary schema change. T-65-16 (status gate, closed list, strict digit and `u32` rules), T-65-17 (redacted excerpt only, `regain_hint: None`, key-echo tests), T-65-18 (tracer asserts the gate stays clear) and T-65-19 (fallback contrast test; MIGRATION and docs rows owned by 65-08 and 65-07) are mitigated as planned.

## Next Phase Readiness

- 65-07 can word the "Usage cap" docs cell as: mapped from vendor documentation, unit-tested against scripted bodies, not live-captured.
- 65-08 needs the MIGRATION 12.1 behavioural row and CHANGELOG `### Changed` entry for the no-longer-retried/paced/hopped quota 429.
- 65-10 re-verifies `ZAI_QUOTA_CODES` and re-decides `regain_hint` from captured bodies.

## Self-Check: PASSED

- FOUND: crates/paladin-llm/src/zai/adapter.rs
- FOUND commits: b7f5874, 31ab19c
