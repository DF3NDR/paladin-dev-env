---
phase: 65-z-ai-full-provider
verified: 2026-12-09T23:59:00Z
status: human_needed
score: 5/5 roadmap success criteria verified (SC5 via recorded owner override on the quota-body clause)
behavior_unverified: 0
overrides_applied: 1
overrides:
  - must_have: "ZAI-05 / SC5: a dated live probe records the quota-body shapes"
    reason: "The 140-call probe drew no 429, so no quota body was captured (quota-capture method (a), none, was approved in plan 65-09). The 14-code quota mapping stays owner-accepted unverified (precedent R-2), is labelled unverified in code docs, MIGRATION M-B-63, both CHANGELOGs, README and switching-providers, and is unit-tested against scripted bodies."
    accepted_by: "owner (rulings recorded in 65-09-SUMMARY.md and 65-10-SUMMARY.md, ruling 4 'Quota mapping')"
    accepted_at: "2026-12-09"
gaps: []
human_verification:
  - test: "Confirm the CI `coverage` job on this branch is at or above the 82% workspace line floor (ADR-0006), and read the figure for crates/paladin-llm/src/zai/adapter.rs"
    expected: "cargo llvm-cov --fail-under-lines passes; adapter.rs figure recorded"
    why_human: "cargo-llvm-cov is not installed in the local environment and the plan forbids a second instrumented tree; 65-12-SUMMARY records coverage as pending CI"
  - test: "Owner triage of review warnings WR-01 and WR-02 (65-REVIEW.md): fix now, or record as accepted"
    expected: "WR-01: empty context-window / network_error finishes keep their name in the EmptyCompletion detail (and the empty network_error retry question is decided); WR-02: config.example.yml billing sentence narrowed to what docs.z.ai says"
    why_human: "Both are quality findings that do not fail a success criterion (see Findings), but the owner decides whether they ship in v0.12.0"
---

# Phase 65: z.ai Full Provider Verification Report

**Phase Goal:** z.ai is a full provider: configured through `llm.zai` like the others, swappable by configuration, honest about its finish reasons and quota errors, documented, and seeded from a real probe.
**Verified:** 2026-12-09
**Status:** human_needed (no gaps; one CI-pending item and two warnings need an owner decision)
**Re-verification:** No, initial verification

## Goal Achievement

