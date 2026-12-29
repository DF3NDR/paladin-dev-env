//! `AgentRuntimeConfig` -- the single X-09 config home for every built-in
//! execution middleware Phase 26 ships (Doc 05, D-10).
//!
//! Mirrors [`crate::config::node_cache::NodeCacheConfig`]'s shape
//! field-for-field (`Default` + `validate()` + `EnvOverridable`). Every one
//! of the twelve sub-structs below defaults to `enabled: false` (or, where a
//! section names a *policy* rather than a feature, to today's-behavior
//! value -- see [`ToolErrorConfig`]), so a v0.9 `config.yml` with no
//! `agent_runtime:` section boots v0.10 with **identical behavior**: X-09's
//! "new subsystems are disabled by default" requirement, asserted by
//! `tests::default_agent_runtime_config_is_inert` and backed at the
//! `Settings` boundary by MIGRATION §9.5's obligation.
//!
//! Scalar fields on each sub-struct are env-overridable under
//! `APP_AGENT_RUNTIME_<SECTION>_<FIELD>` (upper snake-case), mirroring
//! [`crate::config::env_utils`]. Regex rule lists ([`GuardrailConfig::rules`]),
//! per-tool maps ([`ToolCallLimitConfig::per_tool`], [`ToolErrorConfig::per_tool`])
//! and model context tables ([`HistoryTrimmerConfig::model_context_limits`])
//! are **config-file only** -- there is deliberately no environment-variable
//! form for a collection-shaped field, and `tests::env_overrides_apply_to_scalar_fields_only`
//! pins that no such variable has any effect.
//!
//! No field in this tree is secret-shaped: [`ModelFallbackConfig`] names
//! providers only (`providers: Vec<String>`, e.g. `"openai"`) or provider and model
//! pairs (`steps: Vec<`[`FallbackStepConfig`]`>`), never a
//! credential -- those keep coming from
//! `paladin_llm::provider_factory::LlmProviderFactory`'s existing
//! env/config path (D-12, D-41). Because nothing here can hold a secret,
//! this module deliberately does **not** apply the hand-written `Debug`
//! convention [`crate::config::node_cache::NodeCacheConfig`] uses for its
//! `redis_password` field -- every type below derives `Debug` plainly, and
//! `tests::config_carries_no_secret_shaped_field` pins the absence of any
//! key/secret/token/password-shaped field.
//!
//! `PaladinConfig` (`paladin_config.rs:44`, pre-existing, pub fields,
//! `Default`, builder) is **not** touched by this module or by any plan in
//! this phase (D-10, D-34, X-03).
//!
//! # A note on `build_chain`
//!
//! A facade helper `AgentRuntimeConfig::build_chain(&self, deps) ->
//! Result<Vec<Arc<dyn ExecutionMiddleware>>, ..>` will assemble every
//! enabled section into one ordered middleware chain once every built-in
//! middleware exists (landing in plan 26-20, after the other ten plans that
//! consume the sub-structs below). That function's **documented, fixed
//! assembly order** is recorded here now, in this module's rustdoc, so it
//! has exactly one written home rather than being re-derived when the
//! function is finally written:
//!
//! ```text
//! limits -> guardrail -> trimmer/summarizer -> recall -> protocol -> resilience
//! ```
//!
//! That is: [`ModelCallLimitConfig`] and [`TokenBudgetConfig`] and
//! [`ToolCallLimitConfig`] first, then [`GuardrailConfig`], then
//! [`HistoryTrimmerConfig`] and [`SummarizationConfig`], then
//! [`VaultRecallConfig`], then the tool-call protocol middleware (built in
//! plan 26-19, no config sub-struct of its own), and finally
//! [`ModelRetryConfig`] / [`ModelFallbackConfig`] last.
//!
//! `model_fallback` has two spellings of one chain. `providers` sends every hop the request's own
//! model. `steps: [{provider, model}]` (Phase 50, D-15) sends each hop its own model and builds
//! each hop from the operator's `llm.<provider>` block through
//! `LlmProviderFactory::create_from_config` against [`AgentRuntimeDeps::llm_config`]; it is what
//! an Anthropic then Kimi chain needs, since `claude-*` is not a Moonshot model. They are mutually
//! exclusive (a validation error naming both keys), and a `providers`-only config builds exactly
//! as before. There is no environment variable for `steps`.
//!
//! The resilience section is paced by default (PACE-02, D-03): when
//! [`AgentRuntimeDeps::cadence`] is `Some` -- and [`AgentRuntimeDeps::default`] makes it
//! `Some`, over an in-process gate -- the `model_fallback` chain is built with
//! [`ModelFallbackMiddleware::paced`], so a provider `429` on a hop is retried on the same
//! provider after its gate, for up to `treasurer.cadence.fallback_pace_budget_secs`, before the
//! chain hops. A 5xx, timeout or network error still hops at once. Set
//! [`AgentRuntimeDeps::cadence`] to `None` for the plain hop-on-error chain.

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use paladin_core::platform::container::aegis::{RetryPolicy, RetryPredicate};
use paladin_llm::cadence::CadenceWiring;
use paladin_llm::config::llm::LlmConfig;
use paladin_llm::fallback::{FallbackChainError, FallbackStep};
use paladin_llm::provider_factory::LlmProviderFactory;
use paladin_ports::output::arsenal_port::ArsenalPort;
use paladin_ports::output::garrison_port::GarrisonPort;
use paladin_ports::output::llm_port::LlmPort;
use paladin_ports::output::token_counter_port::TokenCounterPort;
use paladin_ports::output::vault_port::VaultPort;
use paladin_storage::cadence::InMemoryCadence;

use crate::application::services::paladin::middleware::{
    ExecutionMiddleware, Guardrail, HistoryTrimmer, ModelCallLimit, ModelFallbackMiddleware,
    ModelRetryMiddleware, SummarizationMiddleware, TokenBudget, ToolCallLimit,
    VaultRecallMiddleware,
};
use crate::config::env_utils::{EnvLookup, EnvOverridable, process_env, read_env_from};
use crate::config::treasurer::CadenceConfig;

/// The single X-09 config home for every built-in execution middleware
/// (D-10). See the module-level documentation for the disabled-by-default
/// contract, the env-override scope and the deliberately-omitted `Debug`
/// redaction convention.
///
/// # Examples
///
/// ```
/// use paladin::config::agent_runtime::AgentRuntimeConfig;
///
/// let config = AgentRuntimeConfig::default();
/// assert!(!config.model_call_limit.enabled);
/// assert!(!config.token_budget.enabled);
/// assert!(config.validate().is_ok());
/// ```
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AgentRuntimeConfig {
    /// Caps the number of model calls the reasoning loop makes (D-08).
    #[serde(default)]
    pub model_call_limit: ModelCallLimitConfig,
    /// Caps the accumulated `total_tokens` a run may spend (D-08).
    #[serde(default)]
    pub token_budget: TokenBudgetConfig,
    /// Caps the number of tool (Armament/handoff) calls a run may make,
    /// overall and per named tool (D-08).
    #[serde(default)]
    pub tool_call_limit: ToolCallLimitConfig,
    /// Screens prompt and/or response text against a rule set (D-09).
    #[serde(default)]
    pub guardrail: GuardrailConfig,
    /// Bounds how much conversation history is kept in the assembled
    /// prompt (D-14, D-15).
    #[serde(default)]
    pub history_trimmer: HistoryTrimmerConfig,
    /// Compacts old history into a Garrison summary entry once a threshold
    /// is crossed (D-16).
    #[serde(default)]
    pub summarization: SummarizationConfig,
    /// Recalls long-term Vault memories into the prompt on the first loop
    /// iteration, best-effort (D-25).
    #[serde(default)]
    pub vault_recall: VaultRecallConfig,
    /// Retries a failed model call according to a policy mirroring
    /// [`paladin_core::platform::container::aegis::RetryPolicy`] (D-12).
    #[serde(default)]
    pub model_retry: ModelRetryConfig,
    /// Falls back across a named provider chain on a transient model
    /// failure (D-12).
    #[serde(default)]
    pub model_fallback: ModelFallbackConfig,
    /// Governs whether a failed tool call is fed back to the model or
    /// fails the run (D-33, D-34).
    #[serde(default)]
    pub tool_errors: ToolErrorConfig,
    /// Bounds the structured-output repair loop's retry count (D-26).
    #[serde(default)]
    pub structured: StructuredOutputConfig,
    /// Whether the built-in `vault_get`/`vault_put` Armaments are wired
    /// into a run's arsenal (D-22).
    #[serde(default)]
    pub vault_tools: VaultToolsConfig,
}

// `#[derive(Default)]` here (unlike `NodeCacheConfig`'s and
// `WaypointStoreConfig`'s hand-written `Default`, which pick non-default
// literal values such as a hostname or a key prefix): every field's
// disabled-by-default value already *is* that field's own type's
// `Default::default()`, so a derived impl and a hand-written one produce an
// identical, compiler-verified result -- clippy's `derivable_impls` lint
// enforces this. The disabled-by-default contract still lives in each
// sub-struct's own hand-written `Default` (see e.g. `ModelCallLimitConfig`
// below), colocated with its `validate()`.
impl AgentRuntimeConfig {
    /// Validates every sub-struct's own invariants. Never clamps, never
    /// panics -- each sub-struct's `validate()` returns a typed error
    /// naming the offending field (X-06, X-09).
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin::config::agent_runtime::{AgentRuntimeConfig, ModelCallLimitConfig};
    ///
    /// let mut config = AgentRuntimeConfig::default();
    /// assert!(config.validate().is_ok());
    ///
    /// config.model_call_limit = ModelCallLimitConfig {
    ///     enabled: true,
    ///     max_calls: 0,
    /// };
    /// assert!(config.validate().is_err());
    /// ```
    pub fn validate(&self) -> Result<(), String> {
        self.model_call_limit.validate()?;
        self.token_budget.validate()?;
        self.tool_call_limit.validate()?;
        self.guardrail.validate()?;
        self.history_trimmer.validate()?;
        self.summarization.validate()?;
        self.vault_recall.validate()?;
        self.model_retry.validate()?;
        self.model_fallback.validate()?;
        self.tool_errors.validate()?;
        self.structured.validate()?;
        self.vault_tools.validate()?;
        Ok(())
    }
}

impl EnvOverridable for AgentRuntimeConfig {
    fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) {
        self.model_call_limit.apply_env_overrides_from(env);
        self.token_budget.apply_env_overrides_from(env);
        self.tool_call_limit.apply_env_overrides_from(env);
        self.guardrail.apply_env_overrides_from(env);
        self.history_trimmer.apply_env_overrides_from(env);
        self.summarization.apply_env_overrides_from(env);
        self.vault_recall.apply_env_overrides_from(env);
        self.model_retry.apply_env_overrides_from(env);
        self.model_fallback.apply_env_overrides_from(env);
        self.tool_errors.apply_env_overrides_from(env);
        self.structured.apply_env_overrides_from(env);
        self.vault_tools.apply_env_overrides_from(env);
    }
}

// ── build_chain: the configuration path (plan 26-20, D-10) ─────────────────

