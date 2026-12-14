//! The operator's reasoning-budget policy: what a request's output cap (`max_tokens`) does when it
//! sits below a floor the operator says a reasoning model needs (Phase 67, REASON-08, D-01..D-05).
//!
//! # Why a floor exists
//!
//! A reasoning model spends part of its output cap on hidden thinking before it writes an answer.
//! A cap that suits a chat model can leave a reasoning model nothing to answer with. Paladin does
//! not know the right number for any deployment, so it ships none: the **operator** states a
//! floor, and a policy says what happens to a request whose cap is below it.
//!
//! # The two settings
//!
//! Both are YAML keys, set per model under `llm.<provider>.models.<id>.` (and, for providers that
//! add one, at provider level under `llm.<provider>.`). Per field, the per-model value wins over
//! the provider-level value, which wins over the default.
//!
//! | Key | Meaning |
//! |-----|---------|
//! | `reasoning_budget_floor` | The smallest output cap, in tokens, the operator accepts for a reasoning model. At least 1. |
//! | `reasoning_budget_policy` | `ignore`, `warn`, `refuse` or `raise`. Unset means `warn`. |
//!
//! # What each policy does
//!
//! A policy acts only when a floor is in force, the model reasons, the request carries an
//! effective cap, and that cap is **below** the floor. A cap exactly equal to the floor is fine.
//!
//! - `ignore`: nothing. The body is sent as it was built, silently.
//! - `warn`: the body is sent unchanged and one `log::warn!` (target `paladin::reasoning`) is
//!   emitted per (model, cap) per adapter instance.
//! - `refuse`: the call fails with [`LlmError::UnsupportedParameter`] before any HTTP request.
//! - `raise`: the cap is lifted to the floor, one `log::warn!` is emitted on **every** raised call
//!   and the response metadata records [`MAX_TOKENS_REQUESTED_METADATA_KEY`] and
//!   [`MAX_TOKENS_EFFECTIVE_METADATA_KEY`].
//!
//! With no floor in force nothing fires under any policy value: the request, the log and the
//! response metadata are exactly what they were before this module existed (D-01). Paladin never
//! compiles in, defaults or recommends a numeric floor.
//!
//! Treasurer admission never reads the per-call cap, so there is no admission-side guard (D-04
//! has no trigger).
// The helpers below are consumed by the provider adapters; without a consuming adapter feature
// the crate-private items are legitimately unused.
#![cfg_attr(
    not(any(
        feature = "kimi",
        feature = "qwen",
        feature = "zai",
        feature = "grok",
        feature = "ollama",
        feature = "openai-compatible",
        feature = "openai",
        feature = "anthropic",
        feature = "deepseek",
        feature = "gemini"
    )),
    allow(dead_code)
)]

use std::collections::HashSet;
use std::fmt;
use std::sync::Mutex;

use paladin_ports::output::llm_port::LlmError;
use paladin_ports::output::model_profile::{EffortSupport, ModelProfile};
use serde::{Deserialize, Serialize};

use crate::sampling::{MAX_TOKENS_EFFECTIVE_METADATA_KEY, MAX_TOKENS_REQUESTED_METADATA_KEY};

/// What happens to a request whose output cap is below the operator's reasoning floor.
///
/// Set through the YAML key `reasoning_budget_policy`. The spelling in YAML is the lower-case
/// variant name, which is also what [`Display`](std::fmt::Display) writes; any other spelling
/// fails at load with an error naming the four valid ones. The default is [`Warn`](Self::Warn),
/// which changes no request bytes.
///
/// # Examples
///
/// ```
/// use paladin_llm::reasoning_budget::ReasoningBudgetPolicy;
///
/// assert_eq!(ReasoningBudgetPolicy::default(), ReasoningBudgetPolicy::Warn);
/// assert_eq!(ReasoningBudgetPolicy::Raise.to_string(), "raise");
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ReasoningBudgetPolicy {
    /// Do nothing; send the request as built.
    Ignore,
    /// Send the request unchanged and log one line per (model, cap) per adapter instance.
    #[default]
    Warn,
    /// Fail the call before any HTTP request.
    Refuse,
    /// Lift the cap to the floor, log every raised call and record both values in the response
    /// metadata.
    Raise,
}

