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

use crate::registry::{ModelOverride, OpenAiWire};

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
    /// measured ids are on the Responses wire and every seeded OpenAI id is on chat, so a seed
    /// or list change that moves a model between wires fails loudly.
    #[test]
    fn seeded_ids_are_chat_and_exactly_the_listed_ids_are_responses() {
        let none = BTreeMap::new();
        for row in seeded::OPENAI {
            assert_eq!(
                wire_for(&none, row.model),
                OpenAiWire::Chat,
                "seeded id {} must stay on chat",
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
}
