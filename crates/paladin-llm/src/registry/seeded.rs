//! The dated per-vendor model tables (ADR-0061 (c), Phase 50 D-05 and D-08).
//!
//! # Single source
//!
//! Every sampling, limit and capability value in this file comes from one of two documents, both
//! operator live seed probes run on the operator's own vendor keys (every effort field comes from
//! a third, `51-EFFORT-PROBE.md`; see "Effort data" below):
//!
//! - `.planning/phases/50-provider-parity-config-driven-model-swap/50-SEED-PROBE.md`, run at
//!   commit `c33022b9` on **2026-10-15** (the transcript's UTC date line, 22:23:15Z).
//! - `.planning/phases/50.1-consumer-surface-readiness/50.1-SEED-PROBE.md`, two runs at commit
//!   `8ad298dd` on **2026-10-20** (UTC date lines 15:20:29Z and 15:55:58Z). Run 1 probed the
//!   current model range of all seven providers; run 2 re-ran only OpenAI, Qwen and Grok to retry
//!   five candidates, and its Anthropic, DeepSeek, Kimi and Gemini sections read SKIPPED by design.
//!
//! A third operator probe seeds the Z.ai table alone:
//!
//! - `.planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md` (the `--probe` and `--usage` runs,
//!   UTC date lines 21:44:57Z and 21:52:15Z) and its sibling `65-EFFORT-PROBE.md` (the `--effort`
//!   run, 21:55:19Z), all three at commit `c2b4ad11` on **2026-12-09**. Only Z.ai was probed (the
//!   other providers read SKIPPED), so no other table's date changes.
//!
//! Each entry's `verified_on` date says which transcript its values come from. In the first two, seven of
//! the nine providers were PROBED (OpenAI, Anthropic, DeepSeek, Kimi, Qwen, Grok, Gemini); Ollama
//! and OpenAI-compatible were SKIPPED (no daemon and no endpoint were configured), so the Ollama
//! table is empty and the OpenAI-compatible adapter has none.
//!
//! **A value with no evidence in that transcript is not written here.** Not from a research
//! note, not from a hand-off, not from memory. A field the transcript does not evidence keeps
//! its fail-closed [`ModelProfile::new`] value; a model with no evidence of its own is not
//! listed (it then runs on the adapter-wide fallback, visibly unprofiled, D-07).
//!
//! A seeded entry *replaces* the adapter-wide fallback for its model (it is not laid over it),
//! which is why a model is listed only when it was measured end to end: a half-measured entry
//! would silently turn every unmeasured field into a refusal.
//!
//! # How a probe turns into a value
//!
//! - `temperature`: [`ParamSupport::Range`]`(lo, hi)` when both probed endpoints were accepted
//!   and the next value outside was rejected; [`ParamSupport::Fixed`]`(v)` when only `v` was
//!   accepted; [`ParamSupport::NotSent`] when every probed value was rejected. Where the
//!   transcript cannot place the upper bound by measurement (OpenAI accepted the value *beyond*
//!   its declared end; Grok's high-end probe was unreachable) the entry says so in a comment and
//!   states the bound the transcript does support: the highest accepted endpoint for OpenAI,
//!   the vendor's own observed "less than 2" rejection text for Grok.
//! - `top_p` and the two penalties were probed at `0.5` only: an accepted value is seeded as
//!   the vendor contract's span (`0..=1`, `-2..=2`) and is marked *contract-derived* below; a
//!   rejected one is `NotSent`. A penalty is also `NotSent` when the adapter's own request type
//!   has no field to carry it (the wire cannot send what the profile would admit).
//! - `stop`: unbounded when five sequences were accepted; the documented maximum from the
//!   operator's evidence when five were rejected; `NotSent` when one was rejected.
//! - `reasoning`: the default call returned reasoning text, or the listing says so.
//! - `json_object` / `json_schema`: the matching JSON probe was accepted.
//! - context window and maximum output: the live listing where it exposed them, otherwise the
//!   operator's vendor-documentation evidence, with its URL and access date next to the value.
//!
//! # Effort data (Phase 51)
//!
//! Every effort field (`with_effort`, `with_effort_verified_on`) comes from one document per
//! provider: `.planning/phases/51-adjustable-reasoning-effort/51-EFFORT-PROBE.md`, the live
//! reasoning-effort probe run at commit `32ce9dd0` on **2026-10-22** (UTC date lines 14:16:46Z to
//! 14:46:52Z), for the first seven providers; and `65-EFFORT-PROBE.md` (UTC 21:55:19Z on
//! **2026-12-09**, the Z.ai `--effort` run) for the Z.ai rows alone. Unlike
//! the sampling fields above, effort data is written **only where it was measured**; a model the
//! probe did not cover keeps [`EffortSupport::Unmeasured`](paladin_ports::output::model_profile::EffortSupport)
//! and refuses an explicit effort naming its `llm.<provider>.models.<model-id>.effort` override
//! (D-03, the owner's D-02 answer "unmeasured"). Each effort row carries a
//! `// Source for the effort data` comment naming its transcript section. The rules, applied
//! mechanically: `levels` are the levels accepted through the confirmed wire form; `coerced` are
//! accepted levels the probe file's vendor-documented section lists as silently run as another;
//! `off` is the off form accepted with no reasoning tokens reported; `auto` is the auto form (for
//! a top-level field, the default call) accepted with reasoning tokens; `budget` is `{min, max}`
//! only when the min was accepted, min - 1 was rejected and the max is in the vendor-documented
//! section. A level is never converted to a budget or the reverse (D-03, D-06).
//!
//! The per-vendor tables are compiled with their adapter's feature, so a build without that
//! adapter carries no unused table.

#[cfg(feature = "anthropic")]
mod anthropic_table {
    use crate::registry::SeededProfile;
    use paladin_ports::output::llm_port::ReasoningEffort::{High, Low, Max, Medium, XHigh};
    use paladin_ports::output::model_profile::{
        EffortLevels, EffortSupport, ModelProfile, ParamSupport, StopSupport,
    };

    /// Anthropic. `claude-haiku-5-5` (2026-10-15, `50-SEED-PROBE.md`) and the ten current
    /// candidates of `50.1-SEED-PROBE.md` (2026-10-20, run 1: `claude-opus-4-8`,
    /// `claude-fable-5-1`, `claude-fable-5`, `claude-opus-5-5`, `claude-opus-5`,
    /// `claude-sonnet-5-5`, `claude-sonnet-5`, `claude-opus-4-7`, `claude-opus-4-6`,
    /// `claude-sonnet-4-6`) were each measured end to end. The eight curated legacy ids (claude-3
    /// family, claude-2.x, claude-instant) all answered 404 `not_found_error` (retired, not
    /// seeded), and the 4.5-generation ids in the live listing were not candidates and were not
    /// probed, so their sampling behaviour is unknown and they are not listed.
    ///
    /// Two shapes were measured. The 5.x ids, `claude-opus-4-8` and `claude-opus-4-7` accept only
    /// `temperature` 1.00 and refuse `top_p` ("is deprecated for this model"); `claude-opus-4-6`
    /// and `claude-sonnet-4-6` accept `temperature` 0..1 and `top_p`. Every row's window and
    /// maximum output are its listing row's `max_input_tokens` and `max_tokens`.
    pub(crate) static ANTHROPIC: &[SeededProfile] = &[
        SeededProfile {
            model: "claude-haiku-5-5",
            verified_on: "2026-10-15",
            build: claude_haiku_5_5,
        },
        SeededProfile {
            model: "claude-opus-4-8",
            verified_on: "2026-10-20",
            build: claude_opus_4_8,
        },
        SeededProfile {
            model: "claude-fable-5-1",
            verified_on: "2026-10-20",
            build: claude_fable_5_1,
        },
        SeededProfile {
            model: "claude-fable-5",
            verified_on: "2026-10-20",
            build: claude_fable_5,
        },
        SeededProfile {
            model: "claude-opus-5-5",
            verified_on: "2026-10-20",
            build: claude_opus_5_5,
        },
        SeededProfile {
            model: "claude-opus-5",
            verified_on: "2026-10-20",
            build: claude_opus_5,
        },
        SeededProfile {
            model: "claude-sonnet-5-5",
            verified_on: "2026-10-20",
            build: claude_sonnet_5_5,
        },
        SeededProfile {
            model: "claude-sonnet-5",
            verified_on: "2026-10-20",
            build: claude_sonnet_5,
        },
        SeededProfile {
            model: "claude-opus-4-7",
            verified_on: "2026-10-20",
            build: claude_opus_4_7,
        },
        SeededProfile {
            model: "claude-opus-4-6",
            verified_on: "2026-10-20",
            build: claude_opus_4_6,
        },
        SeededProfile {
            model: "claude-sonnet-4-6",
            verified_on: "2026-10-20",
            build: claude_sonnet_4_6,
        },
    ];

