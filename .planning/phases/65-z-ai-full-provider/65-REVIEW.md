---
phase: 65-z-ai-full-provider
reviewed: 2026-12-09T00:00:00Z
depth: standard
files_reviewed: 25
files_reviewed_list:
  - .cargo/semver-checks-allowlist.toml
  - .env.example
  - config.example.yml
  - crates/paladin-llm/CHANGELOG.md
  - crates/paladin-llm/Cargo.toml
  - crates/paladin-llm/README.md
  - crates/paladin-llm/examples/live_vendor_smoke.rs
  - crates/paladin-llm/src/compat/engine.rs
  - crates/paladin-llm/src/config/bridge.rs
  - crates/paladin-llm/src/config/llm.rs
  - crates/paladin-llm/src/provider_factory.rs
  - crates/paladin-llm/src/registry/mod.rs
  - crates/paladin-llm/src/registry/seeded.rs
  - crates/paladin-llm/src/response_guards.rs
  - crates/paladin-llm/src/zai/adapter.rs
  - crates/paladin-llm/tests/golden/reasoning_unset/zai.json
  - docs/src/api-reference/feature-flags.md
  - docs/src/appendix/provider-expansion.md
  - docs/src/getting-started/configuration.md
  - docs/src/user-guides/reasoning-effort.md
  - docs/src/user-guides/switching-providers.md
  - src/infrastructure/web/agent_host.rs
  - tests/config_example_roundtrip.rs
  - tests/fixtures/config/config.example.full.yml
  - tests/provider_swap_matrix.rs
findings:
  critical: 0
  warning: 2
  info: 5
  total: 7
status: issues_found
---

# Phase 65: Code Review Report

**Reviewed:** 2026-12-09
**Depth:** standard
**Files Reviewed:** 25
**Status:** issues_found

## Summary

Reviewed the phase 65 diff (`62154e2..HEAD`) for the 25 listed files. For the large files
(`zai/adapter.rs`, `registry/mod.rs`, `registry/seeded.rs`, `provider_factory.rs`) I read the diff and
the non-test production code in context. I checked the seeded z.ai rows and the doc claims against
the committed transcripts `65-SEED-PROBE.md` and `65-EFFORT-PROBE.md`.

No critical issues. I found nothing that breaks the security rules:

- The 429 `error_override` receives the engine's `redact_and_bound` excerpt. Redaction runs before
  truncation, and `bounded_excerpt` only cuts the tail.
- Only an integer leaves `zai_business_code`. No vendor prose enters the error.
- `code_from_cut_text` rejects a cut-mid-number code, because the elision marker follows the cut
  digits immediately and makes the token non-numeric.
- `ZaiConfig` has a manual `Debug` that redacts the key.
- The `llm.zai` block is covered by a Debug and serde leak test.
- The adapter keeps `Policy::none()` redirects.
- The harness stop-probe prints only a fixed enum cell, never response text.

The seeded values match the transcript row by row:

- glm-5, glm-5.1 and glm-5.2: temperature `[0,1]` (1.01 rejected), stop cap 4, effort six levels.
- glm-5.3 and glm-5.4: temperature held at 1.0, stop floor 1 (inconclusive on 2 and 4), effort low,
  high and max.
- `off` is not seeded for any model.
- The 14-code quota list is consistent between the code, the changelog and the docs.

The two warnings below are one error-reporting weakness in the new finish-reason mapping and one
unlabelled billing claim. The info items are documentation fidelity and small robustness points.

## Warnings

### WR-01: New named error finishes lose their name, and a transient one is never retried, when the completion is empty

**File:** `crates/paladin-llm/src/response_guards.rs:115-131` (consumer of the new mapping at
`crates/paladin-llm/src/compat/engine.rs:1076-1086`)
**Issue:** `map_finish_reason` now yields `FinishReason::Error("model_context_window_exceeded")` and
`FinishReason::Error("network_error")`. The comment in `engine.rs` says the name is kept so the
caller can tell them apart. When the completion text is empty, `classify_completion` turns this into
`EmptyCompletion`, and `finish_label` collapses every `FinishReason::Error(_)` to the fixed label
`"error"`. The operator therefore sees `finish_reason=error with empty content ... the model returned
no text` for both a context-window overflow and a vendor network error. The only distinguishing fact
is dropped. The label was written to keep vendor-supplied text out of messages, but these two strings
are engine-owned constants, not vendor text. The new test
(`empty_text_on_a_named_error_finish_is_an_empty_completion_without_max_tokens_advice`) only asserts
that the detail does not contain `max_tokens`, so it does not catch this.

Separately, `EmptyCompletion` is in the engine's non-retryable set. An empty `network_error` finish,
which the vendor itself labels transient, is therefore reported as a permanent empty completion and
never retried.
**Fix:** Give the two engine-owned names their own labels and advice, and leave arbitrary
`Error(text)` at `"error"`:
```rust
fn finish_label(finish: &FinishReason) -> &'static str {
    match finish {
        // ...
        FinishReason::Error(name) if name == "model_context_window_exceeded" => {
            "model_context_window_exceeded"
        }
        FinishReason::Error(name) if name == "network_error" => "network_error",
        FinishReason::Error(_) => "error",
    }
}
```
Add a test asserting that `detail` contains `model_context_window_exceeded`. For `network_error` with
empty text, either document that the empty-completion path is deliberately non-retryable or map it to
a retryable error.