/// Deserializes from the lower-case spelling. Written by hand (not derived) so a misspelling
/// fails with an error naming the valid spellings through every deserializer, including the
/// `config` crate's, whose derived-enum error omits them.
impl<'de> Deserialize<'de> for ReasoningBudgetPolicy {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let text = String::deserialize(deserializer)?;
        match text.as_str() {
            "ignore" => Ok(Self::Ignore),
            "warn" => Ok(Self::Warn),
            "refuse" => Ok(Self::Refuse),
            "raise" => Ok(Self::Raise),
            other => Err(serde::de::Error::unknown_variant(
                other,
                &["ignore", "warn", "refuse", "raise"],
            )),
        }
    }
}

impl fmt::Display for ReasoningBudgetPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Ignore => "ignore",
            Self::Warn => "warn",
            Self::Refuse => "refuse",
            Self::Raise => "raise",
        })
    }
}

/// An operator's reasoning-budget statement: a policy and the floor it guards.
///
/// Paladin ships no floor value. An unset `floor` makes every policy inert (D-01), so a deployment
/// that sets nothing sends exactly the bytes it sent before this setting existed. An unset
/// `policy` resolves to [`ReasoningBudgetPolicy::Warn`].
///
/// # Examples
///
/// ```
/// use paladin_llm::reasoning_budget::{ReasoningBudget, ReasoningBudgetPolicy};
///
/// let budget = ReasoningBudget::new(Some(ReasoningBudgetPolicy::Raise), Some(2048));
/// assert_eq!(budget.floor, Some(2048));
/// assert_eq!(ReasoningBudget::default().floor, None);
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ReasoningBudget {
    /// What to do when the cap is below the floor; `None` leaves the lower level's value (or the
    /// default, `warn`) in force.
    pub policy: Option<ReasoningBudgetPolicy>,
    /// The smallest output cap, in tokens, the operator accepts for a reasoning model; `None`
    /// means no floor, so nothing fires.
    pub floor: Option<u32>,
}

impl ReasoningBudget {
    /// A budget statement with the given policy and floor.
    #[must_use]
    pub fn new(policy: Option<ReasoningBudgetPolicy>, floor: Option<u32>) -> Self {
        Self { policy, floor }
    }
}

/// The settings in force for one request: the effective policy and floor, and the YAML keys that
/// supplied them so a refusal can say which line to change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ResolvedBudget {
    /// The effective policy (`warn` when neither level set one).
    pub policy: ReasoningBudgetPolicy,
    /// The effective floor, `None` when neither level set one.
    pub floor: Option<u32>,
    /// The YAML key that supplied the floor.
    pub floor_key: String,
    /// The YAML key that supplied the policy.
    pub policy_key: String,
}

/// Merge the provider-level and per-model statements, per field: the per-model value wins over
/// the provider-level value, which wins over the default (policy `warn`, no floor).
pub(crate) fn resolve(
    provider: &str,
    model: &str,
    provider_level: ReasoningBudget,
    model_level: ReasoningBudget,
) -> ResolvedBudget {
    let model_key = |field: &str| format!("llm.{provider}.models.{model}.{field}");
    let provider_key = |field: &str| format!("llm.{provider}.{field}");

    let (floor, floor_key) = match (model_level.floor, provider_level.floor) {
        (Some(floor), _) => (Some(floor), model_key("reasoning_budget_floor")),
        (None, Some(floor)) => (Some(floor), provider_key("reasoning_budget_floor")),
        (None, None) => (None, provider_key("reasoning_budget_floor")),
    };
    let (policy, policy_key) = match (model_level.policy, provider_level.policy) {
        (Some(policy), _) => (policy, model_key("reasoning_budget_policy")),
        (None, Some(policy)) => (policy, provider_key("reasoning_budget_policy")),
        (None, None) => (
            ReasoningBudgetPolicy::default(),
            provider_key("reasoning_budget_policy"),
        ),
    };
    ResolvedBudget {
        policy,
        floor,
        floor_key,
        policy_key,
    }
}

/// What [`judge`] decided for one request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BudgetVerdict {
    /// Send the request as built; nothing to record.
    Pass,
    /// Send the request unchanged and log (deduplicated) that the cap is below the floor.
    Warn {
        /// The effective cap the request carries.
        cap: u32,
        /// The floor it is below.
        floor: u32,
    },
    /// Send `effective` in place of `requested` and record both.
    Raise {
        /// The cap the request carried.
        requested: u32,
        /// The floor it was lifted to.
        effective: u32,
    },
}