/// The dependencies [`AgentRuntimeConfig::build_chain`] needs to construct
/// the sections a caller has enabled -- "a caller supplies only what their
/// enabled sections need" (D-10). Every field defaults to the inert /
/// today's-behavior value, mirroring [`AgentRuntimeConfig::default`]'s own
/// contract: [`AgentRuntimeDeps::default()`] plus a fully-disabled
/// `AgentRuntimeConfig` builds an empty chain, never an error.
///
/// # Deviation from the plan's literal dependency list (Rule 2)
///
/// The plan's own action text names four dependencies: the
/// [`LlmProviderFactory`], a token counter, an optional vault, and an
/// optional arsenal. Two more are structurally required and are added here,
/// mirroring the identical, already-precedented deviations in plans 26-11
/// and 26-15 (`HistoryTrimmer::new` and `SummarizationMiddleware::new` both
/// needed a `service_llm_port: Arc<dyn LlmPort>` beyond their own plans'
/// literal constructor text, and `SummarizationMiddleware::new` also needed
/// a `garrison: Arc<dyn GarrisonPort>`):
///
/// - [`Self::llm_port`] -- [`HistoryTrimmer::new`] and
///   [`SummarizationMiddleware::new`] both require the service's own
///   [`LlmPort`] (D-14's "the service port's `get_capabilities()`", D-16's
///   "defaults to the service port"); nothing else in this struct names
///   which port that is.
/// - [`Self::garrison`] -- [`SummarizationMiddleware::new`] requires a
///   [`GarrisonPort`] to `remember()` the resulting summary (D-16); no
///   other field carries one.
///
/// [`Self::vault`]'s presence is likewise not consumed to CONSTRUCT
/// [`VaultRecallMiddleware`] (its `new` takes only a [`VaultRecallConfig`]
/// -- the middleware reads a run's actual grant from
/// [`crate::application::services::paladin::middleware::ModelCallContext::vault`]
/// at runtime, installed at the SERVICE level via
/// [`crate::application::services::paladin::paladin_execution_service::PaladinExecutionService::with_vault`]).
/// Its presence here is instead a `build_chain`-time acknowledgement that
/// the vault is actually wired: enabling `vault_recall` while `deps.vault`
/// is `None` is caught as [`AgentRuntimeConfigError::BuildFailed`] rather
/// than silently installing a middleware that can only ever be a no-op for
/// every run on that service (T-26-64).
pub struct AgentRuntimeDeps {
    /// Resolves [`ModelFallbackConfig::providers`] names into ports (D-12).
    pub llm_provider_factory: LlmProviderFactory,
    /// Feeds [`HistoryTrimmer`]/[`SummarizationMiddleware`]'s token
    /// counting (D-13). Defaults to
    /// [`paladin_memory::token_counter::HeuristicTokenCounter`] -- the
    /// same ungated default [`crate::application::services::paladin::paladin_execution_service::PaladinExecutionService`]
    /// itself uses.
    pub token_counter: Arc<dyn TokenCounterPort>,
    /// The service's own [`LlmPort`] -- see the deviation note above.
    /// Required by `history_trimmer` and `summarization`; `None` while
    /// either is enabled is a typed error, not a silent skip.
    pub llm_port: Option<Arc<dyn LlmPort>>,
    /// Where [`SummarizationMiddleware`] remembers its resulting summary
    /// (D-16). Required by `summarization`; see the deviation note above.
    pub garrison: Option<Arc<dyn GarrisonPort>>,
    /// A distinct summarizer port/model, if different from
    /// [`Self::llm_port`] (D-16's "defaults to the service port" clause).
    pub summarizer_override: Option<Arc<dyn LlmPort>>,
    /// The Vault store `vault_recall` needs WIRED (not constructed from --
    /// see the deviation note above) for its installed middleware to ever
    /// do anything.
    pub vault: Option<Arc<dyn VaultPort>>,
    /// An executable arsenal, reserved for a future config-driven section.
    /// Not consumed by any built-in `build_chain` assembles today -- the
    /// tool-call protocol middleware (D-36) is dependency-injected by a
    /// preset like [`crate::presets::reasoning_agent`], not config-driven,
    /// since it has no [`AgentRuntimeConfig`] sub-struct of its own.
    pub arsenal: Option<Arc<dyn ArsenalPort>>,
    /// Paces every hop of a config-built `model_fallback` chain (PACE-02, D-03): a provider `429`
    /// is retried on the same provider after its gate, for up to the wiring's
    /// `fallback_pace_budget`, before the chain hops. A 5xx, timeout or network error still hops
    /// at once.
    ///
    /// [`Default`] carries an in-process wiring built from `treasurer.cadence`'s own defaults, so
    /// a chain built from configuration is paced unless the caller opts out by setting `None`.
    /// Pass the server's shared wiring instead to share pacing state with the other ports in the
    /// process; this field changes nothing while `model_fallback` is disabled.
    pub cadence: Option<CadenceWiring>,
    /// The operator's `llm:` section, used to build the hops of an
    /// `agent_runtime.model_fallback.steps` chain (D-15, RESEARCH Open Question 7): each step's
    /// provider and model go through `LlmProviderFactory::create_from_config` against this
    /// value, so a step is built from the same `llm.<provider>` block an agent of that provider
    /// is. `None` behaves as an empty `llm:` section: every credential then comes from the
    /// provider's environment variable, exactly as for the `providers` list.
    ///
    /// [`Default`] is `None`. This field changes nothing while `model_fallback` is disabled or
    /// names `providers` only.
    pub llm_config: Option<LlmConfig>,
}

/// The in-process pacing wiring [`AgentRuntimeDeps::default`] carries: `treasurer.cadence`'s
/// defaults over an [`InMemoryCadence`]. `None` only if those defaults somehow failed
/// validation (a unit test proves they do not), in which case the chain is simply not paced.
///
/// Built here from the config value types rather than through `crate::infrastructure`: the
/// configuration layer does not import infrastructure composition.
fn default_cadence() -> Option<CadenceWiring> {
    let config = CadenceConfig::default();
    let policy = config.policy().ok()?;
    Some(CadenceWiring::new(
        Arc::new(InMemoryCadence::new(policy)),
        config.settings(),
    ))
}

/// The fallback middleware for `providers`: paced over `cadence` when it is present (PACE-02,
/// D-03), otherwise the plain hop-on-error chain.
fn fallback_middleware(
    providers: Vec<Arc<dyn LlmPort>>,
    cadence: Option<&CadenceWiring>,
) -> Result<ModelFallbackMiddleware, FallbackChainError> {
    match cadence {
        Some(wiring) => ModelFallbackMiddleware::paced(providers, wiring),
        None => ModelFallbackMiddleware::new(providers),
    }
}

/// The fallback middleware for `steps`, each hop sent its own model (D-15): paced over `cadence`
/// when it is present, otherwise the plain hop-on-error chain.
fn fallback_middleware_from_steps(
    steps: Vec<FallbackStep>,
    cadence: Option<&CadenceWiring>,
) -> Result<ModelFallbackMiddleware, FallbackChainError> {
    match cadence {
        Some(wiring) => ModelFallbackMiddleware::paced_steps(steps, wiring),
        None => ModelFallbackMiddleware::from_steps(steps),
    }
}

impl Default for AgentRuntimeDeps {
    fn default() -> Self {
        Self {
            llm_provider_factory: LlmProviderFactory,
            token_counter: Arc::new(paladin_memory::token_counter::HeuristicTokenCounter),
            llm_port: None,
            garrison: None,
            summarizer_override: None,
            vault: None,
            arsenal: None,
            cadence: default_cadence(),
            llm_config: None,
        }
    }
}

impl AgentRuntimeConfig {
    /// Assembles every ENABLED section into one ordered middleware chain,
    /// in the documented fixed order this struct's own module docs record:
    /// limits → guardrail → trimmer/summarizer → recall → resilience (D-10).
    ///
    /// The tool-call protocol middleware's documented "protocol" position
    /// (D-36) is intentionally not constructed here: it has no
    /// `AgentRuntimeConfig` sub-struct (nothing to enable), and installing
    /// it requires an executable arsenal a preset like
    /// [`crate::presets::reasoning_agent`] already has in hand -- see that
    /// function for the tool-loop middleware set it installs directly.
    ///
    /// A disabled section is never constructed, not even to validate it --
    /// a `guardrail` with an invalid pattern but `enabled: false` never
    /// reaches [`Guardrail::new`] at all.
    ///
    /// # Errors
    ///
    /// Collects **every** construction problem into one
    /// [`AgentRuntimeConfigError::BuildFailed`] rather than stopping at the
    /// first (T-26-64): an invalid guardrail pattern, one or more
    /// unresolvable `model_fallback` provider names, and a section enabled
    /// without the [`AgentRuntimeDeps`] dependency it needs can all be
    /// reported in the same call.
    ///
    /// # Examples
    ///
    /// ```
    /// use paladin::config::agent_runtime::{AgentRuntimeConfig, AgentRuntimeDeps};
    ///
    /// let chain = AgentRuntimeConfig::default()
    ///     .build_chain(&AgentRuntimeDeps::default())
    ///     .expect("a fully-disabled config never fails to build");
    /// assert!(chain.is_empty());
    /// ```
    pub fn build_chain(
        &self,
        deps: &AgentRuntimeDeps,
    ) -> Result<Vec<Arc<dyn ExecutionMiddleware>>, AgentRuntimeConfigError> {
        self.build_chain_with_env(deps, &process_env)
    }

    /// [`build_chain`](Self::build_chain) over an injected environment lookup.
    ///
    /// The provider credentials of a `model_fallback.providers` list are read through `env`
    /// (via [`ModelFallbackConfig::resolve_chain_with_env`]) instead of the process environment,
    /// so a test drives the chain from a map. `model_fallback.steps` resolve through the `llm:`
    /// blocks in `deps` exactly as in `build_chain`. Crate-private: it adds no public API.
    pub(crate) fn build_chain_with_env(
        &self,
        deps: &AgentRuntimeDeps,
        env: EnvLookup<'_>,
    ) -> Result<Vec<Arc<dyn ExecutionMiddleware>>, AgentRuntimeConfigError> {
        let mut chain: Vec<Arc<dyn ExecutionMiddleware>> = Vec::new();
        let mut problems: Vec<String> = Vec::new();

        // ── limits ───────────────────────────────────────────────────────
        // Short-circuit before anything expensive runs.
        if self.model_call_limit.enabled {
            chain.push(Arc::new(ModelCallLimit::new(self.model_call_limit.clone())));
        }
        if self.token_budget.enabled {
            chain.push(Arc::new(TokenBudget::new(self.token_budget.clone())));
        }
        if self.tool_call_limit.enabled {
            chain.push(Arc::new(ToolCallLimit::new(self.tool_call_limit.clone())));
        }

        // ── guardrail ────────────────────────────────────────────────────
        // Screens what the trimmer/summarizer then reshape.
        if self.guardrail.enabled {
            match Guardrail::new(self.guardrail.clone()) {
                Ok(guardrail) => chain.push(Arc::new(guardrail)),
                Err(e) => problems.push(format!("agent_runtime.guardrail: {e}")),
            }
        }

        // ── trimmer/summarizer ───────────────────────────────────────────
        // One position: summarization (which embeds its own trimmer as a
        // degradation fallback, plan 26-15) takes precedence over a
        // standalone trimmer when both are enabled.
        if self.summarization.enabled {
            match (&deps.llm_port, &deps.garrison) {
                (Some(llm_port), Some(garrison)) => {
                    chain.push(Arc::new(SummarizationMiddleware::new(
                        self.summarization.clone(),
                        self.history_trimmer.clone(),
                        deps.token_counter.clone(),
                        llm_port.clone(),
                        deps.summarizer_override.clone(),
                        garrison.clone(),
                    )));
                }
                (None, None) => {
                    problems.push("agent_runtime.summarization requires deps.llm_port".to_string());
                    problems.push("agent_runtime.summarization requires deps.garrison".to_string());
                }
                (None, Some(_)) => {
                    problems.push("agent_runtime.summarization requires deps.llm_port".to_string())
                }
                (Some(_), None) => {
                    problems.push("agent_runtime.summarization requires deps.garrison".to_string())
                }
            }
        } else if self.history_trimmer.enabled {
            match &deps.llm_port {
                Some(llm_port) => chain.push(Arc::new(HistoryTrimmer::new(
                    self.history_trimmer.clone(),
                    deps.token_counter.clone(),
                    llm_port.clone(),
                ))),
                None => problems
                    .push("agent_runtime.history_trimmer requires deps.llm_port".to_string()),
            }
        }

        // ── recall ───────────────────────────────────────────────────────
        // Adds its section once the history is settled.
        if self.vault_recall.enabled {
            if deps.vault.is_some() {
                chain.push(Arc::new(VaultRecallMiddleware::new(
                    self.vault_recall.clone(),
                )));
            } else {
                problems.push("agent_runtime.vault_recall requires deps.vault".to_string());
            }
        }

        // ── resilience ───────────────────────────────────────────────────
        // Shapes the port and must sit closest to the call: retry, then
        // fallback, reusing ModelFallbackConfig::resolve_chain rather than
        // resolving provider names a second time.
        if self.model_retry.enabled {
            let policy: RetryPolicy = (&self.model_retry).into();
            chain.push(Arc::new(ModelRetryMiddleware::new(policy)));
        }
        if self.model_fallback.enabled {
            if !self.model_fallback.providers.is_empty() && !self.model_fallback.steps.is_empty() {
                // `validate` rejects this too; `build_chain` can be called without it, and
                // silently preferring one spelling would hide the other.
                problems.push(
                    "agent_runtime.model_fallback: providers and steps are mutually \
                     exclusive; set only one"
                        .to_string(),
                );
            } else if !self.model_fallback.steps.is_empty() {
                // Steps: each hop built from the operator's `llm:` blocks and sent its own
                // model (D-15).
                match self
                    .model_fallback
                    .resolve_steps(&deps.llm_provider_factory, deps.llm_config.as_ref())
                {
                    Ok(steps) => {
                        match fallback_middleware_from_steps(steps, deps.cadence.as_ref()) {
                            Ok(middleware) => chain.push(Arc::new(middleware)),
                            Err(e) => problems.push(format!("agent_runtime.model_fallback: {e}")),
                        }
                    }
                    Err(AgentRuntimeConfigError::UnresolvedProviders(unresolved)) => {
                        for step in unresolved {
                            problems.push(format!("agent_runtime.model_fallback.steps: {step}"));
                        }
                    }
                    Err(other) => problems.push(format!("agent_runtime.model_fallback: {other}")),
                }
            } else {
                match self
                    .model_fallback
                    .resolve_chain_with_env(&deps.llm_provider_factory, env)
                {
                    Ok(providers) => match fallback_middleware(providers, deps.cadence.as_ref()) {
                        Ok(middleware) => chain.push(Arc::new(middleware)),
                        Err(e) => problems.push(format!("agent_runtime.model_fallback: {e}")),
                    },
                    Err(AgentRuntimeConfigError::UnresolvedProviders(unresolved)) => {
                        for provider in unresolved {
                            problems.push(format!("agent_runtime.model_fallback: {provider}"));
                        }
                    }
                    Err(other) => problems.push(format!("agent_runtime.model_fallback: {other}")),
                }
            }
        }

        if !problems.is_empty() {
            return Err(AgentRuntimeConfigError::BuildFailed(problems));
        }
        Ok(chain)
    }
}

// ── model_call_limit ────────────────────────────────────────────────────────

/// Caps the number of model calls the reasoning loop makes (D-08). Counts
/// once per `before_model`, post-retry -- the service's buffered retries
/// and the summarizer's own calls are not counted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelCallLimitConfig {
    /// Whether this limit is enforced at all. `false` out of the box.
    pub enabled: bool,
    /// The maximum number of model calls a single run may make, once
    /// `enabled`. Must be greater than `0` when `enabled`.
    pub max_calls: u32,
}

impl Default for ModelCallLimitConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            max_calls: 10,
        }
    }
}