### WR-02: Example config states a billing rule the adapter's recorded facts do not establish

**File:** `config.example.yml:105-108`
**Issue:** The comment says "This general endpoint draws on the API balance (pay-as-you-go or usage
bundles); a Coding Plan key is billed against that plan only on the separate Coding Plan endpoint".
The facts the adapter records (module docs F6, `docs.z.ai/devpack/notice/api-key-management`, accessed
2026-11-17) are narrower: Standard and Coding Plan keys are managed separately and "the key type
determines how calls are billed". The adapter docs also say a Standard key used on the Coding Plan
endpoint is billed pay-as-you-go. The sentence about a Coding Plan key on the general endpoint, and
"the general endpoint draws on the API balance", are inferences stated as fact. Nothing in the probe
measured billing, and the sentence carries no "vendor-documented" or "unverified" label. ADR-0061
says docs must not claim more than the probe or the cited source supports.
**Fix:** Restate only what the source says, for example: "Z.ai says the key type determines how a call
is billed (docs.z.ai, accessed 2026-11-17). A Standard key is billed pay-as-you-go on either endpoint.
Use a Coding Plan key only with the Coding Plan endpoint. Billing was not measured." Mirror the same
wording in `docs/src/getting-started/configuration.md` ("Billing follows the key type") where needed.

## Info

### IN-01: Footnote [e] on the z.ai behaviour rows does not mention z.ai

**File:** `docs/src/user-guides/switching-providers.md:404-406` (z.ai rows at lines 374-378 cite `[e]`)
**Issue:** Footnote `[e]` reads "OpenAI penalties ... The same holds for Anthropic and Gemini". The five
new z.ai rows cite `[e]` for `not sent`, but the footnote never names z.ai. The z.ai case is the same
one (the probe accepted 0.5 for both penalties, and the request type has no field), but a reader cannot
see that from the page.
**Fix:** Extend the footnote: "The same holds for Anthropic, Gemini and Z.ai (the 2026-12-09 probe
accepted 0.5 for both penalties on all five seeded models; the request type carries neither field)."

### IN-02: One sentence overstates what the probe settled

**File:** `docs/src/user-guides/switching-providers.md` (Z.ai section, paragraph beginning "Its endpoint and fallback model list")
**Issue:** "The probe settled the temperature range and the stop cap for the seeded models" is not true
for `glm-5.3` and `glm-5.4`. The probe accepted `temperature=1.01` for them, so it did not locate the
upper bound, and it returned empty content for two and four stops, so it did not locate the cap. The
parenthetical points to footnote [j], but the lead clause is still an overclaim in a phase whose rule is
not to claim more than the probe measured.
**Fix:** Reword to "The probe settled the temperature range and the stop cap for `glm-5`, `glm-5.1`
and `glm-5.2`; for `glm-5.3` and `glm-5.4` it left both open (footnote [j])."

### IN-03: The stop-honoured classifier uses bare substring tests

**File:** `crates/paladin-llm/examples/live_vendor_smoke.rs:1441-1450` (`stop_check`)
**Issue:** `text.contains("END")` and `text.contains("ping")` match inside other words, for example
"SEND", "BLEND" or "mapping". A reply that contains "SEND" without the stop word is classed `Ignored`,
and a vendor cap would then be read as lower than it is. The seeded stop caps (4 and the floor of 1)
now rest on this heuristic. On the recorded run the results are consistent with the other rows, so
this is a robustness point, not a wrong seed.
**Fix:** Match `END` and `ping` as whole words, for example by splitting on non-alphanumeric
characters and comparing tokens.

### IN-04: Stale and misleading comment on a retained env-only test

**File:** `crates/paladin-llm/src/provider_factory.rs:1568-1571`
**Issue:** The doc comment says "no `llm.zai` block exists, so `ZAI_API_KEY` and `ZAI_BASE_URL` alone
drive ...", under the heading "quick task 261117-t5c". After phase 65 an `llm.zai` field always exists.
What the test means is that this particular config carries no z.ai block.
**Fix:** Reword to "the config carries no `llm.zai` block, so ...", and update the heading.

### IN-05: Over-long and awkwardly wrapped field doc

**File:** `crates/paladin-llm/src/zai/adapter.rs:317-321`
**Issue:** The `context_window` doc line "...which for Z.ai are none: no seeded row carries a window (the
probe's models listing had none). When set it replaces the adapter's declared window and the" runs past
100 characters, against the project's rust.instructions.md, and wraps mid-sentence. `cargo fmt` does
not reflow comments, so it will not be caught.
**Fix:** Re-wrap the comment to 100 columns or fewer.

---

_Reviewed: 2026-12-09_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