### Observable Truths (ROADMAP success criteria)

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| SC1 | `llm.zai` YAML block with `${ZAI_API_KEY}` placeholder and env fallback; `LlmConfig.zai` break registered in MIGRATION 12.2 for paladin-llm (row + allowlist entry) and facade (manual N row, no allowlist entry) | VERIFIED | `LlmConfig.zai: Option<LlmProviderConfig>` at `config/llm.rs:278`; `ZAI_ENV` layers + `zai_from_layers` in `config/bridge.rs`; `construct_zai` row in `provider_factory.rs`. Test `zai_llm_block_from_yaml_builds_the_adapter_and_reaches_the_mock_wire` passes (placeholder resolves to the env value; env never overrides the block). MIGRATION.md line 58 (paladin-llm `LlmConfig`) and line 59 (paladin-ai `LlmConfig`); `.cargo/semver-checks-allowlist.toml` has the one `paladin-llm / constructible_struct_adds_field / ZAI-01` entry and none for the facade. `scripts/check-migration-allowlist.sh` exit 0 (set-equal). 65-SEMVER-MEASUREMENT.md: paladin-llm 1 lint, 1 item; paladin-ai `223 pass`, no lint, which is the basis for the amended "no allowlist entry for the facade" wording (a162e9a). Factory block tests cover the key never reaching Debug or serde output. |
| SC2 | z.ai in `provider_swap_matrix.rs` and `config_example_roundtrip` fixtures; three `provider_factory` tests pass under `--no-default-features --features zai` | VERIFIED | `cargo test -p paladin-llm --no-default-features --features zai --lib provider_factory`: 22 passed, 0 failed (includes the zai-only guards and the 3 zai block tests). `cargo test --features llm-all --test provider_swap_matrix --test config_example_roundtrip`: 57 + 16 passed; five `zai_*` matrix cases present. z.ai in `tests/fixtures/config/config.example.full.yml` and `config.example.yml`. |
| SC3 | `sensitive` maps to ContentFilter; `model_context_window_exceeded` maps to something other than Length; a z.ai balance/plan 429 is distinct from a transient rate limit and Cadence does not pace on it, each shown against a scripted vendor body | VERIFIED (with WR-01) | `compat/engine.rs:1073-1085` maps `sensitive` to `ContentFilter`, `model_context_window_exceeded` and `network_error` to named `FinishReason::Error`; shared by buffered (l.1317) and stream (l.1592) paths. `zai/adapter.rs`: `ZAI_QUOTA_CODES` (14 codes), `zai_error_override` wired at `error_override: Some(zai_error_override)` (l.562), runs before the shared mapper. Behavioural tests (run, passing): `zai_balance_429_is_a_usage_limit_and_opens_no_cadence_gate` (Cadence gate read after the call), fallback-chain test (quota 429 is not hopped, rate 429 1302 is hopped), per-code table, both body shapes, cut-excerpt handling. 97 zai/finish-reason tests pass. The state-invariant truths (no Cadence gate, no hop) have behavioural tests, so none is PRESENT_BEHAVIOR_UNVERIFIED. |
| SC4 | Docs, rustdoc, `config.example.yml`, switching-providers and reasoning-effort tables describe z.ai as a full provider; the test pinning the block as unread is removed | VERIFIED (with WR-02, IN-01, IN-02) | `a_zai_yaml_section_still_loads_but_is_not_read` deleted in the phase diff and no `is_not_read` remains in the tree. z.ai present in configuration.md (`### Z.ai`), switching-providers (default row, params table l.374-379, effort table l.436-440, response-rules row l.551), reasoning-effort (z.ai bullet), README, provider-expansion, feature-flags, config.example.yml. `check-doc-config` (162 YAML blocks, 0 failed), `check-doc-models`, `check-changelogs` exit 0. Wording flaws are in Findings; none makes the docs describe z.ai as less than a full provider. |
| SC5 | Operator-gated dated live probe with a real `ZAI_API_KEY` recorded (stop cap, quota-body shapes, right default model); model table and effort profile seeded from it (ADR-0061); unprofiled models refuse explicit effort | VERIFIED via override on the quota-body clause | `65-SEED-PROBE.md` and `65-EFFORT-PROBE.md` carry the dated owner-run transcript (2026-12-09, commit c2b4ad11, 75 + 5 + 60 calls, all exit 0, scrubbed, concatenation byte-checked). `registry/seeded.rs` `zai_table::ZAI` has five rows, each `verified_on: "2026-12-09"`, and the values match the transcript rows I read (glm-5.4: temp 1.01 accepted, stops 2 and 4 EMPTY, 5 rejected 1214; effort low/high/max). `ZAI_DEFAULT_MODEL = "glm-5.4"` (owner ruling), propagated to bridge defaults, swap matrix, `config.example.yml`, docs. Stop cap: 4 measured for glm-5/5.1/5.2; floor 1 (explicitly not a measured cap) for glm-5.3/5.4. Effort seeded only for the wire the adapter can send; `off` not seeded. Registry/reasoning suites: 359 passed (all-features); zai-only lib suite: 488 passed. Quota-body shapes were not captured (see Requirements and Overrides). |

**Score:** 5/5 truths verified (1 via override), 0 behavior-unverified.

### Required Artifacts

| Artifact | Status | Details |
|----------|--------|---------|
| `crates/paladin-llm/src/zai/adapter.rs` (2323 lines) | VERIFIED | Substantive, wired through factory, 429 override, seeded table. |
| `crates/paladin-llm/src/config/{llm,bridge}.rs`, `provider_factory.rs` | VERIFIED | Field, layering, factory row, tests. |
| `crates/paladin-llm/src/registry/seeded.rs` ZAI table | VERIFIED | Five probe-backed rows; wired via `pub(crate) use zai_table::ZAI`. |
| `MIGRATION.md` 12.1 (M-B-61/62/63), 12.2 (two rows), `.cargo/semver-checks-allowlist.toml`, both CHANGELOGs | VERIFIED | Scripts exit 0. |
| `65-SEED-PROBE.md`, `65-EFFORT-PROBE.md` | VERIFIED | Dated, scrubbed transcripts. |
| Docs set and `config.example.yml`, `.env.example` | VERIFIED | See SC4. |

### Key Links

| From | To | Via | Status |
|------|----|-----|--------|
| YAML `llm.zai` | `ZaiAdapter` | `LlmConfig.zai` to `zai_from_layers` to `construct_zai` | WIRED (test through the mock wire) |
| Engine 429 | `UsageLimitExceeded` | `error_override` before `map_http_status_with_hints` | WIRED |
| `UsageLimitExceeded` | Cadence and fallback | permanent class, no gate, no hop | WIRED (tests) |
| Seeded rows | `ModelRegistry` | `seeded::ZAI` | WIRED (registry tests) |

### Requirements Coverage

Every ID in the phase appears in a PLAN's `requirements` and in REQUIREMENTS.md; no orphans (traceability table rows 253-258 all map to Phase 65, none missing).

