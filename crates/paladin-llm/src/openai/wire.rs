//! Which OpenAI wire serves a model, and how long a call on it may take (Phase 66).
//!
//! One [`OpenAIAdapter`](super::OpenAIAdapter) speaks two wires: Chat Completions
//! (`/chat/completions`) and Responses (`/responses`). The adapter stays one identity (one
//! `LlmConfig.openai`, one provider name, one Cadence budget); which wire a call travels is a
//! per-model attribute decided here by [`wire_for`].
//!
//! # How the wire is chosen
//!
//! 1. An operator `wire` override under `llm.openai.models.<id>` wins, in either direction.
//! 2. Otherwise exactly the ids in [`RESPONSES_ONLY_MODELS`] use the Responses wire.
//! 3. Every other id uses Chat Completions.
//!
//! Matching is exact string equality and never inspects a model's name: a dated snapshot, an id
//! differing in case and an id with a trailing space are different ids and resolve to chat unless
//! an override names them (D-10).

use std::collections::BTreeMap;
use std::time::Duration;

use crate::registry::{ModelOverride, OpenAiWire};

use super::adapter::OpenAIConfig;

/// The model ids measured to be served only by the Responses wire (D-10).
///
/// Source: `.planning/milestones/v0.11.0-phases/50.1-consumer-surface-readiness/50.1-SEED-PROBE.md`
/// lines 191-192 (run 1, 2026-10-20). `gpt-5.5-pro`, `gpt-5.4-pro` and `gpt-5.2-pro` each
/// answered a default Chat Completions call with HTTP 404 "This is not a chat model and thus not
/// supported in the v1/chat/completions endpoint"; `gpt-5-pro` answered 404 "This model is only
/// supported in v1/responses and not in v1/chat/completions". Nothing is listed from
/// documentation, and no id is matched by suffix or prefix: a model measured later joins this
/// list, and an operator names any other with the `wire` override.
pub(crate) const RESPONSES_ONLY_MODELS: &[&str] =
    &["gpt-5.5-pro", "gpt-5.4-pro", "gpt-5.2-pro", "gpt-5-pro"];

/// The wire that serves `model`: the operator's `wire` override when it sets one, else the
/// Responses wire for exactly the ids in [`RESPONSES_ONLY_MODELS`], else Chat Completions.
///
/// An override entry for the model that leaves `wire` unset, and an empty map, leave the
/// built-in decision unchanged.
pub(crate) fn wire_for(overrides: &BTreeMap<String, ModelOverride>, model: &str) -> OpenAiWire {
    if let Some(wire) = overrides.get(model).and_then(|over| over.wire) {
        return wire;
    }
    if RESPONSES_ONLY_MODELS.contains(&model) {
        OpenAiWire::Responses
    } else {
        OpenAiWire::Chat
    }
}

/// UNMEASURED placeholder (Phase 66 D-02): the shortest per-request timeout, in seconds, a call
/// on the Responses wire gets when the operator set no per-model `timeout_seconds`.
///
/// The value is a guess, not a measurement. A timeout too short loses a possibly-billed call that
/// is never retried (D-03); one too long only waits, and secondary reports put long pro calls at
/// 7-19 minutes. It is pinned by a test, documented as provisional, and warned about once per
/// model on each adapter instance when it applies.
///
/// Owner ruling (2026-12-10, `66-SEED-PROBE.md` `## Owner rulings`, item 1, reply "approve
/// recommendations"): keep 1800 s. The probe's P-13 rows do not support a different number: the
/// longest call anywhere in the run took 30,275 ms (`gpt-5.4-pro`, P-02), and the three long
/// streamed calls completed in 7,478, 6,411 and 5,012 ms having produced only 24 to 44 output
/// tokens, so the probe exercised no long-reasoning call. The value therefore stays unmeasured by
/// a long call, which is why the placeholder label and the pinning test's name are unchanged; an
/// operator who knows their calls sets `llm.openai.models.<id>.timeout_seconds`.
pub(crate) const RESPONSES_DEFAULT_TIMEOUT_SECONDS: u64 = 1800;