    fn claude_haiku_5_5() -> ModelProfile {
        ModelProfile::new()
            // Only temperature 1.00 was accepted; 0.00 and 0.50 answered "`temperature` is
            // deprecated for this model", 1.01 answered "temperature: range: 0..1".
            .with_temperature(ParamSupport::Fixed(1.0))
            // top_p 0.5 answered "`top_p` is deprecated for this model".
            .with_top_p(ParamSupport::NotSent)
            // The Messages API has no such request field (probe: NOT APPLICABLE).
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Five stop sequences were accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: max_input_tokens=1000000, max_tokens=128000.
            .with_context_window(1_000_000)
            .with_max_output_tokens(128_000)
            // The default call carried no reasoning text; the listing capabilities were
            // truncated in the transcript, so reasoning is not evidenced.
            .with_reasoning(false)
            // Anthropic has no JSON mode (probe: NOT APPLICABLE).
            .with_json_object(false)
            .with_json_schema(false)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### claude-haiku-5-5` under `##
            // Anthropic` (run 2, 2026-10-22, commit 32ce9dd0), the `output_config` rows. Owner
            // decision 2026-10-22: `output_config.effort` is confirmed (invalid value drew 400 on
            // 11 of 11). Levels: low, medium, high, xhigh, max accepted. Off: the `thinking`
            // disabled row was accepted (200) with 0 reasoning tokens. Auto: the adaptive row was
            // accepted with 95 reasoning tokens. Not paired: `output_config` alone already reported
            // 137 reasoning tokens at `max` (paired: 227), so `enable_thinking_with_level` is not
            // set. Budget: 1024 and 1023 both drew 400, so none. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh, Max])
                    .with_off(true)
                    .with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `claude-opus-4-8``, probe numbers as in that table, and its listing row.
    fn claude_opus_4_8() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2 and 4 (0.00, 0.50) answered
            // "`temperature` is deprecated for this model", probe 5 (1.01) "temperature: range:
            // 0..1". Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "`top_p` is deprecated for this model".
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: NOT APPLICABLE, the Messages API has no such request field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: one and five stop sequences were accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: max_input_tokens=1000000, max_tokens=128000.
            .with_context_window(1_000_000)
            .with_max_output_tokens(128_000)
            // `reasoning` records whether the default call returned reasoning text
            // (`ModelProfile.reasoning`). 50.1-SEED-PROBE.md probe 1, the default call:
            // `reasoning text: absent`. 51-EFFORT-PROBE.md `### claude-opus-4-8`: 0 reasoning
            // tokens on the default and adaptive calls, 41 only on the non-default `max` +
            // `thinking: adaptive` request. So `false`; the effort data below carries what the
            // model accepts.
            .with_reasoning(false)
            // Probes 12 and 13: NOT APPLICABLE, Anthropic has no JSON mode.
            .with_json_object(false)
            .with_json_schema(false)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### claude-opus-4-8` under `##
            // Anthropic` (run 2, 2026-10-22, commit 32ce9dd0), the `output_config` rows. Owner
            // decision 2026-10-22: `output_config.effort` is confirmed (invalid value drew 400 on
            // 11 of 11). Levels: low, medium, high, xhigh, max accepted. Off: the `thinking`
            // disabled row was accepted (200) with 0 reasoning tokens. Auto: the adaptive row was
            // accepted but reported 0 reasoning tokens, so auto is not seeded. Pairing: at `max`,
            // `output_config` alone reported 0 reasoning tokens against 41 when paired with
            // `thinking: {type: adaptive}` (the paired-versus-alone table), so
            // `enable_thinking_with_level` is set (owner decision 2026-10-22). Budget: 1024 and
            // 1023 both drew 400, so none. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh, Max])
                    .with_off(true)
                    .with_enable_thinking_with_level(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `claude-fable-5-1``, probe numbers as in that table, and its listing row.
    fn claude_fable_5_1() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2 and 4 (0.00, 0.50) answered
            // "`temperature` is deprecated for this model", probe 5 (1.01) "temperature: range:
            // 0..1". Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "`top_p` is deprecated for this model".
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: NOT APPLICABLE, the Messages API has no such request field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: one and five stop sequences were accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: max_input_tokens=1000000, max_tokens=128000.
            .with_context_window(1_000_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the listing
            // capabilities were truncated in the transcript, so reasoning is not evidenced.
            .with_reasoning(false)
            // Probes 12 and 13: NOT APPLICABLE, Anthropic has no JSON mode.
            .with_json_object(false)
            .with_json_schema(false)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### claude-fable-5-1` under `##
            // Anthropic` (run 2, 2026-10-22, commit 32ce9dd0), the `output_config` rows. Owner
            // decision 2026-10-22: `output_config.effort` is confirmed (invalid value drew 400 on
            // 11 of 11). Levels: low, medium, high, xhigh, max accepted. Off: the `thinking`
            // disabled row drew 400, so off is not seeded. Auto: the adaptive row was accepted with
            // 30 reasoning tokens. Not paired: `output_config` alone already reported 36 reasoning
            // tokens at `max` (paired: 36), so `enable_thinking_with_level` is not set. Budget:
            // 1024 and 1023 both drew 400, so none. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh, Max]).with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `claude-fable-5``, probe numbers as in that table, and its listing row.
    fn claude_fable_5() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2 and 4 (0.00, 0.50) answered
            // "`temperature` is deprecated for this model", probe 5 (1.01) "temperature: range:
            // 0..1". Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "`top_p` is deprecated for this model".
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: NOT APPLICABLE, the Messages API has no such request field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: one and five stop sequences were accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: max_input_tokens=1000000, max_tokens=128000.
            .with_context_window(1_000_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) returned reasoning text.
            .with_reasoning(true)
            // Probes 12 and 13: NOT APPLICABLE, Anthropic has no JSON mode.
            .with_json_object(false)
            .with_json_schema(false)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### claude-fable-5` under `##
            // Anthropic` (run 2, 2026-10-22, commit 32ce9dd0), the `output_config` rows. Owner
            // decision 2026-10-22: `output_config.effort` is confirmed (invalid value drew 400 on
            // 11 of 11). Levels: low, medium, high, xhigh, max accepted. Off: the `thinking`
            // disabled row drew 400, so off is not seeded. Auto: the adaptive row was accepted with
            // 11 reasoning tokens. Not paired: `output_config` alone already reported 144 reasoning
            // tokens at `max` (paired: 149), so `enable_thinking_with_level` is not set. Budget:
            // 1024 and 1023 both drew 400, so none. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh, Max]).with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `claude-opus-5-5``, probe numbers as in that table, and its listing row.
    fn claude_opus_5_5() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2 and 4 (0.00, 0.50) answered
            // "`temperature` is deprecated for this model", probe 5 (1.01) "temperature: range:
            // 0..1". Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "`top_p` is deprecated for this model".
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: NOT APPLICABLE, the Messages API has no such request field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: one and five stop sequences were accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: max_input_tokens=1000000, max_tokens=128000.
            .with_context_window(1_000_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the listing
            // capabilities were truncated in the transcript, so reasoning is not evidenced.
            .with_reasoning(false)
            // Probes 12 and 13: NOT APPLICABLE, Anthropic has no JSON mode.
            .with_json_object(false)
            .with_json_schema(false)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### claude-opus-5-5` under `##
            // Anthropic` (run 2, 2026-10-22, commit 32ce9dd0), the `output_config` rows. Owner
            // decision 2026-10-22: `output_config.effort` is confirmed (invalid value drew 400 on
            // 11 of 11). Levels: low, medium, high, xhigh, max accepted. Off: the `thinking`
            // disabled row drew 400, so off is not seeded. Auto: the adaptive row was accepted with
            // 8 reasoning tokens. Not paired: `output_config` alone already reported 106 reasoning
            // tokens at `max` (paired: 106), so `enable_thinking_with_level` is not set. Budget:
            // 1024 and 1023 both drew 400, so none. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh, Max]).with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `claude-opus-5``, probe numbers as in that table, and its listing row.
    fn claude_opus_5() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2 and 4 (0.00, 0.50) answered
            // "`temperature` is deprecated for this model", probe 5 (1.01) "temperature: range:
            // 0..1". Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "`top_p` is deprecated for this model".
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: NOT APPLICABLE, the Messages API has no such request field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: one and five stop sequences were accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: max_input_tokens=1000000, max_tokens=128000.
            .with_context_window(1_000_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) returned reasoning text.
            .with_reasoning(true)
            // Probes 12 and 13: NOT APPLICABLE, Anthropic has no JSON mode.
            .with_json_object(false)
            .with_json_schema(false)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### claude-opus-5` under `##
            // Anthropic` (run 2, 2026-10-22, commit 32ce9dd0), the `output_config` rows. Owner
            // decision 2026-10-22: `output_config.effort` is confirmed (invalid value drew 400 on
            // 11 of 11). Levels: low, medium, high, xhigh, max accepted. Off: the `thinking`
            // disabled row was accepted (200) with 0 reasoning tokens. Auto: the adaptive row was
            // accepted with 12 reasoning tokens. Not paired: `output_config` alone already reported
            // 63 reasoning tokens at `max` (paired: 129), so `enable_thinking_with_level` is not
            // set. Budget: 1024 and 1023 both drew 400, so none. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh, Max])
                    .with_off(true)
                    .with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `claude-sonnet-5-5``, probe numbers as in that table, and its listing row.
    fn claude_sonnet_5_5() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2 and 4 (0.00, 0.50) answered
            // "`temperature` is deprecated for this model", probe 5 (1.01) "temperature: range:
            // 0..1". Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "`top_p` is deprecated for this model".
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: NOT APPLICABLE, the Messages API has no such request field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: one and five stop sequences were accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: max_input_tokens=1000000, max_tokens=128000.
            .with_context_window(1_000_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the listing
            // capabilities were truncated in the transcript, so reasoning is not evidenced.
            .with_reasoning(false)
            // Probes 12 and 13: NOT APPLICABLE, Anthropic has no JSON mode.
            .with_json_object(false)
            .with_json_schema(false)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### claude-sonnet-5-5` under `##
            // Anthropic` (run 2, 2026-10-22, commit 32ce9dd0), the `output_config` rows. Owner
            // decision 2026-10-22: `output_config.effort` is confirmed (invalid value drew 400 on
            // 11 of 11). Levels: low, medium, high, xhigh, max accepted. Off: the `thinking`
            // disabled row drew 400, so off is not seeded. Auto: the adaptive row was accepted but
            // reported 0 reasoning tokens, so auto is not seeded. Not paired: `output_config` alone
            // already reported 65 reasoning tokens at `max` (paired: 66), so
            // `enable_thinking_with_level` is not set. Budget: 1024 and 1023 both drew 400, so
            // none. No documented coercion.
            .with_effort(EffortSupport::Supported(EffortLevels::new([
                Low, Medium, High, XHigh, Max,
            ])))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `claude-sonnet-5``, probe numbers as in that table, and its listing row.
    fn claude_sonnet_5() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2 and 4 (0.00, 0.50) answered
            // "`temperature` is deprecated for this model", probe 5 (1.01) "temperature: range:
            // 0..1". Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "`top_p` is deprecated for this model".
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: NOT APPLICABLE, the Messages API has no such request field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: one and five stop sequences were accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: max_input_tokens=1000000, max_tokens=128000.
            .with_context_window(1_000_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the listing
            // capabilities were truncated in the transcript, so reasoning is not evidenced.
            .with_reasoning(false)
            // Probes 12 and 13: NOT APPLICABLE, Anthropic has no JSON mode.
            .with_json_object(false)
            .with_json_schema(false)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### claude-sonnet-5` under `##
            // Anthropic` (run 2, 2026-10-22, commit 32ce9dd0), the `output_config` rows. Owner
            // decision 2026-10-22: `output_config.effort` is confirmed (invalid value drew 400 on
            // 11 of 11). Levels: low, medium, high, xhigh, max accepted. Off: the `thinking`
            // disabled row was accepted (200) with 0 reasoning tokens. Auto: the adaptive row was
            // accepted but reported 0 reasoning tokens, so auto is not seeded. Not paired:
            // `output_config` alone already reported 164 reasoning tokens at `max` (paired: 141),
            // so `enable_thinking_with_level` is not set. Budget: 1024 and 1023 both drew 400, so
            // none. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh, Max]).with_off(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `claude-opus-4-7``, probe numbers as in that table, and its listing row.
    fn claude_opus_4_7() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2 and 4 (0.00, 0.50) answered
            // "`temperature` is deprecated for this model", probe 5 (1.01) "temperature: range:
            // 0..1". Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "`top_p` is deprecated for this model".
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: NOT APPLICABLE, the Messages API has no such request field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: one and five stop sequences were accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: max_input_tokens=1000000, max_tokens=128000.
            .with_context_window(1_000_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the listing
            // capabilities were truncated in the transcript, so reasoning is not evidenced.
            .with_reasoning(false)
            // Probes 12 and 13: NOT APPLICABLE, Anthropic has no JSON mode.
            .with_json_object(false)
            .with_json_schema(false)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### claude-opus-4-7` under `##
            // Anthropic` (run 2, 2026-10-22, commit 32ce9dd0), the `output_config` rows. Owner
            // decision 2026-10-22: `output_config.effort` is confirmed (invalid value drew 400 on
            // 11 of 11). Levels: low, medium, high, xhigh, max accepted. Off: the `thinking`
            // disabled row was accepted (200) with 0 reasoning tokens. Auto: the adaptive row was
            // accepted but reported 0 reasoning tokens, so auto is not seeded. Pairing: at `max`,
            // `output_config` alone reported 0 reasoning tokens against 50 when paired with
            // `thinking: {type: adaptive}` (the paired-versus-alone table), so
            // `enable_thinking_with_level` is set (owner decision 2026-10-22). Budget: 1024 and
            // 1023 both drew 400, so none. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh, Max])
                    .with_off(true)
                    .with_enable_thinking_with_level(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `claude-opus-4-6``, probe numbers as in that table, and its listing row.
    fn claude_opus_4_6() -> ModelProfile {
        ModelProfile::new()
            // Probes 2, 3 and 4: temperature 0.00, 1.00 and 0.50 ACCEPTED; probe 5: 1.01
            // answered "temperature: range: 0..1".
            .with_temperature(ParamSupport::Range(0.0, 1.0))
            // Probe 6: top_p 0.5 accepted: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: NOT APPLICABLE, the Messages API has no such request field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: one and five stop sequences were accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: max_input_tokens=1000000, max_tokens=128000.
            .with_context_window(1_000_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the listing
            // capabilities were truncated in the transcript, so reasoning is not evidenced.
            .with_reasoning(false)
            // Probes 12 and 13: NOT APPLICABLE, Anthropic has no JSON mode.
            .with_json_object(false)
            .with_json_schema(false)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### claude-opus-4-6` under `##
            // Anthropic` (run 2, 2026-10-22, commit 32ce9dd0), the `output_config` rows. Owner
            // decision 2026-10-22: `output_config.effort` is confirmed (invalid value drew 400 on
            // 11 of 11). Levels: low, medium, high, max accepted; xhigh drew 400, so it is not
            // listed. Off: the `thinking` disabled row was accepted (200) with no reasoning-token
            // count. Auto: the adaptive row was accepted with 46 reasoning tokens. Pairing: at
            // `max`, `output_config` alone reported no reasoning-token count against 48 when
            // paired with `thinking: {type: adaptive}` (the paired-versus-alone table), so
            // `enable_thinking_with_level` is set (owner decision 2026-10-22). Budget:
            // `budget_tokens` 1024 was accepted and 1023 rejected, but the vendor-documented
            // section (platform.claude.com extended-thinking, accessed 2026-10-22) names no fixed
            // upper bound, only "less than max_tokens", so no budget span is seeded and a budget
            // refuses. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, Max])
                    .with_off(true)
                    .with_auto(true)
                    .with_enable_thinking_with_level(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `claude-sonnet-4-6``, probe numbers as in that table, and its listing row.
    fn claude_sonnet_4_6() -> ModelProfile {
        ModelProfile::new()
            // Probes 2, 3 and 4: temperature 0.00, 1.00 and 0.50 ACCEPTED; probe 5: 1.01
            // answered "temperature: range: 0..1".
            .with_temperature(ParamSupport::Range(0.0, 1.0))
            // Probe 6: top_p 0.5 accepted: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: NOT APPLICABLE, the Messages API has no such request field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: one and five stop sequences were accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: max_input_tokens=1000000, max_tokens=128000.
            .with_context_window(1_000_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the listing
            // capabilities were truncated in the transcript, so reasoning is not evidenced.
            .with_reasoning(false)
            // Probes 12 and 13: NOT APPLICABLE, Anthropic has no JSON mode.
            .with_json_object(false)
            .with_json_schema(false)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### claude-sonnet-4-6` under `##
            // Anthropic` (run 2, 2026-10-22, commit 32ce9dd0), the `output_config` rows. Owner
            // decision 2026-10-22: `output_config.effort` is confirmed (invalid value drew 400 on
            // 11 of 11). Levels: low, medium, high, max accepted; xhigh drew 400, so it is not
            // listed. Off: the `thinking` disabled row was accepted (200) with no reasoning-token
            // count. Auto: the adaptive row was accepted with 46 reasoning tokens. Pairing: at
            // `max`, `output_config` alone reported no reasoning-token count against 48 when
            // paired with `thinking: {type: adaptive}` (the paired-versus-alone table), so
            // `enable_thinking_with_level` is set (owner decision 2026-10-22). Budget:
            // `budget_tokens` 1024 was accepted and 1023 rejected, but the vendor-documented
            // section (platform.claude.com extended-thinking, accessed 2026-10-22) names no fixed
            // upper bound, only "less than max_tokens", so no budget span is seeded and a budget
            // refuses. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, Max])
                    .with_off(true)
                    .with_auto(true)
                    .with_enable_thinking_with_level(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }
}
#[cfg(feature = "anthropic")]
pub(crate) use anthropic_table::ANTHROPIC;

#[cfg(feature = "openai")]
mod openai_table {
    use crate::registry::SeededProfile;
    use paladin_ports::output::llm_port::ReasoningEffort::{High, Low, Medium, Minimal, XHigh};
    use paladin_ports::output::model_profile::{
        EffortLevels, EffortSupport, ModelProfile, ParamSupport, StopSupport,
    };

    /// OpenAI. `gpt-5.4-nano` and `gpt-4o-mini` were measured on 2026-10-15
    /// (`50-SEED-PROBE.md`); 17 further ids were measured end to end on 2026-10-20
    /// (`50.1-SEED-PROBE.md`; run 1 except `gpt-6-sol` and `gpt-5`, taken from run 2, which
    /// supersedes run 1 for those two): `gpt-6.1-sol`, `gpt-6-sol`, `gpt-6-luna`, `gpt-6-astra`,
    /// `gpt-5.6-sol`, `gpt-5.6-luna`, `gpt-5.6-terra`, `gpt-5.5`, `gpt-5.4`, `gpt-5.4-mini`,
    /// `gpt-5.2`, `gpt-5.1`, `gpt-5`, `gpt-5-mini`, `gpt-5-nano`, `chat-latest` and `o3`. The
    /// four pro-tier ids (`gpt-5.5-pro`, `gpt-5.4-pro`, `gpt-5.2-pro`, `gpt-5-pro`) answered the
    /// default call 404 on `/v1/chat/completions` (they need the Responses API), so the 50.1
    /// probe measured nothing for them. Three of them, `gpt-5.5-pro`, `gpt-5.4-pro` and
    /// `gpt-5.2-pro`, were then measured over the Responses wire on 2026-12-10 (`66-SEED-PROBE.md`,
    /// one run, commit `4b6daf44`): their three rows are the last in this table, each preceded by
    /// a `// Source: 66-SEED-PROBE.md` comment naming the probe items it is read from, and each
    /// carries no window and no maximum output because the probe measures neither and no
    /// owner-attested figure has been recorded for them. `gpt-5-pro` was not run (owner decision
    /// 2026-12-10) and is not seeded. `chat-latest` is a moving alias: its row is true on its
    /// `verified_on` date only.
    ///
    /// Two sampling shapes were measured. The *fixed* group (`gpt-6.1-sol`, `gpt-6-sol`,
    /// `gpt-6-luna`, `gpt-6-astra`, `gpt-5.6-*`, `gpt-5.5`, `gpt-5`, `gpt-5-mini`, `gpt-5-nano`,
    /// `chat-latest`, `o3`) accepts `temperature` 1.00 only and refuses `top_p`; the *span* group
    /// (`gpt-5.4`, `gpt-5.4-mini`, `gpt-5.2`, `gpt-5.1`, and the earlier `gpt-5.4-nano` and
    /// `gpt-4o-mini`) accepts the whole probed span. Common to all:
    ///
    /// - temperature `0.00`, `0.50`, `1.00` and `1.01` were all accepted by the span group, so
    ///   the upper bound is not located by the transcript (OpenAI accepted the value beyond the
    ///   declared end). It is seeded at the highest probed endpoint, `1.0`, which the probe
    ///   accepted. The fixed group accepted `1.00` only ("Only the default (1) value is
    ///   supported"), so it is `Fixed(1.0)`.
    /// - `top_p` 0.5 was accepted by the span group: `0..=1` is contract-derived. The fixed
    ///   group refused it.
    /// - both penalties were accepted at 0.5 by the span group, but this adapter's request type
    ///   has no penalty field, so the profile says `NotSent`: admitting a value the wire cannot
    ///   carry would drop it silently. The fixed group refused them.
    /// - `stop` was refused for one and for five sequences by every id, so it is `NotSent`; the
    ///   documented maximum of 4 (operator evidence (c)) is only used for a model that rejected
    ///   five but took one, as `gpt-4o-mini` did.
    /// - the live listing exposes no window and no maximum output, so every window and maximum
    ///   output comes from the operator's docs evidence (b), URL and access date in a comment.
    /// - no default call returned reasoning text (Chat Completions never does), so `reasoning`
    ///   is `false` for every OpenAI row; a model that hides its reasoning can still return an
    ///   empty answer under a small output cap (MIGRATION section 10.8).
    /// - the three pro rows also answered the default call with no reasoning text (`summary_len=0`
    ///   on P-01), so `reasoning` is `false` for them too; a `reasoning` item carrying only
    ///   `encrypted_content` is not text. All three accepted `temperature` 1.00 only and refused
    ///   `top_p` (P-08), so they sit in the fixed group.
    pub(crate) static OPENAI: &[SeededProfile] = &[
        SeededProfile {
            model: "gpt-5.4-nano",
            verified_on: "2026-10-15",
            build: gpt_5_4_nano,
        },
        SeededProfile {
            model: "gpt-4o-mini",
            verified_on: "2026-10-15",
            build: gpt_4o_mini,
        },
        SeededProfile {
            model: "gpt-6.1-sol",
            verified_on: "2026-10-20",
            build: gpt_6_1_sol,
        },
        SeededProfile {
            model: "gpt-6-sol",
            verified_on: "2026-10-20",
            build: gpt_6_sol,
        },
        SeededProfile {
            model: "gpt-6-luna",
            verified_on: "2026-10-20",
            build: gpt_6_luna,
        },
        SeededProfile {
            model: "gpt-6-astra",
            verified_on: "2026-10-20",
            build: gpt_6_astra,
        },
        SeededProfile {
            model: "gpt-5.6-sol",
            verified_on: "2026-10-20",
            build: gpt_5_6_sol,
        },
        SeededProfile {
            model: "gpt-5.6-luna",
            verified_on: "2026-10-20",
            build: gpt_5_6_luna,
        },
        SeededProfile {
            model: "gpt-5.6-terra",
            verified_on: "2026-10-20",
            build: gpt_5_6_terra,
        },
        SeededProfile {
            model: "gpt-5.5",
            verified_on: "2026-10-20",
            build: gpt_5_5,
        },
        SeededProfile {
            model: "gpt-5.4",
            verified_on: "2026-10-20",
            build: gpt_5_4,
        },
        SeededProfile {
            model: "gpt-5.4-mini",
            verified_on: "2026-10-20",
            build: gpt_5_4_mini,
        },
        SeededProfile {
            model: "gpt-5.2",
            verified_on: "2026-10-20",
            build: gpt_5_2,
        },
        SeededProfile {
            model: "gpt-5.1",
            verified_on: "2026-10-20",
            build: gpt_5_1,
        },
        SeededProfile {
            model: "gpt-5",
            verified_on: "2026-10-20",
            build: gpt_5,
        },
        SeededProfile {
            model: "gpt-5-mini",
            verified_on: "2026-10-20",
            build: gpt_5_mini,
        },
        SeededProfile {
            model: "gpt-5-nano",
            verified_on: "2026-10-20",
            build: gpt_5_nano,
        },
        SeededProfile {
            model: "chat-latest",
            verified_on: "2026-10-20",
            build: chat_latest,
        },
        SeededProfile {
            model: "o3",
            verified_on: "2026-10-20",
            build: o3,
        },
        SeededProfile {
            model: "gpt-5.5-pro",
            verified_on: "2026-12-10",
            build: gpt_5_5_pro,
        },
        SeededProfile {
            model: "gpt-5.4-pro",
            verified_on: "2026-12-10",
            build: gpt_5_4_pro,
        },
        SeededProfile {
            model: "gpt-5.2-pro",
            verified_on: "2026-12-10",
            build: gpt_5_2_pro,
        },
    ];

    fn gpt_5_4_nano() -> ModelProfile {
        ModelProfile::new()
            .with_temperature(ParamSupport::Range(0.0, 1.0))
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // "Unsupported parameter: 'stop' is not supported with this model" for one and
            // for five sequences.
            .with_stop_sequences(StopSupport::NotSent)
            // docs https://developers.openai.com/api/docs/models/gpt-5.4-nano (accessed
            // 2026-10-15): 400,000 context window, 128,000 max output.
            .with_context_window(400_000)
            .with_max_output_tokens(128_000)
            // No reasoning text in the default call; the `reasoning_tokens` usage key is
            // present on every OpenAI model, so it is not evidence.
            .with_reasoning(false)
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gpt-5.4-nano` under `## OpenAI`
            // (run 1, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision
            // 2026-10-22: the top-level `reasoning_effort` is confirmed (invalid value drew 400 on
            // 17 of 17). Levels accepted (low=0 medium=8 high=6 xhigh=13 reasoning tokens); minimal
            // and max drew 400. Off: `none` was accepted (200) with 0 reasoning tokens. Auto: the
            // default call reported 0 reasoning tokens, so auto is not seeded. No budget field on
            // the wire; no documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh]).with_off(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    fn gpt_4o_mini() -> ModelProfile {
        ModelProfile::new()
            .with_temperature(ParamSupport::Range(0.0, 1.0))
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Five sequences were rejected: "Expected an array with maximum length 4"
            // (`array_above_max_length`), so the maximum is 4.
            .with_stop_sequences(StopSupport::Supported { max: Some(4) })
            // docs https://developers.openai.com/api/docs/models/gpt-4o-mini (accessed
            // 2026-10-15): 128,000 context window, 16,384 max output.
            .with_context_window(128_000)
            .with_max_output_tokens(16_384)
            .with_reasoning(false)
            .with_json_object(true)
            .with_json_schema(true)
        // No effort data: `51-EFFORT-PROBE.md` did not probe this id (the planner excluded it), and
        // the owner's D-02 answer is "unmeasured", so it stays `Unmeasured` with no date.
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gpt-6.1-sol``, probe numbers as in that table, and operator evidence (b) for the limits.
    fn gpt_6_1_sol() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2, 4 and 5 (0.00, 0.50, 1.01) answered
            // "Unsupported value: 'temperature' does not support <v> with this model. Only the
            // default (1) value is supported." Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "Unsupported parameter: 'top_p' is not supported with
            // this model."
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: both penalties answered "Unsupported parameter: ... is not
            // supported with this model." (This adapter's request type has no penalty field.)
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: "Unsupported parameter: 'stop' is not supported with this model."
            // for one and for five sequences. The documented maximum of 4 (operator evidence (c))
            // does not apply: a model that rejects one sequence takes none.
            .with_stop_sequences(StopSupport::NotSent)
            // docs https://developers.openai.com/api/docs/models/gpt-6.1-sol (accessed
            // 2026-10-20): 1,050,000 context window, 128,000 max output tokens.
            .with_context_window(1_050_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the `reasoning_tokens`
            // usage key is present on every OpenAI model, so it is not evidence.
            .with_reasoning(false)
            // Probes 13 and 14: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gpt-6.1-sol` under `## OpenAI`
            // (run 1, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision
            // 2026-10-22: the top-level `reasoning_effort` is confirmed (invalid value drew 400 on
            // 17 of 17). Levels accepted (low=6 medium=8 high=14 xhigh=11 reasoning tokens);
            // minimal and max drew 400. Off: `none` drew 400, so off is not seeded and refuses.
            // Auto: the default call reported 5 reasoning tokens. No budget field on the wire; no
            // documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh]).with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 2 (2026-10-20), `### Probes:
    // `gpt-6-sol``, probe numbers as in that table, and operator evidence (b) for the limits.
    fn gpt_6_sol() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2, 4 and 5 (0.00, 0.50, 1.01) answered
            // "Unsupported value: 'temperature' does not support <v> with this model. Only the
            // default (1) value is supported." Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "Unsupported parameter: 'top_p' is not supported with
            // this model."
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: both penalties answered "Unsupported parameter: ... is not
            // supported with this model." (This adapter's request type has no penalty field.)
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: "Unsupported parameter: 'stop' is not supported with this model."
            // for one and for five sequences. The documented maximum of 4 (operator evidence (c))
            // does not apply: a model that rejects one sequence takes none.
            .with_stop_sequences(StopSupport::NotSent)
            // docs https://developers.openai.com/api/docs/models/gpt-6-sol (accessed
            // 2026-10-20): 1,050,000 context window, 128,000 max output tokens.
            .with_context_window(1_050_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the `reasoning_tokens`
            // usage key is present on every OpenAI model, so it is not evidence.
            .with_reasoning(false)
            // Probes 13 and 14: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gpt-6-sol` under `## OpenAI`
            // (run 1, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision
            // 2026-10-22: the top-level `reasoning_effort` is confirmed (invalid value drew 400 on
            // 17 of 17). Levels accepted (low=7 medium=8 high=14 xhigh=14 reasoning tokens);
            // minimal and max drew 400. Off: `none` was accepted (200) with 0 reasoning tokens.
            // Auto: the default call reported 10 reasoning tokens. No budget field on the wire; no
            // documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh])
                    .with_off(true)
                    .with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gpt-6-luna``, probe numbers as in that table, and operator evidence (b) for the limits.
    fn gpt_6_luna() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2, 4 and 5 (0.00, 0.50, 1.01) answered
            // "Unsupported value: 'temperature' does not support <v> with this model. Only the
            // default (1) value is supported." Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "Unsupported parameter: 'top_p' is not supported with
            // this model."
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: both penalties answered "Unsupported parameter: ... is not
            // supported with this model." (This adapter's request type has no penalty field.)
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: "Unsupported parameter: 'stop' is not supported with this model."
            // for one and for five sequences. The documented maximum of 4 (operator evidence (c))
            // does not apply: a model that rejects one sequence takes none.
            .with_stop_sequences(StopSupport::NotSent)
            // docs https://developers.openai.com/api/docs/models/gpt-6-luna (accessed
            // 2026-10-20): 1,050,000 context window, 128,000 max output tokens.
            .with_context_window(1_050_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the `reasoning_tokens`
            // usage key is present on every OpenAI model, so it is not evidence.
            .with_reasoning(false)
            // Probes 13 and 14: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gpt-6-luna` under `## OpenAI`
            // (run 1, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision
            // 2026-10-22: the top-level `reasoning_effort` is confirmed (invalid value drew 400 on
            // 17 of 17). Levels accepted (low=8 medium=13 high=11 xhigh=8 reasoning tokens);
            // minimal and max drew 400. Off: `none` was accepted (200) with 0 reasoning tokens.
            // Auto: the default call reported 14 reasoning tokens. No budget field on the wire; no
            // documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh])
                    .with_off(true)
                    .with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gpt-6-astra``, probe numbers as in that table, and operator evidence (b) for the limits.
    fn gpt_6_astra() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2, 4 and 5 (0.00, 0.50, 1.01) answered
            // "Unsupported value: 'temperature' does not support <v> with this model. Only the
            // default (1) value is supported." Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "Unsupported parameter: 'top_p' is not supported with
            // this model."
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: both penalties answered "Unsupported parameter: ... is not
            // supported with this model." (This adapter's request type has no penalty field.)
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: "Unsupported parameter: 'stop' is not supported with this model."
            // for one and for five sequences. The documented maximum of 4 (operator evidence (c))
            // does not apply: a model that rejects one sequence takes none.
            .with_stop_sequences(StopSupport::NotSent)
            // docs https://developers.openai.com/api/docs/models/gpt-6-astra (accessed
            // 2026-10-20): 1,050,000 context window, 128,000 max output tokens.
            .with_context_window(1_050_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the `reasoning_tokens`
            // usage key is present on every OpenAI model, so it is not evidence.
            .with_reasoning(false)
            // Probes 13 and 14: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gpt-6-astra` under `## OpenAI`
            // (run 1, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision
            // 2026-10-22: the top-level `reasoning_effort` is confirmed (invalid value drew 400 on
            // 17 of 17). Levels accepted (low=4 medium=7 high=11 xhigh=14 reasoning tokens);
            // minimal and max drew 400. Off: `none` drew 400, so off is not seeded and refuses.
            // Auto: the default call reported 7 reasoning tokens. No budget field on the wire; no
            // documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh]).with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gpt-5.6-sol``, probe numbers as in that table, and operator evidence (b) for the limits.
    fn gpt_5_6_sol() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2, 4 and 5 (0.00, 0.50, 1.01) answered
            // "Unsupported value: 'temperature' does not support <v> with this model. Only the
            // default (1) value is supported." Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "Unsupported parameter: 'top_p' is not supported with
            // this model."
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: both penalties answered "Unsupported parameter: ... is not
            // supported with this model." (This adapter's request type has no penalty field.)
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: "Unsupported parameter: 'stop' is not supported with this model."
            // for one and for five sequences. The documented maximum of 4 (operator evidence (c))
            // does not apply: a model that rejects one sequence takes none.
            .with_stop_sequences(StopSupport::NotSent)
            // docs https://developers.openai.com/api/docs/models/gpt-5.6-sol (accessed
            // 2026-10-20): 1,050,000 context window, 128,000 max output tokens.
            .with_context_window(1_050_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the `reasoning_tokens`
            // usage key is present on every OpenAI model, so it is not evidence.
            .with_reasoning(false)
            // Probes 13 and 14: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gpt-5.6-sol` under `## OpenAI`
            // (run 1, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision
            // 2026-10-22: the top-level `reasoning_effort` is confirmed (invalid value drew 400 on
            // 17 of 17). Levels accepted (low=0 medium=0 high=0 xhigh=0 reasoning tokens); minimal
            // and max drew 400. Off: `none` was accepted (200) with 0 reasoning tokens. Auto: the
            // default call reported 0 reasoning tokens, so auto is not seeded. No budget field on
            // the wire; no documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh]).with_off(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gpt-5.6-luna``, probe numbers as in that table, and operator evidence (b) for the limits.
    fn gpt_5_6_luna() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2, 4 and 5 (0.00, 0.50, 1.01) answered
            // "Unsupported value: 'temperature' does not support <v> with this model. Only the
            // default (1) value is supported." Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "Unsupported parameter: 'top_p' is not supported with
            // this model."
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: both penalties answered "Unsupported parameter: ... is not
            // supported with this model." (This adapter's request type has no penalty field.)
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: "Unsupported parameter: 'stop' is not supported with this model."
            // for one and for five sequences. The documented maximum of 4 (operator evidence (c))
            // does not apply: a model that rejects one sequence takes none.
            .with_stop_sequences(StopSupport::NotSent)
            // docs https://developers.openai.com/api/docs/models/gpt-5.6-luna (accessed
            // 2026-10-20): 1,050,000 context window, 128,000 max output tokens.
            .with_context_window(1_050_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the `reasoning_tokens`
            // usage key is present on every OpenAI model, so it is not evidence.
            .with_reasoning(false)
            // Probes 13 and 14: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gpt-5.6-luna` under `## OpenAI`
            // (run 1, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision
            // 2026-10-22: the top-level `reasoning_effort` is confirmed (invalid value drew 400 on
            // 17 of 17). Levels accepted (low=13 medium=9 high=13 xhigh=14 reasoning tokens);
            // minimal and max drew 400. Off: `none` was accepted (200) with 0 reasoning tokens.
            // Auto: the default call reported 13 reasoning tokens. No budget field on the wire; no
            // documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh])
                    .with_off(true)
                    .with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gpt-5.6-terra``, probe numbers as in that table, and operator evidence (b) for the limits.
    fn gpt_5_6_terra() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2, 4 and 5 (0.00, 0.50, 1.01) answered
            // "Unsupported value: 'temperature' does not support <v> with this model. Only the
            // default (1) value is supported." Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "Unsupported parameter: 'top_p' is not supported with
            // this model."
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: both penalties answered "Unsupported parameter: ... is not
            // supported with this model." (This adapter's request type has no penalty field.)
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: "Unsupported parameter: 'stop' is not supported with this model."
            // for one and for five sequences. The documented maximum of 4 (operator evidence (c))
            // does not apply: a model that rejects one sequence takes none.
            .with_stop_sequences(StopSupport::NotSent)
            // docs https://developers.openai.com/api/docs/models/gpt-5.6-terra (accessed
            // 2026-10-20): 1,050,000 context window, 128,000 max output tokens.
            .with_context_window(1_050_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the `reasoning_tokens`
            // usage key is present on every OpenAI model, so it is not evidence.
            .with_reasoning(false)
            // Probes 13 and 14: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gpt-5.6-terra` under `## OpenAI`
            // (run 1, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision
            // 2026-10-22: the top-level `reasoning_effort` is confirmed (invalid value drew 400 on
            // 17 of 17). Levels accepted (low=9 medium=13 high=12 xhigh=13 reasoning tokens);
            // minimal and max drew 400. Off: `none` was accepted (200) with 0 reasoning tokens.
            // Auto: the default call reported 9 reasoning tokens. No budget field on the wire; no
            // documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh])
                    .with_off(true)
                    .with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gpt-5.5``, probe numbers as in that table, and operator evidence (b) for the limits.
    fn gpt_5_5() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2, 4 and 5 (0.00, 0.50, 1.01) answered
            // "Unsupported value: 'temperature' does not support <v> with this model. Only the
            // default (1) value is supported." Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "Unsupported parameter: 'top_p' is not supported with
            // this model."
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: both penalties answered "Unsupported parameter: ... is not
            // supported with this model." (This adapter's request type has no penalty field.)
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: "Unsupported parameter: 'stop' is not supported with this model."
            // for one and for five sequences. The documented maximum of 4 (operator evidence (c))
            // does not apply: a model that rejects one sequence takes none.
            .with_stop_sequences(StopSupport::NotSent)
            // docs https://developers.openai.com/api/docs/models/gpt-5.5 (accessed
            // 2026-10-20): 1,050,000 context window, 128,000 max output tokens.
            .with_context_window(1_050_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the `reasoning_tokens`
            // usage key is present on every OpenAI model, so it is not evidence.
            .with_reasoning(false)
            // Probes 13 and 14: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gpt-5.5` under `## OpenAI` (run
            // 1, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision
            // 2026-10-22: the top-level `reasoning_effort` is confirmed (invalid value drew 400 on
            // 17 of 17). Levels accepted (low=13 medium=14 high=20 xhigh=41 reasoning tokens);
            // minimal and max drew 400. Off: `none` was accepted (200) with 0 reasoning tokens.
            // Auto: the default call reported 13 reasoning tokens. No budget field on the wire; no
            // documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh])
                    .with_off(true)
                    .with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gpt-5.4``, probe numbers as in that table, and operator evidence (b) for the limits.
    fn gpt_5_4() -> ModelProfile {
        ModelProfile::new()
            // Probes 2-5: 0.00, 1.00, 0.50 and 1.01 all ACCEPTED, so the transcript does not locate
            // the upper bound; seeded at the highest probed endpoint, 1.0 (module docs).
            .with_temperature(ParamSupport::Range(0.0, 1.0))
            // Probe 6: top_p 0.5 ACCEPTED: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: 0.5 ACCEPTED, but this adapter's request type has no penalty field,
            // so both are `NotSent`: admitting a value the wire cannot carry would drop it.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: "Unsupported parameter: 'stop' is not supported with this model."
            // for one and for five sequences. The documented maximum of 4 (operator evidence (c))
            // does not apply: a model that rejects one sequence takes none.
            .with_stop_sequences(StopSupport::NotSent)
            // docs https://developers.openai.com/api/docs/models/gpt-5.4 (accessed
            // 2026-10-20): 1,050,000 context window, 128,000 max output tokens.
            .with_context_window(1_050_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the `reasoning_tokens`
            // usage key is present on every OpenAI model, so it is not evidence.
            .with_reasoning(false)
            // Probes 13 and 14: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gpt-5.4` under `## OpenAI` (run
            // 1, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision
            // 2026-10-22: the top-level `reasoning_effort` is confirmed (invalid value drew 400 on
            // 17 of 17). Levels accepted (low=4 medium=12 high=15 xhigh=14 reasoning tokens);
            // minimal and max drew 400. Off: `none` was accepted (200) with 0 reasoning tokens.
            // Auto: the default call reported 0 reasoning tokens, so auto is not seeded. No budget
            // field on the wire; no documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh]).with_off(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gpt-5.4-mini``, probe numbers as in that table, and operator evidence (b) for the limits.
    fn gpt_5_4_mini() -> ModelProfile {
        ModelProfile::new()
            // Probes 2-5: 0.00, 1.00, 0.50 and 1.01 all ACCEPTED, so the transcript does not locate
            // the upper bound; seeded at the highest probed endpoint, 1.0 (module docs).
            .with_temperature(ParamSupport::Range(0.0, 1.0))
            // Probe 6: top_p 0.5 ACCEPTED: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: 0.5 ACCEPTED, but this adapter's request type has no penalty field,
            // so both are `NotSent`: admitting a value the wire cannot carry would drop it.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: "Unsupported parameter: 'stop' is not supported with this model."
            // for one and for five sequences. The documented maximum of 4 (operator evidence (c))
            // does not apply: a model that rejects one sequence takes none.
            .with_stop_sequences(StopSupport::NotSent)
            // docs https://developers.openai.com/api/docs/models/gpt-5.4-mini (accessed
            // 2026-10-20): 400,000 context window, 128,000 max output tokens.
            .with_context_window(400_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the `reasoning_tokens`
            // usage key is present on every OpenAI model, so it is not evidence.
            .with_reasoning(false)
            // Probes 13 and 14: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gpt-5.4-mini` under `## OpenAI`
            // (run 1, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision
            // 2026-10-22: the top-level `reasoning_effort` is confirmed (invalid value drew 400 on
            // 17 of 17). Levels accepted (low=12 medium=13 high=18 xhigh=50 reasoning tokens);
            // minimal and max drew 400. Off: `none` was accepted (200) with 0 reasoning tokens.
            // Auto: the default call reported 0 reasoning tokens, so auto is not seeded. No budget
            // field on the wire; no documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh]).with_off(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gpt-5.2``, probe numbers as in that table, and operator evidence (b) for the limits.
    fn gpt_5_2() -> ModelProfile {
        ModelProfile::new()
            // Probes 2-5: 0.00, 1.00, 0.50 and 1.01 all ACCEPTED, so the transcript does not locate
            // the upper bound; seeded at the highest probed endpoint, 1.0 (module docs).
            .with_temperature(ParamSupport::Range(0.0, 1.0))
            // Probe 6: top_p 0.5 ACCEPTED: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: 0.5 ACCEPTED, but this adapter's request type has no penalty field,
            // so both are `NotSent`: admitting a value the wire cannot carry would drop it.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: "Unsupported parameter: 'stop' is not supported with this model."
            // for one and for five sequences. The documented maximum of 4 (operator evidence (c))
            // does not apply: a model that rejects one sequence takes none.
            .with_stop_sequences(StopSupport::NotSent)
            // docs https://developers.openai.com/api/docs/models/gpt-5.2 (accessed
            // 2026-10-20): 400,000 context window, 128,000 max output tokens.
            .with_context_window(400_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the `reasoning_tokens`
            // usage key is present on every OpenAI model, so it is not evidence.
            .with_reasoning(false)
            // Probes 13 and 14: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gpt-5.2` under `## OpenAI` (run
            // 1, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision
            // 2026-10-22: the top-level `reasoning_effort` is confirmed (invalid value drew 400 on
            // 17 of 17). Levels accepted (low=6 medium=12 high=26 xhigh=14 reasoning tokens);
            // minimal and max drew 400. Off: `none` was accepted (200) with 0 reasoning tokens.
            // Auto: the default call reported 0 reasoning tokens, so auto is not seeded. No budget
            // field on the wire; no documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High, XHigh]).with_off(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gpt-5.1``, probe numbers as in that table, and operator evidence (b) for the limits.
    // Docs badge "Deprecated"; the live listing shows `shutdown_date=2027-04-01`, after the
    // D-15 cutoff, and the owner decided on 2026-10-20 that a measured deprecated id is seeded
    // (`50.1-PROBE-CANDIDATES.md`, "Owner decision for plan 50.1-09").
    fn gpt_5_1() -> ModelProfile {
        ModelProfile::new()
            // Probes 2-5: 0.00, 1.00, 0.50 and 1.01 all ACCEPTED, so the transcript does not locate
            // the upper bound; seeded at the highest probed endpoint, 1.0 (module docs).
            .with_temperature(ParamSupport::Range(0.0, 1.0))
            // Probe 6: top_p 0.5 ACCEPTED: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: 0.5 ACCEPTED, but this adapter's request type has no penalty field,
            // so both are `NotSent`: admitting a value the wire cannot carry would drop it.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: "Unsupported parameter: 'stop' is not supported with this model."
            // for one and for five sequences. The documented maximum of 4 (operator evidence (c))
            // does not apply: a model that rejects one sequence takes none.
            .with_stop_sequences(StopSupport::NotSent)
            // docs https://developers.openai.com/api/docs/models/gpt-5.1 (accessed
            // 2026-10-20): 400,000 context window, 128,000 max output tokens.
            .with_context_window(400_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the `reasoning_tokens`
            // usage key is present on every OpenAI model, so it is not evidence.
            .with_reasoning(false)
            // Probes 13 and 14: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gpt-5.1` under `## OpenAI` (run
            // 1, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision
            // 2026-10-22: the top-level `reasoning_effort` is confirmed (invalid value drew 400 on
            // 17 of 17). Levels accepted (low=0 medium=10 high=112 reasoning tokens); minimal,
            // xhigh and max drew 400. Off: `none` was accepted (200) with 0 reasoning tokens. Auto:
            // the default call reported 0 reasoning tokens, so auto is not seeded. No budget field
            // on the wire; no documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High]).with_off(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 2 (2026-10-20), `### Probes:
    // `gpt-5``, probe numbers as in that table, and operator evidence (b) for the limits.
    // Docs badge "Deprecated"; the live listing shows `shutdown_date=null`, and the owner decided
    // on 2026-10-20 that a measured deprecated id is seeded (`50.1-PROBE-CANDIDATES.md`).
    // Probes 12 and 14 were ACCEPTED but finished `length` with EMPTY content: hidden reasoning
    // consumed the whole small output budget (MIGRATION section 10.8 names this).
    fn gpt_5() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2, 4 and 5 (0.00, 0.50, 1.01) answered
            // "Unsupported value: 'temperature' does not support <v> with this model. Only the
            // default (1) value is supported." Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "Unsupported parameter: 'top_p' is not supported with
            // this model."
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: both penalties answered "Unsupported parameter: ... is not
            // supported with this model." (This adapter's request type has no penalty field.)
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: "Unsupported parameter: 'stop' is not supported with this model."
            // for one and for five sequences. The documented maximum of 4 (operator evidence (c))
            // does not apply: a model that rejects one sequence takes none.
            .with_stop_sequences(StopSupport::NotSent)
            // docs https://developers.openai.com/api/docs/models/gpt-5 (accessed
            // 2026-10-20): 400,000 context window, 128,000 max output tokens.
            .with_context_window(400_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the `reasoning_tokens`
            // usage key is present on every OpenAI model, so it is not evidence.
            .with_reasoning(false)
            // Probes 13 and 14: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gpt-5` under `## OpenAI` (run 1,
            // 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision 2026-10-22:
            // the top-level `reasoning_effort` is confirmed (invalid value drew 400 on 17 of 17).
            // Levels accepted (minimal=0 low=0 medium=384 high=128 reasoning tokens); xhigh and max
            // drew 400. Off: `none` drew 400, so off is not seeded and refuses. Auto: the default
            // call reported 64 reasoning tokens. No budget field on the wire; no documented
            // coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Minimal, Low, Medium, High]).with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gpt-5-mini``, probe numbers as in that table, and operator evidence (b) for the limits.
    // Docs badge "Deprecated"; the live listing shows `shutdown_date=null`, and the owner decided
    // on 2026-10-20 that a measured deprecated id is seeded (`50.1-PROBE-CANDIDATES.md`).
    // Probe 12 answered 400 "Could not finish the message because max_tokens or model output
    // limit was reached": the `max_completion_tokens` key itself was understood (probe 11
    // names it as the replacement), the budget was spent before any text.
    fn gpt_5_mini() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2, 4 and 5 (0.00, 0.50, 1.01) answered
            // "Unsupported value: 'temperature' does not support <v> with this model. Only the
            // default (1) value is supported." Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "Unsupported parameter: 'top_p' is not supported with
            // this model."
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: both penalties answered "Unsupported parameter: ... is not
            // supported with this model." (This adapter's request type has no penalty field.)
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: "Unsupported parameter: 'stop' is not supported with this model."
            // for one and for five sequences. The documented maximum of 4 (operator evidence (c))
            // does not apply: a model that rejects one sequence takes none.
            .with_stop_sequences(StopSupport::NotSent)
            // docs https://developers.openai.com/api/docs/models/gpt-5-mini (accessed
            // 2026-10-20): 400,000 context window, 128,000 max output tokens.
            .with_context_window(400_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the `reasoning_tokens`
            // usage key is present on every OpenAI model, so it is not evidence.
            .with_reasoning(false)
            // Probes 13 and 14: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gpt-5-mini` under `## OpenAI`
            // (run 1, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision
            // 2026-10-22: the top-level `reasoning_effort` is confirmed (invalid value drew 400 on
            // 17 of 17). Levels accepted (minimal=0 low=0 medium=64 high=64 reasoning tokens);
            // xhigh and max drew 400. Off: `none` drew 400, so off is not seeded and refuses. Auto:
            // the default call reported 0 reasoning tokens, so auto is not seeded. No budget field
            // on the wire; no documented coercion.
            .with_effort(EffortSupport::Supported(EffortLevels::new([
                Minimal, Low, Medium, High,
            ])))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gpt-5-nano``, probe numbers as in that table, and operator evidence (b) for the limits.
    // Docs badge "Deprecated"; the live listing shows `shutdown_date=null`, and the owner decided
    // on 2026-10-20 that a measured deprecated id is seeded (`50.1-PROBE-CANDIDATES.md`).
    // Probes 12 and 14 were ACCEPTED but finished `length` with EMPTY content: hidden reasoning
    // consumed the whole small output budget (MIGRATION section 10.8 names this).
    fn gpt_5_nano() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2, 4 and 5 (0.00, 0.50, 1.01) answered
            // "Unsupported value: 'temperature' does not support <v> with this model. Only the
            // default (1) value is supported." Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "Unsupported parameter: 'top_p' is not supported with
            // this model."
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: both penalties answered "Unsupported parameter: ... is not
            // supported with this model." (This adapter's request type has no penalty field.)
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: "Unsupported parameter: 'stop' is not supported with this model."
            // for one and for five sequences. The documented maximum of 4 (operator evidence (c))
            // does not apply: a model that rejects one sequence takes none.
            .with_stop_sequences(StopSupport::NotSent)
            // docs https://developers.openai.com/api/docs/models/gpt-5-nano (accessed
            // 2026-10-20): 400,000 context window, 128,000 max output tokens.
            .with_context_window(400_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the `reasoning_tokens`
            // usage key is present on every OpenAI model, so it is not evidence.
            .with_reasoning(false)
            // Probes 13 and 14: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gpt-5-nano` under `## OpenAI`
            // (run 1, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision
            // 2026-10-22: the top-level `reasoning_effort` is confirmed (invalid value drew 400 on
            // 17 of 17). Levels accepted (minimal=0 low=64 medium=64 high=448 reasoning tokens);
            // xhigh and max drew 400. Off: `none` drew 400, so off is not seeded and refuses. Auto:
            // the default call reported 128 reasoning tokens. No budget field on the wire; no
            // documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Minimal, Low, Medium, High]).with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `chat-latest``, probe numbers as in that table, and operator evidence (b) for the limits.
    // A moving alias ("points to the latest Instant model currently used in ChatGPT", docs): the
    // row is true on its `verified_on` date only.
    fn chat_latest() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2, 4 and 5 (0.00, 0.50, 1.01) answered
            // "Unsupported value: 'temperature' does not support <v> with this model. Only the
            // default (1) value is supported." Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "Unsupported parameter: 'top_p' is not supported with
            // this model."
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: both penalties answered "Unsupported parameter: ... is not
            // supported with this model." (This adapter's request type has no penalty field.)
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: "Unsupported parameter: 'stop' is not supported with this model."
            // for one and for five sequences. The documented maximum of 4 (operator evidence (c))
            // does not apply: a model that rejects one sequence takes none.
            .with_stop_sequences(StopSupport::NotSent)
            // docs https://developers.openai.com/api/docs/models/chat-latest (accessed
            // 2026-10-20): 400,000 context window, 128,000 max output tokens.
            .with_context_window(400_000)
            .with_max_output_tokens(128_000)
            // Probe 1 (the default call) carried no reasoning text; the `reasoning_tokens`
            // usage key is present on every OpenAI model, so it is not evidence.
            .with_reasoning(false)
            // Probes 13 and 14: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
        // No effort data: `51-EFFORT-PROBE.md` did not probe this id (the planner excluded it), and
        // the owner's D-02 answer is "unmeasured", so it stays `Unmeasured` with no date.
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `o3``, probe numbers as in that table, and operator evidence (b) for the limits.
    // Docs badge "Deprecated"; the live listing shows `shutdown_date=null`, and the owner decided
    // on 2026-10-20 that a measured deprecated id is seeded (`50.1-PROBE-CANDIDATES.md`).
    fn o3() -> ModelProfile {
        ModelProfile::new()
            // Probe 3: temperature 1.00 ACCEPTED; probes 2, 4 and 5 (0.00, 0.50, 1.01) answered
            // "Unsupported value: 'temperature' does not support <v> with this model. Only the
            // default (1) value is supported." Only 1.00 was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // Probe 6: top_p 0.5 answered "Unsupported parameter: 'top_p' is not supported with
            // this model."
            .with_top_p(ParamSupport::NotSent)
            // Probes 7 and 8: both penalties answered "Unsupported parameter: ... is not
            // supported with this model." (This adapter's request type has no penalty field.)
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: "Unsupported parameter: 'stop' is not supported with this model."
            // for one and for five sequences. The documented maximum of 4 (operator evidence (c))
            // does not apply: a model that rejects one sequence takes none.
            .with_stop_sequences(StopSupport::NotSent)
            // docs https://developers.openai.com/api/docs/models/o3 (accessed
            // 2026-10-20): 200,000 context window, 100,000 max output tokens.
            .with_context_window(200_000)
            .with_max_output_tokens(100_000)
            // Probe 1 (the default call) carried no reasoning text; the `reasoning_tokens`
            // usage key is present on every OpenAI model, so it is not evidence.
            .with_reasoning(false)
            // Probes 13 and 14: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### o3` under `## OpenAI` (run 1,
            // 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision 2026-10-22:
            // the top-level `reasoning_effort` is confirmed (invalid value drew 400 on 17 of 17).
            // Levels accepted (low=0 medium=64 high=0 xhigh=0 reasoning tokens); minimal and max
            // drew 400. Off: `none` drew 400, so off is not seeded and refuses. Auto: the default
            // call reported 0 reasoning tokens, so auto is not seeded. No budget field on the wire;
            // no documented coercion.
            .with_effort(EffortSupport::Supported(EffortLevels::new([
                Low, Medium, High, XHigh,
            ])))
            .with_effort_verified_on("2026-10-22")
    }

    // Source: 66-SEED-PROBE.md, run 2026-12-10 (commit 4b6daf44), `gpt-5.5-pro` rows P-01 (default
    // call), P-05 (effort sweep), P-08 (sampling) and P-10 (JSON modes); the Responses wire.
    fn gpt_5_5_pro() -> ModelProfile {
        ModelProfile::new()
            // P-08: `temperature` 0.00, 0.50 and 1.01 answered 400 `unsupported_parameter`
            // ("'temperature' is not supported with this model"); 1.00 answered 200. Only 1.00
            // was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // P-08: `top_p` 0.50 answered 400 `unsupported_parameter` ("'top_p' is not supported
            // with this model").
            .with_top_p(ParamSupport::NotSent)
            // Not probed: P-08 sends `temperature` and `top_p` only, and the adapter's Responses
            // request body has no penalty field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // The Responses wire has no `stop` field, so none can be sent.
            .with_stop_sequences(StopSupport::NotSent)
            // No window and no maximum output: the probe measures neither and the owner has
            // recorded no evidence for them.
            //
            // P-01 (the default call) carried no reasoning text (`summary_len=0`); its
            // `reasoning` item holds `encrypted_content` only.
            .with_reasoning(false)
            // P-10: `json_object` and the flat strict `json_schema` both answered 200 with
            // output that parses as JSON.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 66-SEED-PROBE.md, run 2026-12-10, P-05 rows. Levels
            // accepted (200): medium, high, xhigh. `none`, `minimal`, `low` and `max` answered
            // 400 `unsupported_value` ("Supported values are: 'medium', 'high', and 'xhigh'"),
            // so off is not seeded and refuses. Auto: the default call (P-01, no effort sent)
            // answered 200 and reported 27 reasoning tokens, so auto is seeded (owner ruling
            // 2026-12-10, `## Owner rulings` item 14). No budget field on the wire; no documented
            // coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Medium, High, XHigh]).with_auto(true),
            ))
            .with_effort_verified_on("2026-12-10")
    }

    // Source: 66-SEED-PROBE.md, run 2026-12-10 (commit 4b6daf44), `gpt-5.4-pro` rows P-01 (default
    // call), P-05 (effort sweep), P-08 (sampling) and P-10 (JSON modes); the Responses wire.
    fn gpt_5_4_pro() -> ModelProfile {
        ModelProfile::new()
            // P-08: `temperature` 0.00, 0.50 and 1.01 answered 400 `unsupported_parameter`
            // ("'temperature' is not supported with this model"); 1.00 answered 200. Only 1.00
            // was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // P-08: `top_p` 0.50 answered 400 `unsupported_parameter` ("'top_p' is not supported
            // with this model").
            .with_top_p(ParamSupport::NotSent)
            // Not probed: P-08 sends `temperature` and `top_p` only, and the adapter's Responses
            // request body has no penalty field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // The Responses wire has no `stop` field, so none can be sent.
            .with_stop_sequences(StopSupport::NotSent)
            // No window and no maximum output: the probe measures neither and the owner has
            // recorded no evidence for them.
            //
            // P-01 (the default call) carried no reasoning text (`summary_len=0`); its
            // `reasoning` item holds `encrypted_content` only.
            .with_reasoning(false)
            // P-10: `json_object` and the flat strict `json_schema` both answered 200 with
            // output that parses as JSON.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 66-SEED-PROBE.md, run 2026-12-10, P-05 rows. Levels
            // accepted (200): medium, high, xhigh. `none`, `minimal`, `low` and `max` answered
            // 400 `unsupported_value` ("Supported values are: 'medium', 'high', and 'xhigh'"),
            // so off is not seeded and refuses. Auto: the default call (P-01, no effort sent)
            // answered 200 and reported 18 reasoning tokens, so auto is seeded (owner ruling
            // 2026-12-10, `## Owner rulings` item 14). No budget field on the wire; no documented
            // coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Medium, High, XHigh]).with_auto(true),
            ))
            .with_effort_verified_on("2026-12-10")
    }

    // Source: 66-SEED-PROBE.md, run 2026-12-10 (commit 4b6daf44), `gpt-5.2-pro` rows P-01 (default
    // call), P-05 (effort sweep), P-08 (sampling) and P-10 (JSON modes); the Responses wire.
    fn gpt_5_2_pro() -> ModelProfile {
        ModelProfile::new()
            // P-08: `temperature` 0.00, 0.50 and 1.01 answered 400 `unsupported_parameter`
            // ("'temperature' is not supported with this model"); 1.00 answered 200. Only 1.00
            // was accepted.
            .with_temperature(ParamSupport::Fixed(1.0))
            // P-08: `top_p` 0.50 answered 400 `unsupported_parameter` ("'top_p' is not supported
            // with this model").
            .with_top_p(ParamSupport::NotSent)
            // Not probed: P-08 sends `temperature` and `top_p` only, and the adapter's Responses
            // request body has no penalty field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // The Responses wire has no `stop` field, so none can be sent.
            .with_stop_sequences(StopSupport::NotSent)
            // No window and no maximum output: the probe measures neither and the owner has
            // recorded no evidence for them.
            //
            // P-01 (the default call) carried no reasoning text (`summary_len=0`); its
            // `reasoning` item holds `encrypted_content` only.
            .with_reasoning(false)
            // P-10: `json_object` and the flat strict `json_schema` both answered 200 with
            // output that parses as JSON.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 66-SEED-PROBE.md, run 2026-12-10, P-05 rows. Levels
            // accepted (200): medium, high, xhigh. `none`, `minimal`, `low` and `max` answered
            // 400 `unsupported_value` ("Supported values are: 'medium', 'high', and 'xhigh'"),
            // so off is not seeded and refuses. Auto: the default call (P-01, no effort sent)
            // answered 200 and reported 24 reasoning tokens, so auto is seeded (owner ruling
            // 2026-12-10, `## Owner rulings` item 14). No budget field on the wire; no documented
            // coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Medium, High, XHigh]).with_auto(true),
            ))
            .with_effort_verified_on("2026-12-10")
    }
}
#[cfg(feature = "openai")]
pub(crate) use openai_table::OPENAI;

#[cfg(feature = "deepseek")]
mod deepseek_table {
    use crate::registry::SeededProfile;
    use paladin_ports::output::llm_port::ReasoningEffort::{
        High, Low, Max, Medium, Minimal, XHigh,
    };
    use paladin_ports::output::model_profile::{
        EffortLevels, EffortSupport, ModelProfile, ParamSupport, StopSupport,
    };

    /// DeepSeek. `deepseek-flash` is the live listing's general-purpose model (2026-10-15,
    /// `50-SEED-PROBE.md`); `deepseek-v4-pro` is its larger sibling, listed and probed on
    /// 2026-10-20 (`50.1-SEED-PROBE.md`, run 1). `deepseek-chat` and `deepseek-coder` answered
    /// 200 but are absent from the listing and from the vendor's pricing page (the operator
    /// classes them as undocumented aliases): not seeded.
    pub(crate) static DEEPSEEK: &[SeededProfile] = &[
        SeededProfile {
            model: "deepseek-flash",
            verified_on: "2026-10-15",
            build: deepseek_flash,
        },
        SeededProfile {
            model: "deepseek-v4-pro",
            verified_on: "2026-10-20",
            build: deepseek_v4_pro,
        },
    ];

    fn deepseek_flash() -> ModelProfile {
        ModelProfile::new()
            // 0.00 and 2.00 accepted, 2.01 answered "the valid range of temperature is [0, 2]".
            .with_temperature(ParamSupport::Range(0.0, 2.0))
            // top_p 0.5 accepted: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Both penalties accepted at 0.5: `-2..=2` is contract-derived.
            .with_frequency_penalty(ParamSupport::Range(-2.0, 2.0))
            .with_presence_penalty(ParamSupport::Range(-2.0, 2.0))
            // Five stop sequences accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: context_window=1048576, max_output_tokens=393216.
            .with_context_window(1_048_576)
            .with_max_output_tokens(393_216)
            // The default call returned reasoning text.
            .with_reasoning(true)
            .with_json_object(true)
            // "This response_format type is unavailable now".
            .with_json_schema(false)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### deepseek-flash` under
            // `## DeepSeek` (run 3, 2026-10-22, commit 32ce9dd0), its vendor-documented section
            // (https://api-docs.deepseek.com/guides/thinking_mode, accessed 2026-10-22) and the
            // owner decision of 2026-10-22 (plan 51-11's checkpoint): the top-level
            // `reasoning_effort` is confirmed (invalid value drew 422, parsed 2 of 2). See
            // `deepseek_measured_effort` for the per-field trace.
            .with_effort(deepseek_measured_effort())
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `deepseek-v4-pro``, probe numbers as in that table, and its listing row.
    fn deepseek_v4_pro() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: 0.00 and 2.00 ACCEPTED; probe 5: 2.01 answered "the valid range of
            // temperature is [0, 2]".
            .with_temperature(ParamSupport::Range(0.0, 2.0))
            // Probe 6: top_p 0.5 accepted: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: both penalties accepted at 0.5: `-2..=2` is contract-derived.
            .with_frequency_penalty(ParamSupport::Range(-2.0, 2.0))
            .with_presence_penalty(ParamSupport::Range(-2.0, 2.0))
            // Probe 10: five stop sequences accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: context_window=1048576, max_output_tokens=393216.
            .with_context_window(1_048_576)
            .with_max_output_tokens(393_216)
            // Probe 1 (the default call) returned reasoning text.
            .with_reasoning(true)
            // Probe 12: json_object accepted.
            .with_json_object(true)
            // Probe 13: "This response_format type is unavailable now".
            .with_json_schema(false)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### deepseek-v4-pro` under
            // `## DeepSeek` (run 3, 2026-10-22, commit 32ce9dd0; one of web3sec's three models),
            // its vendor-documented section and the owner decision of 2026-10-22. See
            // `deepseek_measured_effort` for the per-field trace.
            .with_effort(deepseek_measured_effort())
            .with_effort_verified_on("2026-10-22")
    }

    /// The efforts both DeepSeek models took through the top-level `reasoning_effort` and the
    /// `thinking` switch in the 2026-10-22 probe (the two rows agree on every field):
    ///
    /// - `levels` `low`, `high`, `max`: all six levels `minimal`..`max` were accepted (rows
    ///   `top_level_effort`; `deepseek-v4-pro` 37, 25, 36, 35, 35, 39 reasoning tokens,
    ///   `deepseek-flash` 20, 24, 19, 17, 18, 22) and the invalid value drew 422 on both.
    /// - `coerced` `minimal`, `medium`, `xhigh`: the vendor-documented section
    ///   (https://api-docs.deepseek.com/guides/thinking_mode, accessed 2026-10-22) maps minimal to
    ///   low, medium to high and xhigh to high, so those three are accepted but run as another
    ///   level, and refuse whatever the fallback. `low`, `high` and `max` map to themselves.
    /// - `off`: the `thinking` disabled row was accepted (200) and reported no reasoning-token
    ///   count on both models.
    /// - `auto`: the `thinking` enabled row was accepted with reasoning tokens (17 on
    ///   `deepseek-flash`, 110 on `deepseek-v4-pro`).
    /// - `enable_thinking_with_level` is not set: the probe sent `reasoning_effort` alone (no
    ///   paired `thinking` row) and the default call already reasoned (20 and 35 tokens).
    /// - no `budget`: the wire has no budget field.
    fn deepseek_measured_effort() -> EffortSupport {
        EffortSupport::Supported(
            EffortLevels::new([Low, High, Max])
                .with_coerced([Minimal, Medium, XHigh])
                .with_off(true)
                .with_auto(true),
        )
    }
}
#[cfg(feature = "deepseek")]
pub(crate) use deepseek_table::DEEPSEEK;

#[cfg(feature = "kimi")]
mod kimi_table {
    use crate::registry::SeededProfile;
    use paladin_ports::output::llm_port::ReasoningEffort::{High, Low, Max};
    use paladin_ports::output::model_profile::{
        EffortLevels, EffortSupport, ModelProfile, ParamSupport, StopSupport,
    };

    /// Kimi. `kimi-k3` and `kimi-k2.6` were measured. `kimi-k2.7-code` and
    /// `kimi-k2.7-code-highspeed` (listing: 262,144-token window, reasoning) rejected every
    /// probe that disables thinking ("only type=enabled is allowed for this model"), so no
    /// sampling, stop or JSON fact was measured for them and they are not seeded.
    ///
    /// Every probed `temperature` (1.00, 0.50, 1.01) was rejected ("only 0.6 is allowed for this
    /// model"), so temperature is `NotSent`. The allowed value is stated for the thinking-disabled
    /// request the probes sent, and an earlier measurement named a different single value, so the
    /// profile does not pin one: the vendor applies its own legal value to an omitted field. The
    /// `top_p` probe (0.5) and both penalty probes were rejected too ("only 0.95", "only 0 is
    /// allowed"), hence `NotSent`.
    pub(crate) static KIMI: &[SeededProfile] = &[
        SeededProfile {
            model: "kimi-k2.6",
            verified_on: "2026-10-15",
            build: kimi_k2_6,
        },
        SeededProfile {
            model: "kimi-k3",
            verified_on: "2026-10-15",
            build: kimi_k3,
        },
    ];

    fn kimi_k2_6() -> ModelProfile {
        ModelProfile::new()
            .with_temperature(ParamSupport::NotSent)
            .with_top_p(ParamSupport::NotSent)
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Five stop sequences accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing context_length=262144 (docs "256K"); no maximum output is documented
            // (https://platform.kimi.ai/docs/guide/choosing-an-appropriate-kimi-model-for-your-tasks,
            // accessed 2026-10-15), so none is seeded.
            .with_context_window(262_144)
            // The default (thinking) call returned reasoning text.
            .with_reasoning(true)
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### kimi-k2.6` (run 5,
            // 2026-10-22, commit 32ce9dd0), the `thinking_object` rows. Owner decision
            // 2026-10-22: Kimi ships `thinking.effort` (invalid value `bogus-effort-51` drew 400,
            // row 17). Levels: low, high, max accepted (rows 5, 9, 13); minimal, medium, xhigh
            // drew 400 (rows 3, 7, 11), so they are not listed. Off: row 14 accepted, 1 reasoning
            // token against 164 on the default call (row 1). Auto: row 15 accepted, 140 reasoning
            // tokens. No budget field on the wire; the vendor-documented section lists no
            // coercion for Kimi.
            .with_effort(kimi_measured_effort())
            .with_effort_verified_on("2026-10-22")
    }

    fn kimi_k3() -> ModelProfile {
        ModelProfile::new()
            .with_temperature(ParamSupport::NotSent)
            .with_top_p(ParamSupport::NotSent)
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing context_length=1048576 (docs "1M-token context window", same page as
            // above, accessed 2026-10-15); no maximum output is documented.
            .with_context_window(1_048_576)
            .with_reasoning(true)
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### kimi-k3` (run 4, 2026-10-22,
            // commit 32ce9dd0), the `thinking_object` rows. Owner decision 2026-10-22: Kimi ships
            // `thinking.effort` (invalid value drew 400, row 17). Levels: low=40, high=48,
            // max=116 reasoning tokens accepted (rows 5, 9, 13); minimal, medium, xhigh drew 400
            // (rows 3, 7, 11). Off: row 14 accepted, no reasoning-token count reported. Auto:
            // row 15 accepted, 71 reasoning tokens. No budget field; no documented coercion.
            .with_effort(kimi_measured_effort())
            .with_effort_verified_on("2026-10-22")
    }

    /// The efforts both Kimi models took through `thinking.effort` in the 2026-10-22 probe: the
    /// same three levels, `off` and `auto` on `kimi-k3` and `kimi-k2.6` (see the two rows).
    fn kimi_measured_effort() -> EffortSupport {
        EffortSupport::Supported(
            EffortLevels::new([Low, High, Max])
                .with_off(true)
                .with_auto(true),
        )
    }
}
#[cfg(feature = "kimi")]
pub(crate) use kimi_table::KIMI;

#[cfg(feature = "qwen")]
mod qwen_table {
    use crate::registry::SeededProfile;
    use paladin_ports::output::model_profile::{
        BudgetBounds, EffortLevels, EffortSupport, ModelProfile, ParamSupport, StopSupport,
    };

    /// Qwen. `qwen3.8-flash` and `qwen-plus` were measured on 2026-10-15 (`50-SEED-PROBE.md`);
    /// 11 further ids were measured end to end on 2026-10-20 (`50.1-SEED-PROBE.md`; run 1
    /// except `qwen3.7-flash` and `qwen3.5-flash`, taken from run 2, which supersedes run 1 for
    /// those two): `qwen3.8-max`, `qwen3.7-plus`, `qwen3.7-max`, `qwen3.7-flash`, `qwen3.6-plus`,
    /// `qwen3.6-flash`, `qwen3.5-plus`, `qwen3.5-flash`, `qwen-max`, `qwen-flash` and
    /// `qwen-plus-latest` (a moving alias: true on its `verified_on` date only). They share one
    /// sampling shape, measured identically: temperature `0.00` and `1.99` accepted and `2.00`
    /// refused ("Temperature should be in [0.0, 2.0)"), `top_p` and both penalties accepted at
    /// 0.5 (contract-derived spans), five stop sequences accepted, both JSON modes accepted. The
    /// listing exposes no limit, so each window and maximum output is the operator's docs
    /// evidence (b) from the Alibaba Cloud International Model Info page (URL and access date in
    /// a comment). `qwen-turbo` answered 429 `limit_requests` on every probe (a rate limit,
    /// nothing measured) and `qwen3-max` answered 404 "Model not exist." on the International
    /// endpoint: neither is seeded.
    pub(crate) static QWEN: &[SeededProfile] = &[
        SeededProfile {
            model: "qwen3.8-flash",
            verified_on: "2026-10-15",
            build: qwen3_8_flash,
        },
        SeededProfile {
            model: "qwen-plus",
            verified_on: "2026-10-15",
            build: qwen_plus,
        },
        SeededProfile {
            model: "qwen3.8-max",
            verified_on: "2026-10-20",
            build: qwen3_8_max,
        },
        SeededProfile {
            model: "qwen3.7-plus",
            verified_on: "2026-10-20",
            build: qwen3_7_plus,
        },
        SeededProfile {
            model: "qwen3.7-max",
            verified_on: "2026-10-20",
            build: qwen3_7_max,
        },
        SeededProfile {
            model: "qwen3.7-flash",
            verified_on: "2026-10-20",
            build: qwen3_7_flash,
        },
        SeededProfile {
            model: "qwen3.6-plus",
            verified_on: "2026-10-20",
            build: qwen3_6_plus,
        },
        SeededProfile {
            model: "qwen3.6-flash",
            verified_on: "2026-10-20",
            build: qwen3_6_flash,
        },
        SeededProfile {
            model: "qwen3.5-plus",
            verified_on: "2026-10-20",
            build: qwen3_5_plus,
        },
        SeededProfile {
            model: "qwen3.5-flash",
            verified_on: "2026-10-20",
            build: qwen3_5_flash,
        },
        SeededProfile {
            model: "qwen-max",
            verified_on: "2026-10-20",
            build: qwen_max,
        },
        SeededProfile {
            model: "qwen-flash",
            verified_on: "2026-10-20",
            build: qwen_flash,
        },
        SeededProfile {
            model: "qwen-plus-latest",
            verified_on: "2026-10-20",
            build: qwen_plus_latest,
        },
    ];

    fn qwen3_8_flash() -> ModelProfile {
        ModelProfile::new()
            // 0.00 and 1.99 accepted, 2.00 answered "Temperature should be in [0.0, 2.0)".
            .with_temperature(ParamSupport::Range(0.0, 1.99))
            // top_p 0.5 accepted: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Both penalties accepted at 0.5: `-2..=2` is contract-derived.
            .with_frequency_penalty(ParamSupport::Range(-2.0, 2.0))
            .with_presence_penalty(ParamSupport::Range(-2.0, 2.0))
            .with_stop_sequences(StopSupport::Supported { max: None })
            // docs https://help.aliyun.com/en/model-studio/qwen3-8-flash (China/Beijing page,
            // accessed 2026-10-15): 1,000,000 context window, 131,072 max output (thinking
            // mode). The International pages state no limits.
            .with_context_window(1_000_000)
            .with_max_output_tokens(131_072)
            // The default call returned reasoning text.
            .with_reasoning(true)
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### qwen3.8-flash` under `## Qwen`
            // (run 6, 2026-10-22, commit 32ce9dd0), the `enable_thinking` and `thinking_budget`
            // rows.
            // Owner decision 2026-10-22: Qwen ships `enable_thinking` with `thinking_budget`; the
            // wire has no level field, so no level is listed.
            // Off: row 2 accepted, no reasoning-token count. Auto: row 3 accepted, 50 reasoning
            // tokens. Budget: row 4 (1) accepted, row 5 (0) rejected; max 32768 from the
            // vendor-documented section of the probe file (Alibaba Cloud Model Studio "deep
            // thinking", https://www.alibabacloud.com/help/en/model-studio/deep-thinking, accessed
            // 2026-10-22: "Value range 1~32768").
            .with_effort(qwen_effort(true, true))
            .with_effort_verified_on("2026-10-22")
    }

    fn qwen_plus() -> ModelProfile {
        // No context window and no maximum output: the listing exposes neither and the vendor
        // pricing page lists only input price tiers (docs
        // https://www.alibabacloud.com/help/en/model-studio/model-pricing, accessed 2026-10-15).
        ModelProfile::new()
            .with_temperature(ParamSupport::Range(0.0, 1.99))
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            .with_frequency_penalty(ParamSupport::Range(-2.0, 2.0))
            .with_presence_penalty(ParamSupport::Range(-2.0, 2.0))
            .with_stop_sequences(StopSupport::Supported { max: None })
            // No reasoning text in the default call.
            .with_reasoning(false)
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### qwen-plus` under `## Qwen` (run
            // 6, 2026-10-22, commit 32ce9dd0), the `enable_thinking` and `thinking_budget` rows.
            // Owner decision 2026-10-22: Qwen ships `enable_thinking` with `thinking_budget`; the
            // wire has no level field, so no level is listed.
            // Off: row 2 accepted, no reasoning-token count. Auto: row 3 accepted, 1047 reasoning
            // tokens. Budget: row 4 (1) accepted, row 5 (0) rejected; max 32768 from the
            // vendor-documented section of the probe file (Alibaba Cloud Model Studio "deep
            // thinking", https://www.alibabacloud.com/help/en/model-studio/deep-thinking, accessed
            // 2026-10-22: "Value range 1~32768").
            .with_effort(qwen_effort(true, true))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `qwen3.8-max``, probe numbers as in that table, and operator evidence (b) for the limits.
    fn qwen3_8_max() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 1.99 ACCEPTED; probe 5: 2.00 answered
            // "Temperature should be in [0.0, 2.0)".
            .with_temperature(ParamSupport::Range(0.0, 1.99))
            // Probe 6: top_p 0.5 ACCEPTED: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: both penalties ACCEPTED at 0.5: `-2..=2` is contract-derived.
            .with_frequency_penalty(ParamSupport::Range(-2.0, 2.0))
            .with_presence_penalty(ParamSupport::Range(-2.0, 2.0))
            // Probes 9 and 10: one and five stop sequences ACCEPTED.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // docs https://www.alibabacloud.com/help/en/model-studio/qwen3-8-max
            // (Model Info, "Context Limits", accessed 2026-10-20): context window 1,000,000,
            // max input 991808 (thinking: 983616), max output 131,072.
            // The listing exposes no limit.
            .with_context_window(1_000_000)
            .with_max_output_tokens(131_072)
            // Probe 1 (the default call) returned reasoning text.
            .with_reasoning(true)
            // Probes 12 and 13: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### qwen3.8-max` under `## Qwen`
            // (run 6, 2026-10-22, commit 32ce9dd0), the `enable_thinking` and `thinking_budget`
            // rows.
            // Owner decision 2026-10-22: Qwen ships `enable_thinking` with `thinking_budget`; the
            // wire has no level field, so no level is listed.
            // Off: row 2 accepted, no reasoning-token count. Auto: row 3 accepted, 47 reasoning
            // tokens. Budget: row 4 (1) accepted, row 5 (0) rejected; max 32768 from the
            // vendor-documented section of the probe file (Alibaba Cloud Model Studio "deep
            // thinking", https://www.alibabacloud.com/help/en/model-studio/deep-thinking, accessed
            // 2026-10-22: "Value range 1~32768").
            .with_effort(qwen_effort(true, true))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `qwen3.7-plus``, probe numbers as in that table, and operator evidence (b) for the limits.
    // Docs conflict: the vision-model page gives "64k" for the Qwen3.7 maximum output; the
    // operator resolved it on 2026-10-20 to the Model Info value, 131072 (`50.1-SEED-PROBE.md`).
    fn qwen3_7_plus() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 1.99 ACCEPTED; probe 5: 2.00 answered
            // "Temperature should be in [0.0, 2.0)".
            .with_temperature(ParamSupport::Range(0.0, 1.99))
            // Probe 6: top_p 0.5 ACCEPTED: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: both penalties ACCEPTED at 0.5: `-2..=2` is contract-derived.
            .with_frequency_penalty(ParamSupport::Range(-2.0, 2.0))
            .with_presence_penalty(ParamSupport::Range(-2.0, 2.0))
            // Probes 9 and 10: one and five stop sequences ACCEPTED.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // docs https://www.alibabacloud.com/help/en/model-studio/qwen3-7-plus
            // (Model Info, "Context Limits", accessed 2026-10-20): context window 1,000,000,
            // max input 991808 (thinking: 983616), max output 131,072.
            // The listing exposes no limit.
            .with_context_window(1_000_000)
            .with_max_output_tokens(131_072)
            // Probe 1 (the default call) returned reasoning text.
            .with_reasoning(true)
            // Probes 12 and 13: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### qwen3.7-plus` under `## Qwen`
            // (run 6, 2026-10-22, commit 32ce9dd0), the `enable_thinking` and `thinking_budget`
            // rows.
            // Owner decision 2026-10-22: Qwen ships `enable_thinking` with `thinking_budget`; the
            // wire has no level field, so no level is listed.
            // Off: row 2 accepted, no reasoning-token count. Auto: row 3 accepted, 146 reasoning
            // tokens. Budget: row 4 (1) accepted, row 5 (0) rejected; max 32768 from the
            // vendor-documented section of the probe file (Alibaba Cloud Model Studio "deep
            // thinking", https://www.alibabacloud.com/help/en/model-studio/deep-thinking, accessed
            // 2026-10-22: "Value range 1~32768").
            .with_effort(qwen_effort(true, true))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `qwen3.7-max``, probe numbers as in that table, and operator evidence (b) for the limits.
    fn qwen3_7_max() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 1.99 ACCEPTED; probe 5: 2.00 answered
            // "Temperature should be in [0.0, 2.0)".
            .with_temperature(ParamSupport::Range(0.0, 1.99))
            // Probe 6: top_p 0.5 ACCEPTED: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: both penalties ACCEPTED at 0.5: `-2..=2` is contract-derived.
            .with_frequency_penalty(ParamSupport::Range(-2.0, 2.0))
            .with_presence_penalty(ParamSupport::Range(-2.0, 2.0))
            // Probes 9 and 10: one and five stop sequences ACCEPTED.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // docs https://www.alibabacloud.com/help/en/model-studio/qwen3-7-max
            // (Model Info, "Context Limits", accessed 2026-10-20): context window 1,000,000,
            // max input 991808 (thinking: 983616), max output 131,072.
            // The listing exposes no limit.
            .with_context_window(1_000_000)
            .with_max_output_tokens(131_072)
            // Probe 1 (the default call) returned reasoning text.
            .with_reasoning(true)
            // Probes 12 and 13: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### qwen3.7-max` under `## Qwen`
            // (run 6 for the auto and budget rows; the off row is run 7's retry, because run 6's
            // row 2 was a transport error), 2026-10-22, commit 32ce9dd0.
            // Owner decision 2026-10-22: Qwen ships `enable_thinking` with `thinking_budget`; the
            // wire has no level field, so no level is listed.
            // Off: row 2 accepted, no reasoning-token count. Auto: row 3 accepted, 247 reasoning
            // tokens. Budget: row 4 (1) accepted, row 5 (0) rejected; max 32768 from the
            // vendor-documented section of the probe file (Alibaba Cloud Model Studio "deep
            // thinking", https://www.alibabacloud.com/help/en/model-studio/deep-thinking, accessed
            // 2026-10-22: "Value range 1~32768").
            .with_effort(qwen_effort(true, true))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 2 (2026-10-20), `### Probes:
    // `qwen3.7-flash``, probe numbers as in that table, and operator evidence (b) for the limits.
    // Docs conflict: the vision-model page gives "64k" for the Qwen3.7 maximum output; the
    // operator resolved it on 2026-10-20 to the Model Info value, 131072 (`50.1-SEED-PROBE.md`).
    fn qwen3_7_flash() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 1.99 ACCEPTED; probe 5: 2.00 answered
            // "Temperature should be in [0.0, 2.0)".
            .with_temperature(ParamSupport::Range(0.0, 1.99))
            // Probe 6: top_p 0.5 ACCEPTED: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: both penalties ACCEPTED at 0.5: `-2..=2` is contract-derived.
            .with_frequency_penalty(ParamSupport::Range(-2.0, 2.0))
            .with_presence_penalty(ParamSupport::Range(-2.0, 2.0))
            // Probes 9 and 10: one and five stop sequences ACCEPTED.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // docs https://www.alibabacloud.com/help/en/model-studio/qwen3-7-flash
            // (Model Info, "Context Limits", accessed 2026-10-20): context window 1,000,000,
            // max input 991808 (thinking: 983616), max output 131,072.
            // The listing exposes no limit.
            .with_context_window(1_000_000)
            .with_max_output_tokens(131_072)
            // Probe 1 (the default call) returned reasoning text.
            .with_reasoning(true)
            // Probes 12 and 13: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### qwen3.7-flash` under `## Qwen`
            // (run 6, 2026-10-22, commit 32ce9dd0), the `enable_thinking` and `thinking_budget`
            // rows.
            // Owner decision 2026-10-22: Qwen ships `enable_thinking` with `thinking_budget`; the
            // wire has no level field, so no level is listed.
            // Off: row 2 accepted, no reasoning-token count. Auto: row 3 accepted, 823 reasoning
            // tokens. Budget: row 4 (1) accepted, row 5 (0) rejected; max 32768 from the
            // vendor-documented section of the probe file (Alibaba Cloud Model Studio "deep
            // thinking", https://www.alibabacloud.com/help/en/model-studio/deep-thinking, accessed
            // 2026-10-22: "Value range 1~32768").
            .with_effort(qwen_effort(true, true))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `qwen3.6-plus``, probe numbers as in that table, and operator evidence (b) for the limits.
    fn qwen3_6_plus() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 1.99 ACCEPTED; probe 5: 2.00 answered
            // "Temperature should be in [0.0, 2.0)".
            .with_temperature(ParamSupport::Range(0.0, 1.99))
            // Probe 6: top_p 0.5 ACCEPTED: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: both penalties ACCEPTED at 0.5: `-2..=2` is contract-derived.
            .with_frequency_penalty(ParamSupport::Range(-2.0, 2.0))
            .with_presence_penalty(ParamSupport::Range(-2.0, 2.0))
            // Probes 9 and 10: one and five stop sequences ACCEPTED.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // docs https://www.alibabacloud.com/help/en/model-studio/qwen3-6-plus
            // (Model Info, "Context Limits", accessed 2026-10-20): context window 1,000,000,
            // max input 991808 (thinking: 983616), max output 65,536. The listing exposes no limit.
            .with_context_window(1_000_000)
            .with_max_output_tokens(65_536)
            // Probe 1 (the default call) returned reasoning text.
            .with_reasoning(true)
            // Probes 12 and 13: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### qwen3.6-plus` under `## Qwen`
            // (run 6, 2026-10-22, commit 32ce9dd0), the `enable_thinking` and `thinking_budget`
            // rows.
            // Owner decision 2026-10-22: Qwen ships `enable_thinking` with `thinking_budget`; the
            // wire has no level field, so no level is listed.
            // Off: row 2 accepted, no reasoning-token count. Auto: row 3 accepted, 2645 reasoning
            // tokens. Budget: row 4 (1) accepted, row 5 (0) rejected; max 32768 from the
            // vendor-documented section of the probe file (Alibaba Cloud Model Studio "deep
            // thinking", https://www.alibabacloud.com/help/en/model-studio/deep-thinking, accessed
            // 2026-10-22: "Value range 1~32768").
            .with_effort(qwen_effort(true, true))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `qwen3.6-flash``, probe numbers as in that table, and operator evidence (b) for the limits.
    // Probe 3 (temperature 1.99) was ACCEPTED but returned EMPTY content (finish stop); the
    // acceptance, not the answer, is what the temperature range rests on.
    fn qwen3_6_flash() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 1.99 ACCEPTED; probe 5: 2.00 answered
            // "Temperature should be in [0.0, 2.0)".
            .with_temperature(ParamSupport::Range(0.0, 1.99))
            // Probe 6: top_p 0.5 ACCEPTED: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: both penalties ACCEPTED at 0.5: `-2..=2` is contract-derived.
            .with_frequency_penalty(ParamSupport::Range(-2.0, 2.0))
            .with_presence_penalty(ParamSupport::Range(-2.0, 2.0))
            // Probes 9 and 10: one and five stop sequences ACCEPTED.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // docs https://www.alibabacloud.com/help/en/model-studio/qwen3-6-flash
            // (Model Info, "Context Limits", accessed 2026-10-20): context window 1,000,000,
            // max input 991808 (thinking: 983616), max output 65,536. The listing exposes no limit.
            .with_context_window(1_000_000)
            .with_max_output_tokens(65_536)
            // Probe 1 (the default call) returned reasoning text.
            .with_reasoning(true)
            // Probes 12 and 13: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### qwen3.6-flash` under `## Qwen`
            // (run 6, 2026-10-22, commit 32ce9dd0), the `enable_thinking` and `thinking_budget`
            // rows.
            // Owner decision 2026-10-22: Qwen ships `enable_thinking` with `thinking_budget`; the
            // wire has no level field, so no level is listed.
            // Off: row 2 accepted, no reasoning-token count. Auto: row 3 accepted, 318 reasoning
            // tokens. Budget: row 4 (1) accepted, row 5 (0) rejected; max 32768 from the
            // vendor-documented section of the probe file (Alibaba Cloud Model Studio "deep
            // thinking", https://www.alibabacloud.com/help/en/model-studio/deep-thinking, accessed
            // 2026-10-22: "Value range 1~32768").
            .with_effort(qwen_effort(true, true))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `qwen3.5-plus``, probe numbers as in that table, and operator evidence (b) for the limits.
    fn qwen3_5_plus() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 1.99 ACCEPTED; probe 5: 2.00 answered
            // "Temperature should be in [0.0, 2.0)".
            .with_temperature(ParamSupport::Range(0.0, 1.99))
            // Probe 6: top_p 0.5 ACCEPTED: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: both penalties ACCEPTED at 0.5: `-2..=2` is contract-derived.
            .with_frequency_penalty(ParamSupport::Range(-2.0, 2.0))
            .with_presence_penalty(ParamSupport::Range(-2.0, 2.0))
            // Probes 9 and 10: one and five stop sequences ACCEPTED.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // docs https://www.alibabacloud.com/help/en/model-studio/qwen3-5-plus
            // (Model Info, "Context Limits", accessed 2026-10-20): context window 1,000,000,
            // max input 991808 (thinking: 983616), max output 65,536. The listing exposes no limit.
            .with_context_window(1_000_000)
            .with_max_output_tokens(65_536)
            // Probe 1 (the default call) returned reasoning text.
            .with_reasoning(true)
            // Probes 12 and 13: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### qwen3.5-plus` under `## Qwen`
            // (run 6, 2026-10-22, commit 32ce9dd0), the `enable_thinking` and `thinking_budget`
            // rows.
            // Owner decision 2026-10-22: Qwen ships `enable_thinking` with `thinking_budget`; the
            // wire has no level field, so no level is listed.
            // Off: row 2 accepted, no reasoning-token count. Auto: row 3 accepted, 4699 reasoning
            // tokens. Budget: row 4 (1) accepted, row 5 (0) rejected; max 32768 from the
            // vendor-documented section of the probe file (Alibaba Cloud Model Studio "deep
            // thinking", https://www.alibabacloud.com/help/en/model-studio/deep-thinking, accessed
            // 2026-10-22: "Value range 1~32768").
            .with_effort(qwen_effort(true, true))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 2 (2026-10-20), `### Probes:
    // `qwen3.5-flash``, probe numbers as in that table, and operator evidence (b) for the limits.
    fn qwen3_5_flash() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 1.99 ACCEPTED; probe 5: 2.00 answered
            // "Temperature should be in [0.0, 2.0)".
            .with_temperature(ParamSupport::Range(0.0, 1.99))
            // Probe 6: top_p 0.5 ACCEPTED: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: both penalties ACCEPTED at 0.5: `-2..=2` is contract-derived.
            .with_frequency_penalty(ParamSupport::Range(-2.0, 2.0))
            .with_presence_penalty(ParamSupport::Range(-2.0, 2.0))
            // Probes 9 and 10: one and five stop sequences ACCEPTED.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // docs https://www.alibabacloud.com/help/en/model-studio/qwen3-5-flash
            // (Model Info, "Context Limits", accessed 2026-10-20): context window 1,000,000,
            // max input 991808 (thinking: 983616), max output 65,536. The listing exposes no limit.
            .with_context_window(1_000_000)
            .with_max_output_tokens(65_536)
            // Probe 1 (the default call) returned reasoning text.
            .with_reasoning(true)
            // Probes 12 and 13: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### qwen3.5-flash` under `## Qwen`
            // (run 6, 2026-10-22, commit 32ce9dd0), the `enable_thinking` and `thinking_budget`
            // rows.
            // Owner decision 2026-10-22: Qwen ships `enable_thinking` with `thinking_budget`; the
            // wire has no level field, so no level is listed.
            // Off: row 2 accepted, no reasoning-token count. Auto: row 3 accepted, 462 reasoning
            // tokens. Budget: row 4 (1) accepted, row 5 (0) rejected; max 32768 from the
            // vendor-documented section of the probe file (Alibaba Cloud Model Studio "deep
            // thinking", https://www.alibabacloud.com/help/en/model-studio/deep-thinking, accessed
            // 2026-10-22: "Value range 1~32768").
            .with_effort(qwen_effort(true, true))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `qwen-max``, probe numbers as in that table, and operator evidence (b) for the limits.
    // The docs call it functionally equivalent to the snapshot `qwen-max-2025-01-25`; it is not
    // `qwen3-max`, which answered 404 and is not seeded.
    fn qwen_max() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 1.99 ACCEPTED; probe 5: 2.00 answered
            // "Temperature should be in [0.0, 2.0)".
            .with_temperature(ParamSupport::Range(0.0, 1.99))
            // Probe 6: top_p 0.5 ACCEPTED: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: both penalties ACCEPTED at 0.5: `-2..=2` is contract-derived.
            .with_frequency_penalty(ParamSupport::Range(-2.0, 2.0))
            .with_presence_penalty(ParamSupport::Range(-2.0, 2.0))
            // Probes 9 and 10: one and five stop sequences ACCEPTED.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // docs https://www.alibabacloud.com/help/en/model-studio/qwen-max
            // (Model Info, "Context Limits", accessed 2026-10-20): context window 32,768,
            // max input 30720, max output 8,192. The listing exposes no limit.
            .with_context_window(32_768)
            .with_max_output_tokens(8_192)
            // Probe 1 (the default call) carried no reasoning text.
            .with_reasoning(false)
            // Probes 12 and 13: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### qwen-max` under `## Qwen` (run
            // 6, 2026-10-22, commit 32ce9dd0), the `enable_thinking` and `thinking_budget` rows.
            // Owner decision 2026-10-22: Qwen ships `enable_thinking` with `thinking_budget`; the
            // wire has no level field, so no level is listed.
            // Off: row 2 accepted, no reasoning-token count (the model never reports any). Auto:
            // row 3 accepted but with no reasoning tokens, so it is not evidenced. Budget: 1, 0 and
            // -1 were all accepted (rows 4-6), so the field is ignored and no bound is evidenced.
            .with_effort(qwen_effort(false, false))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `qwen-flash``, probe numbers as in that table, and operator evidence (b) for the limits.
    fn qwen_flash() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 1.99 ACCEPTED; probe 5: 2.00 answered
            // "Temperature should be in [0.0, 2.0)".
            .with_temperature(ParamSupport::Range(0.0, 1.99))
            // Probe 6: top_p 0.5 ACCEPTED: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: both penalties ACCEPTED at 0.5: `-2..=2` is contract-derived.
            .with_frequency_penalty(ParamSupport::Range(-2.0, 2.0))
            .with_presence_penalty(ParamSupport::Range(-2.0, 2.0))
            // Probes 9 and 10: one and five stop sequences ACCEPTED.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // docs https://www.alibabacloud.com/help/en/model-studio/qwen-flash
            // (Model Info, "Context Limits", accessed 2026-10-20): context window 1,000,000,
            // max input 997952, max output 32,768. The listing exposes no limit.
            .with_context_window(1_000_000)
            .with_max_output_tokens(32_768)
            // Probe 1 (the default call) carried no reasoning text.
            .with_reasoning(false)
            // Probes 12 and 13: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### qwen-flash` under `## Qwen` (run
            // 6, 2026-10-22, commit 32ce9dd0), the `enable_thinking` and `thinking_budget` rows.
            // Owner decision 2026-10-22: Qwen ships `enable_thinking` with `thinking_budget`; the
            // wire has no level field, so no level is listed.
            // Off: row 2 accepted, no reasoning-token count. Auto: row 3 accepted, 336 reasoning
            // tokens. Budget: row 4 (1) accepted, row 5 (0) rejected; max 32768 from the
            // vendor-documented section of the probe file (Alibaba Cloud Model Studio "deep
            // thinking", https://www.alibabacloud.com/help/en/model-studio/deep-thinking, accessed
            // 2026-10-22: "Value range 1~32768").
            .with_effort(qwen_effort(true, true))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `qwen-plus-latest``, probe numbers as in that table,
    // and operator evidence (b) for the limits.
    // A moving alias ("This dynamically updated version implements changes without prior
    // notice", docs): the row is true on its `verified_on` date only.
    fn qwen_plus_latest() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 1.99 ACCEPTED; probe 5: 2.00 answered
            // "Temperature should be in [0.0, 2.0)".
            .with_temperature(ParamSupport::Range(0.0, 1.99))
            // Probe 6: top_p 0.5 ACCEPTED: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: both penalties ACCEPTED at 0.5: `-2..=2` is contract-derived.
            .with_frequency_penalty(ParamSupport::Range(-2.0, 2.0))
            .with_presence_penalty(ParamSupport::Range(-2.0, 2.0))
            // Probes 9 and 10: one and five stop sequences ACCEPTED.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // docs https://www.alibabacloud.com/help/en/model-studio/qwen-plus
            // (section "Dynamic Updates"; Model Info, "Context Limits", accessed 2026-10-20):
            // context window 1,000,000, max input 995904, max output 32,768.
            // The listing exposes no limit.
            .with_context_window(1_000_000)
            .with_max_output_tokens(32_768)
            // Probe 1 (the default call) carried no reasoning text.
            .with_reasoning(false)
            // Probes 12 and 13: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### qwen-plus-latest` under `##
            // Qwen` (run 6, 2026-10-22, commit 32ce9dd0), the `enable_thinking` and
            // `thinking_budget` rows.
            // Owner decision 2026-10-22: Qwen ships `enable_thinking` with `thinking_budget`; the
            // wire has no level field, so no level is listed.
            // Off: row 2 accepted, no reasoning-token count. Auto (row 3) and budget 1 (row 4) drew
            // 400 "parameter.enable_thinking only support stream call", so neither is evidenced for
            // this non-streaming call.
            .with_effort(qwen_effort(false, false))
            .with_effort_verified_on("2026-10-22")
    }

    /// The `thinking_budget` upper bound the seed uses: the vendor-documented figure in
    /// `51-EFFORT-PROBE.md`'s `## Vendor-documented bounds and coercions` (Alibaba Cloud Model
    /// Studio "deep thinking", accessed 2026-10-22: "Value range 1~32768"). The page states it for
    /// the console's debugging panel and names no per-model API bound, and the transcript's own
    /// rejection bodies name larger figures (262144, 81920); the lowest figure is seeded so a
    /// budget the seed admits is within every one of them.
    const THINKING_BUDGET_DOCUMENTED_MAX: u32 = 32_768;

    /// A Qwen row's measured effort: no levels (the wire has no level field), `off` as measured,
    /// `auto` only where the auto form was accepted with reasoning tokens, and the budget span
    /// `1..=THINKING_BUDGET_DOCUMENTED_MAX` only where budget 1 was accepted and 0 rejected.
    fn qwen_effort(auto: bool, budget: bool) -> EffortSupport {
        let mut levels = EffortLevels::new([]).with_off(true).with_auto(auto);
        if budget {
            levels = levels.with_budget(BudgetBounds::new(1, THINKING_BUDGET_DOCUMENTED_MAX));
        }
        EffortSupport::Supported(levels)
    }
}
#[cfg(feature = "qwen")]
pub(crate) use qwen_table::QWEN;

#[cfg(feature = "grok")]
mod grok_table {
    use crate::registry::SeededProfile;
    use paladin_ports::output::llm_port::ReasoningEffort::{High, Low, Medium, Minimal, XHigh};
    use paladin_ports::output::model_profile::{
        EffortLevels, EffortSupport, ModelProfile, ParamSupport, StopSupport,
    };

    /// Grok. `grok-4.3`, `grok-4.5` and `grok-4.6` were measured on 2026-10-15
    /// (`50-SEED-PROBE.md`). On 2026-10-20 (`50.1-SEED-PROBE.md`) `grok-4.20-reasoning` and
    /// `grok-4.20-non-reasoning` were measured end to end (run 1), and `grok-4.7` was seeded
    /// under a recorded exception (below). Each id is seeded under the exact id the probe used,
    /// and the lookup is exact-match: the dated `grok-4.20-0309-*` ids that the listing shows and
    /// every other alias of the same model (`grok-4.20`, `grok-4.20-beta`, ...) are NOT covered
    /// and run on the adapter-wide fallback. `grok-build-0.1` and the multi-agent id were not
    /// probed, and the image and video ids are not chat models: none is seeded.
    ///
    /// **`grok-4.7` exception (owner ruling, 2026-10-20).** Its `temperature=2.00` probe failed
    /// at the vendor identically in both runs (`UNREACHABLE: error sending request`); `0.00` and
    /// `0.50` were accepted and `2.01` was a clean 400, so the vendor's 0..2 range is
    /// established. The owner ruled that a reproducible vendor-side failure at the top endpoint,
    /// observed identically in two independent runs, counts as a measured outcome for that one
    /// row, so `grok-4.7` is seeded with a range that stops below 2.00 (`0.0..=1.99`, like the
    /// three rows above). It applies to `grok-4.7` only and changes no other row.
    ///
    /// Common to `grok-4.3`, `grok-4.5` and `grok-4.6`:
    ///
    /// - temperature: `0.00` and `0.50` were accepted and `2.01` was rejected ("Temperature must
    ///   be less than 2 but temperature = 2.01"), but the high-end probe (`2.00`) was UNREACHABLE
    ///   (a transport error, three times), so the upper bound itself was never measured. The
    ///   vendor's own rejection text states the bound is strictly below 2, so the range is
    ///   seeded as `0.0..=1.99`, the largest value under it, the same half-open shape the Qwen
    ///   probe measured at 1.99. Leaving temperature `NotSent` instead would drop a parameter the
    ///   probe showed Grok accepts. Re-running the Grok probe turns the stated bound into a
    ///   measured one.
    /// - `top_p` 0.5 was accepted: `0..=1` is contract-derived.
    /// - both penalties and `stop` (one and five sequences) were rejected ("does not support
    ///   parameter ...").
    ///
    /// The two `grok-4.20-*` aliases differ in one respect from the rows above: their
    /// `temperature=2.00` probe was ACCEPTED, so their range is the measured `0.0..=2.0`.
    /// `grok-4.20-non-reasoning` also accepted one and five stop sequences; the reasoning alias
    /// rejected `stop`. The listing and the docs expose no maximum output for either.
    pub(crate) static GROK: &[SeededProfile] = &[
        SeededProfile {
            model: "grok-4.3",
            verified_on: "2026-10-15",
            build: grok_4_3,
        },
        SeededProfile {
            model: "grok-4.6",
            verified_on: "2026-10-15",
            build: grok_4_6,
        },
        SeededProfile {
            model: "grok-4.5",
            verified_on: "2026-10-15",
            build: grok_4_5,
        },
        SeededProfile {
            model: "grok-4.20-reasoning",
            verified_on: "2026-10-20",
            build: grok_4_20_reasoning,
        },
        SeededProfile {
            model: "grok-4.20-non-reasoning",
            verified_on: "2026-10-20",
            build: grok_4_20_non_reasoning,
        },
        SeededProfile {
            model: "grok-4.7",
            verified_on: "2026-10-20",
            build: grok_4_7,
        },
    ];

    fn grok_4_3() -> ModelProfile {
        ModelProfile::new()
            .with_temperature(ParamSupport::Range(0.0, 1.99))
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            .with_stop_sequences(StopSupport::NotSent)
            // Listing context_length=1000000 (docs "1M", https://docs.x.ai/docs/models,
            // accessed 2026-10-15); no maximum output is documented.
            .with_context_window(1_000_000)
            // The default call returned reasoning text.
            .with_reasoning(true)
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### grok-4.3` under `## Grok` (run
            // 8, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision
            // 2026-10-22: Grok ships the top-level `reasoning_effort` (invalid value drew 400,
            // row 8). Levels: minimal, low, medium, high, xhigh accepted (rows 2-6; 353, 270,
            // 877, 426, 245 reasoning tokens), max rejected 400 (row 7). Auto: the default call
            // (row 1) reported 327 reasoning tokens. Off: no row, and the vendor-documented
            // section says reasoning "cannot be disabled" on its listed models. Coerced: that
            // section names neither this model nor a coercion for it.
            .with_effort(grok_five_levels())
            .with_effort_verified_on("2026-10-22")
    }

    fn grok_4_6() -> ModelProfile {
        ModelProfile::new()
            // The 2026-10-15 basis (`temperature=2.00` UNREACHABLE) is what this range rests on.
            // The 2026-10-20 re-probe differs: run 1 ACCEPTED 2.00 (200), run 2 was UNREACHABLE
            // (`50.1-SEED-PROBE.md`, "Differences found"). The range is left as seeded.
            .with_temperature(ParamSupport::Range(0.0, 1.99))
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            .with_stop_sequences(StopSupport::NotSent)
            // Listing context_length=500000 (docs "500k", https://docs.x.ai/docs/models,
            // accessed 2026-10-15); no maximum output is documented.
            .with_context_window(500_000)
            .with_reasoning(true)
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### grok-4.6` under `## Grok` (run
            // 8, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision
            // 2026-10-22: top-level `reasoning_effort` (invalid value drew 400, row 8). Levels:
            // minimal, low, medium, high, xhigh accepted (rows 2-6; 145, 154, 126, 296, 267
            // reasoning tokens), max rejected 400 (row 7). Auto: default call (row 1), 189
            // reasoning tokens. Off: no row; the docs say reasoning "cannot be disabled". The
            // vendor-documented section lists `xhigh` as available on grok-4.6, so none is coerced.
            .with_effort(grok_five_levels())
            .with_effort_verified_on("2026-10-22")
    }

    fn grok_4_5() -> ModelProfile {
        ModelProfile::new()
            // The 2026-10-15 basis (`temperature=2.00` UNREACHABLE) is what this range rests on.
            // The 2026-10-20 re-probe differs: run 1 answered REJECTED (500) "Internal error
            // during token parsing", run 2 was UNREACHABLE (`50.1-SEED-PROBE.md`, "Differences
            // found"). The range is left as seeded.
            .with_temperature(ParamSupport::Range(0.0, 1.99))
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            .with_stop_sequences(StopSupport::NotSent)
            // Listing context_length=500000 (docs "500k", same source and date).
            .with_context_window(500_000)
            // The default call carried no reasoning text, but the listing declares
            // capabilities.reasoning_effort (default "high"), which says so.
            .with_reasoning(true)
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### grok-4.5` under `## Grok` (run
            // 8, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows, and its
            // vendor-documented section (https://docs.x.ai/docs/guides/reasoning, accessed
            // 2026-10-22). Owner decision 2026-10-22: top-level `reasoning_effort` (invalid value
            // drew 400, row 8). Accepted: minimal, low, medium, high, xhigh (rows 2-6; 133, 128,
            // 132, 126, 120 reasoning tokens); max rejected 400 (row 7). Coerced: the docs say
            // `xhigh` "is available on grok-4.6 and later" and on grok-4.5 is "treated as
            // high", so `xhigh` is listed as coerced and refuses whatever the fallback. Auto:
            // default call (row 1), 130 reasoning tokens. Off: no row; the docs say it "cannot be
            // disabled".
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Minimal, Low, Medium, High])
                    .with_coerced([XHigh])
                    .with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `grok-4.20-reasoning``, probe numbers as in that table. The probe used the alias; the
    // listing row is `grok-4.20-0309-reasoning`, whose `aliases` field names it. Only the alias
    // is seeded: the dated id is a distinct exact-match key and is not covered.
    fn grok_4_20_reasoning() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 2.00 ACCEPTED; probe 5: 2.01 answered
            // "Temperature must be less than 2 but temperature = 2.01".
            .with_temperature(ParamSupport::Range(0.0, 2.0))
            // Probe 6: top_p 0.5 ACCEPTED: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: both penalties answered "Model grok-4.20-reasoning does not
            // support parameter ...".
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: `stop` answered "does not support parameter stop" for one and
            // for five sequences. (Operator evidence (c) documents up to 4 and "not supported
            // by reasoning models"; the measured rejection decides.)
            .with_stop_sequences(StopSupport::NotSent)
            // Listing context_length=1000000. No maximum output is documented (operator
            // evidence (b), https://docs.x.ai/developers/models/grok-4.20-reasoning, accessed
            // 2026-10-20), so none is seeded.
            .with_context_window(1_000_000)
            // Probe 1 (the default call) returned reasoning text.
            .with_reasoning(true)
            // Probes 12 and 13: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### grok-4.20-reasoning` under
            // `## Grok` (run 8, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Every
            // level (minimal..max, rows 2-7) and the invalid value (row 8) drew 400 "Model
            // grok-4.20-reasoning does not support parameter reasoningEffort", so no level is
            // listed; the default call (row 1) reported 351 reasoning tokens, so the model
            // reasons and only `auto` (the default call) is evidenced. Off: no row.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([]).with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `grok-4.20-non-reasoning``, probe numbers as in that table. The probe used the alias; the
    // listing row is `grok-4.20-0309-non-reasoning`. Only the alias is seeded.
    fn grok_4_20_non_reasoning() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 2.00 ACCEPTED; probe 5: 2.01 answered
            // "Temperature must be less than 2 but temperature = 2.01".
            .with_temperature(ParamSupport::Range(0.0, 2.0))
            // Probe 6: top_p 0.5 ACCEPTED: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: both penalties answered "Model grok-4.20-non-reasoning does not
            // support parameter ...".
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: one and five stop sequences ACCEPTED.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing context_length=1000000. No maximum output is documented (operator
            // evidence (b), https://docs.x.ai/developers/models/grok-4.20-non-reasoning,
            // accessed 2026-10-20), so none is seeded.
            .with_context_window(1_000_000)
            // Probe 1 (the default call) carried no reasoning text.
            .with_reasoning(false)
            // Probes 12 and 13: json_object and json_schema ACCEPTED.
            .with_json_object(true)
            .with_json_schema(true)
        // No effort data: `51-EFFORT-PROBE.md` did not probe this alias (the planner excluded
        // it), and the owner's D-02 answer is "unmeasured", so it stays `Unmeasured`.
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, `### Probes: `grok-4.7`` in run 1 and in run
    // 2 (both 2026-10-20, commit 8ad298dd), probe numbers as in those tables, and its listing row.
    //
    // RECORDED EXCEPTION (owner ruling, 2026-10-20, `50.1-PROBE-CANDIDATES.md`, "Owner
    // decisions for plan 50.1-09"): probe 3, `temperature=2.00`, was UNREACHABLE ("error sending
    // request") in BOTH runs, so the temperature upper bound was never measured here. The
    // `temperature=2.00` probe of the sibling rows did NOT fail identically on 2026-10-20:
    // `grok-4.3` was UNREACHABLE in both runs, `grok-4.6` was ACCEPTED (200) in run 1 and
    // UNREACHABLE in run 2, and `grok-4.5` answered REJECTED (500) "Internal error during token
    // parsing" in run 1 and was UNREACHABLE in run 2. The owner ruled that a reproducible
    // vendor-side failure at the top endpoint, observed identically in two independent runs,
    // counts as a measured outcome for that one row, and that this row is seeded anyway. It
    // applies to `grok-4.7` only and changes no other row.
    fn grok_4_7() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 4: temperature 0.00 and 0.50 ACCEPTED in both runs; probe 5: 2.01
            // answered a clean 400 "Temperature must be less than 2 but temperature = 2.01",
            // which establishes the vendor's 0..2 range. 2.00 fails at the vendor, so the range
            // stops at 1.99, the largest value under the stated bound (the shape the Qwen probe
            // measured, and the one the `grok-4.3`, `grok-4.5` and `grok-4.6` rows use). The
            // registry's range type is inclusive, so this is how "below 2.00" is expressed;
            // 1.99 itself was not probed for `grok-4.7`. A caller cannot send 2.00.
            .with_temperature(ParamSupport::Range(0.0, 1.99))
            // Probe 6: top_p 0.5 ACCEPTED: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: both penalties answered "Model grok-4.7 does not support parameter
            // ...".
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probes 9 and 10: `stop` answered "does not support parameter stop" for one and for
            // five sequences.
            .with_stop_sequences(StopSupport::NotSent)
            // Listing context_length=500000. No maximum output is seeded: the docs state "No text
            // output limit" (owner ruling, 2026-10-20), which is no number.
            .with_context_window(500_000)
            // The listing declares capabilities.reasoning_effort (default "high") and the run 2
            // default call returned reasoning text.
            .with_reasoning(true)
            // Probes 12 and 13: json_object and json_schema ACCEPTED in both runs.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### grok-4.7` under `## Grok` (run
            // 8, 2026-10-22, commit 32ce9dd0), the `top_level_effort` rows. Owner decision
            // 2026-10-22: top-level `reasoning_effort` (invalid value drew 400, row 8). Levels:
            // minimal, low, medium, high, xhigh accepted (rows 2-6; 96, 91, 84, 105, 99
            // reasoning tokens), max rejected 400 (row 7). Auto: default call (row 1), 93
            // reasoning tokens. Off: no row; the vendor-documented section says "cannot be
            // disabled". It lists `xhigh` as available on grok-4.7, so none is coerced.
            .with_effort(grok_five_levels())
            .with_effort_verified_on("2026-10-22")
    }

    /// The efforts `grok-4.3`, `grok-4.6` and `grok-4.7` took through the top-level
    /// `reasoning_effort` in the 2026-10-22 probe: the five levels `minimal` to `xhigh`, and
    /// `auto` (the default call, which reported reasoning tokens on each).
    fn grok_five_levels() -> EffortSupport {
        EffortSupport::Supported(
            EffortLevels::new([Minimal, Low, Medium, High, XHigh]).with_auto(true),
        )
    }
}
#[cfg(feature = "grok")]
pub(crate) use grok_table::GROK;

#[cfg(feature = "gemini")]
mod gemini_table {
    use crate::registry::SeededProfile;
    use paladin_ports::output::llm_port::ReasoningEffort::{High, Low, Medium, Minimal};
    use paladin_ports::output::model_profile::{
        EffortLevels, EffortSupport, ModelProfile, ParamSupport, StopSupport,
    };

    /// Gemini. `gemini-3.5-flash-lite`, `gemini-3.5-flash` and `gemini-3.6-flash` were
    /// measured on 2026-10-15 (`50-SEED-PROBE.md`); nine further ids were measured end to end on
    /// 2026-10-20 (`50.1-SEED-PROBE.md`, run 1): `gemini-4-argon`, `gemini-3.8-flash`,
    /// `gemini-3.7-flash`, `gemini-3.1-pro-preview`, `gemini-pro-latest`, `gemini-flash-latest`,
    /// `gemini-flash-lite-latest`, `gemini-3.1-flash-lite` and `gemini-3-flash-preview`. A
    /// `*-latest` id is a moving alias and a `*-preview` id a preview: such a row is true on its
    /// `verified_on` date only. `gemini-2.5-pro`, `gemini-2.5-flash` and `gemini-2.5-flash-lite`
    /// answered the default call 404 ("no longer available to new users"), so nothing was
    /// measured for them and they are not seeded.
    ///
    /// Common to all twelve: temperature `0.00` and `2.00` accepted and `2.01` rejected
    /// ("temperature must be in the range [0.0, 2.0]"); `top_p` 0.5 accepted (`0..=1` is
    /// contract-derived); the `generateContent` wire has no penalty field (probe: NOT
    /// APPLICABLE), so both penalties are `NotSent`; five stop sequences accepted; JSON object
    /// (`responseMimeType`) and JSON schema (`responseSchema`) both accepted; the listing
    /// reports `thinking=true` and an `inputTokenLimit` of 1048576. The `outputTokenLimit` is
    /// 65536 for every id except `gemini-4-argon`, which reports 32768.
    pub(crate) static GEMINI: &[SeededProfile] = &[
        SeededProfile {
            model: "gemini-3.5-flash-lite",
            verified_on: "2026-10-15",
            build: gemini_3_5_flash_lite,
        },
        SeededProfile {
            model: "gemini-3.6-flash",
            verified_on: "2026-10-15",
            build: gemini_3_6_flash,
        },
        SeededProfile {
            model: "gemini-3.5-flash",
            verified_on: "2026-10-15",
            build: gemini_3_5_flash,
        },
        SeededProfile {
            model: "gemini-4-argon",
            verified_on: "2026-10-20",
            build: gemini_4_argon,
        },
        SeededProfile {
            model: "gemini-3.8-flash",
            verified_on: "2026-10-20",
            build: gemini_3_8_flash,
        },
        SeededProfile {
            model: "gemini-3.7-flash",
            verified_on: "2026-10-20",
            build: gemini_3_7_flash,
        },
        SeededProfile {
            model: "gemini-3.1-pro-preview",
            verified_on: "2026-10-20",
            build: gemini_3_1_pro_preview,
        },
        SeededProfile {
            model: "gemini-pro-latest",
            verified_on: "2026-10-20",
            build: gemini_pro_latest,
        },
        SeededProfile {
            model: "gemini-flash-latest",
            verified_on: "2026-10-20",
            build: gemini_flash_latest,
        },
        SeededProfile {
            model: "gemini-flash-lite-latest",
            verified_on: "2026-10-20",
            build: gemini_flash_lite_latest,
        },
        SeededProfile {
            model: "gemini-3.1-flash-lite",
            verified_on: "2026-10-20",
            build: gemini_3_1_flash_lite,
        },
        SeededProfile {
            model: "gemini-3-flash-preview",
            verified_on: "2026-10-20",
            build: gemini_3_flash_preview,
        },
    ];

    fn measured() -> ModelProfile {
        ModelProfile::new()
            .with_temperature(ParamSupport::Range(0.0, 2.0))
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            .with_stop_sequences(StopSupport::Supported { max: None })
            .with_context_window(1_048_576)
            .with_max_output_tokens(65_536)
            .with_reasoning(true)
            .with_json_object(true)
            .with_json_schema(true)
    }

    fn gemini_3_5_flash_lite() -> ModelProfile {
        measured()
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gemini-3.5-flash-lite` under `##
            // Gemini` (run 9, 2026-10-22, commit 32ce9dd0), the `thinking_level` rows. Owner
            // decision 2026-10-22: lowercase `thinkingLevel` is confirmed (invalid value drew 400
            // on 12 of 12; uppercase `HIGH` also accepted, lowercase kept). Levels accepted
            // (minimal=- low=75 medium=209 high=328 reasoning tokens, `-` = no count), including
            // `minimal`. Off: `thinkingBudget` 0 drew 400, so off is not seeded and refuses. Auto:
            // the default call reported no reasoning-token count, so auto is not seeded. Budget:
            // `thinkingBudget` 128 and 1 were accepted and -5 rejected, but no vendor-documented
            // bound is in the probe file (no Gemini 2.5 id was probed), so no budget span is seeded
            // and a budget refuses. No documented coercion.
            .with_effort(EffortSupport::Supported(EffortLevels::new([
                Minimal, Low, Medium, High,
            ])))
            .with_effort_verified_on("2026-10-22")
    }

    fn gemini_3_6_flash() -> ModelProfile {
        measured()
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gemini-3.6-flash` under `##
            // Gemini` (run 9, 2026-10-22, commit 32ce9dd0), the `thinking_level` rows. Owner
            // decision 2026-10-22: lowercase `thinkingLevel` is confirmed (invalid value drew 400
            // on 12 of 12; uppercase `HIGH` also accepted, lowercase kept). Levels accepted
            // (minimal=- low=155 medium=286 high=181 reasoning tokens, `-` = no count), including
            // `minimal`. Off: `thinkingBudget` 0 was accepted (200) with no reasoning-token count.
            // Auto (no `thinkingConfig`, the default call): 165 reasoning tokens. Budget:
            // `thinkingBudget` 128 and 1 were accepted and -5 rejected, but no vendor-documented
            // bound is in the probe file (no Gemini 2.5 id was probed), so no budget span is seeded
            // and a budget refuses. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Minimal, Low, Medium, High])
                    .with_off(true)
                    .with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    fn gemini_3_5_flash() -> ModelProfile {
        measured()
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gemini-3.5-flash` under `##
            // Gemini` (run 9, 2026-10-22, commit 32ce9dd0), the `thinking_level` rows. Owner
            // decision 2026-10-22: lowercase `thinkingLevel` is confirmed (invalid value drew 400
            // on 12 of 12; uppercase `HIGH` also accepted, lowercase kept). Levels accepted
            // (minimal=- low=181 medium=167 high=207 reasoning tokens, `-` = no count), including
            // `minimal`. Off: `thinkingBudget` 0 was accepted (200) with no reasoning-token count.
            // Auto (no `thinkingConfig`, the default call): 234 reasoning tokens. Budget:
            // `thinkingBudget` 128 and 1 were accepted and -5 rejected, but no vendor-documented
            // bound is in the probe file (no Gemini 2.5 id was probed), so no budget span is seeded
            // and a budget refuses. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Minimal, Low, Medium, High])
                    .with_off(true)
                    .with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gemini-4-argon``, probe numbers as in that table, and its listing row.
    fn gemini_4_argon() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 2.00 ACCEPTED; probe 5: 2.01 answered
            // "temperature must be in the range [0.0, 2.0]".
            .with_temperature(ParamSupport::Range(0.0, 2.0))
            // Probe 6: top_p 0.5 accepted: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: NOT APPLICABLE, the generateContent wire has no penalty field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probe 10: five stop sequences accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: inputTokenLimit=1048576, outputTokenLimit=32768.
            .with_context_window(1_048_576)
            .with_max_output_tokens(32_768)
            // Listing: thinking=true.
            .with_reasoning(true)
            // Probes 12 and 13: responseMimeType and responseSchema both accepted.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gemini-4-argon` under `##
            // Gemini` (run 9, 2026-10-22, commit 32ce9dd0), the `thinking_level` rows. Owner
            // decision 2026-10-22: lowercase `thinkingLevel` is confirmed (invalid value drew 400
            // on 12 of 12; uppercase `HIGH` also accepted, lowercase kept). Levels accepted (low=-
            // medium=227 high=415 reasoning tokens, `-` = no count); `minimal` drew 400, so it is
            // not listed. Off: `thinkingBudget` 0 was accepted (200) with no reasoning-token count.
            // Auto (no `thinkingConfig`, the default call): 34 reasoning tokens. Budget:
            // `thinkingBudget` 128 and 1 were accepted and -5 rejected, but no vendor-documented
            // bound is in the probe file (no Gemini 2.5 id was probed), so no budget span is seeded
            // and a budget refuses. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High])
                    .with_off(true)
                    .with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gemini-3.8-flash``, probe numbers as in that table, and its listing row.
    fn gemini_3_8_flash() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 2.00 ACCEPTED; probe 5: 2.01 answered
            // "temperature must be in the range [0.0, 2.0]".
            .with_temperature(ParamSupport::Range(0.0, 2.0))
            // Probe 6: top_p 0.5 accepted: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: NOT APPLICABLE, the generateContent wire has no penalty field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probe 10: five stop sequences accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: inputTokenLimit=1048576, outputTokenLimit=65536.
            .with_context_window(1_048_576)
            .with_max_output_tokens(65_536)
            // Listing: thinking=true.
            .with_reasoning(true)
            // Probes 12 and 13: responseMimeType and responseSchema both accepted.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gemini-3.8-flash` under `##
            // Gemini` (run 9, 2026-10-22, commit 32ce9dd0), the `thinking_level` rows. Owner
            // decision 2026-10-22: lowercase `thinkingLevel` is confirmed (invalid value drew 400
            // on 12 of 12; uppercase `HIGH` also accepted, lowercase kept). Levels accepted (low=34
            // medium=235 high=232 reasoning tokens, `-` = no count); `minimal` drew 400, so it is
            // not listed. Off: `thinkingBudget` 0 was accepted but reported 206 reasoning tokens,
            // so off is not seeded. Auto (no `thinkingConfig`, the default call): 245 reasoning
            // tokens. Budget: `thinkingBudget` 128 and 1 were accepted and -5 rejected, but no
            // vendor-documented bound is in the probe file (no Gemini 2.5 id was probed), so no
            // budget span is seeded and a budget refuses. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High]).with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gemini-3.7-flash``, probe numbers as in that table, and its listing row.
    fn gemini_3_7_flash() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 2.00 ACCEPTED; probe 5: 2.01 answered
            // "temperature must be in the range [0.0, 2.0]".
            .with_temperature(ParamSupport::Range(0.0, 2.0))
            // Probe 6: top_p 0.5 accepted: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: NOT APPLICABLE, the generateContent wire has no penalty field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probe 10: five stop sequences accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: inputTokenLimit=1048576, outputTokenLimit=65536.
            .with_context_window(1_048_576)
            .with_max_output_tokens(65_536)
            // Listing: thinking=true.
            .with_reasoning(true)
            // Probes 12 and 13: responseMimeType and responseSchema both accepted.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gemini-3.7-flash` under `##
            // Gemini` (run 9, 2026-10-22, commit 32ce9dd0), the `thinking_level` rows. Owner
            // decision 2026-10-22: lowercase `thinkingLevel` is confirmed (invalid value drew 400
            // on 12 of 12; uppercase `HIGH` also accepted, lowercase kept). Levels accepted (low=60
            // medium=200 high=324 reasoning tokens, `-` = no count); `minimal` drew 400, so it is
            // not listed. Off: `thinkingBudget` 0 was accepted but reported 48 reasoning tokens, so
            // off is not seeded. Auto (no `thinkingConfig`, the default call): 243 reasoning
            // tokens. Budget: `thinkingBudget` 128 and 1 were accepted and -5 rejected, but no
            // vendor-documented bound is in the probe file (no Gemini 2.5 id was probed), so no
            // budget span is seeded and a budget refuses. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High]).with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gemini-3.1-pro-preview``, probe numbers as in that table, and its listing row.
    // A preview id: its row is true on its `verified_on` date only, because the vendor
    // may change or retire a preview without notice.
    fn gemini_3_1_pro_preview() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 2.00 ACCEPTED; probe 5: 2.01 answered
            // "temperature must be in the range [0.0, 2.0]".
            .with_temperature(ParamSupport::Range(0.0, 2.0))
            // Probe 6: top_p 0.5 accepted: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: NOT APPLICABLE, the generateContent wire has no penalty field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probe 10: five stop sequences accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: inputTokenLimit=1048576, outputTokenLimit=65536.
            .with_context_window(1_048_576)
            .with_max_output_tokens(65_536)
            // Listing: thinking=true.
            .with_reasoning(true)
            // Probes 12 and 13: responseMimeType and responseSchema both accepted.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gemini-3.1-pro-preview` under
            // `## Gemini` (run 9, 2026-10-22, commit 32ce9dd0), the `thinking_level` rows. Owner
            // decision 2026-10-22: lowercase `thinkingLevel` is confirmed (invalid value drew 400
            // on 12 of 12; uppercase `HIGH` also accepted, lowercase kept). Levels accepted
            // (low=322 medium=981 high=498 reasoning tokens, `-` = no count); `minimal` drew 400,
            // so it is not listed. Off: `thinkingBudget` 0 drew 400, so off is not seeded and
            // refuses. Auto (no `thinkingConfig`, the default call): 424 reasoning tokens. Budget:
            // `thinkingBudget` 128 and 1 were accepted and -5 rejected, but no vendor-documented
            // bound is in the probe file (no Gemini 2.5 id was probed), so no budget span is seeded
            // and a budget refuses. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High]).with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gemini-pro-latest``, probe numbers as in that table, and its listing row.
    // A moving alias: its row is true on its `verified_on` date only, because the
    // vendor re-points the alias at a newer model without changing the id.
    fn gemini_pro_latest() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 2.00 ACCEPTED; probe 5: 2.01 answered
            // "temperature must be in the range [0.0, 2.0]".
            .with_temperature(ParamSupport::Range(0.0, 2.0))
            // Probe 6: top_p 0.5 accepted: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: NOT APPLICABLE, the generateContent wire has no penalty field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probe 10: five stop sequences accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: inputTokenLimit=1048576, outputTokenLimit=65536.
            .with_context_window(1_048_576)
            .with_max_output_tokens(65_536)
            // Listing: thinking=true.
            .with_reasoning(true)
            // Probes 12 and 13: responseMimeType and responseSchema both accepted.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gemini-pro-latest` under `##
            // Gemini` (run 9, 2026-10-22, commit 32ce9dd0), the `thinking_level` rows. Owner
            // decision 2026-10-22: lowercase `thinkingLevel` is confirmed (invalid value drew 400
            // on 12 of 12; uppercase `HIGH` also accepted, lowercase kept). Levels accepted
            // (low=355 medium=521 high=406 reasoning tokens, `-` = no count); `minimal` drew 400,
            // so it is not listed. Off: `thinkingBudget` 0 drew 400, so off is not seeded and
            // refuses. Auto (no `thinkingConfig`, the default call): 399 reasoning tokens. Budget:
            // `thinkingBudget` 128 and 1 were accepted and -5 rejected, but no vendor-documented
            // bound is in the probe file (no Gemini 2.5 id was probed), so no budget span is seeded
            // and a budget refuses. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High]).with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gemini-flash-latest``, probe numbers as in that table, and its listing row.
    // A moving alias: its row is true on its `verified_on` date only, because the
    // vendor re-points the alias at a newer model without changing the id.
    fn gemini_flash_latest() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 2.00 ACCEPTED; probe 5: 2.01 answered
            // "temperature must be in the range [0.0, 2.0]".
            .with_temperature(ParamSupport::Range(0.0, 2.0))
            // Probe 6: top_p 0.5 accepted: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: NOT APPLICABLE, the generateContent wire has no penalty field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probe 10: five stop sequences accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: inputTokenLimit=1048576, outputTokenLimit=65536.
            .with_context_window(1_048_576)
            .with_max_output_tokens(65_536)
            // Listing: thinking=true.
            .with_reasoning(true)
            // Probes 12 and 13: responseMimeType and responseSchema both accepted.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gemini-flash-latest` under `##
            // Gemini` (run 9, 2026-10-22, commit 32ce9dd0), the `thinking_level` rows. Owner
            // decision 2026-10-22: lowercase `thinkingLevel` is confirmed (invalid value drew 400
            // on 12 of 12; uppercase `HIGH` also accepted, lowercase kept). Levels accepted
            // (low=188 medium=198 high=259 reasoning tokens, `-` = no count); `minimal` drew 400,
            // so it is not listed. Off: `thinkingBudget` 0 was accepted but reported 109 reasoning
            // tokens, so off is not seeded. Auto (no `thinkingConfig`, the default call): 181
            // reasoning tokens. Budget: `thinkingBudget` 128 and 1 were accepted and -5 rejected,
            // but no vendor-documented bound is in the probe file (no Gemini 2.5 id was probed), so
            // no budget span is seeded and a budget refuses. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, Medium, High]).with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gemini-flash-lite-latest``, probe numbers as in that table, and its listing row.
    // A moving alias: its row is true on its `verified_on` date only, because the
    // vendor re-points the alias at a newer model without changing the id.
    fn gemini_flash_lite_latest() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 2.00 ACCEPTED; probe 5: 2.01 answered
            // "temperature must be in the range [0.0, 2.0]".
            .with_temperature(ParamSupport::Range(0.0, 2.0))
            // Probe 6: top_p 0.5 accepted: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: NOT APPLICABLE, the generateContent wire has no penalty field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probe 10: five stop sequences accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: inputTokenLimit=1048576, outputTokenLimit=65536.
            .with_context_window(1_048_576)
            .with_max_output_tokens(65_536)
            // Listing: thinking=true.
            .with_reasoning(true)
            // Probes 12 and 13: responseMimeType and responseSchema both accepted.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gemini-flash-lite-latest` under
            // `## Gemini` (run 9, 2026-10-22, commit 32ce9dd0), the `thinking_level` rows. Owner
            // decision 2026-10-22: lowercase `thinkingLevel` is confirmed (invalid value drew 400
            // on 12 of 12; uppercase `HIGH` also accepted, lowercase kept). Levels accepted
            // (minimal=- low=163 medium=223 high=217 reasoning tokens, `-` = no count), including
            // `minimal`. Off: `thinkingBudget` 0 drew 400, so off is not seeded and refuses. Auto:
            // the default call reported no reasoning-token count, so auto is not seeded. Budget:
            // `thinkingBudget` 128 and 1 were accepted and -5 rejected, but no vendor-documented
            // bound is in the probe file (no Gemini 2.5 id was probed), so no budget span is seeded
            // and a budget refuses. No documented coercion.
            .with_effort(EffortSupport::Supported(EffortLevels::new([
                Minimal, Low, Medium, High,
            ])))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gemini-3.1-flash-lite``, probe numbers as in that table, and its listing row.
    fn gemini_3_1_flash_lite() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 2.00 ACCEPTED; probe 5: 2.01 answered
            // "temperature must be in the range [0.0, 2.0]".
            .with_temperature(ParamSupport::Range(0.0, 2.0))
            // Probe 6: top_p 0.5 accepted: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: NOT APPLICABLE, the generateContent wire has no penalty field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probe 10: five stop sequences accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: inputTokenLimit=1048576, outputTokenLimit=65536.
            .with_context_window(1_048_576)
            .with_max_output_tokens(65_536)
            // Listing: thinking=true.
            .with_reasoning(true)
            // Probes 12 and 13: responseMimeType and responseSchema both accepted.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gemini-3.1-flash-lite` under `##
            // Gemini` (run 9, 2026-10-22, commit 32ce9dd0), the `thinking_level` rows. Owner
            // decision 2026-10-22: lowercase `thinkingLevel` is confirmed (invalid value drew 400
            // on 12 of 12; uppercase `HIGH` also accepted, lowercase kept). Levels accepted
            // (minimal=- low=143 medium=280 high=370 reasoning tokens, `-` = no count), including
            // `minimal`. Off: `thinkingBudget` 0 was accepted (200) with no reasoning-token count.
            // Auto: the default call reported no reasoning-token count, so auto is not seeded.
            // Budget: `thinkingBudget` 128 and 1 were accepted and -5 rejected, but no vendor-
            // documented bound is in the probe file (no Gemini 2.5 id was probed), so no budget
            // span is seeded and a budget refuses. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Minimal, Low, Medium, High]).with_off(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }

    // Source for the row below: `50.1-SEED-PROBE.md`, run 1 (2026-10-20), `### Probes:
    // `gemini-3-flash-preview``, probe numbers as in that table, and its listing row.
    // A preview id: its row is true on its `verified_on` date only, because the vendor
    // may change or retire a preview without notice.
    fn gemini_3_flash_preview() -> ModelProfile {
        ModelProfile::new()
            // Probes 2 and 3: temperature 0.00 and 2.00 ACCEPTED; probe 5: 2.01 answered
            // "temperature must be in the range [0.0, 2.0]".
            .with_temperature(ParamSupport::Range(0.0, 2.0))
            // Probe 6: top_p 0.5 accepted: `0..=1` is contract-derived.
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probes 7 and 8: NOT APPLICABLE, the generateContent wire has no penalty field.
            .with_frequency_penalty(ParamSupport::NotSent)
            .with_presence_penalty(ParamSupport::NotSent)
            // Probe 10: five stop sequences accepted.
            .with_stop_sequences(StopSupport::Supported { max: None })
            // Listing: inputTokenLimit=1048576, outputTokenLimit=65536.
            .with_context_window(1_048_576)
            .with_max_output_tokens(65_536)
            // Listing: thinking=true.
            .with_reasoning(true)
            // Probes 12 and 13: responseMimeType and responseSchema both accepted.
            .with_json_object(true)
            .with_json_schema(true)
            // Source for the effort data: 51-EFFORT-PROBE.md, `### gemini-3-flash-preview` under
            // `## Gemini` (run 9, 2026-10-22, commit 32ce9dd0), the `thinking_level` rows. Owner
            // decision 2026-10-22: lowercase `thinkingLevel` is confirmed (invalid value drew 400
            // on 12 of 12; uppercase `HIGH` also accepted, lowercase kept). Levels accepted
            // (minimal=- low=236 medium=315 high=288 reasoning tokens, `-` = no count), including
            // `minimal`. Off: `thinkingBudget` 0 was accepted (200) with no reasoning-token count.
            // Auto (no `thinkingConfig`, the default call): 278 reasoning tokens. Budget:
            // `thinkingBudget` 128 and 1 were accepted and -5 rejected, but no vendor-documented
            // bound is in the probe file (no Gemini 2.5 id was probed), so no budget span is seeded
            // and a budget refuses. No documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Minimal, Low, Medium, High])
                    .with_off(true)
                    .with_auto(true),
            ))
            .with_effort_verified_on("2026-10-22")
    }
}
#[cfg(feature = "gemini")]
pub(crate) use gemini_table::GEMINI;

#[cfg(feature = "zai")]
mod zai_table {
    use crate::registry::SeededProfile;
    use paladin_ports::output::llm_port::ReasoningEffort::{
        High, Low, Max, Medium, Minimal, XHigh,
    };
    use paladin_ports::output::model_profile::{
        EffortLevels, EffortSupport, ModelProfile, ParamSupport, StopSupport,
    };

    /// Z.ai. Five models, each measured end to end by the operator live seed probe of
    /// 2026-12-09 (`.planning/phases/65-z-ai-full-provider/65-SEED-PROBE.md`, runs `--probe`
    /// at UTC 21:44:57Z and `--usage` at 21:52:15Z, commit `c2b4ad11`). That transcript is the
    /// table's sole source: nothing here comes from the vendor's documentation, a research note
    /// or memory, and a value the transcript did not observe is not written.
    ///
    /// Two shapes were measured. `glm-5`, `glm-5.1` and `glm-5.2` accepted `temperature` 0.00
    /// and 1.00, rejected 1.01 ("限制数值范围[0,1]", business code 1210) and honoured two and four
    /// stop sequences while rejecting five ("A maximum of 4 stop words is allowed", code 1214).
    /// `glm-5.3` and `glm-5.4` accepted 1.01, so the transcript does not locate their upper
    /// `temperature` bound, and returned EMPTY content for two and four stop sequences, so the
    /// transcript cannot read their stop cap; both are seeded at the conservative reading and
    /// flagged in their rows (owner rulings, plan 65-10 Task 2).
    ///
    /// No context window and no maximum output is seeded: the transcript's models listing
    /// carries only `created`, `object` and `owned_by` for each id, so neither is evidenced.
    /// Effort data comes from the probe's effort run (`65-EFFORT-PROBE.md`, UTC 21:55:19Z, same
    /// commit), and only from the form the adapter's wire can carry: the top-level
    /// `reasoning_effort` field (`ReasoningWire::TopLevelEffort`, owner ruling 3 of plan 65-10).
    /// `glm-5.3` and `glm-5.4` accepted `low`, `high` and `max` and rejected `minimal`, `medium`
    /// and `xhigh` ("This model always engages in thinking and cannot be disabled; please use
    /// low, high, or max"). `glm-5`, `glm-5.1` and `glm-5.2` accepted all six levels. `auto` is
    /// the probe's default call and `thinking: enabled`, both accepted by all five. `off` is not
    /// seeded for any model: `TopLevelEffort` would send `reasoning_effort: "none"`, which the
    /// probe never sent (the `thinking: disabled` form it did send is not this wire's form), and
    /// `glm-5.3` and `glm-5.4` rejected every off form. The effort run never sent
    /// `thinking.effort`, so no `ThinkingObject` level is claimed. The two penalties are
    /// `NotSent` although the probe accepted 0.5 for both: the adapter's request type carries
    /// neither field, so the profile does not admit a value the wire cannot send (this file's
    /// header rule).
    pub(crate) static ZAI: &[SeededProfile] = &[
        // Source: 65-SEED-PROBE.md, run `--probe` (2026-12-09), `glm-5` probe rows 1-15.
        SeededProfile {
            model: "glm-5",
            verified_on: "2026-12-09",
            build: glm_stop_honoured,
        },
        // Source: 65-SEED-PROBE.md, run `--probe` (2026-12-09), `glm-5.1` probe rows 1-15.
        SeededProfile {
            model: "glm-5.1",
            verified_on: "2026-12-09",
            build: glm_stop_honoured,
        },
        // Source: 65-SEED-PROBE.md, run `--probe` (2026-12-09), `glm-5.2` probe rows 1-15.
        SeededProfile {
            model: "glm-5.2",
            verified_on: "2026-12-09",
            build: glm_stop_honoured,
        },
        // Source: 65-SEED-PROBE.md, run `--probe` (2026-12-09), `glm-5.3` probe rows 1-15.
        SeededProfile {
            model: "glm-5.3",
            verified_on: "2026-12-09",
            build: glm_stop_inconclusive,
        },
        // Source: 65-SEED-PROBE.md, run `--probe` (2026-12-09), `glm-5.4` probe rows 1-15.
        SeededProfile {
            model: "glm-5.4",
            verified_on: "2026-12-09",
            build: glm_stop_inconclusive,
        },
    ];

    /// The fields all five models share, exactly as the transcript's rows show them; the two
    /// builders below add what differs.
    fn glm_measured() -> ModelProfile {
        ModelProfile::new()
            // Probe row 6: top_p 0.5 accepted by every model. Contract-derived span, as for every
            // other vendor (the edge was probed at 0.5 only).
            .with_top_p(ParamSupport::Range(0.0, 1.0))
            // Probe rows 7 and 8: both penalties accepted at 0.5, but the adapter's request type
            // carries neither field, so they stay NotSent (ModelProfile::new() default).
            // Probe row 1 returned reasoning text; the `--usage` run reports reasoning tokens
            // inside completion_tokens for all five models.
            .with_reasoning(true)
            // Probe rows 14 and 15: json_object and json_schema both accepted.
            .with_json_object(true)
            .with_json_schema(true)
    }

    /// `glm-5`, `glm-5.1` and `glm-5.2`.
    fn glm_stop_honoured() -> ModelProfile {
        glm_measured()
            // Probe rows 2, 3 and 5: 0.00 and 1.00 accepted, 1.01 rejected (code 1210,
            // "限制数值范围[0,1]").
            .with_temperature(ParamSupport::Range(0.0, 1.0))
            // Probe rows 10 and 11: two and four stop sequences accepted and `stop honoured`;
            // row 12: five rejected (code 1214, "A maximum of 4 stop words is allowed").
            .with_stop_sequences(StopSupport::Supported { max: Some(4) })
            // Source for the effort data: 65-EFFORT-PROBE.md, `### glm-5.2`, `### glm-5.1` and
            // `### glm-5` under `## Z.ai` (2026-12-09, commit c2b4ad11), the `top_level_effort`
            // rows 2-7: `minimal`, `low`, `medium`, `high`, `xhigh` and `max` all answered 200.
            // Auto: row 1 (default) and row 9 (`thinking: enabled`) answered 200 and reasoned.
            // Off is not seeded: `reasoning_effort: "none"` was not probed (owner ruling 3). No
            // budget field on the wire; no documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Minimal, Low, Medium, High, XHigh, Max]).with_auto(true),
            ))
            .with_effort_verified_on("2026-12-09")
    }

    /// `glm-5.3` and `glm-5.4`.
    fn glm_stop_inconclusive() -> ModelProfile {
        glm_measured()
            // Probe rows 2, 3, 4 and 5: 0.00, 0.50, 1.00 AND 1.01 all accepted, so the upper bound
            // is not located by measurement. 1.0 is the highest probed value that was accepted at
            // a declared endpoint (the reading the OpenAI rows use); an owner ruling may widen it.
            .with_temperature(ParamSupport::Range(0.0, 1.0))
            // Probe row 9: one stop sequence accepted. Rows 10 and 11: two and four accepted but
            // the content was EMPTY (`stop inconclusive`), which proves nothing about the cap;
            // row 12: five rejected (code 1214). The stop-cap reading rule gives no count above 1,
            // so 1 is the conservative floor, not a measured cap (owner ruling, plan 65-10).
            .with_stop_sequences(StopSupport::Supported { max: Some(1) })
            // Source for the effort data: 65-EFFORT-PROBE.md, `### glm-5.4` and `### glm-5.3` under
            // `## Z.ai` (2026-12-09, commit c2b4ad11), the `top_level_effort` rows 2-7: `low`,
            // `high` and `max` answered 200; `minimal`, `medium` and `xhigh` answered 400 (code
            // 1210, "This model always engages in thinking and cannot be disabled; please use
            // low, high, or max"). Auto: row 1 (default) and row 9 (`thinking: enabled`) answered
            // 200 and reasoned. Off is not seeded: rows 2 and 8 (`thinking: disabled`) were
            // rejected and `reasoning_effort: "none"` was not probed (owner ruling 3). No budget
            // field on the wire; no documented coercion.
            .with_effort(EffortSupport::Supported(
                EffortLevels::new([Low, High, Max]).with_auto(true),
            ))
            .with_effort_verified_on("2026-12-09")
    }
}
#[cfg(feature = "zai")]
pub(crate) use zai_table::ZAI;

#[cfg(feature = "ollama")]
mod ollama_table {
    use crate::registry::SeededProfile;

    /// Ollama: empty. The 2026-10-15 probe SKIPPED it (`OLLAMA_BASE_URL` was not set, so no local
    /// daemon was configured), and Ollama serves whatever the operator pulled, so there is no
    /// model to seed. Every Ollama model runs on the adapter-wide fallback, visibly unprofiled.
    pub(crate) static OLLAMA: &[SeededProfile] = &[];
}
#[cfg(feature = "ollama")]
pub(crate) use ollama_table::OLLAMA;