impl ModelCallLimitConfig {
    /// Rejects `max_calls == 0` when `enabled`; never clamps.
    pub fn validate(&self) -> Result<(), String> {
        if self.enabled && self.max_calls == 0 {
            return Err(
                "agent_runtime.model_call_limit.max_calls must be greater than 0 when enabled"
                    .to_string(),
            );
        }
        Ok(())
    }
}

impl EnvOverridable for ModelCallLimitConfig {
    fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) {
        if let Some(v) = read_env_from::<bool>(env, "APP_AGENT_RUNTIME_MODEL_CALL_LIMIT_ENABLED") {
            self.enabled = v;
        }
        if let Some(v) = read_env_from::<u32>(env, "APP_AGENT_RUNTIME_MODEL_CALL_LIMIT_MAX_CALLS") {
            self.max_calls = v;
        }
    }
}

// ── token_budget ─────────────────────────────────────────────────────────────

/// Caps the accumulated `total_tokens` a run may spend (D-08). Accumulates
/// `response.usage.total_tokens` in `after_model`; the overshoot when the
/// budget is crossed is at most one response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TokenBudgetConfig {
    /// Whether this budget is enforced at all. `false` out of the box.
    pub enabled: bool,
    /// The maximum accumulated token count a single run may spend, once
    /// `enabled`. Must be greater than `0` when `enabled`.
    pub max_tokens: u32,
}

impl Default for TokenBudgetConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            max_tokens: 100_000,
        }
    }
}

impl TokenBudgetConfig {
    /// Rejects `max_tokens == 0` when `enabled`; never clamps.
    pub fn validate(&self) -> Result<(), String> {
        if self.enabled && self.max_tokens == 0 {
            return Err(
                "agent_runtime.token_budget.max_tokens must be greater than 0 when enabled"
                    .to_string(),
            );
        }
        Ok(())
    }
}

impl EnvOverridable for TokenBudgetConfig {
    fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) {
        if let Some(v) = read_env_from::<bool>(env, "APP_AGENT_RUNTIME_TOKEN_BUDGET_ENABLED") {
            self.enabled = v;
        }
        if let Some(v) = read_env_from::<u32>(env, "APP_AGENT_RUNTIME_TOKEN_BUDGET_MAX_TOKENS") {
            self.max_tokens = v;
        }
    }
}

// ── tool_call_limit ──────────────────────────────────────────────────────────

/// Caps the number of tool (Armament/handoff) calls a run may make,
/// overall and per named tool (D-08). Denies with `ToolFlow::Deny` rather
/// than failing the run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolCallLimitConfig {
    /// Whether this limit is enforced at all. `false` out of the box.
    pub enabled: bool,
    /// The overall maximum number of tool calls a single run may make,
    /// once `enabled`. Must be greater than `0` when `enabled`.
    pub max_calls: u32,
    /// Per-tool-name overrides of `max_calls`. **Config-file only** -- no
    /// environment variable can populate this map (see the module-level
    /// documentation).
    #[serde(default)]
    pub per_tool: HashMap<String, u32>,
}

impl Default for ToolCallLimitConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            max_calls: 20,
            per_tool: HashMap::new(),
        }
    }
}

impl ToolCallLimitConfig {
    /// Rejects `max_calls == 0` when `enabled`; never clamps.
    pub fn validate(&self) -> Result<(), String> {
        if self.enabled && self.max_calls == 0 {
            return Err(
                "agent_runtime.tool_call_limit.max_calls must be greater than 0 when enabled"
                    .to_string(),
            );
        }
        Ok(())
    }
}

impl EnvOverridable for ToolCallLimitConfig {
    fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) {
        if let Some(v) = read_env_from::<bool>(env, "APP_AGENT_RUNTIME_TOOL_CALL_LIMIT_ENABLED") {
            self.enabled = v;
        }
        if let Some(v) = read_env_from::<u32>(env, "APP_AGENT_RUNTIME_TOOL_CALL_LIMIT_MAX_CALLS") {
            self.max_calls = v;
        }
        // `per_tool` is config-file only (see module docs) -- no env var
        // reads into this map.
    }
}

// ── guardrail ────────────────────────────────────────────────────────────────

/// Which part of a model interaction a [`GuardrailRuleConfig`] screens
/// (D-09).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuardrailTarget {
    /// Screen the rendered prompt sections in `before_model`.
    Prompt,
    /// Screen `response.content` in `after_model`.
    Response,
    /// Screen both.
    Both,
}

/// What a [`GuardrailRuleConfig`] does when its pattern matches (D-09).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum GuardrailOnMatch {
    /// Fail the run with `PaladinError::GuardrailTripped`.
    Fail,
    /// Replace every match with `replacement`.
    Redact {
        /// The replacement text.
        replacement: String,
    },
    /// Finish the run immediately with `message` as the output.
    Finish {
        /// The message to finish with.
        message: String,
    },
}

/// One config-supplied guardrail rule. The regex form only -- the
/// code-only `Predicate` matcher (D-09) has no config representation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuardrailRuleConfig {
    /// A human-readable name for this rule, used in error messages and
    /// traces.
    pub name: String,
    /// Which part of the interaction this rule screens.
    pub target: GuardrailTarget,
    /// The regular expression pattern (compiled at construction, plan
    /// 26-08 -- never here).
    pub pattern: String,
    /// What to do when `pattern` matches.
    pub on_match: GuardrailOnMatch,
}

/// Screens prompt and/or response text against a rule set (D-09). Default
/// rule set is empty, per the PRD.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuardrailConfig {
    /// Whether the guardrail middleware is wired at all. `false` out of
    /// the box.
    pub enabled: bool,
    /// The configured rule set. **Config-file only** -- no environment
    /// variable can populate this list.
    #[serde(default)]
    pub rules: Vec<GuardrailRuleConfig>,
    /// The maximum byte length of any rule's `pattern` this config
    /// accepts. Not a ReDoS mitigation (the `regex` crate is
    /// linear-time and has no such surface) but a documented bound
    /// rather than an implicit reliance on `regex`'s internal size
    /// ceiling (RESEARCH.md Pitfall 5). Defaults to `65536` (`1 << 16`)
    /// bytes; enforced by the compile path in plan 26-08.
    pub pattern_size_limit_bytes: usize,
}

impl Default for GuardrailConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            rules: Vec::new(),
            pattern_size_limit_bytes: 1 << 16,
        }
    }
}

impl GuardrailConfig {
    /// Rejects a zero `pattern_size_limit_bytes`; never clamps.
    pub fn validate(&self) -> Result<(), String> {
        if self.pattern_size_limit_bytes == 0 {
            return Err(
                "agent_runtime.guardrail.pattern_size_limit_bytes must be greater than 0"
                    .to_string(),
            );
        }
        Ok(())
    }
}

impl EnvOverridable for GuardrailConfig {
    fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) {
        if let Some(v) = read_env_from::<bool>(env, "APP_AGENT_RUNTIME_GUARDRAIL_ENABLED") {
            self.enabled = v;
        }
        if let Some(v) =
            read_env_from::<usize>(env, "APP_AGENT_RUNTIME_GUARDRAIL_PATTERN_SIZE_LIMIT_BYTES")
        {
            self.pattern_size_limit_bytes = v;
        }
        // `rules` is config-file only (see module docs) -- no env var
        // reads into this list.
    }
}

// ── history_trimmer ──────────────────────────────────────────────────────────

/// Bounds how much conversation history is kept in the assembled prompt
/// (D-14, D-15).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HistoryTrimmerConfig {
    /// Whether the trimmer is wired at all. `false` out of the box.
    pub enabled: bool,
    /// Tokens reserved for the model's response, subtracted from the
    /// resolved context limit before history is admitted. Must be less
    /// than `default_context_tokens`.
    pub reserve_for_response: u32,
    /// The context-token limit used when a model's limit cannot be
    /// resolved from `model_context_limits` or the port's own
    /// `get_capabilities()` (D-14).
    pub default_context_tokens: u32,
    /// Per-model context-token overrides, consulted before the port's own
    /// `get_capabilities()`. **Config-file only** -- no environment
    /// variable can populate this map.
    #[serde(default)]
    pub model_context_limits: HashMap<String, u32>,
    /// Replaces the hard-coded `recall_recent(20)` call once the trimmer
    /// is installed.
    pub recall_limit: u32,
}

impl Default for HistoryTrimmerConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            reserve_for_response: 1024,
            default_context_tokens: 8192,
            model_context_limits: HashMap::new(),
            recall_limit: 20,
        }
    }
}

impl HistoryTrimmerConfig {
    /// Rejects `reserve_for_response >= default_context_tokens` -- a
    /// trimmer that reserves at least the whole context budget could
    /// never admit any history. Never clamps.
    pub fn validate(&self) -> Result<(), String> {
        if self.reserve_for_response >= self.default_context_tokens {
            return Err(format!(
                "agent_runtime.history_trimmer.reserve_for_response ({}) must be less than \
                 default_context_tokens ({})",
                self.reserve_for_response, self.default_context_tokens
            ));
        }
        Ok(())
    }
}

impl EnvOverridable for HistoryTrimmerConfig {
    fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) {
        if let Some(v) = read_env_from::<bool>(env, "APP_AGENT_RUNTIME_HISTORY_TRIMMER_ENABLED") {
            self.enabled = v;
        }
        if let Some(v) = read_env_from::<u32>(
            env,
            "APP_AGENT_RUNTIME_HISTORY_TRIMMER_RESERVE_FOR_RESPONSE",
        ) {
            self.reserve_for_response = v;
        }
        if let Some(v) = read_env_from::<u32>(
            env,
            "APP_AGENT_RUNTIME_HISTORY_TRIMMER_DEFAULT_CONTEXT_TOKENS",
        ) {
            self.default_context_tokens = v;
        }
        if let Some(v) = read_env_from::<u32>(env, "APP_AGENT_RUNTIME_HISTORY_TRIMMER_RECALL_LIMIT")
        {
            self.recall_limit = v;
        }
        // `model_context_limits` is config-file only (see module docs) --
        // no env var reads into this map.
    }
}

// ── summarization ────────────────────────────────────────────────────────────

/// Compacts old history into a Garrison summary entry once a threshold is
/// crossed (D-16).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SummarizationConfig {
    /// Whether the summarization middleware is wired at all. `false` out
    /// of the box.
    pub enabled: bool,
    /// Summarize once the effective history exceeds this many tokens (via
    /// the installed `TokenCounterPort`), if set.
    #[serde(default)]
    pub threshold_tokens: Option<u32>,
    /// Summarize once the effective history exceeds this many messages
    /// (the PRD acceptance figure).
    pub threshold_messages: u32,
    /// How many of the oldest raw entries beyond this count are folded
    /// into the summary.
    pub keep_recent: u32,
    /// The model used to produce the summary, if different from the
    /// service's own port and the Paladin's model.
    #[serde(default)]
    pub summarizer_model: Option<String>,
}

impl Default for SummarizationConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            threshold_tokens: None,
            threshold_messages: 30,
            keep_recent: 10,
            summarizer_model: None,
        }
    }
}

impl SummarizationConfig {
    /// Rejects `threshold_messages == 0` when `enabled`; never clamps.
    pub fn validate(&self) -> Result<(), String> {
        if self.enabled && self.threshold_messages == 0 {
            return Err(
                "agent_runtime.summarization.threshold_messages must be greater than 0 when \
                 enabled"
                    .to_string(),
            );
        }
        Ok(())
    }
}

impl EnvOverridable for SummarizationConfig {
    fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) {
        if let Some(v) = read_env_from::<bool>(env, "APP_AGENT_RUNTIME_SUMMARIZATION_ENABLED") {
            self.enabled = v;
        }
        if let Some(v) =
            read_env_from::<u32>(env, "APP_AGENT_RUNTIME_SUMMARIZATION_THRESHOLD_TOKENS")
        {
            self.threshold_tokens = Some(v);
        }
        if let Some(v) =
            read_env_from::<u32>(env, "APP_AGENT_RUNTIME_SUMMARIZATION_THRESHOLD_MESSAGES")
        {
            self.threshold_messages = v;
        }
        if let Some(v) = read_env_from::<u32>(env, "APP_AGENT_RUNTIME_SUMMARIZATION_KEEP_RECENT") {
            self.keep_recent = v;
        }
        if let Some(v) =
            read_env_from::<String>(env, "APP_AGENT_RUNTIME_SUMMARIZATION_SUMMARIZER_MODEL")
        {
            self.summarizer_model = Some(v);
        }
    }
}

// ── vault_recall ─────────────────────────────────────────────────────────────

/// Recalls long-term Vault memories into the prompt on the first loop
/// iteration, best-effort (D-25).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VaultRecallConfig {
    /// Whether the recall middleware is wired at all. `false` out of the
    /// box.
    pub enabled: bool,
    /// How many top-scoring records to request from the Vault's `search`.
    pub top_k: u32,
    /// Drop results scoring below this floor.
    pub score_floor: f32,
}

impl Default for VaultRecallConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            top_k: 5,
            score_floor: 0.0,
        }
    }
}

impl VaultRecallConfig {
    /// Rejects `top_k == 0` when `enabled`, and a `score_floor` outside
    /// `[0.0, 1.0]`; never clamps.
    pub fn validate(&self) -> Result<(), String> {
        if self.enabled && self.top_k == 0 {
            return Err(
                "agent_runtime.vault_recall.top_k must be greater than 0 when enabled".to_string(),
            );
        }
        if !(0.0..=1.0).contains(&self.score_floor) {
            return Err(
                "agent_runtime.vault_recall.score_floor must be between 0.0 and 1.0".to_string(),
            );
        }
        Ok(())
    }
}