/// Where a Responses-wire call's timeout came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TimeoutSource {
    /// The model's own `timeout_seconds` override.
    Override,
    /// [`RESPONSES_DEFAULT_TIMEOUT_SECONDS`], the unmeasured placeholder.
    BuiltInDefault,
    /// The adapter-wide `timeout_seconds`, already at least the built-in default.
    AdapterWide,
}

/// The per-request timeout for a Responses-wire call to `model`, and where it came from.
///
/// The model's `timeout_seconds` override wins outright, even when shorter than the adapter-wide
/// value (the operator asked for it). Without one the call gets the larger of the adapter-wide
/// `timeout_seconds` and [`RESPONSES_DEFAULT_TIMEOUT_SECONDS`], so a Responses call is never
/// bounded more tightly than the chat default it would otherwise have inherited.
pub(crate) fn responses_timeout(config: &OpenAIConfig, model: &str) -> (Duration, TimeoutSource) {
    if let Some(seconds) = config
        .model_overrides
        .get(model)
        .and_then(|over| over.timeout_seconds)
    {
        return (Duration::from_secs(seconds), TimeoutSource::Override);
    }
    if config.timeout_seconds >= RESPONSES_DEFAULT_TIMEOUT_SECONDS {
        (
            Duration::from_secs(config.timeout_seconds),
            TimeoutSource::AdapterWide,
        )
    } else {
        (
            Duration::from_secs(RESPONSES_DEFAULT_TIMEOUT_SECONDS),
            TimeoutSource::BuiltInDefault,
        )
    }
}