| Requirement | Status | Evidence |
|-------------|--------|----------|
| ZAI-01 | SATISFIED | SC1. Wording was amended by the owner (a162e9a) to the measured facade register; text now matches the code. |
| ZAI-02 | SATISFIED | SC2. |
| ZAI-03 | SATISFIED | SC3; see WR-01 for the empty-completion label. |
| ZAI-04 | SATISFIED | SC3. The mapping itself is inferred from vendor docs and unverified live (below). |
| ZAI-05 | SATISFIED WITH RECORDED DEVIATION | Stop-sequence cap, default model and the model table and effort profile are all probe-backed. The quota-body-shapes clause is NOT met by evidence: the probe drew no 429 and captured no quota body. The owner approved quota method (a), none, in plan 65-09 and ruled "owner-accepted unverified" in 65-10. Judged on that explicit acceptance, ZAI-05 is satisfied. Stated plainly: the requirement text still says quota-body shapes are recorded, and they are not. Unlike ZAI-01, the REQUIREMENTS.md and ROADMAP wording was not amended to match. I recommend the owner amend ZAI-05 and SC5 to "quota-body capture attempted, none drawn; mapping owner-accepted unverified" so the record is not self-contradictory. |
| ZAI-06 | SATISFIED | SC4. |

### Behavioral Spot-Checks (run by the verifier)

| Behavior | Command | Result |
|----------|---------|--------|
| zai-only factory suite | `cargo test -p paladin-llm --no-default-features --features zai --lib provider_factory` | 22 passed |
| zai-only full lib | `... --features zai --lib` | 488 passed, 0 failed |
| zai, finish-reason, empty-completion tests | `... --lib -- zai map_finish empty_text` | 97 passed |
| registry and reasoning (all features) | `cargo test -p paladin-llm --all-features --lib -- registry reasoning` | 359 passed |
| swap matrix and roundtrip | `cargo test --features llm-all --test provider_swap_matrix --test config_example_roundtrip` | 57 and 16 passed |
| gate scripts | check-migration-allowlist, check-changelogs, check-doc-models, check-doc-config, check-key-shapes, check-no-stub-panics | all exit 0 |

I did not rerun the full workspace suite, clippy, semver or `make security`; I rely on the orchestrator's report of those (65-12) and spot-ran only the above. No live call was made (container cannot reach api.z.ai).

### Anti-Patterns

No `TBD`/`FIXME`/`XXX` added in the phase diff outside `.planning/`. No stubs found in the z.ai code. The test pinning the block as unread is gone.

### Findings on the code-review warnings

- **WR-01 (finish_label collapses the named error finishes; an empty `network_error` is not retried): WARNING, does not fail SC3.** Confirmed by reading `response_guards.rs:115-131`: `finish_label` returns `"error"` for every `FinishReason::Error(_)`, and `EmptyCompletion` is in the engine's non-retryable set (`engine.rs:1206`). SC3 and ZAI-03 require `model_context_window_exceeded` to map to something other than `Length`, and it does, on both paths. The important honesty property also holds: the `max_tokens` advice is withheld, so an operator is not told to raise `max_tokens` after a context overflow. What is lost is the name in the empty-text detail (the non-empty case keeps it on the response). Recommended small fix, as the review proposes: engine-owned labels for the two names plus a test asserting the detail contains the name, and a decision on retrying an empty `network_error`.
- **WR-02 (config.example.yml billing claim broader than the cited fact): WARNING, does not fail SC4.** Confirmed at `config.example.yml:105-108`: "This general endpoint draws on the API balance ... a Coding Plan key is billed against that plan only on the separate Coding Plan endpoint" is an inference, unlabelled, in a phase whose rule (ADR-0061) is not to claim more than the source or probe supports. `docs/src/getting-started/configuration.md` is correctly narrower ("Z.ai ... says ... the key type deciding how calls are billed"). No model row or measured value is affected. Recommend narrowing the sample comment to the configuration.md wording.
- IN-01, IN-02 (docs overstate the probe for glm-5.3/5.4; footnote [e] omits z.ai) share WR-02's character: documentation fidelity only. IN-03 to IN-05 are robustness and style.

### Human Verification Required

1. **CI coverage job.** Confirm the `coverage` job is at or above 82% workspace lines and note the `zai/adapter.rs` figure. Cannot be checked locally (`cargo-llvm-cov` not installed). Pending, not failed.
2. **Owner triage of WR-01 and WR-02** (and optionally the ZAI-05/SC5 wording amendment above): fix before v0.12.0 or record as accepted.

### Gaps Summary

None. All five success criteria hold in the code and the tests I ran. The two residual weaknesses are a lost label in an empty-completion message and an over-broad billing sentence in a sample config. The one standing unproven item is the quota-body mapping, which is unverified against a live body by design and is disclosed as such at every place it is described. Status is `human_needed` only because the coverage run is pending CI and the owner has two warnings and one wording amendment to rule on.

---

_Verified: 2026-12-09_
_Verifier: Claude (gsd-verifier)_