impl EnvOverridable for VaultRecallConfig {
    fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) {
        if let Some(v) = read_env_from::<bool>(env, "APP_AGENT_RUNTIME_VAULT_RECALL_ENABLED") {
            self.enabled = v;
        }
        if let Some(v) = read_env_from::<u32>(env, "APP_AGENT_RUNTIME_VAULT_RECALL_TOP_K") {
            self.top_k = v;
        }
        if let Some(v) = read_env_from::<f32>(env, "APP_AGENT_RUNTIME_VAULT_RECALL_SCORE_FLOOR") {
            self.score_floor = v;
        }
    }
}

// ── model_retry ──────────────────────────────────────────────────────────────

/// Which classified errors a [`ModelRetryConfig`] retries -- mirrors
/// [`paladin_core::platform::container::aegis::RetryPredicate`]'s wire
/// form (D-12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RetryOnConfig {
    /// Retry only transient errors (the default).
    TransientOnly,
    /// Retry transient and unknown-classified errors.
    TransientAndUnknown,
}

/// Retries a failed model call according to a policy mirroring
/// [`paladin_core::platform::container::aegis::RetryPolicy`]'s fields and
/// `Default` values (D-12).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelRetryConfig {
    /// Whether retry is wired at all. `false` out of the box -- with no
    /// retry middleware the loop keeps today's shape byte-for-byte (X-03).
    pub enabled: bool,
    /// Maximum number of attempts (including the first). Must be at least
    /// `1`.
    pub max_attempts: u32,
    /// The delay before attempt 2, before any `backoff_factor` scaling, in
    /// milliseconds.
    pub initial_interval_ms: u64,
    /// The multiplier applied per additional attempt.
    pub backoff_factor: f64,
    /// The ceiling every computed delay is capped at, in milliseconds.
    pub max_interval_ms: u64,
    /// Whether to add random jitter to avoid a thundering-herd retry
    /// storm.
    pub jitter: bool,
    /// Which classified errors this policy retries.
    pub retry_on: RetryOnConfig,
}

impl Default for ModelRetryConfig {
    /// Mirrors `RetryPolicy::default()` (`aegis.rs:98`): `max_attempts: 3`,
    /// `initial_interval_ms: 500`, `backoff_factor: 2.0`,
    /// `max_interval_ms: 60_000`, `jitter: true`,
    /// `retry_on: TransientOnly`.
    fn default() -> Self {
        Self {
            enabled: false,
            max_attempts: 3,
            initial_interval_ms: 500,
            backoff_factor: 2.0,
            max_interval_ms: 60_000,
            jitter: true,
            retry_on: RetryOnConfig::TransientOnly,
        }
    }
}

impl ModelRetryConfig {
    /// Rejects `max_attempts == 0` -- never interpreted as unlimited
    /// retries, and never silently treated as a single attempt (mirrors
    /// `Aegis::validate`'s `RetryMaxAttemptsZero` rule).
    pub fn validate(&self) -> Result<(), String> {
        if self.max_attempts == 0 {
            return Err(
                "agent_runtime.model_retry.max_attempts must be at least 1, got 0".to_string(),
            );
        }
        Ok(())
    }
}

impl EnvOverridable for ModelRetryConfig {
    fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) {
        if let Some(v) = read_env_from::<bool>(env, "APP_AGENT_RUNTIME_MODEL_RETRY_ENABLED") {
            self.enabled = v;
        }
        if let Some(v) = read_env_from::<u32>(env, "APP_AGENT_RUNTIME_MODEL_RETRY_MAX_ATTEMPTS") {
            self.max_attempts = v;
        }
        if let Some(v) =
            read_env_from::<u64>(env, "APP_AGENT_RUNTIME_MODEL_RETRY_INITIAL_INTERVAL_MS")
        {
            self.initial_interval_ms = v;
        }
        if let Some(v) = read_env_from::<f64>(env, "APP_AGENT_RUNTIME_MODEL_RETRY_BACKOFF_FACTOR") {
            self.backoff_factor = v;
        }
        if let Some(v) = read_env_from::<u64>(env, "APP_AGENT_RUNTIME_MODEL_RETRY_MAX_INTERVAL_MS")
        {
            self.max_interval_ms = v;
        }
        if let Some(v) = read_env_from::<bool>(env, "APP_AGENT_RUNTIME_MODEL_RETRY_JITTER") {
            self.jitter = v;
        }
        if let Some(v) = read_env_from::<String>(env, "APP_AGENT_RUNTIME_MODEL_RETRY_RETRY_ON") {
            match v.to_ascii_lowercase().as_str() {
                "transient_only" => self.retry_on = RetryOnConfig::TransientOnly,
                "transient_and_unknown" => self.retry_on = RetryOnConfig::TransientAndUnknown,
                // Unparseable: leave the field at its prior value,
                // matching read_env's own silently-swallowed-parse-error
                // contract.
                _ => {}
            }
        }
    }
}

impl From<&ModelRetryConfig> for RetryPolicy {
    /// Maps all six mirrored fields 1:1 (D-12). `ModelRetryConfig::default()`
    /// converts to a `RetryPolicy` equal to `RetryPolicy::default()` field
    /// for field -- both mirror the exact same six values, so the two
    /// cannot drift (`tests::model_retry_config_maps_to_retry_policy_defaults`).
    fn from(config: &ModelRetryConfig) -> Self {
        RetryPolicy {
            max_attempts: config.max_attempts,
            initial_interval: Duration::from_millis(config.initial_interval_ms),
            backoff_factor: config.backoff_factor,
            max_interval: Duration::from_millis(config.max_interval_ms),
            jitter: config.jitter,
            retry_on: match config.retry_on {
                RetryOnConfig::TransientOnly => RetryPredicate::TransientOnly,
                RetryOnConfig::TransientAndUnknown => RetryPredicate::TransientAndUnknown,
            },
        }
    }
}

// ── model_fallback ───────────────────────────────────────────────────────────

/// Falls back across a named provider chain on a transient model failure
/// (D-12). Names providers only; the factory resolves them at
/// `build_chain` time. Credentials keep coming from
/// `LlmProviderFactory`'s existing env/config path, never from this
/// struct (D-12, D-41) -- see `tests::config_carries_no_secret_shaped_field`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ModelFallbackConfig {
    /// Whether fallback is wired at all. `false` out of the box.
    pub enabled: bool,
    /// Provider **names** (e.g. `"openai"`, `"anthropic"`) resolved
    /// through `LlmProviderFactory::create` in provider order, forming
    /// the fallback chain. Never a credential. Every hop is sent the
    /// request's own model; to send each hop a model of its own use
    /// [`Self::steps`] instead. Mutually exclusive with [`Self::steps`].
    #[serde(default)]
    pub providers: Vec<String>,
    /// The fallback chain as ordered `{provider, model}` steps (D-15): each hop is sent the
    /// step's own model, paced under that `(provider, model)`, and built from the operator's
    /// `llm.<provider>` block through `LlmProviderFactory::create_from_config`. Names only,
    /// never a credential. Mutually exclusive with [`Self::providers`]; empty by default, in
    /// which case `providers` is the chain exactly as before.
    #[serde(default)]
    pub steps: Vec<FallbackStepConfig>,
}

/// One step of [`ModelFallbackConfig::steps`]: a provider name and the model that provider's hop
/// is sent. Names only, never a credential (T-50-14-02): the key comes from the provider's
/// `llm:` block, resolved by `LlmProviderFactory::create_from_config`.
///
/// ```yaml
/// agent_runtime:
///   model_fallback:
///     enabled: true
///     steps:
///       - { provider: anthropic, model: claude-sonnet-4 }
///       - { provider: kimi, model: kimi-k2 }
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FallbackStepConfig {
    /// The provider name, as it is spelled under `llm:` (e.g. `"anthropic"`, `"kimi"`).
    pub provider: String,
    /// The model this step's hop is sent, in place of the request's own.
    pub model: String,
}

impl ModelFallbackConfig {
    /// Rejects a mis-shaped chain when `enabled`; never clamps. A disabled section is inert and
    /// is not inspected.
    ///
    /// `providers` and `steps` are two spellings of one chain, so setting both is an error
    /// naming both keys, and so is enabling fallback with neither. A step with an empty
    /// provider or model is rejected naming its index.
    pub fn validate(&self) -> Result<(), String> {
        if !self.enabled {
            return Ok(());
        }
        match (self.providers.is_empty(), self.steps.is_empty()) {
            (true, true) => {
                return Err("agent_runtime.model_fallback.providers or \
                     agent_runtime.model_fallback.steps must be set when enabled"
                    .to_string());
            }
            (false, false) => {
                return Err("agent_runtime.model_fallback.providers and \
                     agent_runtime.model_fallback.steps are mutually exclusive; set only one"
                    .to_string());
            }
            _ => {}
        }
        for (index, step) in self.steps.iter().enumerate() {
            if step.provider.trim().is_empty() {
                return Err(format!(
                    "agent_runtime.model_fallback.steps[{index}].provider must not be empty"
                ));
            }
            if step.model.trim().is_empty() {
                return Err(format!(
                    "agent_runtime.model_fallback.steps[{index}].model must not be empty"
                ));
            }
        }
        Ok(())
    }
}

impl EnvOverridable for ModelFallbackConfig {
    fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) {
        if let Some(v) = read_env_from::<bool>(env, "APP_AGENT_RUNTIME_MODEL_FALLBACK_ENABLED") {
            self.enabled = v;
        }
        // `providers` is config-file only (see module docs) -- no env var
        // reads into this list.
    }
}

/// Every provider name `paladin_llm::provider_factory` can ever construct,
/// independent of which cargo features happen to be compiled into the
/// CURRENT build (D-12). Mirrors that crate's own registry declaration
/// order (`provider_factory.rs`'s `build_provider_registry`) and its own
/// `CONFIG_RECOGNISED_SPELLINGS` test list; a divergence between this list
/// and either of those is the defect class both exist to avoid.
///
/// [`ModelFallbackConfig::resolve_chain`] uses this list to distinguish an
/// outright-unknown provider name from a real provider whose feature is
/// simply not compiled into the CURRENT build -- a distinction
/// `LlmProviderFactory::create` itself cannot make, because a
/// feature-gated-off provider has no row in its registry at all and so is
/// indistinguishable, from inside that crate, from a name that was never a
/// provider (D-10's own "structurally absent" design in that crate).
const KNOWN_PROVIDER_NAMES: [&str; 10] = [
    "openai",
    "deepseek",
    "anthropic",
    "kimi",
    "qwen",
    "zai",
    "grok",
    "gemini",
    "openai-compatible",
    "ollama",
];

/// One provider name [`ModelFallbackConfig::resolve_chain`] could not
/// resolve, distinguishing three failure kinds an operator should not
/// confuse (D-12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnresolvedProvider {
    /// `name` is not a provider name `paladin_llm` recognises at all --
    /// likely a typo.
    Unknown {
        /// The offending name, exactly as configured.
        name: String,
    },
    /// `name` is a real provider, but its cargo feature was not compiled
    /// into this build.
    NotCompiled {
        /// The offending name, exactly as configured.
        name: String,
    },
    /// `name` is a real, compiled-in provider, but
    /// `LlmProviderFactory::create` failed to construct it for another
    /// reason (typically a missing credential) -- NEVER misreported as
    /// `Unknown`/`NotCompiled`, because the name itself was recognised.
    ConstructionFailed {
        /// The offending name, exactly as configured.
        name: String,
        /// The underlying factory error's message.
        reason: String,
    },
}

impl fmt::Display for UnresolvedProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnresolvedProvider::Unknown { name } => write!(f, "unknown provider '{name}'"),
            UnresolvedProvider::NotCompiled { name } => {
                write!(f, "provider '{name}' is not compiled into this build")
            }
            UnresolvedProvider::ConstructionFailed { name, reason } => {
                write!(f, "provider '{name}' could not be constructed: {reason}")
            }
        }
    }
}

/// Errors from [`ModelFallbackConfig::resolve_chain`] and
/// [`AgentRuntimeConfig::build_chain`] (D-12, T-26-64).
///
/// `#[non_exhaustive]`: [`AgentRuntimeConfig::build_chain`] added
/// [`Self::BuildFailed`] beside the pre-existing
/// [`Self::UnresolvedProviders`] (plan 26-10) -- a downstream `match` must
/// carry a wildcard arm rather than assume this is (and stays) a
/// single-variant enum.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AgentRuntimeConfigError {
    /// One or more configured provider names could not be resolved.
    /// Collects EVERY offending name rather than stopping at the first, so
    /// an operator fixing a config learns about every typo in one pass.
    #[error(
        "agent_runtime.model_fallback.providers: {}",
        .0.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
    )]
    UnresolvedProviders(Vec<UnresolvedProvider>),

    /// One or more sections [`AgentRuntimeConfig::build_chain`] tried to
    /// assemble failed to construct -- an invalid guardrail pattern, an
    /// unresolvable fallback provider, or a section enabled without the
    /// [`AgentRuntimeDeps`] dependency it needs. Collects EVERY problem
    /// rather than stopping at the first (T-26-64): an operator fixing a
    /// config wants the whole list in one pass, not one failure at a time.
    #[error(
        "agent_runtime.build_chain: {} configuration problem(s):\n{}",
        .0.len(),
        .0.iter().map(|p| format!("- {p}")).collect::<Vec<_>>().join("\n")
    )]
    BuildFailed(Vec<String>),
}