/// Whether the model counts as a reasoning model for this policy (D-21): its profile says so, or
/// its effort support is `Supported`. Seeded rows are never edited to make this true.
fn reasons(profile: &ModelProfile) -> bool {
    profile.reasoning || matches!(profile.effort, EffortSupport::Supported(..))
}

/// Judge one request's effective output cap against the operator's floor, before anything is sent.
///
/// Fires only when a floor is in force, the model reasons, a cap exists and the cap is strictly
/// below the floor. Judged before `sampling::check_max_tokens`, which then checks whatever cap
/// results against the profile's maximum output.
///
/// # Errors
///
/// [`LlmError::UnsupportedParameter`] (param `max_tokens`) under `refuse`, and under `raise` when
/// the floor is above the profile's `max_output_tokens`.
pub(crate) fn judge(
    resolved: &ResolvedBudget,
    provider: &str,
    model: &str,
    profile: &ModelProfile,
    cap: Option<u32>,
) -> Result<BudgetVerdict, LlmError> {
    let (Some(floor), Some(cap)) = (resolved.floor, cap) else {
        return Ok(BudgetVerdict::Pass);
    };
    if cap >= floor || !reasons(profile) {
        return Ok(BudgetVerdict::Pass);
    }
    match resolved.policy {
        ReasoningBudgetPolicy::Ignore => Ok(BudgetVerdict::Pass),
        ReasoningBudgetPolicy::Warn => Ok(BudgetVerdict::Warn { cap, floor }),
        ReasoningBudgetPolicy::Refuse => Err(LlmError::unsupported_parameter(
            "max_tokens",
            cap.to_string(),
            provider,
            model,
            format!(
                "the effective max_tokens ({cap}) is below the reasoning floor ({floor}) set by \
                 `{}`, and `{}` is `refuse`. Raise max_tokens to at least {floor}, or change \
                 `{}`",
                resolved.floor_key, resolved.policy_key, resolved.floor_key
            ),
        )),
        ReasoningBudgetPolicy::Raise => {
            if let Some(maximum) = profile.max_output_tokens
                && floor > maximum
            {
                return Err(LlmError::unsupported_parameter(
                    "max_tokens",
                    cap.to_string(),
                    provider,
                    model,
                    format!(
                        "the reasoning floor ({floor}) set by `{}` is above this model's maximum \
                         output ({maximum} tokens), so the cap cannot be raised to it. Lower \
                         `{}` to {maximum} or less, or correct the model's max_output_tokens",
                        resolved.floor_key, resolved.floor_key
                    ),
                ));
            }
            Ok(BudgetVerdict::Raise {
                requested: cap,
                effective: floor,
            })
        }
    }
}

/// The cap a request carries after the reasoning-budget policy ran, and what a raise must record.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    not(any(
        feature = "anthropic",
        feature = "deepseek",
        feature = "gemini",
        feature = "kimi",
        feature = "qwen",
        feature = "zai",
        feature = "grok",
        feature = "ollama",
        feature = "openai-compatible"
    )),
    allow(dead_code)
)]
pub(crate) struct AppliedCap {
    /// The effective cap to send; `None` when the request carried none.
    pub cap: Option<u32>,
    /// The cap the request carried, set only when the cap was raised.
    pub requested: Option<String>,
    /// The cap actually sent, set only when the cap was raised.
    pub effective: Option<String>,
}

impl AppliedCap {
    /// A cap the policy left alone: nothing to record.
    #[cfg_attr(
        not(any(
            feature = "anthropic",
            feature = "deepseek",
            feature = "gemini",
            feature = "kimi",
            feature = "qwen",
            feature = "zai",
            feature = "grok",
            feature = "ollama",
            feature = "openai-compatible"
        )),
        allow(dead_code)
    )]
    fn unchanged(cap: Option<u32>) -> Self {
        Self {
            cap,
            requested: None,
            effective: None,
        }
    }
}

/// The most distinct (model, cap) `warn` verdicts one adapter instance remembers. Past it a new
/// pair warns every time instead of being remembered: memory stays bounded and the signal is never
/// lost.
const BUDGET_LOG_CAPACITY: usize = 256;