/// The per-request timeout a chat-wire model's own `timeout_seconds` override sets, if any.
///
/// `None` leaves the request exactly as it was: the client-wide timeout applies and the request
/// carries no per-request timeout.
pub(crate) fn chat_timeout_override(config: &OpenAIConfig, model: &str) -> Option<Duration> {
    config
        .model_overrides
        .get(model)
        .and_then(|over| over.timeout_seconds)
        .map(Duration::from_secs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::seeded;

    fn with_wire(model: &str, wire: Option<OpenAiWire>) -> BTreeMap<String, ModelOverride> {
        let over = ModelOverride {
            wire,
            ..ModelOverride::default()
        };
        BTreeMap::from([(model.to_string(), over)])
    }

    /// The invariant test of the assumption-delta decision: with no overrides exactly the four
    /// listed ids are on the Responses wire and every other seeded OpenAI id is on chat. The
    /// list decides the wire, never the seeded table: seeding a pro id (66-SEED-PROBE.md,
    /// 2026-12-10) must not move it onto chat, and a seed or list change that moves a model
    /// between wires fails loudly.
    #[test]
    fn seeded_ids_are_chat_and_exactly_the_listed_ids_are_responses() {
        let none = BTreeMap::new();
        for row in seeded::OPENAI {
            let want = if RESPONSES_ONLY_MODELS.contains(&row.model) {
                OpenAiWire::Responses
            } else {
                OpenAiWire::Chat
            };
            assert_eq!(
                wire_for(&none, row.model),
                want,
                "seeded id {} is on the wrong wire",
                row.model
            );
        }
        for id in ["gpt-5.5-pro", "gpt-5.4-pro", "gpt-5.2-pro", "gpt-5-pro"] {
            assert_eq!(wire_for(&none, id), OpenAiWire::Responses, "{id}");
        }
        assert_eq!(RESPONSES_ONLY_MODELS.len(), 4);
    }

    #[test]
    fn an_operator_override_wins_in_either_direction() {
        assert_eq!(
            wire_for(&with_wire("gpt-4o", Some(OpenAiWire::Responses)), "gpt-4o"),
            OpenAiWire::Responses
        );
        assert_eq!(
            wire_for(
                &with_wire("gpt-5.5-pro", Some(OpenAiWire::Chat)),
                "gpt-5.5-pro"
            ),
            OpenAiWire::Chat
        );
        // An override naming an unlisted, otherwise unknown id also routes it.
        assert_eq!(
            wire_for(
                &with_wire("my-future-model", Some(OpenAiWire::Responses)),
                "my-future-model"
            ),
            OpenAiWire::Responses
        );
    }

    /// RESP-01 adjacency edge: matching is exact, never by name shape.
    #[test]
    fn matching_is_exact_a_snapshot_a_case_change_and_a_trailing_space_are_chat() {
        let none = BTreeMap::new();
        for id in [
            "gpt-5.5-pro-2026-04-23",
            "GPT-5.5-PRO",
            "gpt-5.5-Pro",
            "gpt-5.5-pro ",
            " gpt-5.5-pro",
            "gpt-5.5",
            "gpt-5.5-pro-preview",
            "o3-pro",
        ] {
            assert_eq!(wire_for(&none, id), OpenAiWire::Chat, "{id:?}");
        }
        // Unless an override names them.
        let over = with_wire("gpt-5.5-pro-2026-04-23", Some(OpenAiWire::Responses));
        assert_eq!(
            wire_for(&over, "gpt-5.5-pro-2026-04-23"),
            OpenAiWire::Responses
        );
    }

    /// RESP-01 empty edge: an empty map, and an entry that leaves `wire` unset, change nothing.
    #[test]
    fn an_empty_map_or_an_unset_wire_leaves_the_built_in_decision() {
        let empty = BTreeMap::new();
        let unset = with_wire("gpt-5.5-pro", None);
        assert_eq!(wire_for(&empty, "gpt-5.5-pro"), OpenAiWire::Responses);
        assert_eq!(wire_for(&unset, "gpt-5.5-pro"), OpenAiWire::Responses);
        let unset_chat = with_wire("gpt-4o", None);
        assert_eq!(wire_for(&unset_chat, "gpt-4o"), OpenAiWire::Chat);
    }

    #[test]
    fn responses_default_timeout_is_the_unmeasured_d02_placeholder() {
        assert_eq!(RESPONSES_DEFAULT_TIMEOUT_SECONDS, 1800);
    }

    fn config(adapter_wide: u64, over: Option<u64>) -> OpenAIConfig {
        let mut config = OpenAIConfig::new("k".to_string(), "gpt-5.5-pro".to_string());
        config.timeout_seconds = adapter_wide;
        if let Some(seconds) = over {
            let entry = ModelOverride {
                timeout_seconds: Some(seconds),
                ..ModelOverride::default()
            };
            config
                .model_overrides
                .insert("gpt-5.5-pro".to_string(), entry);
        }
        config
    }

    #[test]
    fn responses_timeout_table() {
        // The override wins even when smaller than the adapter-wide value.
        assert_eq!(
            responses_timeout(&config(300, Some(60)), "gpt-5.5-pro"),
            (Duration::from_secs(60), TimeoutSource::Override)
        );
        assert_eq!(
            responses_timeout(&config(3600, Some(60)), "gpt-5.5-pro"),
            (Duration::from_secs(60), TimeoutSource::Override)
        );
        // No override, adapter-wide 300: the built-in 1800.
        assert_eq!(
            responses_timeout(&config(300, None), "gpt-5.5-pro"),
            (Duration::from_secs(1800), TimeoutSource::BuiltInDefault)
        );
        // No override, adapter-wide 3600: never shorter than the adapter-wide value.
        assert_eq!(
            responses_timeout(&config(3600, None), "gpt-5.5-pro"),
            (Duration::from_secs(3600), TimeoutSource::AdapterWide)
        );
        // Exactly the placeholder is the adapter-wide value, not the built-in.
        assert_eq!(
            responses_timeout(&config(1800, None), "gpt-5.5-pro"),
            (Duration::from_secs(1800), TimeoutSource::AdapterWide)
        );
        // An override for another model does not apply.
        assert_eq!(
            responses_timeout(&config(300, Some(60)), "gpt-5.4-pro"),
            (Duration::from_secs(1800), TimeoutSource::BuiltInDefault)
        );
    }

    #[test]
    fn chat_timeout_override_is_none_without_an_override() {
        assert_eq!(
            chat_timeout_override(&config(300, None), "gpt-5.5-pro"),
            None
        );
        assert_eq!(
            chat_timeout_override(&config(300, Some(7)), "gpt-5.5-pro"),
            Some(Duration::from_secs(7))
        );
    }
}