impl ModelFallbackConfig {
    /// Resolve `providers` (in configured order) through `factory`, one
    /// [`paladin_ports::output::llm_port::LlmPort`] per name, forming the
    /// fallback chain [`crate::application::services::paladin::middleware::ModelFallbackMiddleware::new`]
    /// consumes (D-12). Returns an empty chain without touching `factory`
    /// at all when `!self.enabled` -- a disabled section installs nothing
    /// (mirrors every other built-in's `enabled`-first check, D-10).
    ///
    /// Collects EVERY unresolvable name into one
    /// [`AgentRuntimeConfigError::UnresolvedProviders`] rather than
    /// stopping at the first, distinguishing an outright-unknown name from
    /// a real provider whose cargo feature is not compiled into this
    /// build (via `KNOWN_PROVIDER_NAMES`, a list independent of the
    /// CURRENT build's compiled features).
    ///
    /// Credentials are NEVER read from or stored in this struct (D-12,
    /// D-41): every resolved port's credential continues to come from
    /// `LlmProviderFactory`'s existing env/config path -- this method only
    /// ever passes a provider NAME to `factory.create`.
    ///
    /// Called from `AgentRuntimeConfig::build_chain` (plan 26-20); code
    /// composition (`ModelFallbackMiddleware::new(chain)` directly) remains
    /// the primary API, and this is the configuration path (D-12).
    pub fn resolve_chain(
        &self,
        factory: &LlmProviderFactory,
    ) -> Result<Vec<Arc<dyn LlmPort>>, AgentRuntimeConfigError> {
        self.resolve_chain_with_env(factory, &process_env)
    }

    /// [`resolve_chain`](Self::resolve_chain) over an injected environment lookup.
    ///
    /// Every provider's credential variable is read through `env` (via
    /// `LlmProviderFactory::create_with_env`) instead of the process environment, so a test
    /// builds a credentialed chain from a map without writing the process. Crate-private: it
    /// adds no public API.
    pub(crate) fn resolve_chain_with_env(
        &self,
        factory: &LlmProviderFactory,
        env: EnvLookup<'_>,
    ) -> Result<Vec<Arc<dyn LlmPort>>, AgentRuntimeConfigError> {
        if !self.enabled {
            return Ok(Vec::new());
        }

        let mut chain = Vec::with_capacity(self.providers.len());
        let mut problems = Vec::new();

        for name in &self.providers {
            match factory.create_with_env(name, env) {
                Ok(port) => chain.push(port),
                // Only `UnknownProvider` means "this name has no registry
                // row" -- which is ambiguous between "never a provider" and
                // "a provider, but its feature is off" until resolved
                // against `KNOWN_PROVIDER_NAMES`. Any OTHER factory error
                // (`ConfigurationMissing`, `AdapterCreationFailed`) means
                // the name WAS recognised and compiled in, but construction
                // failed for a different reason -- never misreported as
                // Unknown/NotCompiled.
                Err(paladin_llm::provider_factory::ProviderFactoryError::UnknownProvider(_)) => {
                    let normalized = name.to_lowercase().replace('_', "-");
                    if KNOWN_PROVIDER_NAMES.contains(&normalized.as_str()) {
                        problems.push(UnresolvedProvider::NotCompiled { name: name.clone() });
                    } else {
                        problems.push(UnresolvedProvider::Unknown { name: name.clone() });
                    }
                }
                Err(other) => problems.push(UnresolvedProvider::ConstructionFailed {
                    name: name.clone(),
                    reason: other.to_string(),
                }),
            }
        }

        if !problems.is_empty() {
            return Err(AgentRuntimeConfigError::UnresolvedProviders(problems));
        }
        Ok(chain)
    }
}

impl ModelFallbackConfig {
    /// Resolve `steps` (in configured order) into [`FallbackStep`]s, each built through
    /// `LlmProviderFactory::create_from_config` against `llm_config` with the step's model
    /// (D-15, RESEARCH Open Question 7). `None` is an empty `llm:` section.
    ///
    /// Returns no steps without touching `factory` when `!self.enabled`. Collects EVERY
    /// unresolvable step into one [`AgentRuntimeConfigError::UnresolvedProviders`], each named by
    /// its provider, index and model, distinguishing an unknown name, a real provider not
    /// compiled into this build, and a construction failure (typically a missing credential),
    /// exactly as [`ModelFallbackConfig::resolve_chain`] does.
    ///
    /// Credentials are never read from this struct: every key comes from the provider's `llm:`
    /// block or its environment variable (T-50-14-02).
    pub fn resolve_steps(
        &self,
        factory: &LlmProviderFactory,
        llm_config: Option<&LlmConfig>,
    ) -> Result<Vec<FallbackStep>, AgentRuntimeConfigError> {
        if !self.enabled {
            return Ok(Vec::new());
        }

        // `None` is an empty `llm:` section: every credential then comes from the provider's
        // environment variable.
        let empty = LlmConfig::default();
        let llm_config = llm_config.unwrap_or(&empty);

        let mut steps = Vec::with_capacity(self.steps.len());
        let mut problems = Vec::new();

        for (index, step) in self.steps.iter().enumerate() {
            // `UnresolvedProvider` is a public enum with a single `name` per variant, so the
            // step's index and model ride in the name: an operator reading the error finds the
            // step without counting list entries.
            let label = format!(
                "{} (step {index}, model {})",
                step.provider.trim(),
                step.model.trim()
            );
            match factory.create_from_config(
                llm_config,
                step.provider.trim(),
                Some(step.model.trim()),
            ) {
                Ok(port) => steps.push(FallbackStep::new(port, step.model.trim())),
                // As in `resolve_chain`: only `UnknownProvider` is ambiguous between "never a
                // provider" and "its feature is off"; every other factory error means the name
                // was recognised and compiled in.
                Err(paladin_llm::provider_factory::ProviderFactoryError::UnknownProvider(_)) => {
                    let normalized = step.provider.trim().to_lowercase().replace('_', "-");
                    if KNOWN_PROVIDER_NAMES.contains(&normalized.as_str()) {
                        problems.push(UnresolvedProvider::NotCompiled { name: label });
                    } else {
                        problems.push(UnresolvedProvider::Unknown { name: label });
                    }
                }
                Err(other) => problems.push(UnresolvedProvider::ConstructionFailed {
                    name: label,
                    reason: other.to_string(),
                }),
            }
        }

        if !problems.is_empty() {
            return Err(AgentRuntimeConfigError::UnresolvedProviders(problems));
        }
        Ok(steps)
    }
}

// ── tool_errors ──────────────────────────────────────────────────────────────

/// How a failed tool (Armament/handoff) call is surfaced to the model
/// (D-33, D-34).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolErrorMode {
    /// Feed the failure back into the model's context and continue --
    /// today's v0.9 behavior, unchanged (D-33).
    FeedToModel,
    /// Fail the run with a structured `PaladinError::ArmamentFailed`-style
    /// error. The new opt-in.
    FailRun,
}

/// Governs whether a failed tool call is fed back to the model or fails
/// the run (D-33, D-34). Default is [`ToolErrorMode::FeedToModel`] --
/// today's behavior, not a new default. This is the one section whose
/// default is a today's-behavior *policy* rather than `enabled: false`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolErrorConfig {
    /// The default mode applied to every tool call not named in
    /// `per_tool`.
    pub mode: ToolErrorMode,
    /// Per-tool-name overrides of `mode`. **Config-file only** -- no
    /// environment variable can populate this map.
    #[serde(default)]
    pub per_tool: HashMap<String, ToolErrorMode>,
}

impl Default for ToolErrorConfig {
    fn default() -> Self {
        Self {
            mode: ToolErrorMode::FeedToModel,
            per_tool: HashMap::new(),
        }
    }
}

impl ToolErrorConfig {
    /// Always valid -- an enum-typed mode and a per-tool override map have
    /// no invalid state to reject.
    pub fn validate(&self) -> Result<(), String> {
        Ok(())
    }
}

impl EnvOverridable for ToolErrorConfig {
    fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) {
        if let Some(v) = read_env_from::<String>(env, "APP_AGENT_RUNTIME_TOOL_ERRORS_MODE") {
            match v.to_ascii_lowercase().as_str() {
                "feed_to_model" => self.mode = ToolErrorMode::FeedToModel,
                "fail_run" => self.mode = ToolErrorMode::FailRun,
                // Unparseable: leave the field at its prior value,
                // matching read_env's own silently-swallowed-parse-error
                // contract.
                _ => {}
            }
        }
        // `per_tool` is config-file only (see module docs) -- no env var
        // reads into this map.
    }
}

// ── structured ───────────────────────────────────────────────────────────────

/// Bounds the structured-output repair loop's retry count (D-26).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StructuredOutputConfig {
    /// How many re-prompt attempts `run_structured` makes after an
    /// initial parse/shape failure, before returning
    /// `PaladinError::StructuredOutputInvalid`.
    pub max_repair_attempts: u32,
}

impl Default for StructuredOutputConfig {
    fn default() -> Self {
        Self {
            max_repair_attempts: 1,
        }
    }
}

impl StructuredOutputConfig {
    /// Always valid -- any `u32` (including `0`, meaning "no repair
    /// attempts") is an acceptable value.
    pub fn validate(&self) -> Result<(), String> {
        Ok(())
    }
}

impl EnvOverridable for StructuredOutputConfig {
    fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) {
        if let Some(v) =
            read_env_from::<u32>(env, "APP_AGENT_RUNTIME_STRUCTURED_MAX_REPAIR_ATTEMPTS")
        {
            self.max_repair_attempts = v;
        }
    }
}

// ── vault_tools ──────────────────────────────────────────────────────────────

/// Whether the built-in `vault_get`/`vault_put` Armaments are wired into a
/// run's arsenal (D-22). Opt-in.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct VaultToolsConfig {
    /// Whether the vault tools are wired at all. `false` out of the box.
    pub enabled: bool,
}

impl VaultToolsConfig {
    /// Always valid -- a single bool has no invalid state to reject.
    pub fn validate(&self) -> Result<(), String> {
        Ok(())
    }
}

impl EnvOverridable for VaultToolsConfig {
    fn apply_env_overrides_from(&mut self, env: EnvLookup<'_>) {
        if let Some(v) = read_env_from::<bool>(env, "APP_AGENT_RUNTIME_VAULT_TOOLS_ENABLED") {
            self.enabled = v;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use config::{Config, File, FileFormat};

    /// A minimal `Settings`-shaped wrapper used to exercise
    /// `agent_runtime`'s deserialization behavior in isolation, without
    /// needing every other required `Settings` field populated.
    #[derive(Debug, Deserialize)]
    struct Wrapper {
        #[serde(default)]
        agent_runtime: AgentRuntimeConfig,
    }

    fn deserialize_wrapper(yaml: &str) -> Wrapper {
        Config::builder()
            .add_source(File::from_str(yaml, FileFormat::Yaml))
            .build()
            .expect("config should build from the inline yaml fixture")
            .try_deserialize()
            .expect("wrapper should deserialize")
    }

    /// Deserializes only the `agent_runtime:` key out of a tracked config
    /// file, ignoring every other field entirely (unlike
    /// `Settings::load_from_file`, which requires every provider block --
    /// including pre-existing, out-of-scope gaps such as
    /// `config.example.yml`'s deliberately-credential-less `llm.ollama`
    /// block -- to be present and well-typed). This isolates the
    /// `agent_runtime` pinning assertion from unrelated config schema
    /// drift.
    fn deserialize_wrapper_from_file(path: &str) -> Wrapper {
        Config::builder()
            .add_source(File::new(path, FileFormat::Yaml))
            .build()
            .unwrap_or_else(|e| panic!("{path} should build: {e}"))
            .try_deserialize()
            .unwrap_or_else(|e| panic!("{path}'s agent_runtime section should deserialize: {e}"))
    }

    /// Test 1: the default `AgentRuntimeConfig` is fully inert -- every
    /// sub-struct that has an `enabled` flag is `false`, every collection
    /// is empty, and `tool_errors.mode` is today's `FeedToModel` behavior
    /// (D-33).
    #[test]
    fn default_agent_runtime_config_is_inert() {
        let config = AgentRuntimeConfig::default();

        assert!(!config.model_call_limit.enabled);
        assert!(!config.token_budget.enabled);
        assert!(!config.tool_call_limit.enabled);
        assert!(config.tool_call_limit.per_tool.is_empty());
        assert!(!config.guardrail.enabled);
        assert!(config.guardrail.rules.is_empty());
        assert!(!config.history_trimmer.enabled);
        assert!(config.history_trimmer.model_context_limits.is_empty());
        assert!(!config.summarization.enabled);
        assert!(!config.vault_recall.enabled);
        assert!(!config.model_retry.enabled);
        assert!(!config.model_fallback.enabled);
        // This is the deliberate "today's-behavior policy" default, not an
        // `enabled: false` flag (D-33).
        assert_eq!(config.tool_errors.mode, ToolErrorMode::FeedToModel);
        assert!(!config.vault_tools.enabled);

        assert!(config.validate().is_ok());
    }

    /// Test 2: `agent_runtime: {}` deserializes to a value equal to
    /// `AgentRuntimeConfig::default()`.
    #[test]
    fn empty_agent_runtime_table_deserializes_to_default() {
        let wrapper = deserialize_wrapper("agent_runtime: {}\n");
        assert_eq!(wrapper.agent_runtime, AgentRuntimeConfig::default());
    }

    /// Test 3: a document with no `agent_runtime` key at all resolves the
    /// field to `AgentRuntimeConfig::default()`.
    #[test]
    fn absent_agent_runtime_section_deserializes_to_default() {
        let wrapper = deserialize_wrapper("{}\n");
        assert_eq!(wrapper.agent_runtime, AgentRuntimeConfig::default());
    }

    /// Test 4: an out-of-range or zero scalar on four representative
    /// sub-structs is rejected by `validate()`, each naming the offending
    /// field.
    #[test]
    fn validate_rejects_zero_and_out_of_range_scalars() {
        let config = ModelCallLimitConfig {
            enabled: true,
            max_calls: 0,
        };
        assert!(config.validate().unwrap_err().contains("max_calls"));

        let config = TokenBudgetConfig {
            enabled: true,
            max_tokens: 0,
        };
        assert!(config.validate().unwrap_err().contains("max_tokens"));

        let config = HistoryTrimmerConfig {
            reserve_for_response: u32::MAX,
            default_context_tokens: 8192,
            ..HistoryTrimmerConfig::default()
        };
        assert!(
            config
                .validate()
                .unwrap_err()
                .contains("reserve_for_response")
        );

        let config = ModelRetryConfig {
            max_attempts: 0,
            ..ModelRetryConfig::default()
        };
        assert!(config.validate().unwrap_err().contains("max_attempts"));
    }

    /// A lookup over an in-memory map: no process-environment read and no mutation (D-09, D-10).
    fn lookup_over<'a>(
        map: &'a HashMap<&'static str, &'static str>,
    ) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| map.get(name).map(|v| (*v).to_string())
    }