/// Per-adapter record of the reasoning-budget verdicts already logged.
///
/// `warn` lines are deduplicated per (model, cap); `raise` lines never are, because a raise
/// changes what a call spends and each one must be visible (D-03). One lives on each adapter
/// instance, so a hot loop of identical requests warns once in total.
#[derive(Debug)]
pub(crate) struct BudgetLog {
    warned: Mutex<HashSet<(String, u32)>>,
    capacity: usize,
}

impl Default for BudgetLog {
    fn default() -> Self {
        Self::new()
    }
}

impl BudgetLog {
    /// An empty log with the production capacity.
    pub(crate) fn new() -> Self {
        Self::with_capacity(BUDGET_LOG_CAPACITY)
    }

    /// An empty log remembering at most `capacity` pairs; tests use a small one.
    pub(crate) fn with_capacity(capacity: usize) -> Self {
        Self {
            warned: Mutex::new(HashSet::new()),
            capacity,
        }
    }

    /// Record that a `warn` verdict fired for `model` at `cap` against `floor`.
    ///
    /// Emits one `log::warn!` (target `paladin::reasoning`) the first time this instance sees the
    /// (model, cap) pair and returns whether it warned. Past capacity a new pair is not remembered
    /// and warns on every call. The text names provider, model, two integers and the reasoning-
    /// budget keys only.
    pub(crate) fn record_warn(&self, provider: &str, model: &str, cap: u32, floor: u32) -> bool {
        // A poisoned lock only means another thread panicked while holding it; the set it guards
        // is still a valid set of "already warned" keys, so recover it rather than panic.
        let mut warned = self
            .warned
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        let key = (model.to_string(), cap);
        if warned.contains(&key) {
            return false;
        }
        if warned.len() < self.capacity {
            warned.insert(key);
        }
        log::warn!(
            target: "paladin::reasoning",
            "provider '{provider}' model '{model}': max_tokens {cap} is below the operator's \
             reasoning floor {floor}; the request was sent unchanged because the reasoning-budget \
             policy is `warn`. Set `reasoning_budget_policy` to `raise` or `refuse`, or lower the \
             floor"
        );
        true
    }

    /// Judge `cap` for `model` and act on the verdict: the one seam the direct adapters share.
    ///
    /// `provider_level` is the adapter config's statement and `model_level` the per-model
    /// override's; they are merged per field by [`resolve`]. A `warn` verdict is logged (once per
    /// (model, cap)); a `raise` verdict is logged on every call and returned as the lifted cap
    /// together with the two response-metadata values. Judged before
    /// `sampling::check_max_tokens`, so the effective cap is what that check and the vendor's
    /// minimum see.
    ///
    /// # Errors
    ///
    /// [`LlmError::UnsupportedParameter`] under `refuse`, and under `raise` when the floor is above
    /// the profile's maximum output (see [`judge`]).
    #[cfg_attr(
        not(any(
            feature = "anthropic",
            feature = "deepseek",
            feature = "gemini",
            feature = "kimi",
            feature = "qwen",
            feature = "zai",
            feature = "grok",
            feature = "ollama",
            feature = "openai-compatible"
        )),
        allow(dead_code)
    )]
    pub(crate) fn apply(
        &self,
        provider: &str,
        model: &str,
        provider_level: ReasoningBudget,
        model_level: ReasoningBudget,
        profile: &ModelProfile,
        cap: Option<u32>,
    ) -> Result<AppliedCap, LlmError> {
        let resolved = resolve(provider, model, provider_level, model_level);
        Ok(match judge(&resolved, provider, model, profile, cap)? {
            BudgetVerdict::Pass => AppliedCap::unchanged(cap),
            BudgetVerdict::Warn { cap, floor } => {
                self.record_warn(provider, model, cap, floor);
                AppliedCap::unchanged(Some(cap))
            }
            BudgetVerdict::Raise {
                requested,
                effective,
            } => {
                self.record_raise(provider, model, requested, effective);
                AppliedCap {
                    cap: Some(effective),
                    requested: Some(requested.to_string()),
                    effective: Some(effective.to_string()),
                }
            }
        })
    }

    /// Record that a `raise` verdict lifted `model`'s cap from `requested` to `effective`.
    ///
    /// Emits one `log::warn!` (target `paladin::reasoning`) on every call and returns `true`:
    /// raise lines are never deduplicated (D-03). The text names provider, model, two integers
    /// and the two response-metadata keys only.
    pub(crate) fn record_raise(
        &self,
        provider: &str,
        model: &str,
        requested: u32,
        effective: u32,
    ) -> bool {
        log::warn!(
            target: "paladin::reasoning",
            "provider '{provider}' model '{model}': max_tokens {requested} was raised to \
             {effective}, the operator's reasoning floor, because the reasoning-budget policy is \
             `raise`. Both values are recorded in the response metadata under '{}' and '{}'",
            MAX_TOKENS_REQUESTED_METADATA_KEY,
            MAX_TOKENS_EFFECTIVE_METADATA_KEY,
        );
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use paladin_ports::output::llm_port::ReasoningEffort;
    use paladin_ports::output::model_profile::EffortLevels;

    const PROVIDER: &str = "openai";
    const MODEL: &str = "gpt-4o-mini";

    fn resolved(policy: Option<ReasoningBudgetPolicy>, floor: Option<u32>) -> ResolvedBudget {
        resolve(
            PROVIDER,
            MODEL,
            ReasoningBudget::default(),
            ReasoningBudget::new(policy, floor),
        )
    }

    fn reasoning_flag() -> ModelProfile {
        ModelProfile::new().with_reasoning(true)
    }

    fn effort_only() -> ModelProfile {
        ModelProfile::new().with_effort(EffortSupport::Supported(EffortLevels::new([
            ReasoningEffort::High,
        ])))
    }

    fn plain() -> ModelProfile {
        ModelProfile::new()
    }

    #[test]
    fn verdict_table_over_policy_floor_model_and_cap() {
        use ReasoningBudgetPolicy::{Ignore, Raise, Refuse, Warn};
        let policies = [None, Some(Ignore), Some(Warn), Some(Refuse), Some(Raise)];
        let profiles = [
            ("flag", reasoning_flag(), true),
            ("effort", effort_only(), true),
            ("plain", plain(), false),
        ];
        for policy in policies {
            for (label, profile, model_reasons) in &profiles {
                // No floor: nothing fires, whatever the cap.
                for cap in [None, Some(1), Some(4096)] {
                    let verdict = judge(&resolved(policy, None), PROVIDER, MODEL, profile, cap);
                    assert_eq!(
                        verdict.unwrap(),
                        BudgetVerdict::Pass,
                        "no floor, {policy:?}, {label}, {cap:?}"
                    );
                }
                // No cap: never fires, whatever the floor.
                let verdict = judge(
                    &resolved(policy, Some(2048)),
                    PROVIDER,
                    MODEL,
                    profile,
                    None,
                );
                assert_eq!(verdict.unwrap(), BudgetVerdict::Pass, "no cap, {label}");
                // Cap equal to the floor or above it: does not fire.
                for cap in [2048, 2049, 100_000] {
                    let verdict = judge(
                        &resolved(policy, Some(2048)),
                        PROVIDER,
                        MODEL,
                        profile,
                        Some(cap),
                    );
                    assert_eq!(verdict.unwrap(), BudgetVerdict::Pass, "cap {cap}, {label}");
                }
                // One below the floor: fires per policy, and only for a reasoning model.
                let verdict = judge(
                    &resolved(policy, Some(2048)),
                    PROVIDER,
                    MODEL,
                    profile,
                    Some(2047),
                );
                if !model_reasons {
                    assert_eq!(verdict.unwrap(), BudgetVerdict::Pass, "plain model");
                    continue;
                }
                match policy.unwrap_or_default() {
                    Ignore => assert_eq!(verdict.unwrap(), BudgetVerdict::Pass),
                    Warn => assert_eq!(
                        verdict.unwrap(),
                        BudgetVerdict::Warn {
                            cap: 2047,
                            floor: 2048
                        }
                    ),
                    Refuse => assert!(matches!(
                        verdict,
                        Err(LlmError::UnsupportedParameter { ref param, .. }) if param == "max_tokens"
                    )),
                    Raise => assert_eq!(
                        verdict.unwrap(),
                        BudgetVerdict::Raise {
                            requested: 2047,
                            effective: 2048
                        }
                    ),
                }
            }
        }
    }

    #[test]
    fn a_cap_equal_to_the_floor_does_not_fire_but_one_below_does() {
        let refuse = resolved(Some(ReasoningBudgetPolicy::Refuse), Some(1000));
        let profile = reasoning_flag();
        assert_eq!(
            judge(&refuse, PROVIDER, MODEL, &profile, Some(1000)).unwrap(),
            BudgetVerdict::Pass
        );
        assert!(judge(&refuse, PROVIDER, MODEL, &profile, Some(999)).is_err());
    }

    #[test]
    fn refusal_names_the_model_cap_floor_and_the_key_that_supplied_the_floor() {
        let refuse = resolved(Some(ReasoningBudgetPolicy::Refuse), Some(2048));
        let error = judge(&refuse, PROVIDER, MODEL, &reasoning_flag(), Some(1000)).unwrap_err();
        let text = error.to_string();
        for needle in [
            "max_tokens",
            MODEL,
            "1000",
            "2048",
            "llm.openai.models.gpt-4o-mini.reasoning_budget_floor",
        ] {
            assert!(text.contains(needle), "`{needle}` missing from: {text}");
        }
    }

    #[test]
    fn raise_to_a_floor_above_the_profile_maximum_is_refused_naming_the_floor_and_the_maximum() {
        let raise = resolved(Some(ReasoningBudgetPolicy::Raise), Some(9000));
        let profile = reasoning_flag().with_max_output_tokens(8192);
        let error = judge(&raise, PROVIDER, MODEL, &profile, Some(100)).unwrap_err();
        let text = error.to_string();
        for needle in [
            "9000",
            "8192",
            "llm.openai.models.gpt-4o-mini.reasoning_budget_floor",
        ] {
            assert!(text.contains(needle), "`{needle}` missing from: {text}");
        }
        // A floor exactly at the maximum is reachable.
        let at_max = resolved(Some(ReasoningBudgetPolicy::Raise), Some(8192));
        assert_eq!(
            judge(&at_max, PROVIDER, MODEL, &profile, Some(100)).unwrap(),
            BudgetVerdict::Raise {
                requested: 100,
                effective: 8192
            }
        );
    }

    #[test]
    fn per_field_the_model_wins_over_the_provider_which_wins_over_the_default() {
        let provider_level = ReasoningBudget::new(Some(ReasoningBudgetPolicy::Refuse), Some(4000));

        // Neither level: default policy, no floor.
        let none = resolve(
            PROVIDER,
            MODEL,
            ReasoningBudget::default(),
            ReasoningBudget::default(),
        );
        assert_eq!(none.policy, ReasoningBudgetPolicy::Warn);
        assert_eq!(none.floor, None);

        // Provider level only.
        let only_provider = resolve(PROVIDER, MODEL, provider_level, ReasoningBudget::default());
        assert_eq!(only_provider.policy, ReasoningBudgetPolicy::Refuse);
        assert_eq!(only_provider.floor, Some(4000));
        assert_eq!(only_provider.floor_key, "llm.openai.reasoning_budget_floor");
        assert_eq!(
            only_provider.policy_key,
            "llm.openai.reasoning_budget_policy"
        );

        // Model level overrides the policy only: the floor still comes from the provider.
        let mixed = resolve(
            PROVIDER,
            MODEL,
            provider_level,
            ReasoningBudget::new(Some(ReasoningBudgetPolicy::Ignore), None),
        );
        assert_eq!(mixed.policy, ReasoningBudgetPolicy::Ignore);
        assert_eq!(mixed.floor, Some(4000));
        assert_eq!(mixed.floor_key, "llm.openai.reasoning_budget_floor");
        assert_eq!(
            mixed.policy_key,
            "llm.openai.models.gpt-4o-mini.reasoning_budget_policy"
        );

        // Model level overrides the floor: the key names the model block.
        let model_floor = resolve(
            PROVIDER,
            MODEL,
            provider_level,
            ReasoningBudget::new(None, Some(500)),
        );
        assert_eq!(model_floor.policy, ReasoningBudgetPolicy::Refuse);
        assert_eq!(model_floor.floor, Some(500));
        assert_eq!(
            model_floor.floor_key,
            "llm.openai.models.gpt-4o-mini.reasoning_budget_floor"
        );
    }

    #[test]
    fn concurrent_identical_warn_verdicts_log_once() {
        let log = std::sync::Arc::new(BudgetLog::new());
        let handles: Vec<_> = (0..8)
            .map(|_| {
                let log = std::sync::Arc::clone(&log);
                std::thread::spawn(move || log.record_warn(PROVIDER, MODEL, 100, 2048))
            })
            .collect();
        let logged = handles
            .into_iter()
            .map(|handle| handle.join().unwrap())
            .filter(|logged| *logged)
            .count();
        assert_eq!(logged, 1, "exactly one thread logs the shared verdict");
    }

    #[test]
    fn a_poisoned_warn_set_is_recovered() {
        let log = std::sync::Arc::new(BudgetLog::new());
        let poisoner = std::sync::Arc::clone(&log);
        let _ = std::thread::spawn(move || {
            let _guard = poisoner.warned.lock().unwrap();
            panic!("poison the lock");
        })
        .join();
        assert!(log.record_warn(PROVIDER, MODEL, 100, 2048));
        assert!(!log.record_warn(PROVIDER, MODEL, 100, 2048));
    }

    #[test]
    fn warn_pairs_are_remembered_per_model_and_cap_up_to_capacity_then_log_every_time() {
        let log = BudgetLog::with_capacity(2);
        assert!(log.record_warn(PROVIDER, MODEL, 1, 10));
        assert!(!log.record_warn(PROVIDER, MODEL, 1, 10));
        assert!(log.record_warn(PROVIDER, MODEL, 2, 10));
        assert!(log.record_warn(PROVIDER, "other-model", 1, 10));
        // At capacity: a new pair is not remembered, so it logs on every call.
        assert!(log.record_warn(PROVIDER, MODEL, 3, 10));
        assert!(log.record_warn(PROVIDER, MODEL, 3, 10));
        // Pairs remembered before capacity still deduplicate.
        assert!(!log.record_warn(PROVIDER, MODEL, 1, 10));
    }

    #[test]
    fn apply_returns_the_cap_per_policy_and_records_a_raise_only() {
        use ReasoningBudgetPolicy::{Ignore, Raise, Refuse, Warn};
        let log = BudgetLog::new();
        let profile = reasoning_flag();
        let run = |policy, cap| {
            log.apply(
                PROVIDER,
                MODEL,
                ReasoningBudget::default(),
                ReasoningBudget::new(Some(policy), Some(256)),
                &profile,
                cap,
            )
        };
        for policy in [Ignore, Warn] {
            let applied = run(policy, Some(64)).unwrap();
            assert_eq!(applied, AppliedCap::unchanged(Some(64)), "{policy}");
        }
        assert!(run(Refuse, Some(64)).is_err());
        let raised = run(Raise, Some(64)).unwrap();
        assert_eq!(raised.cap, Some(256));
        assert_eq!(raised.requested.as_deref(), Some("64"));
        assert_eq!(raised.effective.as_deref(), Some("256"));
        // An absent cap never gains one, under any policy.
        for policy in [Ignore, Warn, Refuse, Raise] {
            assert_eq!(run(policy, None).unwrap(), AppliedCap::unchanged(None));
        }
    }

    #[test]
    fn every_raise_logs() {
        let log = BudgetLog::new();
        assert!(log.record_raise(PROVIDER, MODEL, 100, 2048));
        assert!(log.record_raise(PROVIDER, MODEL, 100, 2048));
    }

    #[test]
    fn policy_deserializes_the_four_spellings_and_names_them_on_a_misspelling() {
        for (text, policy) in [
            ("ignore", ReasoningBudgetPolicy::Ignore),
            ("warn", ReasoningBudgetPolicy::Warn),
            ("refuse", ReasoningBudgetPolicy::Refuse),
            ("raise", ReasoningBudgetPolicy::Raise),
        ] {
            let parsed: ReasoningBudgetPolicy =
                serde_json::from_str(&format!("\"{text}\"")).unwrap();
            assert_eq!(parsed, policy);
            assert_eq!(parsed.to_string(), text);
            assert_eq!(
                serde_json::to_string(&parsed).unwrap(),
                format!("\"{text}\"")
            );
        }
        let error = serde_json::from_str::<ReasoningBudgetPolicy>("\"rise\"")
            .unwrap_err()
            .to_string();
        for valid in ["ignore", "warn", "refuse", "raise"] {
            assert!(error.contains(valid), "`{valid}` missing from: {error}");
        }
    }
}