    /// Applies `vars` to a default [`AgentRuntimeConfig`] through the injected lookup.
    fn overlay(vars: &[(&'static str, &'static str)]) -> AgentRuntimeConfig {
        let map: HashMap<&'static str, &'static str> = vars.iter().copied().collect();
        let lookup = lookup_over(&map);
        let mut config = AgentRuntimeConfig::default();
        config.apply_env_overrides_from(&lookup);
        config
    }

    /// Test 5: `APP_AGENT_RUNTIME_TOKEN_BUDGET_*` env vars override their
    /// scalar fields; env vars named after a map/list-shaped field have no
    /// effect at all.
    #[test]
    fn env_overrides_apply_to_scalar_fields_only() {
        let config = overlay(&[
            ("APP_AGENT_RUNTIME_TOKEN_BUDGET_ENABLED", "true"),
            ("APP_AGENT_RUNTIME_TOKEN_BUDGET_MAX_TOKENS", "250"),
            // These names follow the documented scheme but target
            // map/list-shaped fields -- no code reads them.
            ("APP_AGENT_RUNTIME_GUARDRAIL_RULES", "[]"),
            ("APP_AGENT_RUNTIME_TOOL_CALL_LIMIT_PER_TOOL", "{}"),
            (
                "APP_AGENT_RUNTIME_HISTORY_TRIMMER_MODEL_CONTEXT_LIMITS",
                "{}",
            ),
        ]);

        assert!(config.token_budget.enabled);
        assert_eq!(config.token_budget.max_tokens, 250);
        assert!(config.guardrail.rules.is_empty());
        assert!(config.tool_call_limit.per_tool.is_empty());
        assert!(config.history_trimmer.model_context_limits.is_empty());
    }

    /// HYG-07 / D-09: one variable per middleware, passed to `AgentRuntimeConfig` only, reaches
    /// every child through the same lookup and sets exactly that field.
    #[test]
    fn one_variable_per_middleware_reaches_its_field_through_the_injected_lookup() {
        let config = overlay(&[
            ("APP_AGENT_RUNTIME_MODEL_CALL_LIMIT_MAX_CALLS", "7"),
            ("APP_AGENT_RUNTIME_TOKEN_BUDGET_ENABLED", "true"),
            ("APP_AGENT_RUNTIME_TOOL_CALL_LIMIT_MAX_CALLS", "9"),
            (
                "APP_AGENT_RUNTIME_GUARDRAIL_PATTERN_SIZE_LIMIT_BYTES",
                "4096",
            ),
            ("APP_AGENT_RUNTIME_HISTORY_TRIMMER_RECALL_LIMIT", "11"),
            (
                "APP_AGENT_RUNTIME_SUMMARIZATION_SUMMARIZER_MODEL",
                "summary-model",
            ),
            ("APP_AGENT_RUNTIME_VAULT_RECALL_TOP_K", "3"),
            ("APP_AGENT_RUNTIME_MODEL_RETRY_MAX_ATTEMPTS", "4"),
            ("APP_AGENT_RUNTIME_MODEL_FALLBACK_ENABLED", "true"),
            ("APP_AGENT_RUNTIME_TOOL_ERRORS_MODE", "fail_run"),
            ("APP_AGENT_RUNTIME_STRUCTURED_MAX_REPAIR_ATTEMPTS", "2"),
            ("APP_AGENT_RUNTIME_VAULT_TOOLS_ENABLED", "true"),
        ]);

        assert_eq!(config.model_call_limit.max_calls, 7);
        assert!(
            !config.model_call_limit.enabled,
            "only the named field changes"
        );
        assert!(config.token_budget.enabled);
        assert_eq!(config.tool_call_limit.max_calls, 9);
        assert_eq!(config.guardrail.pattern_size_limit_bytes, 4096);
        assert_eq!(config.history_trimmer.recall_limit, 11);
        assert_eq!(
            config.summarization.summarizer_model.as_deref(),
            Some("summary-model")
        );
        assert_eq!(config.vault_recall.top_k, 3);
        assert_eq!(config.model_retry.max_attempts, 4);
        assert!(config.model_fallback.enabled);
        assert_eq!(config.tool_errors.mode, ToolErrorMode::FailRun);
        assert_eq!(config.structured.max_repair_attempts, 2);
        assert!(config.vault_tools.enabled);
    }

    /// An empty lookup leaves every section at its default.
    #[test]
    fn an_empty_lookup_leaves_every_field_at_its_default() {
        assert_eq!(overlay(&[]), AgentRuntimeConfig::default());
    }

    /// Values the old `read_env` path refused or ignored behave identically through the lookup:
    /// a non-numeric limit, a non-boolean flag and an unknown mode leave the field unchanged.
    #[test]
    fn invalid_values_are_ignored_through_the_injected_lookup() {
        let config = overlay(&[
            ("APP_AGENT_RUNTIME_MODEL_CALL_LIMIT_MAX_CALLS", "many"),
            ("APP_AGENT_RUNTIME_TOKEN_BUDGET_ENABLED", "yes"),
            ("APP_AGENT_RUNTIME_TOOL_CALL_LIMIT_MAX_CALLS", "-1"),
            ("APP_AGENT_RUNTIME_MODEL_RETRY_RETRY_ON", "sometimes"),
            ("APP_AGENT_RUNTIME_TOOL_ERRORS_MODE", "explode"),
            ("APP_AGENT_RUNTIME_VAULT_RECALL_SCORE_FLOOR", "high"),
        ]);

        assert_eq!(config, AgentRuntimeConfig::default());
    }

    /// The mode and retry-policy spellings are case-insensitive, as before.
    #[test]
    fn mode_spellings_are_case_insensitive_through_the_injected_lookup() {
        let config = overlay(&[
            (
                "APP_AGENT_RUNTIME_MODEL_RETRY_RETRY_ON",
                "TRANSIENT_AND_UNKNOWN",
            ),
            ("APP_AGENT_RUNTIME_TOOL_ERRORS_MODE", "Fail_Run"),
        ]);

        assert_eq!(
            config.model_retry.retry_on,
            RetryOnConfig::TransientAndUnknown
        );
        assert_eq!(config.tool_errors.mode, ToolErrorMode::FailRun);
    }

    /// Test 6: `ModelFallbackConfig` -- the one sub-struct that names an
    /// external system -- exposes provider **names** only. Its field list
    /// is `enabled: bool` and `providers: Vec<String>`; neither name
    /// contains `key`, `secret`, `token` or `password`, and a real
    /// `Debug` rendering never surfaces one either.
    #[test]
    fn config_carries_no_secret_shaped_field() {
        let config = ModelFallbackConfig {
            enabled: true,
            providers: vec!["openai".to_string(), "anthropic".to_string()],
            steps: vec![
                FallbackStepConfig {
                    provider: "anthropic".to_string(),
                    model: "claude-sonnet-4".to_string(),
                },
                FallbackStepConfig {
                    provider: "kimi".to_string(),
                    model: "kimi-k2".to_string(),
                },
            ],
        };
        let rendered = format!("{config:?}").to_ascii_lowercase();
        for banned in ["key", "secret", "token", "password"] {
            assert!(
                !rendered.contains(banned),
                "ModelFallbackConfig's Debug output unexpectedly mentions '{banned}': \
                 {rendered}"
            );
        }
    }

    /// Test 7 (Task 2): loading the tracked `config.test.yml` (no
    /// `agent_runtime:` key) resolves every section to
    /// `AgentRuntimeConfig::default()` and `Settings::validate()`
    /// succeeds. This backs the narrowest honest form of MIGRATION §9.5's
    /// obligation for this phase: this plan adds no server-boot behavior,
    /// so the claim is exactly "a config file with no `agent_runtime:` key
    /// resolves every section to inert". The **full** v0.9-config boot
    /// test across every subsystem is SHIP-02 / Phase 29 scope -- not
    /// discharged here. Reads the tracked `config.test.yml` only, never a
    /// developer's untracked local `config.yml` (Phase 24's carried
    /// concern: that file is known not to deserialize).
    #[test]
    fn v0_9_config_resolves_every_agent_runtime_section_inert() {
        let settings = crate::config::settings::Settings::load_from_file("config.test.yml")
            .expect("config.test.yml should load");
        assert_eq!(settings.agent_runtime, AgentRuntimeConfig::default());
        assert!(settings.validate().is_ok());
    }

    /// Test 8 (Task 2): the `agent_runtime:` block in the tracked
    /// `config.example.yml`, with every field written out explicitly,
    /// deserializes to a value equal to `AgentRuntimeConfig::default()` --
    /// so the documented example and the code default cannot silently
    /// drift apart.
    #[test]
    fn example_config_agent_runtime_block_round_trips_to_default() {
        let wrapper = deserialize_wrapper_from_file("config.example.yml");
        assert_eq!(wrapper.agent_runtime, AgentRuntimeConfig::default());
    }

    /// Test 9 (Task 2): `AgentRuntimeConfig::default().validate()`
    /// succeeds, and so does every sub-struct's own
    /// `Default::default().validate()`.
    #[test]
    fn every_sub_struct_validates_under_its_own_default() {
        assert!(AgentRuntimeConfig::default().validate().is_ok());
        assert!(ModelCallLimitConfig::default().validate().is_ok());
        assert!(TokenBudgetConfig::default().validate().is_ok());
        assert!(ToolCallLimitConfig::default().validate().is_ok());
        assert!(GuardrailConfig::default().validate().is_ok());
        assert!(HistoryTrimmerConfig::default().validate().is_ok());
        assert!(SummarizationConfig::default().validate().is_ok());
        assert!(VaultRecallConfig::default().validate().is_ok());
        assert!(ModelRetryConfig::default().validate().is_ok());
        assert!(ModelFallbackConfig::default().validate().is_ok());
        assert!(ToolErrorConfig::default().validate().is_ok());
        assert!(StructuredOutputConfig::default().validate().is_ok());
        assert!(VaultToolsConfig::default().validate().is_ok());
    }

    // ── paced fallback chains (plan 43-06, PACE-02, D-03) ───────────────

    /// A primary that answers a 429 (7 s) then a text, and a backup that answers at once.
    fn rate_limited_primary_and_backup() -> (
        Arc<paladin_llm::mock::MockLlmAdapter>,
        Arc<paladin_llm::mock::MockLlmAdapter>,
    ) {
        use paladin_llm::mock::{MockLlmAdapter, MockScriptEntry};
        use paladin_ports::output::llm_port::LlmError;

        let primary = Arc::new(
            MockLlmAdapter::new()
                .with_provider_name("primary")
                .with_script(vec![
                    MockScriptEntry::Error(LlmError::rate_limited(Some(Duration::from_secs(7)))),
                    MockScriptEntry::Text("from primary".to_string()),
                ]),
        );
        let backup = Arc::new(
            MockLlmAdapter::new()
                .with_provider_name("backup")
                .with_response("from backup"),
        );
        (primary, backup)
    }

    /// Install `middleware`'s port the way a service would, call it once, and return the name of
    /// the provider that served the response.
    async fn served_by_through(middleware: &ModelFallbackMiddleware) -> String {
        use crate::application::services::paladin::middleware::{ModelCallContext, PromptAssembly};
        use crate::core::base::entity::Entity;
        use crate::core::platform::container::paladin::{MaxLoops, PaladinData};
        use paladin_core::platform::container::prompt::{PromptItem, PromptType, UserPrompt};
        use paladin_llm::fallback::SERVED_BY_METADATA_KEY;
        use paladin_ports::output::llm_port::LlmRequest;

        let paladin = Entity::new(
            PaladinData {
                system_prompt: "system".to_string(),
                max_loops: MaxLoops::Fixed(1),
                ..Default::default()
            },
            None,
        );
        let assembly = PromptAssembly::new("system", "input", "", vec![], None);
        let mut cx = ModelCallContext::new(uuid::Uuid::new_v4(), &paladin, assembly);
        middleware
            .before_model(&mut cx)
            .await
            .expect("installing the override cannot fail");
        let port = cx.llm_override.take().expect("the chain is installed");
        let prompt = PromptItem::new(PromptType::User(UserPrompt {
            query: "quest".to_string(),
            context: None,
        }))
        .expect("prompt");
        let response = port
            .generate(LlmRequest::new("mock-model", prompt))
            .await
            .expect("the chain serves");
        response
            .metadata
            .get(SERVED_BY_METADATA_KEY)
            .cloned()
            .expect("a fallback chain stamps the serving provider")
    }

    /// Default dependencies carry an in-process wiring built from `treasurer.cadence`'s own
    /// defaults, so a config-built chain is paced unless the caller opts out.
    #[test]
    fn default_deps_carry_an_in_process_cadence() {
        let defaults = CadenceConfig::default();
        assert!(
            defaults.policy().is_ok(),
            "the default cadence policy validates, so `default_cadence` never falls back to None"
        );
        let wiring = AgentRuntimeDeps::default()
            .cadence
            .expect("a default dependency set carries pacing");
        assert_eq!(*wiring.settings(), defaults.settings());
    }

    /// With a wiring the chain paces: the 429 is retried on the primary after its gate and the
    /// backup is never reached.
    #[tokio::test(start_paused = true)]
    async fn fallback_middleware_installs_the_paced_chain_when_cadence_is_present() {
        let wiring = AgentRuntimeDeps::default().cadence.expect("default wiring");
        let (primary, backup) = rate_limited_primary_and_backup();
        let providers: Vec<Arc<dyn LlmPort>> = vec![primary.clone(), backup.clone()];
        let middleware = fallback_middleware(providers, Some(&wiring)).expect("non-empty chain");

        let start = tokio::time::Instant::now();
        let served_by = served_by_through(&middleware).await;

        assert_eq!(served_by, "primary");
        assert_eq!(primary.call_count(), 2);
        assert_eq!(backup.call_count(), 0);
        assert!(
            start.elapsed() >= Duration::from_secs(7),
            "{:?}",
            start.elapsed()
        );
    }

    /// Without a wiring the chain is the plain one: a 429 hops at once, as before this phase.
    #[tokio::test(start_paused = true)]
    async fn fallback_middleware_without_cadence_hops_on_a_429() {
        let (primary, backup) = rate_limited_primary_and_backup();
        let providers: Vec<Arc<dyn LlmPort>> = vec![primary.clone(), backup.clone()];
        let middleware = fallback_middleware(providers, None).expect("non-empty chain");

        let start = tokio::time::Instant::now();
        let served_by = served_by_through(&middleware).await;

        assert_eq!(served_by, "backup");
        assert_eq!(primary.call_count(), 1);
        assert_eq!(start.elapsed(), Duration::ZERO);
    }

    /// Opting out through the dependencies reaches `build_chain`: a config-built chain with
    /// `cadence: None` still builds, and so does one with the default wiring.
    ///
    /// The provider credential comes from an injected lookup (`build_chain_with_env`), so the
    /// test neither reads nor writes the process environment.
    #[test]
    fn build_chain_with_model_fallback_builds_paced_and_unpaced() {
        let config = AgentRuntimeConfig {
            model_fallback: ModelFallbackConfig {
                enabled: true,
                providers: vec!["openai".to_string()],
                ..ModelFallbackConfig::default()
            },
            ..AgentRuntimeConfig::default()
        };
        let map = HashMap::from([("OPENAI_API_KEY", "test-key")]);
        let lookup = lookup_over(&map);
        let paced = config.build_chain_with_env(&AgentRuntimeDeps::default(), &lookup);
        let unpaced = config.build_chain_with_env(
            &AgentRuntimeDeps {
                cadence: None,
                ..AgentRuntimeDeps::default()
            },
            &lookup,
        );
        for chain in [paced, unpaced] {
            let chain = chain.expect("a resolvable provider builds");
            assert_eq!(chain.len(), 1);
            assert_eq!(chain[0].name(), "model_fallback");
        }
    }

    // ── ModelFallbackConfig::resolve_chain (plan 26-10, D-12) ───────────

    /// Test 1: `{ enabled: true, providers: ["openai", "deepseek"] }`
    /// resolves to two ports, in that order. Both are default-compiled
    /// features, so this runs under both the default and `--all-features`
    /// builds; credentials come only from the factory's own env path
    /// (D-12) -- here an injected lookup over a map, so the process
    /// environment is neither read nor written.
    #[test]
    fn resolve_chain_builds_ports_in_configured_order() {
        let map = HashMap::from([
            ("OPENAI_API_KEY", "test-key"),
            ("DEEPSEEK_API_KEY", "test-key"),
        ]);
        let lookup = lookup_over(&map);

        let config = ModelFallbackConfig {
            enabled: true,
            providers: vec!["openai".to_string(), "deepseek".to_string()],
            ..ModelFallbackConfig::default()
        };
        let factory = LlmProviderFactory::new();
        let result = config.resolve_chain_with_env(&factory, &lookup);

        let chain = result.expect("both providers are compiled and credentialed");
        assert_eq!(chain.len(), 2);
        assert_eq!(chain[0].get_provider_name(), "openai");
        assert_eq!(chain[1].get_provider_name(), "deepseek");
    }

    /// Test 2: two entirely bogus names both surface in the SAME typed
    /// error, not just the first (D-12: an operator learns about every
    /// typo at once).
    #[test]
    fn unknown_provider_is_a_typed_error_listing_every_offender() {
        let config = ModelFallbackConfig {
            enabled: true,
            providers: vec![
                "totally-bogus-one".to_string(),
                "totally-bogus-two".to_string(),
            ],
            ..ModelFallbackConfig::default()
        };
        let factory = LlmProviderFactory::new();
        // `Vec<Arc<dyn LlmPort>>` is not `Debug` (a trait object), so
        // `.unwrap_err()` cannot be used here -- match instead.
        let err = match config.resolve_chain(&factory) {
            Err(e) => e,
            Ok(_) => panic!("two bogus provider names must not resolve"),
        };

        let AgentRuntimeConfigError::UnresolvedProviders(problems) = &err else {
            panic!("expected UnresolvedProviders, got {err:?}");
        };
        assert_eq!(problems.len(), 2);
        assert!(matches!(
            &problems[0],
            UnresolvedProvider::Unknown { name } if name == "totally-bogus-one"
        ));
        assert!(matches!(
            &problems[1],
            UnresolvedProvider::Unknown { name } if name == "totally-bogus-two"
        ));
        let message = err.to_string();
        assert!(message.contains("totally-bogus-one"), "{message}");
        assert!(message.contains("totally-bogus-two"), "{message}");
    }

    /// Test 3: `"ollama"` is a REAL provider name, but this crate's default
    /// feature set (`llm-openai`, `llm-anthropic`, `llm-deepseek`) does not
    /// compile it in -- reported as `NotCompiled`, never `Unknown`.
    /// Deliberately run under the DEFAULT feature set, not
    /// `--all-features`: under `--all-features` every `KNOWN_PROVIDER_NAMES`
    /// entry is compiled, so no name can ever exercise this branch (there
    /// would be nothing left "not compiled" to name) -- corrected from the
    /// plan's stated `--all-features` invocation for this one test
    /// (deviation, Rule 3).
    #[cfg(not(feature = "llm-ollama"))]
    #[test]
    fn uncompiled_provider_is_reported_distinctly_from_unknown() {
        let config = ModelFallbackConfig {
            enabled: true,
            providers: vec!["ollama".to_string()],
            ..ModelFallbackConfig::default()
        };
        let factory = LlmProviderFactory::new();
        let err = match config.resolve_chain(&factory) {
            Err(e) => e,
            Ok(_) => panic!("ollama must not resolve when its feature is not compiled in"),
        };

        let AgentRuntimeConfigError::UnresolvedProviders(problems) = &err else {
            panic!("expected UnresolvedProviders, got {err:?}");
        };
        assert_eq!(
            problems,
            &vec![UnresolvedProvider::NotCompiled {
                name: "ollama".to_string()
            }]
        );
        assert!(err.to_string().contains("not compiled into this build"));
    }

    /// Test 4: `enabled: false` (the default) resolves to no chain and
    /// never touches the factory -- an invalid/unresolvable `providers`
    /// list has zero effect while disabled.
    #[test]
    fn disabled_config_resolves_to_no_chain() {
        let config = ModelFallbackConfig {
            enabled: false,
            providers: vec!["this-would-be-unresolvable".to_string()],
            ..ModelFallbackConfig::default()
        };
        let factory = LlmProviderFactory::new();
        // `Vec<Arc<dyn LlmPort>>` is not `Debug`/`PartialEq` (a trait
        // object), so `assert_eq!` against `Vec::new()` cannot be used --
        // `.is_empty()` instead.
        match config.resolve_chain(&factory) {
            Ok(chain) => assert!(chain.is_empty()),
            Err(e) => panic!("a disabled config must never fail to resolve: {e}"),
        }
    }

    /// Test 5: resolution reads credentials from the factory's existing
    /// env/config path only -- `ModelFallbackConfig` itself contributes no
    /// credential, and a resolved port still works when the ONLY source of
    /// its credential is that env var (here an injected lookup over a map).
    #[test]
    fn config_holds_no_credential() {
        let map = HashMap::from([("OPENAI_API_KEY", "test-key")]);
        let lookup = lookup_over(&map);

        let config = ModelFallbackConfig {
            enabled: true,
            providers: vec!["openai".to_string()],
            ..ModelFallbackConfig::default()
        };
        let factory = LlmProviderFactory::new();
        let result = config.resolve_chain_with_env(&factory, &lookup);

        let chain = result.expect("openai resolves once its credential is in the environment");
        assert_eq!(chain.len(), 1);
        assert_eq!(chain[0].get_provider_name(), "openai");
    }

    /// Test 6: `ModelRetryConfig::default()` converts to a `RetryPolicy`
    /// equal to `RetryPolicy::default()`, field for field.
    #[test]
    fn model_retry_config_maps_to_retry_policy_defaults() {
        let converted: RetryPolicy = (&ModelRetryConfig::default()).into();
        assert_eq!(converted, RetryPolicy::default());
    }

    // ── ModelFallbackConfig::steps (plan 50-14, D-15, RESEARCH OQ7) ─────

    fn step_config(provider: &str, model: &str) -> FallbackStepConfig {
        FallbackStepConfig {
            provider: provider.to_string(),
            model: model.to_string(),
        }
    }

    fn steps_config(steps: Vec<FallbackStepConfig>) -> ModelFallbackConfig {
        ModelFallbackConfig {
            enabled: true,
            steps,
            ..ModelFallbackConfig::default()
        }
    }

    /// A `llm:` section with an Anthropic and a DeepSeek block, each carrying a literal key so
    /// resolution reads no environment variable.
    fn two_block_llm_config() -> LlmConfig {
        LlmConfig {
            anthropic: Some(
                paladin_llm::config::llm::LlmProviderConfig::new("test-anthropic-key")
                    .with_default_model("block-anthropic-default"),
            ),
            deepseek: Some(
                paladin_llm::config::llm::LlmProviderConfig::new("test-deepseek-key")
                    .with_default_model("block-deepseek-default"),
            ),
            ..LlmConfig::default()
        }
    }

    #[test]
    fn steps_deserialize_from_yaml_and_providers_only_configs_are_unchanged() {
        let wrapper = deserialize_wrapper(
            r#"
agent_runtime:
  model_fallback:
    enabled: true
    steps:
      - { provider: anthropic, model: m1 }
      - { provider: kimi, model: m2 }
"#,
        );
        let fallback = wrapper.agent_runtime.model_fallback;
        assert!(fallback.enabled);
        assert!(fallback.providers.is_empty());
        assert_eq!(
            fallback.steps,
            vec![step_config("anthropic", "m1"), step_config("kimi", "m2")]
        );
        assert!(fallback.validate().is_ok());

        let wrapper = deserialize_wrapper(
            r#"
agent_runtime:
  model_fallback:
    enabled: true
    providers: [openai, deepseek]
"#,
        );
        let fallback = wrapper.agent_runtime.model_fallback;
        assert!(
            fallback.steps.is_empty(),
            "an existing config gains no steps"
        );
        assert_eq!(fallback.providers, ["openai", "deepseek"]);
        assert!(fallback.validate().is_ok());
    }

    #[test]
    fn providers_and_steps_together_are_a_validation_error_naming_both_keys() {
        let config = ModelFallbackConfig {
            enabled: true,
            providers: vec!["openai".to_string()],
            steps: vec![step_config("anthropic", "m1")],
        };
        let message = config.validate().unwrap_err();
        assert!(
            message.contains("model_fallback.providers"),
            "names providers: {message}"
        );
        assert!(
            message.contains("model_fallback.steps"),
            "names steps: {message}"
        );
        assert!(
            AgentRuntimeConfig {
                model_fallback: config,
                ..AgentRuntimeConfig::default()
            }
            .validate()
            .is_err(),
            "the section validator is reached from the whole config"
        );
    }

    #[test]
    fn enabled_with_neither_providers_nor_steps_names_both_keys() {
        let config = ModelFallbackConfig {
            enabled: true,
            ..ModelFallbackConfig::default()
        };
        let message = config.validate().unwrap_err();
        assert!(message.contains("model_fallback.providers"), "{message}");
        assert!(message.contains("model_fallback.steps"), "{message}");
    }

    #[test]
    fn a_step_with_an_empty_provider_or_model_names_its_index() {
        let message = steps_config(vec![step_config("anthropic", "m1"), step_config("", "m2")])
            .validate()
            .unwrap_err();
        assert!(message.contains("steps[1].provider"), "{message}");

        let message = steps_config(vec![step_config("anthropic", "  ")])
            .validate()
            .unwrap_err();
        assert!(message.contains("steps[0].model"), "{message}");
    }

    #[test]
    fn a_disabled_section_is_not_inspected() {
        let config = ModelFallbackConfig {
            enabled: false,
            providers: vec!["openai".to_string()],
            steps: vec![step_config("", "")],
        };
        assert!(config.validate().is_ok());
    }

    #[test]
    fn resolve_steps_builds_each_step_with_its_own_model_from_the_llm_blocks() {
        let config = steps_config(vec![
            step_config("anthropic", "step-model-one"),
            step_config("deepseek", "step-model-two"),
        ]);
        let steps = config
            .resolve_steps(&LlmProviderFactory::new(), Some(&two_block_llm_config()))
            .expect("both providers are compiled and carry a key in their block");

        assert_eq!(steps.len(), 2);
        assert_eq!(steps[0].port.get_provider_name(), "anthropic");
        assert_eq!(steps[0].model, "step-model-one");
        assert_eq!(steps[1].port.get_provider_name(), "deepseek");
        assert_eq!(steps[1].model, "step-model-two");
    }

    #[test]
    fn resolve_steps_on_a_disabled_section_builds_nothing() {
        let config = ModelFallbackConfig {
            enabled: false,
            steps: vec![step_config("totally-bogus", "m")],
            ..ModelFallbackConfig::default()
        };
        let steps = config
            .resolve_steps(&LlmProviderFactory::new(), None)
            .expect("a disabled section never fails to resolve");
        assert!(steps.is_empty());
    }

    #[test]
    fn resolve_steps_collects_every_failure_naming_provider_index_and_model() {
        let config = steps_config(vec![
            step_config("totally-bogus", "bogus-model"),
            step_config("anthropic", "ok-model"),
            // A real provider whose block names a variable that is not set: recognised, but its
            // key cannot be resolved.
            step_config("deepseek", "unkeyed-model"),
        ]);
        let llm = LlmConfig {
            deepseek: Some(paladin_llm::config::llm::LlmProviderConfig::new(
                "${PALADIN_TEST_50_14_UNSET_KEY_VARIABLE}",
            )),
            ..two_block_llm_config()
        };
        let err = match config.resolve_steps(&LlmProviderFactory::new(), Some(&llm)) {
            Err(e) => e,
            Ok(_) => panic!("a bogus provider and an unresolvable key must not resolve"),
        };

        let AgentRuntimeConfigError::UnresolvedProviders(problems) = &err else {
            panic!("expected UnresolvedProviders, got {err:?}");
        };
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(
            matches!(&problems[0], UnresolvedProvider::Unknown { name }
                if name.contains("totally-bogus") && name.contains("step 0") && name.contains("bogus-model")),
            "{:?}",
            problems[0]
        );
        assert!(
            matches!(&problems[1], UnresolvedProvider::ConstructionFailed { name, .. }
                if name.contains("deepseek") && name.contains("step 2") && name.contains("unkeyed-model")),
            "{:?}",
            problems[1]
        );
        let message = err.to_string();
        assert!(!message.contains("test-anthropic-key"), "{message}");
    }

    #[test]
    fn build_chain_builds_a_steps_chain_paced_and_unpaced() {
        let config = AgentRuntimeConfig {
            model_fallback: steps_config(vec![
                step_config("anthropic", "m1"),
                step_config("deepseek", "m2"),
            ]),
            ..AgentRuntimeConfig::default()
        };
        for cadence in [None, AgentRuntimeDeps::default().cadence] {
            let deps = AgentRuntimeDeps {
                cadence,
                llm_config: Some(two_block_llm_config()),
                ..AgentRuntimeDeps::default()
            };
            let chain = config.build_chain(&deps).expect("both steps resolve");
            assert_eq!(chain.len(), 1);
            assert_eq!(chain[0].name(), "model_fallback");
        }
    }

    #[test]
    fn build_chain_reports_an_unresolvable_step_and_a_providers_steps_clash() {
        let config = AgentRuntimeConfig {
            model_fallback: steps_config(vec![step_config("totally-bogus", "m1")]),
            ..AgentRuntimeConfig::default()
        };
        let err = match config.build_chain(&AgentRuntimeDeps::default()) {
            Err(e) => e,
            Ok(_) => panic!("a bogus step must not build"),
        };
        assert!(err.to_string().contains("totally-bogus"), "{err}");

        let clash = AgentRuntimeConfig {
            model_fallback: ModelFallbackConfig {
                enabled: true,
                providers: vec!["openai".to_string()],
                steps: vec![step_config("anthropic", "m1")],
            },
            ..AgentRuntimeConfig::default()
        };
        let err = match clash.build_chain(&AgentRuntimeDeps::default()) {
            Err(e) => e,
            Ok(_) => panic!("providers and steps together must not build"),
        };
        let message = err.to_string();
        assert!(message.contains("providers"), "{message}");
        assert!(message.contains("steps"), "{message}");
    }

    #[test]
    fn default_deps_carry_no_llm_config() {
        assert!(AgentRuntimeDeps::default().llm_config.is_none());
    }

    // ── AgentRuntimeConfig::build_chain (plan 26-20, D-10) ──────────────

    fn mock_llm_port() -> Arc<dyn LlmPort> {
        Arc::new(paladin_llm::mock::MockLlmAdapter::new().with_response("ack"))
    }

    fn in_memory_garrison() -> Arc<dyn GarrisonPort> {
        Arc::new(
            paladin_memory::garrison::in_memory_garrison::InMemoryGarrison::new(
                paladin_core::platform::container::garrison::GarrisonConfig::default(),
            ),
        )
    }

    fn in_memory_vault() -> Arc<dyn VaultPort> {
        Arc::new(paladin_memory::vault::InMemoryVault::new())
    }

    fn full_deps() -> AgentRuntimeDeps {
        AgentRuntimeDeps {
            llm_port: Some(mock_llm_port()),
            garrison: Some(in_memory_garrison()),
            vault: Some(in_memory_vault()),
            ..AgentRuntimeDeps::default()
        }
    }

    /// Test 1: a fully-disabled config assembles no middleware -- the
    /// inertness guarantee proven at the assembly point, not only at the
    /// config point (`default_agent_runtime_config_is_inert` proves the
    /// latter).
    #[test]
    fn build_chain_on_a_default_config_returns_an_empty_chain() {
        let config = AgentRuntimeConfig::default();
        let chain = config
            .build_chain(&AgentRuntimeDeps::default())
            .expect("a fully-disabled config never fails to build");
        assert!(chain.is_empty());
    }

    /// Test 2: with three dependency-free sections enabled, exactly three
    /// middlewares are returned -- no extra, no missing.
    #[test]
    fn build_chain_assembles_only_enabled_sections() {
        let config = AgentRuntimeConfig {
            model_call_limit: ModelCallLimitConfig {
                enabled: true,
                max_calls: 10,
            },
            guardrail: GuardrailConfig {
                enabled: true,
                ..GuardrailConfig::default()
            },
            model_retry: ModelRetryConfig {
                enabled: true,
                ..ModelRetryConfig::default()
            },
            ..AgentRuntimeConfig::default()
        };
        let chain = config
            .build_chain(&AgentRuntimeDeps::default())
            .expect("three dependency-free sections must build");
        assert_eq!(chain.len(), 3);
    }

    /// Test 3: with every config-driven section enabled (and every
    /// dependency supplied), the returned sequence of `name()` values
    /// equals the documented fixed order by EXACT comparison -- limits
    /// (three), guardrail, trimmer/summarizer (one slot: summarization
    /// wins when both are enabled), recall, resilience (two). The
    /// documented order's "protocol" position has no `AgentRuntimeConfig`
    /// sub-struct (D-36) and is therefore not part of `build_chain`'s own
    /// output -- see `build_chain`'s rustdoc.
    ///
    /// The provider credential is an injected lookup (`build_chain_with_env`), so no
    /// process-environment write (and no `serial` group) is involved.
    #[test]
    fn build_chain_uses_the_documented_fixed_order() {
        let config = AgentRuntimeConfig {
            model_call_limit: ModelCallLimitConfig {
                enabled: true,
                max_calls: 10,
            },
            token_budget: TokenBudgetConfig {
                enabled: true,
                max_tokens: 1000,
            },
            tool_call_limit: ToolCallLimitConfig {
                enabled: true,
                ..ToolCallLimitConfig::default()
            },
            guardrail: GuardrailConfig {
                enabled: true,
                ..GuardrailConfig::default()
            },
            summarization: SummarizationConfig {
                enabled: true,
                ..SummarizationConfig::default()
            },
            vault_recall: VaultRecallConfig {
                enabled: true,
                ..VaultRecallConfig::default()
            },
            model_retry: ModelRetryConfig {
                enabled: true,
                ..ModelRetryConfig::default()
            },
            model_fallback: ModelFallbackConfig {
                enabled: true,
                providers: vec!["openai".to_string()],
                ..ModelFallbackConfig::default()
            },
            ..AgentRuntimeConfig::default()
        };

        let map = HashMap::from([("OPENAI_API_KEY", "test-key")]);
        let chain = config.build_chain_with_env(&full_deps(), &lookup_over(&map));
        let chain = chain.expect("every section here is fully supplied");

        let names: Vec<&str> = chain.iter().map(|m| m.name()).collect();
        assert_eq!(
            names,
            vec![
                "model_call_limit",
                "token_budget",
                "tool_call_limit",
                "guardrail",
                "summarization",
                "vault_recall",
                "model_retry",
                "model_fallback",
            ]
        );
    }

    /// Test 4: an invalid guardrail regex AND two unknown fallback
    /// providers together produce ONE error naming all three problems --
    /// never just the first (T-26-64).
    #[test]
    fn build_chain_reports_every_configuration_failure_at_once() {
        let config = AgentRuntimeConfig {
            guardrail: GuardrailConfig {
                enabled: true,
                rules: vec![GuardrailRuleConfig {
                    name: "bad".to_string(),
                    target: GuardrailTarget::Prompt,
                    pattern: "(unclosed".to_string(),
                    on_match: GuardrailOnMatch::Fail,
                }],
                ..GuardrailConfig::default()
            },
            model_fallback: ModelFallbackConfig {
                enabled: true,
                providers: vec![
                    "totally-bogus-one".to_string(),
                    "totally-bogus-two".to_string(),
                ],
                ..ModelFallbackConfig::default()
            },
            ..AgentRuntimeConfig::default()
        };

        let err = match config.build_chain(&AgentRuntimeDeps::default()) {
            Err(e) => e,
            Ok(_) => panic!("an invalid guardrail and two bogus providers must not build"),
        };
        let AgentRuntimeConfigError::BuildFailed(problems) = &err else {
            panic!("expected BuildFailed, got {err:?}");
        };
        assert_eq!(problems.len(), 3, "{problems:?}");
        let message = err.to_string();
        assert!(message.contains("guardrail"), "{message}");
        assert!(message.contains("totally-bogus-one"), "{message}");
        assert!(message.contains("totally-bogus-two"), "{message}");
    }

    /// Test 5: enabling `vault_recall` without `deps.vault`, or
    /// `summarization` without `deps.garrison`, is a typed error naming the
    /// missing dependency -- never a silently-skipped section.
    #[test]
    fn build_chain_requires_the_dependency_a_section_needs() {
        let vault_recall_only = AgentRuntimeConfig {
            vault_recall: VaultRecallConfig {
                enabled: true,
                ..VaultRecallConfig::default()
            },
            ..AgentRuntimeConfig::default()
        };
        let err = match vault_recall_only.build_chain(&AgentRuntimeDeps::default()) {
            Err(e) => e,
            Ok(_) => panic!("vault_recall without a vault must not silently build"),
        };
        let AgentRuntimeConfigError::BuildFailed(problems) = &err else {
            panic!("expected BuildFailed, got {err:?}");
        };
        assert!(
            problems.iter().any(|p| p.contains("vault_recall")),
            "{problems:?}"
        );

        let summarization_only = AgentRuntimeConfig {
            summarization: SummarizationConfig {
                enabled: true,
                ..SummarizationConfig::default()
            },
            ..AgentRuntimeConfig::default()
        };
        // Supply an llm_port but deliberately withhold garrison.
        let deps = AgentRuntimeDeps {
            llm_port: Some(mock_llm_port()),
            ..AgentRuntimeDeps::default()
        };
        let err = match summarization_only.build_chain(&deps) {
            Err(e) => e,
            Ok(_) => panic!("summarization without a garrison must not silently build"),
        };
        let AgentRuntimeConfigError::BuildFailed(problems) = &err else {
            panic!("expected BuildFailed, got {err:?}");
        };
        assert!(
            problems.iter().any(|p| p.contains("summarization")),
            "{problems:?}"
        );
    }

    /// Test 6: a section with an invalid pattern but `enabled: false` does
    /// not fail `build_chain` -- a disabled section is never constructed,
    /// not even to validate it.
    #[test]
    fn a_disabled_section_is_never_constructed() {
        let config = AgentRuntimeConfig {
            guardrail: GuardrailConfig {
                enabled: false,
                rules: vec![GuardrailRuleConfig {
                    name: "bad".to_string(),
                    target: GuardrailTarget::Prompt,
                    pattern: "(unclosed".to_string(),
                    on_match: GuardrailOnMatch::Fail,
                }],
                ..GuardrailConfig::default()
            },
            ..AgentRuntimeConfig::default()
        };
        let chain = config
            .build_chain(&AgentRuntimeDeps::default())
            .expect("a disabled section, however invalid, must never fail build_chain");
        assert!(chain.is_empty());
    }
}
